//! Als-Dan Bedrijfsregels ("Event-Triggers"):
//!
//! Waar `planner.rs` op vaste kloktijden draait, reageren deze regels op echte lokale
//! bedrijfsgebeurtenissen in ARNET:
//! - `voorraad_laag`      : actief product onder voorraaddrempel (`threshold_value` stuks)
//! - `factuur_vervallen`  : verstuurde verkoopfactuur >= `threshold_value` dagen te laat
//! - `inkoop_vervallen`   : onbetaalde inkoopfactuur >= `threshold_value` dagen te laat
//! - `saldo_laag`         : vrij besteedbaar banksaldo onder `threshold_value` eurocent
//! - `crm_opvolging`      : open CRM-deal met opvolgdatum vandaag of eerder
//! - `dagomzet_doel`      : echte webshop-dagomzet >= `threshold_value` eurocent
//!
//! Veiligheid (niet onderhandelbaar):
//! - Controleert altijd eerst de noodstop (`emergency_active`).
//! - Voert NOOIT direct betalingen, prijswijzigingen of externe berichten uit.
//! - Alleen 3 veilige uitkomsten: `melding`, `taak` (intern) of `goedkeuring` (`approvals::ACTIE`).
//! - Cooldown + deduplicatie per `(rule_id, matched_key)` voorkomt herhaalde meldingen/spam.

use crate::agents;
use crate::approvals::{self, Request, ACTIE};
use crate::cashflow;
use crate::db::{err, euro, Cents};
use crate::facturatie;
use crate::inkoop;
use crate::notify;
use crate::offertes;
use crate::shopify;
use crate::store::{append_log, emergency_active, now, Paths};
use crate::tasks;
use chrono::{DateTime, Duration, Local, NaiveDate, SecondsFormat, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

const ACTOR: &str = "Als-Dan Regels";
pub const MAX_RULES: i64 = 100;

pub const TRIGGER_KINDS: [&str; 6] = [
    "voorraad_laag",
    "factuur_vervallen",
    "inkoop_vervallen",
    "saldo_laag",
    "crm_opvolging",
    "dagomzet_doel",
];

pub const ACTION_KINDS: [&str; 3] = ["melding", "taak", "goedkeuring"];

#[derive(Clone, Debug, Deserialize)]
pub struct NewEventRule {
    pub title: String,
    pub trigger_kind: String,
    #[serde(default)]
    pub threshold_value: i64,
    pub action_kind: String,
    #[serde(default = "default_agent")]
    pub target_agent_id: String,
    #[serde(default)]
    pub action_note: String,
    #[serde(default = "default_cooldown")]
    pub cooldown_hours: i64,
}

fn default_agent() -> String {
    "ceo".into()
}

fn default_cooldown() -> i64 {
    24
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EventRule {
    pub id: i64,
    pub title: String,
    pub trigger_kind: String,
    pub threshold_value: i64,
    pub action_kind: String,
    pub target_agent_id: String,
    pub action_note: String,
    pub cooldown_hours: i64,
    pub active: bool,
    pub last_fired_at: Option<String>,
    pub fire_count: i64,
    pub created_at: String,
    pub updated_at: String,
    pub condition_summary: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EventRuleRun {
    pub id: i64,
    pub rule_id: i64,
    pub rule_title: String,
    pub matched_key: String,
    pub summary: String,
    pub outcome: String,
    pub fired_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RuleEvalReport {
    pub evaluated_rules: usize,
    pub fired_count: usize,
    pub skipped_cooldown: usize,
    pub runs: Vec<EventRuleRun>,
}

#[derive(Clone, Debug)]
struct MatchHit {
    key: String,
    summary: String,
}

pub fn describe_condition(trigger_kind: &str, threshold: i64) -> String {
    match trigger_kind {
        "voorraad_laag" => format!("Als productvoorraad onder {threshold} stuks zakt"),
        "factuur_vervallen" => format!("Als een verkoopfactuur {threshold}+ dagen te laat is"),
        "inkoop_vervallen" => format!("Als een inkoopfactuur {threshold}+ dagen te laat is"),
        "saldo_laag" => format!("Als vrij besteedbaar saldo onder {} zakt", euro(threshold)),
        "crm_opvolging" => "Als een open CRM-deal vandaag of eerder opgevolgd moet worden".into(),
        "dagomzet_doel" => format!("Als echte webshop-dagomzet minstens {} bereikt", euro(threshold)),
        _ => trigger_kind.into(),
    }
}

fn map_rule(r: &rusqlite::Row) -> rusqlite::Result<EventRule> {
    let trigger_kind: String = r.get(2)?;
    let threshold_value: i64 = r.get(3)?;
    let condition_summary = describe_condition(&trigger_kind, threshold_value);
    Ok(EventRule {
        id: r.get(0)?,
        title: r.get(1)?,
        trigger_kind,
        threshold_value,
        action_kind: r.get(4)?,
        target_agent_id: r.get(5)?,
        action_note: r.get(6)?,
        cooldown_hours: r.get(7)?,
        active: r.get::<_, i64>(8)? != 0,
        last_fired_at: r.get(9)?,
        fire_count: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
        condition_summary,
    })
}

pub fn list(conn: &Connection) -> Result<Vec<EventRule>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, trigger_kind, threshold_value, action_kind, target_agent_id, action_note,
                    cooldown_hours, active, last_fired_at, fire_count, created_at, updated_at
             FROM event_rules
             ORDER BY active DESC, id DESC",
        )
        .map_err(err)?;
    let rows = stmt.query_map([], map_rule).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn get(conn: &Connection, id: i64) -> Result<EventRule, String> {
    conn.query_row(
        "SELECT id, title, trigger_kind, threshold_value, action_kind, target_agent_id, action_note,
                cooldown_hours, active, last_fired_at, fire_count, created_at, updated_at
         FROM event_rules WHERE id = ?1",
        [id],
        map_rule,
    )
    .optional()
    .map_err(err)?
    .ok_or_else(|| format!("Als-Dan regel #{id} bestaat niet"))
}

pub fn list_runs(conn: &Connection, limit: usize) -> Result<Vec<EventRuleRun>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT r.id, r.rule_id, e.title, r.matched_key, r.summary, r.outcome, r.fired_at
             FROM event_rule_runs r
             JOIN event_rules e ON e.id = r.rule_id
             ORDER BY r.id DESC
             LIMIT ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([limit.clamp(1, 200) as i64], |r| {
            Ok(EventRuleRun {
                id: r.get(0)?,
                rule_id: r.get(1)?,
                rule_title: r.get(2)?,
                matched_key: r.get(3)?,
                summary: r.get(4)?,
                outcome: r.get(5)?,
                fired_at: r.get(6)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn create(conn: &Connection, paths: &Paths, input: &NewEventRule) -> Result<EventRule, String> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM event_rules", [], |r| r.get(0)).map_err(err)?;
    if count >= MAX_RULES {
        return Err(format!("Je hebt het maximum van {MAX_RULES} Als-Dan regels bereikt"));
    }
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 100 {
        return Err("Geef de regel een naam (1 tot 100 tekens)".into());
    }
    let trigger_kind = input.trigger_kind.trim();
    if !TRIGGER_KINDS.contains(&trigger_kind) {
        return Err(format!("Onbekende voorwaarde '{trigger_kind}'"));
    }
    let action_kind = input.action_kind.trim();
    if !ACTION_KINDS.contains(&action_kind) {
        return Err("Kies melding, taak of goedkeuring als actie".into());
    }
    if !(1..=720).contains(&input.cooldown_hours) {
        return Err("De pauzetijd (cooldown) is 1 tot 720 uur".into());
    }
    if input.threshold_value < 0 {
        return Err("De drempelwaarde kan niet negatief zijn".into());
    }
    if crate::assistent::about_money(&input.action_note) && action_kind != "goedkeuring" {
        return Err("Acties met geld of betalingen moeten altijd via 'goedkeuring' verlopen".into());
    }
    let agent_id = if input.target_agent_id.trim().is_empty() { "ceo" } else { input.target_agent_id.trim() };
    let known_agent = agents::list(conn)?.into_iter().any(|a| a.id == agent_id);
    if !known_agent {
        return Err(format!("Agent '{agent_id}' bestaat niet"));
    }
    let note: String = input.action_note.trim().chars().take(400).collect();
    let ts = now();
    conn.execute(
        "INSERT INTO event_rules (title, trigger_kind, threshold_value, action_kind, target_agent_id, action_note, cooldown_hours, active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8, ?8)",
        params![title, trigger_kind, input.threshold_value, action_kind, agent_id, note, input.cooldown_hours, ts],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, ACTOR, "Als-Dan regel aangemaakt", &format!("{title} — {}", describe_condition(trigger_kind, input.threshold_value)))?;
    get(conn, id)
}

pub fn toggle(conn: &Connection, paths: &Paths, id: i64, active: bool) -> Result<EventRule, String> {
    let old = get(conn, id)?;
    conn.execute(
        "UPDATE event_rules SET active = ?1, updated_at = ?2 WHERE id = ?3",
        params![if active { 1 } else { 0 }, now(), id],
    )
    .map_err(err)?;
    append_log(paths, ACTOR, if active { "Als-Dan regel geactiveerd" } else { "Als-Dan regel gepauzeerd" }, &old.title)?;
    get(conn, id)
}

pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let old = get(conn, id)?;
    conn.execute("DELETE FROM event_rules WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, ACTOR, "Als-Dan regel verwijderd", &old.title)
}

fn evaluate_trigger(conn: &Connection, rule: &EventRule, today: NaiveDate) -> Result<Vec<MatchHit>, String> {
    let today_s = today.format("%Y-%m-%d").to_string();
    let mut hits = Vec::new();
    match rule.trigger_kind.as_str() {
        "voorraad_laag" => {
            let mut stmt = conn
                .prepare("SELECT id, title, inventory FROM shopify_products WHERE status = 'ACTIVE' AND tracks_inventory = 1 AND inventory <= ?1 ORDER BY inventory ASC LIMIT 10")
                .map_err(err)?;
            let rows = stmt
                .query_map([rule.threshold_value], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))
                .map_err(err)?;
            for r in rows {
                let (pid, title, inv) = r.map_err(err)?;
                hits.push(MatchHit {
                    key: format!("stock:{pid}"),
                    summary: format!("Lage voorraad voor '{title}': nog {inv} stuks (drempel {})", rule.threshold_value),
                });
            }
        }
        "factuur_vervallen" => {
            let cutoff = today - Duration::days(rule.threshold_value.max(0));
            let cutoff_s = cutoff.format("%Y-%m-%d").to_string();
            for inv in facturatie::list(conn, 500)?.into_iter().filter(|i| i.status == facturatie::VERSTUURD) {
                if let Some(due) = inv.due_date.as_deref() {
                    if due <= cutoff_s.as_str() {
                        let nr = inv.number.clone().unwrap_or_else(|| format!("#{}", inv.id));
                        let days_late = NaiveDate::parse_from_str(due, "%Y-%m-%d")
                            .map(|d| (today - d).num_days().max(0))
                            .unwrap_or(0);
                        hits.push(MatchHit {
                            key: format!("inv:{}", inv.id),
                            summary: format!(
                                "Factuur {nr} aan {} ({}) is {days_late} dagen over de vervaldatum ({due})",
                                inv.customer_name,
                                euro(inv.totals.total_cents)
                            ),
                        });
                    }
                }
            }
        }
        "inkoop_vervallen" => {
            let cutoff = today - Duration::days(rule.threshold_value.max(0));
            let cutoff_s = cutoff.format("%Y-%m-%d").to_string();
            for p in inkoop::list(conn, true)? {
                if p.due_date <= cutoff_s {
                    let days_late = NaiveDate::parse_from_str(&p.due_date, "%Y-%m-%d")
                        .map(|d| (today - d).num_days().max(0))
                        .unwrap_or(0);
                    hits.push(MatchHit {
                        key: format!("pur:{}", p.id),
                        summary: format!(
                            "Inkoopfactuur {} van {} ({}) is {days_late} dagen vervallen ({})",
                            p.number,
                            p.supplier,
                            euro(p.total_cents),
                            p.due_date
                        ),
                    });
                }
            }
        }
        "saldo_laag" => {
            let cf = cashflow::overview_at(conn, 30, today)?;
            if let Some(free) = cf.free_cash_cents {
                if free < rule.threshold_value as Cents {
                    hits.push(MatchHit {
                        key: format!("cash:{today_s}"),
                        summary: format!(
                            "Vrij besteedbaar saldo is {} — onder drempel {}",
                            euro(free),
                            euro(rule.threshold_value)
                        ),
                    });
                }
            }
        }
        "crm_opvolging" => {
            for q in offertes::list(conn)? {
                if q.status == "verstuurd" && !q.valid_until.is_empty() && q.valid_until <= today_s {
                    hits.push(MatchHit {
                        key: format!("quote:{}:{}", q.id, q.valid_until),
                        summary: format!(
                            "Offerte {} voor {} ({}) verloopt of is verlopen op {}",
                            q.number,
                            q.relation_name,
                            euro(q.totals.total_cents),
                            q.valid_until
                        ),
                    });
                }
            }
        }
        "dagomzet_doel" => {
            let shop = shopify::summary(conn)?;
            if shop.last_sync.is_some() && shop.revenue_today_cents >= rule.threshold_value as Cents && rule.threshold_value > 0 {
                hits.push(MatchHit {
                    key: format!("rev:{today_s}"),
                    summary: format!(
                        "Dagomzet-mijlpaal bereikt: {} vandaag ({} bestellingen, doel {})",
                        euro(shop.revenue_today_cents),
                        shop.orders_today,
                        euro(rule.threshold_value)
                    ),
                });
            }
        }
        _ => {}
    }
    hits.truncate(5);
    Ok(hits)
}

fn in_cooldown(conn: &Connection, rule_id: i64, matched_key: &str, cooldown_hours: i64, at: DateTime<Utc>) -> Result<bool, String> {
    let since = (at - Duration::hours(cooldown_hours)).to_rfc3339_opts(SecondsFormat::Secs, true);
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM event_rule_runs WHERE rule_id = ?1 AND matched_key = ?2 AND fired_at >= ?3",
            params![rule_id, matched_key, since],
            |r| r.get(0),
        )
        .map_err(err)?;
    Ok(count > 0)
}

fn execute_action(conn: &Connection, paths: &Paths, rule: &EventRule, hit: &MatchHit) -> Result<String, String> {
    let detail = if rule.action_note.is_empty() {
        hit.summary.clone()
    } else {
        format!("{}\nInstructie: {}", hit.summary, rule.action_note)
    };
    match rule.action_kind.as_str() {
        "melding" => {
            let key = format!("regel:{}:{}:{}", rule.id, hit.key, Local::now().format("%Y-%m-%d"));
            let _ = notify::enqueue(conn, "regel", &key, &format!("[{}] {}", rule.title, detail))?;
            Ok("Melding klaargezet".into())
        }
        "taak" => {
            let title = format!("[Regel] {}", rule.title);
            let t = tasks::create(conn, &rule.target_agent_id, &title, &detail, false)?;
            Ok(format!("Interne taak #{} aangemaakt voor {}", t.id, rule.target_agent_id))
        }
        "goedkeuring" => {
            let t = tasks::create(conn, &rule.target_agent_id, &format!("[Regel] {}", rule.title), &detail, false)?;
            let a = approvals::request(
                conn,
                paths,
                Request {
                    task_id: t.id,
                    agent_id: &rule.target_agent_id,
                    kind: ACTIE,
                    title: &format!("{}: {}", rule.title, hit.summary.chars().take(80).collect::<String>()),
                    detail: &detail,
                    amount_cents: None,
                    platform: None,
                },
            )?;
            Ok(format!("Voorstel #{} wacht op jouw goedkeuring", a.id))
        }
        _ => Err("Onbekende actie".into()),
    }
}

/// Evalueert alle actieve Als-Dan regels; respecteert altijd noodstop en cooldown.
pub fn tick(conn: &Connection, paths: &Paths) -> Result<RuleEvalReport, String> {
    evaluate_at(conn, paths, Utc::now(), Local::now().date_naive())
}

pub fn evaluate_at(conn: &Connection, paths: &Paths, at: DateTime<Utc>, today: NaiveDate) -> Result<RuleEvalReport, String> {
    if emergency_active(paths) {
        return Ok(RuleEvalReport { evaluated_rules: 0, fired_count: 0, skipped_cooldown: 0, runs: Vec::new() });
    }
    let rules: Vec<EventRule> = list(conn)?.into_iter().filter(|r| r.active).collect();
    let evaluated_rules = rules.len();
    let mut fired_count = 0usize;
    let mut skipped_cooldown = 0usize;
    let mut runs = Vec::new();
    let ts = at.to_rfc3339_opts(SecondsFormat::Secs, true);

    for rule in rules {
        if emergency_active(paths) {
            break;
        }
        let hits = evaluate_trigger(conn, &rule, today)?;
        for hit in hits {
            if in_cooldown(conn, rule.id, &hit.key, rule.cooldown_hours, at)? {
                skipped_cooldown += 1;
                continue;
            }
            let outcome = execute_action(conn, paths, &rule, &hit)?;
            conn.execute(
                "INSERT INTO event_rule_runs (rule_id, matched_key, summary, outcome, fired_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![rule.id, hit.key, hit.summary, outcome, ts],
            )
            .map_err(err)?;
            let run_id = conn.last_insert_rowid();
            conn.execute(
                "UPDATE event_rules SET last_fired_at = ?1, fire_count = fire_count + 1, updated_at = ?1 WHERE id = ?2",
                params![ts, rule.id],
            )
            .map_err(err)?;
            append_log(paths, ACTOR, &format!("Regel geactiveerd: {}", rule.title), &format!("{} → {}", hit.summary, outcome))?;
            fired_count += 1;
            runs.push(EventRuleRun {
                id: run_id,
                rule_id: rule.id,
                rule_title: rule.title.clone(),
                matched_key: hit.key,
                summary: hit.summary,
                outcome,
                fired_at: ts.clone(),
            });
        }
    }

    Ok(RuleEvalReport { evaluated_rules, fired_count, skipped_cooldown, runs })
}

pub fn summary_text(conn: &Connection) -> Result<String, String> {
    let all = list(conn)?;
    if all.is_empty() {
        return Ok("Er zijn nog geen Als-Dan bedrijfsregels ingesteld. Je kunt ze aanmaken bij Automatiseringen → Als-Dan Regels.".into());
    }
    let active = all.iter().filter(|r| r.active).count();
    let mut lines = vec![format!("Als-Dan bedrijfsregels: {active} actief van {} totaal.", all.len())];
    for r in all.iter().take(10) {
        lines.push(format!(
            "- [{}] {} — {} → {} (agent: {}, {}× geactiveerd)",
            if r.active { "actief" } else { "gepauzeerd" },
            r.title,
            r.condition_summary,
            r.action_kind,
            r.target_agent_id,
            r.fire_count
        ));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::store::{set_emergency_stop, Paths};

    fn test_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("cfg"), data_dir: dir.path().join("data") };
        (dir, p)
    }

    #[test]
    fn overdue_invoice_rule_fires_once_and_respects_cooldown_and_emergency_stop() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let today = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let at = DateTime::parse_from_rfc3339("2026-11-20T09:00:00Z").unwrap().with_timezone(&Utc);

        // Factuur 10 dagen over vervaldatum
        conn.execute(
            "INSERT INTO invoices (id, number, customer_name, customer_email, customer_address, notes, issue_date, due_date, status, created_at)
             VALUES (1, '2026-0010', 'Studio Noord', 'info@noord.nl', '', '', '2026-10-25', '2026-11-10', 'verstuurd', '2026-10-25T10:00:00Z')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code) VALUES (1, 'Advies', 1, 50000, 'hoog')",
            [],
        ).unwrap();

        let rule = create(&conn, &paths, &NewEventRule {
            title: "Vervallen factuur opvolgen".into(),
            trigger_kind: "factuur_vervallen".into(),
            threshold_value: 7,
            action_kind: "goedkeuring".into(),
            target_agent_id: "finance".into(),
            action_note: "Zet herinnering klaar".into(),
            cooldown_hours: 24,
        }).unwrap();

        // Noodstop blokkeert evaluatie volledig
        set_emergency_stop(&paths, true, "test").unwrap();
        let blocked = evaluate_at(&conn, &paths, at, today).unwrap();
        assert_eq!(blocked.fired_count, 0);
        set_emergency_stop(&paths, false, "klaar").unwrap();

        // Eerste ronde: vuurt 1× en maakt goedkeuring aan
        let r1 = evaluate_at(&conn, &paths, at, today).unwrap();
        assert_eq!(r1.fired_count, 1);
        assert_eq!(approvals::pending_count(&conn).unwrap(), 1);

        // Tweede ronde 2 uur later: geblokkeerd door 24u cooldown
        let r2 = evaluate_at(&conn, &paths, at + Duration::hours(2), today).unwrap();
        assert_eq!(r2.fired_count, 0);
        assert_eq!(r2.skipped_cooldown, 1);

        // Na pauzeren & verwijderen werkt CRUD schoon
        assert!(!toggle(&conn, &paths, rule.id, false).unwrap().active);
        delete(&conn, &paths, rule.id).unwrap();
        assert!(list(&conn).unwrap().is_empty());
    }

    #[test]
    fn low_cash_rule_integrates_with_cashflow_radar() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let today = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let at = DateTime::parse_from_rfc3339("2026-11-20T09:00:00Z").unwrap().with_timezone(&Utc);

        // Banksaldo €800,00 (onder drempel €1.500,00)
        conn.execute(
            "INSERT INTO bank_accounts (iban, balance_cents, balance_day, updated_at) VALUES ('NL91ABNA0417164300', 80000, '2026-11-19', '2026-11-19T10:00:00Z')",
            [],
        ).unwrap();

        create(&conn, &paths, &NewEventRule {
            title: "Buffer onder €1.500".into(),
            trigger_kind: "saldo_laag".into(),
            threshold_value: 150_000,
            action_kind: "melding".into(),
            target_agent_id: "ceo".into(),
            action_note: "".into(),
            cooldown_hours: 24,
        }).unwrap();

        let rep = evaluate_at(&conn, &paths, at, today).unwrap();
        assert_eq!(rep.fired_count, 1);
        assert!(rep.runs[0].summary.contains("€800,00"));
        assert!(!notify::list(&conn, 10).unwrap().is_empty());
    }
}
