//! Terugkerende Facturen / Abonnementen-generator (Retainers):
//!
//! Voor vaste klanten die maandelijks, per kwartaal of jaarlijks hetzelfde bedrag betalen.
//! Zodra `next_run_date <= vandaag`, maakt ARNET een echte **conceptfactuur** aan in `facturatie.rs`
//! en schuift `next_run_date` door naar de volgende periode.
//!
//! Veiligheid:
//! - Maakt uitsluitend een **conceptfactuur** (`status = 'concept'`).
//! - Verstuurt een factuur NOOIT zelf: de gebruiker controleert en keurt het versturen altijd zelf goed.
//! - Respecteert altijd de noodstop (`emergency_active`).

use crate::boekhouding::{self, GEEN, HOOG, LAAG, NUL, VERLEGD};
use crate::cashflow::monthly_equivalent;
use crate::db::{err, euro, Cents};
use crate::facturatie::{self, Invoice, Line, NewInvoice};
use crate::relaties;
use crate::store::{append_log, emergency_active, now, Paths};
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

const ACTOR: &str = "Abonnementen";
pub const FREQUENCIES: [&str; 3] = ["maandelijks", "kwartaal", "jaarlijks"];
pub const VAT_CODES: [&str; 5] = [HOOG, LAAG, NUL, VERLEGD, GEEN];

#[derive(Clone, Debug, Deserialize)]
pub struct NewRetainer {
    pub relation_id: i64,
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// Bedrag exclusief btw in centen.
    pub amount_cents: Cents,
    #[serde(default = "default_vat")]
    pub vat_code: String,
    #[serde(default = "default_freq")]
    pub frequency: String,
    #[serde(default = "default_day")]
    pub day_of_month: u8,
    /// Eerste factuurdatum (`YYYY-MM-DD`). Leeg = volgende geldige datum.
    #[serde(default)]
    pub next_run_date: String,
    #[serde(default)]
    pub notes: String,
}

fn default_vat() -> String {
    HOOG.into()
}
fn default_freq() -> String {
    "maandelijks".into()
}
fn default_day() -> u8 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Retainer {
    pub id: i64,
    pub relation_id: i64,
    pub relation_name: String,
    pub relation_email: String,
    pub title: String,
    pub description: String,
    pub amount_cents: Cents,
    pub monthly_cents: Cents,
    pub vat_code: String,
    pub frequency: String,
    pub day_of_month: u8,
    pub next_run_date: String,
    pub last_generated_at: Option<String>,
    pub active: bool,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

fn map_retainer(r: &rusqlite::Row) -> rusqlite::Result<Retainer> {
    let amount_cents: Cents = r.get(6)?;
    let frequency: String = r.get(8)?;
    let monthly_cents = monthly_equivalent(amount_cents, &frequency);
    Ok(Retainer {
        id: r.get(0)?,
        relation_id: r.get(1)?,
        relation_name: r.get(2)?,
        relation_email: r.get(3)?,
        title: r.get(4)?,
        description: r.get(5)?,
        amount_cents,
        monthly_cents,
        vat_code: r.get(7)?,
        frequency,
        day_of_month: r.get::<_, i64>(9)?.clamp(1, 28) as u8,
        next_run_date: r.get(10)?,
        last_generated_at: r.get(11)?,
        active: r.get::<_, i64>(12)? != 0,
        notes: r.get(13)?,
        created_at: r.get(14)?,
        updated_at: r.get(15)?,
    })
}

const SELECT_RETAINERS: &str =
    "SELECT t.id, t.relation_id, r.name, r.email, t.title, t.description, t.amount_cents,
            t.vat_code, t.frequency, t.day_of_month, t.next_run_date, t.last_generated_at,
            t.active, t.notes, t.created_at, t.updated_at
     FROM recurring_invoices t
     JOIN relations r ON r.id = t.relation_id";

pub fn list(conn: &Connection) -> Result<Vec<Retainer>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT_RETAINERS} ORDER BY t.active DESC, t.next_run_date ASC, t.id DESC"))
        .map_err(err)?;
    let rows = stmt.query_map([], map_retainer).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn get(conn: &Connection, id: i64) -> Result<Retainer, String> {
    conn.query_row(&format!("{SELECT_RETAINERS} WHERE t.id = ?1"), [id], map_retainer)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Terugkerende factuur #{id} bestaat niet"))
}

fn add_months(date: NaiveDate, months: u32, day: u8) -> NaiveDate {
    let total_m = (date.year() * 12 + (date.month() as i32 - 1)) + months as i32;
    let ny = total_m.div_euclid(12);
    let nm = (total_m.rem_euclid(12) + 1) as u32;
    let d = u32::from(day.clamp(1, 28));
    NaiveDate::from_ymd_opt(ny, nm, d).unwrap_or(date)
}

fn advance_date(from: NaiveDate, frequency: &str, day_of_month: u8) -> NaiveDate {
    let months = match frequency {
        "kwartaal" => 3,
        "jaarlijks" => 12,
        _ => 1,
    };
    add_months(from, months, day_of_month)
}

pub fn create(conn: &Connection, paths: &Paths, input: &NewRetainer) -> Result<Retainer, String> {
    let rel = relaties::get(conn, input.relation_id)?;
    if rel.archived {
        return Err("Deze klant is gearchiveerd".into());
    }
    if rel.kind == relaties::LEVERANCIER {
        return Err(format!("'{}' staat als leverancier, niet als klant", rel.name));
    }
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 100 {
        return Err("Vul een omschrijving in (1 tot 100 tekens)".into());
    }
    if input.amount_cents <= 0 {
        return Err("Het bedrag exclusief btw moet groter dan €0,00 zijn".into());
    }
    let vat_code = if input.vat_code.trim().is_empty() { HOOG } else { input.vat_code.trim() };
    if !VAT_CODES.contains(&vat_code) {
        return Err("Ongeldig btw-tarief".into());
    }
    let frequency = if input.frequency.trim().is_empty() { "maandelijks" } else { input.frequency.trim() };
    if !FREQUENCIES.contains(&frequency) {
        return Err("Kies maandelijks, kwartaal of jaarlijks".into());
    }
    let day = input.day_of_month.clamp(1, 28);
    let today = Local::now().date_naive();
    let next_run = if input.next_run_date.trim().is_empty() {
        let this_month = NaiveDate::from_ymd_opt(today.year(), today.month(), u32::from(day)).unwrap_or(today);
        if this_month >= today {
            this_month
        } else {
            add_months(this_month, 1, day)
        }
    } else {
        NaiveDate::parse_from_str(input.next_run_date.trim(), "%Y-%m-%d")
            .map_err(|_| "Ongeldige startdatum (gebruik JJJJ-MM-DD)".to_string())?
    };
    let desc: String = if input.description.trim().is_empty() {
        title.to_string()
    } else {
        input.description.trim().chars().take(160).collect()
    };
    let notes: String = input.notes.trim().chars().take(300).collect();
    let ts = now();

    conn.execute(
        "INSERT INTO recurring_invoices
         (relation_id, title, description, amount_cents, vat_code, frequency, day_of_month, next_run_date, active, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9, ?10, ?10)",
        params![input.relation_id, title, desc, input.amount_cents, vat_code, frequency, day as i64, next_run.format("%Y-%m-%d").to_string(), notes, ts],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(
        paths,
        ACTOR,
        "Terugkerende factuur aangemaakt",
        &format!("{} — {title} ({}, {frequency}, start {})", rel.name, euro(input.amount_cents), next_run.format("%Y-%m-%d")),
    )?;
    get(conn, id)
}

pub fn toggle(conn: &Connection, paths: &Paths, id: i64, active: bool) -> Result<Retainer, String> {
    let old = get(conn, id)?;
    conn.execute(
        "UPDATE recurring_invoices SET active = ?1, updated_at = ?2 WHERE id = ?3",
        params![if active { 1 } else { 0 }, now(), id],
    )
    .map_err(err)?;
    append_log(paths, ACTOR, if active { "Abonnement hervat" } else { "Abonnement gepauzeerd" }, &format!("{} — {}", old.relation_name, old.title))?;
    get(conn, id)
}

pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let old = get(conn, id)?;
    conn.execute("DELETE FROM recurring_invoices WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, ACTOR, "Abonnement verwijderd", &format!("{} — {}", old.relation_name, old.title))
}

/// Maakt direct één echte **conceptfactuur** aan voor dit abonnement en schuift `next_run_date` door.
pub fn generate_now(conn: &Connection, paths: &Paths, id: i64) -> Result<(Retainer, Invoice), String> {
    if emergency_active(paths) {
        return Err("Noodstop actief: geen conceptfactuur aangemaakt".into());
    }
    let ret = get(conn, id)?;
    let rel = relaties::get(conn, ret.relation_id)?;
    let today = Local::now().date_naive();
    let period_label = format!("{} ({:02}-{:04})", ret.description, today.month(), today.year());
    let inv = facturatie::create_concept(
        conn,
        paths,
        &NewInvoice {
            customer_name: rel.name.clone(),
            customer_email: rel.email.clone(),
            customer_address: rel.address.clone(),
            customer_vat_id: rel.vat_id.clone(),
            notes: if ret.notes.is_empty() {
                format!("Terugkerende factuur: {}", ret.title)
            } else {
                ret.notes.clone()
            },
            lines: vec![Line {
                description: period_label,
                quantity: 1,
                unit_cents: ret.amount_cents,
                vat_code: if ret.vat_code.is_empty() { boekhouding::HOOG.into() } else { ret.vat_code.clone() },
            }],
        },
    )?;

    let cur_next = NaiveDate::parse_from_str(&ret.next_run_date, "%Y-%m-%d").unwrap_or(today);
    let mut new_next = advance_date(cur_next.max(today), &ret.frequency, ret.day_of_month);
    if new_next <= today {
        new_next = advance_date(today, &ret.frequency, ret.day_of_month);
    }
    let ts = now();
    conn.execute(
        "UPDATE recurring_invoices SET next_run_date = ?1, last_generated_at = ?2, updated_at = ?2 WHERE id = ?3",
        params![new_next.format("%Y-%m-%d").to_string(), ts, id],
    )
    .map_err(err)?;
    append_log(
        paths,
        ACTOR,
        "Conceptfactuur uit abonnement gemaakt",
        &format!("{} — {} (factuur #{}, nog niet verstuurd; volgende {})", ret.relation_name, ret.title, inv.id, new_next.format("%Y-%m-%d")),
    )?;
    Ok((get(conn, id)?, inv))
}

/// Achtergrondronde: maakt conceptfacturen aan voor alle actieve abonnementen waarvan `next_run_date <= vandaag`.
pub fn generate_due(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    generate_due_at(conn, paths, Local::now().date_naive())
}

pub fn generate_due_at(conn: &Connection, paths: &Paths, today: NaiveDate) -> Result<usize, String> {
    if emergency_active(paths) {
        return Ok(0);
    }
    let today_s = today.format("%Y-%m-%d").to_string();
    let due_ids: Vec<i64> = list(conn)?
        .into_iter()
        .filter(|r| r.active && r.next_run_date <= today_s)
        .map(|r| r.id)
        .collect();
    let mut made = 0usize;
    for id in due_ids {
        if emergency_active(paths) {
            break;
        }
        if generate_now(conn, paths, id).is_ok() {
            made += 1;
        }
    }
    Ok(made)
}

pub fn summary_text(conn: &Connection) -> Result<String, String> {
    let all = list(conn)?;
    if all.is_empty() {
        return Ok("Nog geen terugkerende facturen (abonnementen/retainers) ingesteld. Beheer ze bij Facturen → Abonnementen.".into());
    }
    let active: Vec<&Retainer> = all.iter().filter(|r| r.active).collect();
    let mrr: Cents = active.iter().map(|r| r.monthly_cents).sum();
    let mut lines = vec![format!(
        "Terugkerende facturen: {} actief ({} totaal), geschatte maandwaarde excl. btw: {}.",
        active.len(),
        all.len(),
        euro(mrr)
    )];
    for r in active.iter().take(10) {
        lines.push(format!(
            "- {} — {} ({} {}, volgende conceptfactuur {})",
            r.relation_name,
            r.title,
            euro(r.amount_cents),
            r.frequency,
            r.next_run_date
        ));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::relaties::RelationInput;

    fn test_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("cfg"), data_dir: dir.path().join("data") };
        (dir, p)
    }

    #[test]
    fn creates_retainer_and_generates_draft_invoice_advancing_next_date() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();

        let cust = relaties::create(
            &conn,
            &paths,
            &RelationInput {
                kind: relaties::KLANT.into(),
                name: "Studio Retainer BV".into(),
                email: "factuur@retainer.nl".into(),
                address: "Kanaalstraat 12".into(),
                ..RelationInput::default()
            },
        )
        .unwrap();

        let ret = create(
            &conn,
            &paths,
            &NewRetainer {
                relation_id: cust.id,
                title: "Maandelijks onderhoud".into(),
                description: "Hosting en support".into(),
                amount_cents: 50_000,
                vat_code: HOOG.into(),
                frequency: "maandelijks".into(),
                day_of_month: 1,
                next_run_date: "2026-11-01".into(),
                notes: "".into(),
            },
        )
        .unwrap();
        assert_eq!(ret.monthly_cents, 50_000);

        let made = generate_due_at(&conn, &paths, NaiveDate::from_ymd_opt(2026, 11, 5).unwrap()).unwrap();
        assert_eq!(made, 1);

        let invoices = facturatie::list(&conn, 10).unwrap();
        assert_eq!(invoices.len(), 1);
        assert_eq!(invoices[0].status, facturatie::CONCEPT, "nooit automatisch versturen");
        assert_eq!(invoices[0].totals.net_cents, 50_000);

        let updated = get(&conn, ret.id).unwrap();
        assert!(updated.last_generated_at.is_some());
        assert!(updated.next_run_date > "2026-11-05".to_string());
    }
}
