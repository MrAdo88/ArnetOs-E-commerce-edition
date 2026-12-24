//! Slimme Betalingsherinneringen-keten (Debiteuren-opvolging in 3 treden):
//!
//! - Trede 1 (≥ 7 dagen over vervaldatum): vriendelijke herinnering
//! - Trede 2 (≥ 14 dagen over vervaldatum): zakelijke 2e herinnering
//! - Trede 3 (≥ 21 dagen over vervaldatum): laatste aanmaning (sommatie)
//!
//! Veiligheid:
//! - Stopt direct zodra een factuur op `betaald` staat (of via een bankafschrift is gekoppeld).
//! - Verstuurt NOOIT automatisch een e-mail: elke trede maakt een kant-en-klaar conceptvoorstel
//!   in `approvals.rs` (`ACTIE`) dat de ondernemer eerst goedkeurt.
//! - Deduplicatie via `UNIQUE(invoice_id, stage)` in `reminder_log`.

use crate::approvals::{self, Request, ACTIE};
use crate::db::{err, euro, Cents};
use crate::facturatie;
use crate::store::{append_log, emergency_active, load_settings, now, Paths};
use crate::tasks;
use chrono::{Local, NaiveDate};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const ACTOR: &str = "Herinneringen-keten";

pub const STAGE_DAYS: [(i64, i64, &str); 3] = [
    (1, 7, "Trede 1 — Vriendelijke herinnering (7+ dagen)"),
    (2, 14, "Trede 2 — Zakelijke 2e herinnering (14+ dagen)"),
    (3, 21, "Trede 3 — Laatste aanmaning (21+ dagen)"),
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReminderCandidate {
    pub invoice_id: i64,
    pub invoice_number: String,
    pub customer_name: String,
    pub customer_email: String,
    pub due_date: String,
    pub days_overdue: i64,
    pub total_cents: Cents,
    /// Hoogst voorgestelde trede tot nu toe (0 = nog geen).
    pub last_stage: i64,
    /// Volgende geadviseerde trede (`Some(1..=3)` als aan de beurt, anders `None`).
    pub next_stage: Option<i64>,
    pub next_stage_label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReminderHistoryRow {
    pub id: i64,
    pub invoice_id: i64,
    pub invoice_number: String,
    pub customer_name: String,
    pub stage: i64,
    pub approval_id: Option<i64>,
    pub status: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReminderChainOverview {
    pub generated_date: String,
    pub overdue_count: usize,
    pub overdue_total_cents: Cents,
    pub actionable_count: usize,
    pub candidates: Vec<ReminderCandidate>,
    pub history: Vec<ReminderHistoryRow>,
}

fn stage_label(stage: i64) -> &'static str {
    STAGE_DAYS
        .iter()
        .find(|(s, _, _)| *s == stage)
        .map(|(_, _, l)| *l)
        .unwrap_or("Herinnering")
}

pub fn overview(conn: &Connection) -> Result<ReminderChainOverview, String> {
    overview_at(conn, Local::now().date_naive())
}

pub fn overview_at(conn: &Connection, today: NaiveDate) -> Result<ReminderChainOverview, String> {
    let today_s = today.format("%Y-%m-%d").to_string();

    // Lees hoogste bestaande trede per factuur uit reminder_log
    let mut max_stage: HashMap<i64, i64> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT invoice_id, MAX(stage) FROM reminder_log GROUP BY invoice_id")
            .map_err(err)?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).map_err(err)?;
        for row in rows {
            let (inv_id, st) = row.map_err(err)?;
            max_stage.insert(inv_id, st);
        }
    }

    let invoices = facturatie::list(conn, 2_000)?;
    let mut candidates = Vec::new();
    let mut overdue_total_cents: Cents = 0;

    for inv in invoices.into_iter().filter(|i| i.status == facturatie::VERSTUURD) {
        let Some(due_s) = inv.due_date.as_deref() else { continue };
        let Ok(due) = NaiveDate::parse_from_str(due_s, "%Y-%m-%d") else { continue };
        let days_overdue = (today - due).num_days();
        if days_overdue <= 0 {
            continue;
        }
        overdue_total_cents += inv.totals.total_cents;
        let last_stage = *max_stage.get(&inv.id).unwrap_or(&0);
        let eligible_stage = if days_overdue >= 21 {
            3
        } else if days_overdue >= 14 {
            2
        } else if days_overdue >= 7 {
            1
        } else {
            0
        };
        let next_stage = if eligible_stage > last_stage {
            Some(last_stage + 1)
        } else {
            None
        };
        let next_stage_label = next_stage.map(|s| stage_label(s).to_string()).unwrap_or_else(|| {
            if last_stage >= 3 {
                "Alle 3 treden voorgesteld".into()
            } else {
                format!("Wacht op trede {} (vanaf {} dagen)", last_stage + 1, STAGE_DAYS[last_stage as usize].1)
            }
        });
        candidates.push(ReminderCandidate {
            invoice_id: inv.id,
            invoice_number: inv.number.unwrap_or_else(|| format!("#{}", inv.id)),
            customer_name: inv.customer_name,
            customer_email: inv.customer_email,
            due_date: due_s.into(),
            days_overdue,
            total_cents: inv.totals.total_cents,
            last_stage,
            next_stage,
            next_stage_label,
        });
    }

    candidates.sort_by(|a, b| b.days_overdue.cmp(&a.days_overdue).then(b.total_cents.cmp(&a.total_cents)));
    let overdue_count = candidates.len();
    let actionable_count = candidates.iter().filter(|c| c.next_stage.is_some()).count();

    let mut history = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT r.id, r.invoice_id, COALESCE(i.number, '#' || r.invoice_id), COALESCE(i.customer_name, '?'),
                        r.stage, r.approval_id, r.status, r.created_at
                 FROM reminder_log r
                 LEFT JOIN invoices i ON i.id = r.invoice_id
                 ORDER BY r.id DESC
                 LIMIT 50",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ReminderHistoryRow {
                    id: r.get(0)?,
                    invoice_id: r.get(1)?,
                    invoice_number: r.get(2)?,
                    customer_name: r.get(3)?,
                    stage: r.get(4)?,
                    approval_id: r.get(5)?,
                    status: r.get(6)?,
                    created_at: r.get(7)?,
                })
            })
            .map_err(err)?;
        for row in rows {
            history.push(row.map_err(err)?);
        }
    }

    Ok(ReminderChainOverview {
        generated_date: today_s,
        overdue_count,
        overdue_total_cents,
        actionable_count,
        candidates,
        history,
    })
}

fn draft_body(stage: i64, customer: &str, nr: &str, due: &str, total: Cents, company: &str, iban: &str) -> String {
    let sender = if company.trim().is_empty() { "[Jouw bedrijfsnaam]" } else { company.trim() };
    let bank_line = if iban.trim().is_empty() {
        "Het bedrag kun je overmaken op ons bekende rekeningnummer."
    } else {
        iban.trim()
    };
    let bank_clause = if iban.trim().is_empty() {
        bank_line.to_string()
    } else {
        format!("Je kunt het bedrag overmaken op IBAN {bank_line} onder vermelding van factuurnummer {nr}.")
    };
    match stage {
        1 => format!(
            "Beste {customer},\n\nWellicht is het aan je aandacht ontsnapt, maar onze factuur {nr} van {} (vervaldatum {due}) staat nog open.\n{bank_clause}\nMocht je inmiddels betaald hebben, dan kun je dit bericht natuurlijk als niet verzonden beschouwen.\n\nMet vriendelijke groet,\n{sender}",
            euro(total)
        ),
        2 => format!(
            "Beste {customer},\n\nOndanks onze eerdere herinnering hebben wij de betaling voor factuur {nr} van {} (vervaldatum {due}) nog niet mogen ontvangen.\nWe verzoeken je vriendelijk dit bedrag binnen 7 dagen te voldoen. {bank_clause}\n\nMet vriendelijke groet,\n{sender}",
            euro(total)
        ),
        _ => format!(
            "Beste {customer},\n\nDit is onze laatste herinnering voor de openstaande factuur {nr} van {} (oorspronkelijke vervaldatum {due}).\nWe verzoeken je het volledige bedrag uiterlijk binnen 5 werkdagen te voldoen om verdere incassokosten te voorkomen. {bank_clause}\n\nMet vriendelijke groet,\n{sender}",
            euro(total)
        ),
    }
}

/// Zet voor een vervallen factuur de opgegeven trede (1, 2 of 3) als goedkeuringsvoorstel klaar.
pub fn propose_stage(conn: &Connection, paths: &Paths, invoice_id: i64, stage: i64) -> Result<approvals::Approval, String> {
    if emergency_active(paths) {
        return Err("Noodstop actief: herinneringsvoorstel geblokkeerd".into());
    }
    if !(1..=3).contains(&stage) {
        return Err("Kies trede 1, 2 of 3".into());
    }
    let inv = facturatie::list(conn, 5_000)?
        .into_iter()
        .find(|i| i.id == invoice_id)
        .ok_or_else(|| format!("Factuur #{invoice_id} bestaat niet"))?;
    if inv.status != facturatie::VERSTUURD {
        return Err("Alleen verstuurde, onbetaalde facturen krijgen een betalingsherinnering".into());
    }
    let already: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM reminder_log WHERE invoice_id = ?1 AND stage = ?2)",
            params![invoice_id, stage],
            |r| r.get(0),
        )
        .map_err(err)?;
    if already {
        return Err(format!("Trede {stage} is al voorgesteld voor deze factuur"));
    }

    let settings = load_settings(paths).unwrap_or_default();
    let nr = inv.number.unwrap_or_else(|| format!("#{}", inv.id));
    let due = inv.due_date.unwrap_or_else(|| "-".into());
    let body = draft_body(stage, &inv.customer_name, &nr, &due, inv.totals.total_cents, &settings.company_name, &settings.company_iban);
    let title = format!("Betalingsherinnering trede {stage}: factuur {nr} ({})", inv.customer_name);
    let detail = format!("Aan: {} <{}>\nBedrag: {}\n\nConcept (wordt pas verstuurd na jouw akkoord):\n\n{body}", inv.customer_name, inv.customer_email, euro(inv.totals.total_cents));

    let t = tasks::create(conn, "facturatie", &title, &detail, false)?;
    let ap = approvals::request(
        conn,
        paths,
        Request {
            task_id: t.id,
            agent_id: "facturatie",
            kind: ACTIE,
            title: &title,
            detail: &detail,
            amount_cents: None,
            platform: None,
        },
    )?;

    conn.execute(
        "INSERT INTO reminder_log (invoice_id, stage, approval_id, status, created_at) VALUES (?1, ?2, ?3, 'voorgesteld', ?4)",
        params![invoice_id, stage, ap.id, now()],
    )
    .map_err(err)?;
    append_log(paths, ACTOR, &format!("Herinnering trede {stage} voorgesteld"), &format!("Factuur {nr} — {} (goedkeuring #{})", inv.customer_name, ap.id))?;
    Ok(ap)
}

pub fn summary_text(conn: &Connection) -> Result<String, String> {
    let o = overview(conn)?;
    if o.overdue_count == 0 {
        return Ok("Geen vervallen onbetaalde facturen: de betalingsherinneringen-keten is helemaal schoon.".into());
    }
    let mut lines = vec![format!(
        "Betalingsherinneringen-keten ({}): {} vervallen factu(u)r(en), totaal {} ({} klaar voor volgende trede).",
        o.generated_date,
        o.overdue_count,
        euro(o.overdue_total_cents),
        o.actionable_count
    )];
    for c in o.candidates.iter().take(8) {
        lines.push(format!(
            "- Factuur {} ({}) — {}, {} dagen te laat | {}",
            c.invoice_number,
            c.customer_name,
            euro(c.total_cents),
            c.days_overdue,
            c.next_stage_label
        ));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn test_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("cfg"), data_dir: dir.path().join("data") };
        (dir, p)
    }

    #[test]
    fn reminder_chain_detects_overdue_stages_deduplicates_and_stops_when_paid() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let today = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();

        // Factuur 16 dagen te laat -> trede 1 eerst, daarna trede 2 mogelijk
        conn.execute(
            "INSERT INTO invoices (id, number, customer_name, customer_email, customer_address, notes, issue_date, due_date, status, created_at)
             VALUES (1, '2026-0100', 'Bakkerij Piet', 'piet@bakker.nl', '', '', '2026-10-26', '2026-11-09', 'verstuurd', '2026-10-26T10:00:00Z')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code) VALUES (1, 'Website', 1, 100000, 'hoog')",
            [],
        ).unwrap();

        let o1 = overview_at(&conn, today).unwrap();
        assert_eq!(o1.overdue_count, 1);
        assert_eq!(o1.actionable_count, 1);
        assert_eq!(o1.candidates[0].days_overdue, 16);
        assert_eq!(o1.candidates[0].next_stage, Some(1));

        let ap1 = propose_stage(&conn, &paths, 1, 1).unwrap();
        assert_eq!(ap1.status, approvals::WACHT);
        // Dubbele trede 1 wordt geblokkeerd
        assert!(propose_stage(&conn, &paths, 1, 1).is_err());

        // Nu schuift volgende trede door naar 2 (want 16 >= 14 dagen)
        let o2 = overview_at(&conn, today).unwrap();
        assert_eq!(o2.candidates[0].last_stage, 1);
        assert_eq!(o2.candidates[0].next_stage, Some(2));

        // Zodra betaald verdwijnt hij direct uit de keten
        conn.execute("UPDATE invoices SET status = 'betaald' WHERE id = 1", []).unwrap();
        let o3 = overview_at(&conn, today).unwrap();
        assert_eq!(o3.overdue_count, 0);
        assert!(propose_stage(&conn, &paths, 1, 2).is_err());
    }
}
