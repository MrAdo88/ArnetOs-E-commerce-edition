//! Urenregistratie (Fase 8, Business Edition, B34): uren per klant en project bijhouden, met een
//! timer of met de hand, en niet-gefactureerde uren met één klik omzetten in een conceptfactuur.
//!
//! Een conceptfactuur maken is geen actie met geld: versturen gaat zoals altijd via de
//! Facturatie-agent en wacht op goedkeuring. Wordt een concept verwijderd, dan tellen de uren
//! vanzelf weer als "nog niet gefactureerd" (ze wijzen dan naar een factuur die niet meer bestaat).

use crate::db::{err, Cents};
use crate::facturatie::{self, Invoice, Line, NewInvoice, LINE_VAT};
use crate::store::{now, Paths};
use chrono::{Datelike, Duration, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// Langste registratie in één keer: een etmaal.
const MAX_MINUTES: i64 = 24 * 60;

#[derive(Clone, Debug, Deserialize)]
pub struct NewEntry {
    /// JJJJ-MM-DD
    pub day: String,
    pub client: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub description: String,
    pub minutes: i64,
    /// Uurtarief exclusief btw; 0 = niet declarabel
    #[serde(default)]
    pub rate_cents: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry {
    pub id: i64,
    pub day: String,
    pub client: String,
    pub project: String,
    pub description: String,
    pub minutes: i64,
    pub rate_cents: Cents,
    /// Factuur (concept of verstuurd) waarop deze uren staan
    pub invoice_id: Option<i64>,
}

impl Entry {
    pub fn amount_cents(&self) -> Cents {
        amount(self.minutes, self.rate_cents)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct TimerStart {
    pub client: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rate_cents: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Timer {
    pub client: String,
    pub project: String,
    pub description: String,
    pub rate_cents: Cents,
    /// RFC 3339 (UTC)
    pub started_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Unbilled {
    pub client: String,
    pub minutes: i64,
    pub amount_cents: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Summary {
    /// Maandag van deze week
    pub week_start: String,
    pub week_minutes: i64,
    pub week_billable_minutes: i64,
    /// Declarabele uren die nog niet op een factuur staan, per klant
    pub unbilled: Vec<Unbilled>,
    pub unbilled_cents: Cents,
    pub timer: Option<Timer>,
}

/// Bedrag voor een aantal minuten tegen een uurtarief, afgerond op hele centen.
pub fn amount(minutes: i64, rate_cents: Cents) -> Cents {
    (minutes * rate_cents + 30) / 60
}

/// "2:30", "2,5", "2.5", "2u", "90m" of "90" (minuten) → minuten.
pub fn parse_minutes(input: &str) -> Result<i64, String> {
    let s = input.trim().to_lowercase().replace(' ', "");
    let bad = || format!("'{input}' is geen tijdsduur. Schrijf bijv. 2:30, 2,5 of 90m");
    let minutes = if let Some((h, m)) = s.split_once(':') {
        let h: i64 = h.parse().map_err(|_| bad())?;
        let m: i64 = m.parse().map_err(|_| bad())?;
        if !(0..60).contains(&m) {
            return Err(bad());
        }
        h * 60 + m
    } else if let Some(m) = s.strip_suffix('m') {
        m.parse().map_err(|_| bad())?
    } else if s.contains([',', '.']) || s.ends_with('u') || s.ends_with('h') {
        let h: f64 = s.trim_end_matches(['u', 'h']).replace(',', ".").parse().map_err(|_| bad())?;
        (h * 60.0).round() as i64
    } else {
        s.parse().map_err(|_| bad())?
    };
    if !(1..=MAX_MINUTES).contains(&minutes) {
        return Err("Een registratie is minimaal 1 minuut en maximaal 24 uur".into());
    }
    Ok(minutes)
}

/// "2:05"
pub fn format_minutes(minutes: i64) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

fn clean(s: &str, max: usize, what: &str) -> Result<String, String> {
    let t = s.trim();
    if t.chars().count() > max {
        return Err(format!("{what} is te lang (max. {max} tekens)"));
    }
    Ok(t.to_string())
}

fn check_rate(rate_cents: Cents) -> Result<(), String> {
    if !(0..=1_000_000).contains(&rate_cents) {
        return Err("Het uurtarief moet tussen €0 en €10.000 liggen".into());
    }
    Ok(())
}

pub fn add(conn: &Connection, e: &NewEntry) -> Result<Entry, String> {
    NaiveDate::parse_from_str(&e.day, "%Y-%m-%d").map_err(|_| "Ongeldige datum".to_string())?;
    let client = clean(&e.client, 80, "De klantnaam")?;
    if client.is_empty() {
        return Err("Vul de klant in".into());
    }
    let project = clean(&e.project, 60, "De projectnaam")?;
    let description = clean(&e.description, 200, "De omschrijving")?;
    if !(1..=MAX_MINUTES).contains(&e.minutes) {
        return Err("Een registratie is minimaal 1 minuut en maximaal 24 uur".into());
    }
    check_rate(e.rate_cents)?;
    conn.execute(
        "INSERT INTO time_entries (day, client, project, description, minutes, rate_cents, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![e.day, client, project, description, e.minutes, e.rate_cents, now()],
    )
    .map_err(err)?;
    get(conn, conn.last_insert_rowid())
}

/// Alleen geldige factuurverwijzingen: een verwijderd concept geeft de uren weer vrij.
const SELECT: &str = "SELECT e.id, e.day, e.client, e.project, e.description, e.minutes, e.rate_cents, \
     (SELECT i.id FROM invoices i WHERE i.id = e.invoice_id) FROM time_entries e";

fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Entry> {
    Ok(Entry {
        id: r.get(0)?,
        day: r.get(1)?,
        client: r.get(2)?,
        project: r.get(3)?,
        description: r.get(4)?,
        minutes: r.get(5)?,
        rate_cents: r.get(6)?,
        invoice_id: r.get(7)?,
    })
}

pub fn get(conn: &Connection, id: i64) -> Result<Entry, String> {
    conn.query_row(&format!("{SELECT} WHERE e.id = ?1"), [id], from_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Registratie niet gevonden".to_string())
}

/// Registraties vanaf een dag (JJJJ-MM-DD), nieuwste eerst.
pub fn list(conn: &Connection, from_day: &str) -> Result<Vec<Entry>, String> {
    let mut stmt = conn.prepare(&format!("{SELECT} WHERE e.day >= ?1 ORDER BY e.day DESC, e.id DESC")).map_err(err)?;
    let rows = stmt.query_map([from_day], from_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn delete(conn: &Connection, id: i64) -> Result<(), String> {
    if get(conn, id)?.invoice_id.is_some() {
        return Err("Deze uren staan al op een factuur. Verwijder eerst de conceptfactuur".into());
    }
    conn.execute("DELETE FROM time_entries WHERE id = ?1", [id]).map_err(err)?;
    Ok(())
}

pub fn timer(conn: &Connection) -> Result<Option<Timer>, String> {
    conn.query_row("SELECT client, project, description, rate_cents, started_at FROM time_timer WHERE id = 1", [], |r| {
        Ok(Timer { client: r.get(0)?, project: r.get(1)?, description: r.get(2)?, rate_cents: r.get(3)?, started_at: r.get(4)? })
    })
    .optional()
    .map_err(err)
}

pub fn timer_start(conn: &Connection, t: &TimerStart) -> Result<Timer, String> {
    if timer(conn)?.is_some() {
        return Err("Er loopt al een timer. Stop die eerst".into());
    }
    let client = clean(&t.client, 80, "De klantnaam")?;
    if client.is_empty() {
        return Err("Vul de klant in".into());
    }
    let project = clean(&t.project, 60, "De projectnaam")?;
    let description = clean(&t.description, 200, "De omschrijving")?;
    check_rate(t.rate_cents)?;
    conn.execute(
        "INSERT INTO time_timer (id, client, project, description, rate_cents, started_at) VALUES (1, ?1, ?2, ?3, ?4, ?5)",
        params![client, project, description, t.rate_cents, now()],
    )
    .map_err(err)?;
    timer(conn)?.ok_or_else(|| "Timer niet gestart".to_string())
}

/// Stopt de timer en bewaart de tijd (naar boven afgerond op hele minuten, max. 24 uur).
pub fn timer_stop(conn: &Connection) -> Result<Entry, String> {
    let t = timer(conn)?.ok_or("Er loopt geen timer")?;
    let started = chrono::DateTime::parse_from_rfc3339(&t.started_at).map_err(|e| format!("Starttijd onleesbaar: {e}"))?;
    let seconds = (chrono::Utc::now() - started.with_timezone(&chrono::Utc)).num_seconds().max(1);
    let minutes = ((seconds + 59) / 60).min(MAX_MINUTES);
    let day = started.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
    let entry = add(
        conn,
        &NewEntry { day, client: t.client, project: t.project, description: t.description, minutes, rate_cents: t.rate_cents },
    )?;
    conn.execute("DELETE FROM time_timer WHERE id = 1", []).map_err(err)?;
    Ok(entry)
}

pub fn timer_cancel(conn: &Connection) -> Result<(), String> {
    conn.execute("DELETE FROM time_timer WHERE id = 1", []).map_err(err)?;
    Ok(())
}

fn monday(today: NaiveDate) -> NaiveDate {
    today - Duration::days(today.weekday().num_days_from_monday() as i64)
}

/// Samenvatting voor vandaag (lokale tijd).
pub fn summary_today(conn: &Connection) -> Result<Summary, String> {
    summary(conn, chrono::Local::now().date_naive())
}

pub fn summary(conn: &Connection, today: NaiveDate) -> Result<Summary, String> {
    let week_start = monday(today).format("%Y-%m-%d").to_string();
    let week = list(conn, &week_start)?;
    let mut stmt = conn.prepare(&format!("{SELECT} WHERE e.rate_cents > 0 ORDER BY e.client")).map_err(err)?;
    let billable: Vec<Entry> = stmt.query_map([], from_row).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut unbilled: Vec<Unbilled> = Vec::new();
    for e in billable.iter().filter(|e| e.invoice_id.is_none()) {
        match unbilled.iter_mut().find(|u| u.client == e.client) {
            Some(u) => {
                u.minutes += e.minutes;
                u.amount_cents += e.amount_cents();
            }
            None => unbilled.push(Unbilled { client: e.client.clone(), minutes: e.minutes, amount_cents: e.amount_cents() }),
        }
    }
    Ok(Summary {
        week_start,
        week_minutes: week.iter().map(|e| e.minutes).sum(),
        week_billable_minutes: week.iter().filter(|e| e.rate_cents > 0).map(|e| e.minutes).sum(),
        unbilled_cents: unbilled.iter().map(|u| u.amount_cents).sum(),
        unbilled,
        timer: timer(conn)?,
    })
}

/// B457: herkent directe chatvragen naar gewerkte of niet-gefactureerde uren en timerstand (0 tokens, alleen lezen).
pub fn vraagt_uren_overzicht(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "uurtarief", "hoe bereken", "hoe werkt", "wat is een", "uitleg", "registreer", "start timer", "stop timer",
        "factureer mijn", "factureer de", "factureer uren",
        "how to calculate", "hourly rate", "how does", "start a timer",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "urenoverzicht",
        "uren overzicht",
        "mijn uren",
        "hoeveel uren heb ik",
        "hoeveel uur heb ik",
        "niet gefactureerde uren",
        "nog niet gefactureerde uren",
        "openstaande uren",
        "welke uren zijn nog niet gefactureerd",
        "welke uren staan open",
        "loopt mijn timer",
        "loopt er een timer",
        "my hours",
        "hours this week",
        "unbilled hours",
        "show my hours",
        "is my timer running",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B457: leesbaar 0-token overzicht van timer, uren deze week en nog niet gefactureerde uren.
pub fn summary_text(s: &Summary, english: bool) -> String {
    if s.week_minutes == 0 && s.unbilled.is_empty() && s.timer.is_none() {
        return if english {
            format!(
                "No hours recorded this week (since {}) and no unbilled billable hours are open. No timer is running. Open Money → Hours to log time.",
                s.week_start
            )
        } else {
            format!(
                "Deze week (vanaf {}) zijn er nog geen uren geregistreerd en er staan geen niet-gefactureerde declarabele uren open. Er loopt geen timer. Open Geld → Uren om uren vast te leggen.",
                s.week_start
            )
        };
    }
    let mut lines = Vec::new();
    lines.push(if english {
        format!("Hours overview (week since {}, read-only):", s.week_start)
    } else {
        format!("Urenoverzicht (week vanaf {}, alleen gelezen):", s.week_start)
    });
    if let Some(t) = &s.timer {
        let proj = if t.project.is_empty() { String::new() } else { format!(" · {}", t.project) };
        lines.push(String::new());
        lines.push(if english {
            format!("**Running timer:** {}{proj} (started {})", t.client, t.started_at)
        } else {
            format!("**Lopende timer:** {}{proj} (gestart {})", t.client, t.started_at)
        });
    }
    lines.push(String::new());
    lines.push(if english {
        format!(
            "- **This week:** {} total ({} billable)",
            format_minutes(s.week_minutes),
            format_minutes(s.week_billable_minutes)
        )
    } else {
        format!(
            "- **Deze week:** {} uur totaal ({} uur declarabel)",
            format_minutes(s.week_minutes),
            format_minutes(s.week_billable_minutes)
        )
    });
    if s.unbilled.is_empty() {
        lines.push(if english {
            "- **Unbilled billable hours:** none".into()
        } else {
            "- **Nog niet gefactureerde uren:** geen".into()
        });
    } else {
        lines.push(if english {
            format!("- **Unbilled billable hours total:** {}", crate::db::euro(s.unbilled_cents))
        } else {
            format!("- **Nog niet gefactureerde uren totaal:** {}", crate::db::euro(s.unbilled_cents))
        });
        for u in s.unbilled.iter().take(10) {
            lines.push(if english {
                format!("  - **{}:** {} · {}", u.client, format_minutes(u.minutes), crate::db::euro(u.amount_cents))
            } else {
                format!("  - **{}:** {} uur · {}", u.client, format_minutes(u.minutes), crate::db::euro(u.amount_cents))
            });
        }
    }
    lines.push(String::new());
    lines.push(if english {
        "Open Money → Hours to log time or turn unbilled hours into a draft invoice.".into()
    } else {
        "Open Geld → Uren om uren bij te werken of openstaande uren om te zetten naar een conceptfactuur.".into()
    });
    lines.join("\n")
}

#[derive(Clone, Debug, Deserialize)]
pub struct InvoiceHours {
    pub client: String,
    pub customer_email: String,
    #[serde(default)]
    pub customer_address: String,
    /// hoog (21%), laag (9%) of nul (0%)
    pub vat_code: String,
}

/// Maakt een conceptfactuur van alle declarabele, nog niet gefactureerde uren van een klant:
/// één regel per project en tarief, bijv. "Website: 12:30 uur à €85,00".
pub fn invoice_hours(conn: &Connection, paths: &Paths, req: &InvoiceHours) -> Result<Invoice, String> {
    if !LINE_VAT.contains(&req.vat_code.as_str()) {
        return Err(facturatie::VAT_CHOICE.into());
    }
    let mut stmt =
        conn.prepare(&format!("{SELECT} WHERE e.client = ?1 AND e.rate_cents > 0 ORDER BY e.day, e.id")).map_err(err)?;
    let entries: Vec<Entry> = stmt
        .query_map([req.client.trim()], from_row)
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?
        .into_iter()
        .filter(|e| e.invoice_id.is_none())
        .collect();
    if entries.is_empty() {
        return Err(format!("Er zijn geen openstaande declarabele uren voor '{}'", req.client.trim()));
    }
    // Groeperen per project en tarief, in volgorde van eerste registratie
    let mut groups: Vec<(String, Cents, i64)> = Vec::new();
    for e in &entries {
        let project = if e.project.is_empty() { "Werkzaamheden".to_string() } else { e.project.clone() };
        match groups.iter_mut().find(|g| g.0 == project && g.1 == e.rate_cents) {
            Some(g) => g.2 += e.minutes,
            None => groups.push((project, e.rate_cents, e.minutes)),
        }
    }
    let first = &entries[0].day;
    let last = &entries[entries.len() - 1].day;
    let lines = groups
        .iter()
        .map(|(project, rate, minutes)| {
            let suffix = format!(": {} uur à {}", format_minutes(*minutes), crate::db::euro(*rate));
            let room = 120 - suffix.chars().count();
            let name: String = project.chars().take(room).collect();
            Line { description: format!("{name}{suffix}"), quantity: 1, unit_cents: amount(*minutes, *rate), vat_code: req.vat_code.clone() }
        })
        .collect();
    let invoice = facturatie::create_concept(
        conn,
        paths,
        &NewInvoice {
            customer_name: req.client.trim().to_string(),
            customer_email: req.customer_email.trim().to_string(),
            customer_address: req.customer_address.trim().to_string(),
            notes: if first == last { format!("Uren van {first}") } else { format!("Uren van {first} t/m {last}") },
            lines,
            // Btw-nummer uit Relaties (nodig bij verlegde btw, en handig op een zakelijke factuur)
            customer_vat_id: crate::relaties::find_by_name(conn, &req.client)?.map(|r| r.vat_id).unwrap_or_default(),
        },
    )?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    for e in &entries {
        tx.execute("UPDATE time_entries SET invoice_id = ?1 WHERE id = ?2", params![invoice.id, e.id]).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    Ok(invoice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boekhouding::HOOG;

    fn entry(day: &str, client: &str, project: &str, minutes: i64, rate: Cents) -> NewEntry {
        NewEntry { day: day.into(), client: client.into(), project: project.into(), description: String::new(), minutes, rate_cents: rate }
    }

    fn paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        (dir, p)
    }

    #[test]
    fn parses_common_ways_to_write_a_duration() {
        for (input, want) in [("2:30", 150), ("2,5", 150), ("2.5", 150), ("2u", 120), ("1,25h", 75), ("90m", 90), ("45", 45), (" 0:05 ", 5)] {
            assert_eq!(parse_minutes(input).unwrap(), want, "{input}");
        }
        for bad in ["", "abc", "2:75", "0", "25:00", "-1"] {
            assert!(parse_minutes(bad).is_err(), "{bad}");
        }
        assert_eq!(format_minutes(150), "2:30");
        assert_eq!(format_minutes(5), "0:05");
    }

    #[test]
    fn amounts_are_rounded_to_cents() {
        assert_eq!(amount(60, 8_500), 8_500);
        assert_eq!(amount(150, 8_500), 21_250);
        assert_eq!(amount(7, 10_000), 1_167); // 11,666… → 11,67
        assert_eq!(amount(90, 0), 0);
    }

    #[test]
    fn validates_entries() {
        let conn = crate::db::open_in_memory().unwrap();
        assert!(add(&conn, &entry("2026-13-01", "A", "", 60, 0)).is_err());
        assert!(add(&conn, &entry("2026-10-20", " ", "", 60, 0)).unwrap_err().contains("klant"));
        assert!(add(&conn, &entry("2026-10-20", "A", "", 0, 0)).is_err());
        assert!(add(&conn, &entry("2026-10-20", "A", "", 60, -1)).is_err());
        let e = add(&conn, &entry("2026-10-20", " Bakkerij De Molen ", "Website", 90, 8_500)).unwrap();
        assert_eq!((e.client.as_str(), e.amount_cents(), e.invoice_id), ("Bakkerij De Molen", 12_750, None));
    }

    #[test]
    fn week_summary_and_unbilled_per_client() {
        let conn = crate::db::open_in_memory().unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap(); // donderdag
        add(&conn, &entry("2026-10-19", "Molen", "Website", 120, 8_500)).unwrap(); // maandag
        add(&conn, &entry("2026-10-22", "Molen", "Website", 30, 8_500)).unwrap();
        add(&conn, &entry("2026-10-21", "Intern", "Administratie", 60, 0)).unwrap();
        add(&conn, &entry("2026-10-12", "Jansen", "", 60, 10_000)).unwrap(); // vorige week
        let s = summary(&conn, today).unwrap();
        assert_eq!(s.week_start, "2026-10-19");
        assert_eq!((s.week_minutes, s.week_billable_minutes), (210, 150));
        assert_eq!(s.unbilled.len(), 2);
        assert_eq!(s.unbilled_cents, 21_250 + 10_000);
        assert!(s.timer.is_none());
    }

    #[test]
    fn timer_runs_once_and_saves_at_least_a_minute() {
        let conn = crate::db::open_in_memory().unwrap();
        let start = TimerStart { client: "Molen".into(), project: "Website".into(), description: "Bugfix".into(), rate_cents: 8_500 };
        timer_start(&conn, &start).unwrap();
        assert!(timer_start(&conn, &start).unwrap_err().contains("al een timer"));
        let e = timer_stop(&conn).unwrap();
        assert_eq!((e.minutes, e.description.as_str()), (1, "Bugfix"));
        assert!(timer(&conn).unwrap().is_none());
        assert!(timer_stop(&conn).is_err());
        timer_start(&conn, &start).unwrap();
        timer_cancel(&conn).unwrap();
        assert!(timer(&conn).unwrap().is_none());
    }

    #[test]
    fn hours_become_a_concept_invoice_and_are_released_when_it_is_deleted() {
        let conn = crate::db::open_in_memory().unwrap();
        let (_d, p) = paths();
        add(&conn, &entry("2026-10-01", "Molen", "Website", 90, 8_500)).unwrap();
        add(&conn, &entry("2026-10-03", "Molen", "Website", 60, 8_500)).unwrap();
        add(&conn, &entry("2026-10-04", "Molen", "", 30, 6_000)).unwrap();
        add(&conn, &entry("2026-10-05", "Molen", "Overleg", 45, 0)).unwrap(); // niet declarabel
        let other = add(&conn, &entry("2026-10-05", "Jansen", "App", 60, 9_000)).unwrap();
        let req = InvoiceHours { client: "Molen".into(), customer_email: "info@molen.nl".into(), customer_address: String::new(), vat_code: HOOG.into() };

        let inv = invoice_hours(&conn, &p, &req).unwrap();
        assert_eq!(inv.status, facturatie::CONCEPT);
        let lines: Vec<(String, Cents)> = inv.lines.iter().map(|l| (l.description.clone(), l.unit_cents)).collect();
        assert_eq!(
            lines,
            vec![("Website: 2:30 uur à €85,00".to_string(), 21_250), ("Werkzaamheden: 0:30 uur à €60,00".to_string(), 3_000)]
        );
        assert_eq!(inv.notes, "Uren van 2026-10-01 t/m 2026-10-04");
        // Uren staan nu op de factuur: niet nog eens factureren, niet verwijderen
        assert!(invoice_hours(&conn, &p, &req).unwrap_err().contains("geen openstaande"));
        let on_invoice = list(&conn, "2026-10-01").unwrap().into_iter().find(|e| e.client == "Molen" && e.rate_cents > 0).unwrap();
        assert!(delete(&conn, on_invoice.id).unwrap_err().contains("factuur"));
        assert_eq!(get(&conn, other.id).unwrap().invoice_id, None);
        assert_eq!(summary(&conn, NaiveDate::from_ymd_opt(2026, 10, 5).unwrap()).unwrap().unbilled_cents, 9_000);

        // Concept weg → uren weer open
        facturatie::delete_concept(&conn, &p, inv.id).unwrap();
        assert_eq!(get(&conn, on_invoice.id).unwrap().invoice_id, None);
        assert!(invoice_hours(&conn, &p, &req).is_ok());
    }

    #[test]
    fn invoice_needs_valid_email_and_vat() {
        let conn = crate::db::open_in_memory().unwrap();
        let (_d, p) = paths();
        add(&conn, &entry("2026-10-01", "Molen", "Website", 60, 8_500)).unwrap();
        let mut req = InvoiceHours { client: "Molen".into(), customer_email: "geen-email".into(), customer_address: String::new(), vat_code: HOOG.into() };
        assert!(invoice_hours(&conn, &p, &req).is_err());
        req.customer_email = "info@molen.nl".into();
        req.vat_code = "50".into();
        assert!(invoice_hours(&conn, &p, &req).is_err());
        // Mislukte pogingen laten de uren open
        assert_eq!(list(&conn, "2026-10-01").unwrap()[0].invoice_id, None);
    }

    #[test]
    fn b457_vraagt_uren_overzicht_and_summary_text() {
        assert!(vraagt_uren_overzicht("Hoeveel uren heb ik deze week gewerkt?"));
        assert!(vraagt_uren_overzicht("Welke uren zijn nog niet gefactureerd?"));
        assert!(vraagt_uren_overzicht("Loopt mijn timer nog?"));
        assert!(vraagt_uren_overzicht("Show my unbilled hours"));
        assert!(!vraagt_uren_overzicht("Hoe bereken ik mijn uurtarief?"));
        assert!(!vraagt_uren_overzicht("Start timer voor Molen"));
        assert!(!vraagt_uren_overzicht("Factureer mijn uren voor Molen"));

        let conn = crate::db::open_in_memory().unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 10, 7).unwrap();
        assert!(summary_text(&summary(&conn, day).unwrap(), false).contains("nog geen uren geregistreerd"));

        add(&conn, &entry("2026-10-06", "Molen", "Website", 120, 8_500)).unwrap();
        timer_start(&conn, &TimerStart { client: "Jansen".into(), project: "Advies".into(), description: String::new(), rate_cents: 9_000 }).unwrap();
        let s = summary(&conn, day).unwrap();
        let nl = summary_text(&s, false);
        assert!(nl.contains("Lopende timer:** Jansen · Advies") && nl.contains("2:00 uur totaal") && nl.contains("€170,00"), "{nl}");
        let en = summary_text(&s, true);
        assert!(en.contains("Running timer:** Jansen · Advies") && en.contains("Unbilled billable hours total:** €170,00"), "{en}");
    }
}
