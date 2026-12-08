//! ARNET Administratie, fase 1 (B35): offertes. Een offerte hoort bij een relatie (klant), krijgt
//! meteen een nummer (OF-2026-0001; offertes hoeven niet gatenloos te zijn) en een geldigheidsdatum.
//! Is de klant akkoord, dan wordt de offerte met één klik een conceptfactuur; versturen van die
//! factuur gaat zoals altijd via de Facturatie-agent en wacht op goedkeuring.
//!
//! ARNET verstuurt een offerte niet zelf: je bewaart hem als PDF en stuurt hem zelf, en zet hem
//! daarna op "verstuurd".

use crate::db::{err, euro, today, Cents};
use crate::facturatie::{self, render_pdf, totals, Invoice, Line, NewInvoice, PdfDoc, Totals, LINE_VAT};
use crate::relaties;
use crate::store::{append_log, now, valid_email, Paths, Settings};
use chrono::{Duration, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

pub const CONCEPT: &str = "concept";
pub const VERSTUURD: &str = "verstuurd";
pub const GEACCEPTEERD: &str = "geaccepteerd";
pub const AFGEWEZEN: &str = "afgewezen";
pub const GEFACTUREERD: &str = "gefactureerd";

#[derive(Clone, Debug, Deserialize)]
pub struct NewQuote {
    pub relation_id: i64,
    pub title: String,
    #[serde(default)]
    pub intro: String,
    /// Aantal dagen geldig (standaard 30)
    #[serde(default = "default_valid_days")]
    pub valid_days: i64,
    pub lines: Vec<Line>,
}

fn default_valid_days() -> i64 {
    30
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Quote {
    pub id: i64,
    pub number: String,
    pub relation_id: i64,
    pub relation_name: String,
    pub title: String,
    pub intro: String,
    pub created_on: String,
    pub valid_until: String,
    /// concept | verstuurd | geaccepteerd | afgewezen | gefactureerd
    pub status: String,
    /// Verstuurd en de geldigheid is voorbij
    pub expired: bool,
    pub invoice_id: Option<i64>,
    pub lines: Vec<Line>,
    pub totals: Totals,
}

fn validate_lines(lines: &[Line]) -> Result<(), String> {
    if lines.is_empty() || lines.len() > 50 {
        return Err("Een offerte heeft 1 tot 50 regels".into());
    }
    for l in lines {
        if l.description.trim().is_empty() || l.description.chars().count() > 120 {
            return Err("Elke regel heeft een omschrijving nodig (max. 120 tekens)".into());
        }
        if !(1..=100_000).contains(&l.quantity) {
            return Err("Het aantal moet tussen 1 en 100.000 liggen".into());
        }
        if l.unit_cents <= 0 {
            return Err("De prijs moet groter zijn dan 0".into());
        }
        if !LINE_VAT.contains(&l.vat_code.as_str()) {
            return Err(facturatie::VAT_CHOICE.into());
        }
    }
    Ok(())
}

/// Volgend offertenummer van een jaar: OF-2026-0001, OF-2026-0002, …
pub fn next_number(conn: &Connection, year: i32) -> Result<String, String> {
    let prefix = format!("OF-{year}-");
    let last: Option<String> = conn
        .query_row("SELECT number FROM quotes WHERE number LIKE ?1 ORDER BY number DESC LIMIT 1", [format!("{prefix}%")], |r| r.get(0))
        .optional()
        .map_err(err)?;
    let n = last.and_then(|l| l[prefix.len()..].parse::<u32>().ok()).unwrap_or(0) + 1;
    Ok(format!("{prefix}{n:04}"))
}

fn check(conn: &Connection, q: &NewQuote) -> Result<relaties::Relation, String> {
    let rel = relaties::get(conn, q.relation_id)?;
    if rel.archived {
        return Err("Deze relatie is gearchiveerd".into());
    }
    if !rel.is_customer() {
        return Err(format!("'{}' staat als leverancier, niet als klant", rel.name));
    }
    let title = q.title.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return Err("Geef de offerte een titel (max. 120 tekens)".into());
    }
    if q.intro.chars().count() > 2000 {
        return Err("De omschrijving is te lang (max. 2000 tekens)".into());
    }
    if !(1..=365).contains(&q.valid_days) {
        return Err("Een offerte is 1 tot 365 dagen geldig".into());
    }
    validate_lines(&q.lines)?;
    facturatie::check_reverse_charge(&q.lines, &rel.vat_id)
        .map_err(|e| if rel.vat_id.is_empty() { format!("{e}. Vul het btw-nummer van '{}' in bij Relaties", rel.name) } else { e })?;
    Ok(rel)
}

fn save_lines(conn: &Connection, id: i64, lines: &[Line]) -> Result<(), String> {
    conn.execute("DELETE FROM quote_lines WHERE quote_id = ?1", [id]).map_err(err)?;
    for l in lines {
        conn.execute(
            "INSERT INTO quote_lines (quote_id, description, quantity, unit_cents, vat_code) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, l.description.trim(), l.quantity, l.unit_cents, l.vat_code],
        )
        .map_err(err)?;
    }
    Ok(())
}

pub fn create(conn: &Connection, paths: &Paths, q: &NewQuote) -> Result<Quote, String> {
    create_on(conn, paths, q, chrono::Local::now().date_naive())
}

pub fn create_on(conn: &Connection, paths: &Paths, q: &NewQuote, day: NaiveDate) -> Result<Quote, String> {
    let rel = check(conn, q)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    let number = next_number(&tx, chrono::Datelike::year(&day))?;
    let valid_until = (day + Duration::days(q.valid_days)).format("%Y-%m-%d").to_string();
    tx.execute(
        "INSERT INTO quotes (number, relation_id, title, intro, valid_until, status, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![number, rel.id, q.title.trim(), q.intro.trim(), valid_until, CONCEPT, format!("{}T12:00:00Z", day.format("%Y-%m-%d"))],
    )
    .map_err(err)?;
    let id = tx.last_insert_rowid();
    save_lines(&tx, id, &q.lines)?;
    tx.commit().map_err(err)?;
    let quote = get(conn, id)?;
    append_log(paths, "gebruiker", "Offerte gemaakt", &format!("{} — {} — {}", quote.number, rel.name, euro(quote.totals.total_cents)))?;
    Ok(quote)
}

/// Een concept aanpassen (relatie, titel, tekst, regels). De geldigheid telt vanaf de aanmaakdag.
pub fn update(conn: &Connection, paths: &Paths, id: i64, q: &NewQuote) -> Result<Quote, String> {
    let old = get(conn, id)?;
    if old.status != CONCEPT {
        return Err("Alleen een concept kan aangepast worden".into());
    }
    check(conn, q)?;
    let created = NaiveDate::parse_from_str(&old.created_on, "%Y-%m-%d").map_err(|e| e.to_string())?;
    let valid_until = (created + Duration::days(q.valid_days)).format("%Y-%m-%d").to_string();
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute(
        "UPDATE quotes SET relation_id = ?1, title = ?2, intro = ?3, valid_until = ?4 WHERE id = ?5",
        params![q.relation_id, q.title.trim(), q.intro.trim(), valid_until, id],
    )
    .map_err(err)?;
    save_lines(&tx, id, &q.lines)?;
    tx.commit().map_err(err)?;
    let quote = get(conn, id)?;
    append_log(paths, "gebruiker", "Offerte aangepast", &quote.number)?;
    Ok(quote)
}

const COLUMNS: &str = "q.id, q.number, q.relation_id, r.name, q.title, q.intro, substr(q.created_at, 1, 10), q.valid_until, q.status, \
     (SELECT i.id FROM invoices i WHERE i.id = q.invoice_id)";

fn read(conn: &Connection, where_sql: &str, arg: Option<i64>) -> Result<Vec<Quote>, String> {
    let sql = format!("SELECT {COLUMNS} FROM quotes q JOIN relations r ON r.id = q.relation_id {where_sql} ORDER BY q.id DESC");
    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let map = |r: &rusqlite::Row| -> rusqlite::Result<Quote> {
        Ok(Quote {
            id: r.get(0)?,
            number: r.get(1)?,
            relation_id: r.get(2)?,
            relation_name: r.get(3)?,
            title: r.get(4)?,
            intro: r.get(5)?,
            created_on: r.get(6)?,
            valid_until: r.get(7)?,
            status: r.get(8)?,
            expired: false,
            invoice_id: r.get(9)?,
            lines: Vec::new(),
            totals: Totals::default(),
        })
    };
    let mut quotes: Vec<Quote> = match arg {
        Some(a) => stmt.query_map([a], map).map_err(err)?.collect::<Result<_, _>>().map_err(err)?,
        None => stmt.query_map([], map).map_err(err)?.collect::<Result<_, _>>().map_err(err)?,
    };
    let today = today();
    for q in &mut quotes {
        let mut ls = conn
            .prepare("SELECT description, quantity, unit_cents, vat_code FROM quote_lines WHERE quote_id = ?1 ORDER BY id")
            .map_err(err)?;
        q.lines = ls
            .query_map([q.id], |r| Ok(Line { description: r.get(0)?, quantity: r.get(1)?, unit_cents: r.get(2)?, vat_code: r.get(3)? }))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        q.totals = totals(&q.lines);
        q.expired = q.status == VERSTUURD && q.valid_until < today;
        // Gefactureerd maar de (concept)factuur is verwijderd → weer geaccepteerd
        if q.status == GEFACTUREERD && q.invoice_id.is_none() {
            q.status = GEACCEPTEERD.into();
        }
    }
    Ok(quotes)
}

pub fn get(conn: &Connection, id: i64) -> Result<Quote, String> {
    read(conn, "WHERE q.id = ?1", Some(id))?.pop().ok_or_else(|| "Offerte niet gevonden".to_string())
}

pub fn list(conn: &Connection) -> Result<Vec<Quote>, String> {
    read(conn, "", None)
}

pub fn delete_concept(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let q = get(conn, id)?;
    if q.status != CONCEPT {
        return Err("Alleen een concept kan verwijderd worden; een verstuurde offerte blijft bewaard".into());
    }
    conn.execute("DELETE FROM quote_lines WHERE quote_id = ?1", [id]).map_err(err)?;
    conn.execute("DELETE FROM quotes WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Offerte verwijderd", &q.number)?;
    Ok(())
}

/// Status zetten: verstuurd, geaccepteerd of afgewezen (gefactureerd gaat via `to_invoice`).
pub fn set_status(conn: &Connection, paths: &Paths, id: i64, status: &str) -> Result<Quote, String> {
    let q = get(conn, id)?;
    let allowed = match (q.status.as_str(), status) {
        (CONCEPT, VERSTUURD) => true,
        (CONCEPT | VERSTUURD, GEACCEPTEERD | AFGEWEZEN) => true,
        (GEACCEPTEERD | AFGEWEZEN, VERSTUURD) => true, // terugdraaien
        _ => false,
    };
    if !allowed {
        return Err(format!("Een offerte met status '{}' kan niet naar '{status}'", q.status));
    }
    let decided = if status == GEACCEPTEERD || status == AFGEWEZEN { Some(now()) } else { None };
    conn.execute("UPDATE quotes SET status = ?1, decided_at = ?2 WHERE id = ?3", params![status, decided, id]).map_err(err)?;
    append_log(paths, "gebruiker", &format!("Offerte {status}"), &format!("{} — {}", q.number, q.relation_name))?;
    get(conn, id)
}

/// Maakt van een geaccepteerde offerte een conceptfactuur voor de klant (zelfde regels).
pub fn to_invoice(conn: &Connection, paths: &Paths, id: i64) -> Result<Invoice, String> {
    let q = get(conn, id)?;
    if q.status != GEACCEPTEERD {
        return Err("Zet de offerte eerst op 'geaccepteerd'".into());
    }
    let rel = relaties::get(conn, q.relation_id)?;
    if !valid_email(&rel.email) {
        return Err(format!("Vul eerst het e-mailadres van '{}' in bij Relaties", rel.name));
    }
    let inv = facturatie::create_concept(
        conn,
        paths,
        &NewInvoice {
            customer_name: rel.name.clone(),
            customer_email: rel.email.clone(),
            customer_address: rel.address.clone(),
            notes: format!("Volgens offerte {} ({})", q.number, q.title).chars().take(200).collect(),
            lines: q.lines.clone(),
            customer_vat_id: rel.vat_id.clone(),
        },
    )?;
    conn.execute("UPDATE quotes SET status = ?1, invoice_id = ?2 WHERE id = ?3", params![GEFACTUREERD, inv.id, id]).map_err(err)?;
    Ok(inv)
}

/// Bewaart de offerte als PDF in `dir` en geeft het pad terug (zie `facturatie::save_pdf`).
pub fn save_pdf(conn: &Connection, settings: &Settings, id: i64, dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let q = get(conn, id)?;
    let bytes = pdf(settings, conn, id)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Map {} maken mislukt: {e}", dir.display()))?;
    let path = dir.join(format!("offerte-{}.pdf", q.number));
    std::fs::write(&path, bytes).map_err(|e| format!("PDF bewaren mislukt: {e}"))?;
    Ok(path)
}

pub fn pdf(settings: &Settings, conn: &Connection, id: i64) -> Result<Vec<u8>, String> {
    let q = get(conn, id)?;
    let rel = relaties::get(conn, q.relation_id)?;
    let date = |d: &str| NaiveDate::parse_from_str(d, "%Y-%m-%d").map(|d| d.format("%d-%m-%Y").to_string()).unwrap_or_else(|_| d.into());
    let customer_address = if rel.contact.is_empty() { rel.address.clone() } else { format!("t.a.v. {}\n{}", rel.contact, rel.address) };
    render_pdf(
        settings,
        &PdfDoc {
            title: "OFFERTE",
            file_title: format!("Offerte {}", q.number),
            meta: vec![
                format!("Offertenummer: {}", q.number),
                format!("Datum: {}", date(&q.created_on)),
                format!("Geldig tot: {}", date(&q.valid_until)),
            ],
            to_label: "Offerte voor",
            customer_name: &rel.name,
            customer_address: &customer_address,
            customer_vat_id: &rel.vat_id,
            reverse_charge: q.lines.iter().any(|l| l.vat_code == crate::boekhouding::VERLEGD),
            vat_exempt: facturatie::has_exempt(&q.lines),
            intro: &format!("{}\n{}", q.title, q.intro),
            lines: &q.lines,
            totals: &q.totals,
            closing: vec![
                format!("Deze offerte is geldig tot en met {}.", date(&q.valid_until)),
                "Akkoord? Laat het ons weten, dan gaan we voor je aan de slag.".into(),
            ],
            notes: "",
        },
    )
}

/// Totaal van openstaande offertes (verstuurd, nog geldig), voor het dashboard.
pub fn open_total(conn: &Connection) -> Result<(usize, Cents), String> {
    let open: Vec<Quote> = list(conn)?.into_iter().filter(|q| q.status == VERSTUURD && !q.expired).collect();
    Ok((open.len(), open.iter().map(|q| q.totals.total_cents).sum()))
}

/// B435: alleen-lezen samenvatting van openstaande, verlopen en nog te factureren offertes.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct OpenQuotesSummary {
    pub expired: Vec<Quote>,
    pub open_current: Vec<Quote>,
    pub accepted_uninvoiced: Vec<Quote>,
    pub concepts: usize,
    pub open_total_cents: Cents,
    pub expired_cents: Cents,
}

/// B435: berekent zonder wijzigingen welke offertes openstaan, verlopen zijn of nog gefactureerd kunnen worden.
pub fn open_quotes_summary(conn: &Connection) -> Result<OpenQuotesSummary, String> {
    let mut out = OpenQuotesSummary::default();
    for q in list(conn)? {
        match q.status.as_str() {
            VERSTUURD => {
                out.open_total_cents += q.totals.total_cents;
                if q.expired {
                    out.expired_cents += q.totals.total_cents;
                    out.expired.push(q);
                } else {
                    out.open_current.push(q);
                }
            }
            GEACCEPTEERD if q.invoice_id.is_none() => out.accepted_uninvoiced.push(q),
            CONCEPT => out.concepts += 1,
            _ => {}
        }
    }
    out.expired.sort_by(|a, b| a.valid_until.cmp(&b.valid_until).then_with(|| a.id.cmp(&b.id)));
    out.open_current.sort_by(|a, b| a.valid_until.cmp(&b.valid_until).then_with(|| a.id.cmp(&b.id)));
    out.accepted_uninvoiced.sort_by_key(|a| a.id);
    Ok(out)
}

/// B435: herkent directe chatvragen naar openstaande of verlopen offertes (0 tokens, alleen lezen).
pub fn vraagt_openstaande_offertes(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "maak een", "schrijf een", "hoe maak", "hoe werkt", "wat moet er op", "wat is een", "uitleg", "stuur een", "verstuur een",
        "create a", "make a", "how do i", "how does", "send a", "what should be on",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "openstaande offertes",
        "verlopen offertes",
        "offertes zijn verlopen",
        "offertes staan nog open",
        "offertes staan open",
        "overzicht van mijn offertes",
        "hoe staan mijn offertes",
        "geaccepteerde offertes",
        "open quotes",
        "expired quotes",
        "pending quotes",
        "which quotes are open",
        "which quotes are expired",
        "show my quotes",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B435: leesbaar 0-token overzicht van openstaande, verlopen en geaccepteerde offertes voor de ARIA-chat.
pub fn open_quotes_text(summary: &OpenQuotesSummary, english: bool) -> String {
    let total_sent = summary.expired.len() + summary.open_current.len();
    if total_sent == 0 && summary.accepted_uninvoiced.is_empty() {
        let mut msg = if english {
            "There are currently no open sent quotes or uninvoiced accepted quotes.".to_string()
        } else {
            "Er staan op dit moment geen verstuurde offertes open en er wachten geen geaccepteerde offertes op facturatie.".to_string()
        };
        if summary.concepts > 0 {
            if english {
                msg.push_str(&format!(" ({} draft quote(s) under Money → Quotes.)", summary.concepts));
            } else {
                msg.push_str(&format!(" ({} conceptofferte(s) bij Geld → Offertes.)", summary.concepts));
            }
        }
        return msg;
    }
    let mut lines = Vec::new();
    lines.push(if english {
        format!(
            "Quotes overview ({} sent: {}, of which {} expired: {}; {} accepted not yet invoiced, read-only):",
            total_sent,
            euro(summary.open_total_cents),
            summary.expired.len(),
            euro(summary.expired_cents),
            summary.accepted_uninvoiced.len()
        )
    } else {
        format!(
            "Offertes-overzicht ({} verstuurd: {}, waarvan {} verlopen: {}; {} geaccepteerd nog niet gefactureerd, alleen gelezen):",
            total_sent,
            euro(summary.open_total_cents),
            summary.expired.len(),
            euro(summary.expired_cents),
            summary.accepted_uninvoiced.len()
        )
    });
    if !summary.expired.is_empty() {
        lines.push(String::new());
        lines.push(if english { "**Expired (past validity date):**".into() } else { "**Verlopen (geldigheid voorbij):**".into() });
        for q in summary.expired.iter().take(10) {
            if english {
                lines.push(format!("- **{}** — {} ({}) · {} · valid until {}", q.number, q.relation_name, q.title, euro(q.totals.total_cents), q.valid_until));
            } else {
                lines.push(format!("- **{}** — {} ({}) · {} · geldig t/m {}", q.number, q.relation_name, q.title, euro(q.totals.total_cents), q.valid_until));
            }
        }
    }
    if !summary.open_current.is_empty() {
        lines.push(String::new());
        lines.push(if english { "**Open (still valid):**".into() } else { "**Openstaand (nog geldig):**".into() });
        for q in summary.open_current.iter().take(10) {
            if english {
                lines.push(format!("- **{}** — {} ({}) · {} · valid until {}", q.number, q.relation_name, q.title, euro(q.totals.total_cents), q.valid_until));
            } else {
                lines.push(format!("- **{}** — {} ({}) · {} · geldig t/m {}", q.number, q.relation_name, q.title, euro(q.totals.total_cents), q.valid_until));
            }
        }
    }
    if !summary.accepted_uninvoiced.is_empty() {
        lines.push(String::new());
        lines.push(if english { "**Accepted (ready to invoice):**".into() } else { "**Geaccepteerd (klaar om te factureren):**".into() });
        for q in summary.accepted_uninvoiced.iter().take(10) {
            lines.push(format!("- **{}** — {} ({}) · {}", q.number, q.relation_name, q.title, euro(q.totals.total_cents)));
        }
    }
    if summary.concepts > 0 {
        lines.push(String::new());
        lines.push(if english {
            format!("Also in Quotes: {} draft(s).", summary.concepts)
        } else {
            format!("Daarnaast bij Offertes: {} concept(en).", summary.concepts)
        });
    }
    lines.push(String::new());
    lines.push(if english {
        "Open Money → Quotes to follow up or convert an accepted quote into a draft invoice.".into()
    } else {
        "Open Geld → Offertes om op te volgen of een geaccepteerde offerte om te zetten naar een conceptfactuur.".into()
    });
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relaties::{RelationInput, KLANT, LEVERANCIER};

    fn setup() -> (Connection, tempfile::TempDir, Paths, i64) {
        let conn = crate::db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        let rel = relaties::create(
            &conn,
            &p,
            &RelationInput {
                kind: KLANT.into(),
                name: "Van Dijk Advies".into(),
                contact: "Anna van Dijk".into(),
                email: "info@vandijk.nl".into(),
                address: "Kerkstraat 1\n1234 AB Utrecht".into(),
                payment_days: 30,
                ..Default::default()
            },
        )
        .unwrap();
        (conn, dir, p, rel.id)
    }

    fn quote(rel: i64) -> NewQuote {
        NewQuote {
            relation_id: rel,
            title: "Nieuwe website".into(),
            intro: "Ontwerp en bouw van een website met 5 pagina's.".into(),
            valid_days: 30,
            lines: vec![
                Line { description: "Ontwerp".into(), quantity: 1, unit_cents: 120_000, vat_code: "hoog".into() },
                Line { description: "Pagina's bouwen".into(), quantity: 5, unit_cents: 25_000, vat_code: "hoog".into() },
            ],
        }
    }

    #[test]
    fn numbers_run_per_year() {
        let (conn, _d, p, rel) = setup();
        let day = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
        let a = create_on(&conn, &p, &quote(rel), day).unwrap();
        let b = create_on(&conn, &p, &quote(rel), day).unwrap();
        let c = create_on(&conn, &p, &quote(rel), NaiveDate::from_ymd_opt(2027, 1, 2).unwrap()).unwrap();
        assert_eq!((a.number.as_str(), b.number.as_str(), c.number.as_str()), ("OF-2026-0001", "OF-2026-0002", "OF-2027-0001"));
        assert_eq!(a.valid_until, "2026-11-21");
        assert_eq!(a.created_on, "2026-10-22");
        // 1.200 + 5 × 250 = 2.450 + 21% = 2.964,50
        assert_eq!((a.totals.net_cents, a.totals.total_cents), (245_000, 296_450));
        assert_eq!(a.relation_name, "Van Dijk Advies");
    }

    #[test]
    fn checks_customer_and_lines() {
        let (conn, _d, p, rel) = setup();
        let sup = relaties::create(&conn, &p, &RelationInput { kind: LEVERANCIER.into(), name: "Drukkerij".into(), payment_days: 14, ..Default::default() }).unwrap();
        assert!(create(&conn, &p, &quote(sup.id)).unwrap_err().contains("leverancier"));
        let mut q = quote(rel);
        q.lines.clear();
        assert!(create(&conn, &p, &q).is_err());
        let mut q = quote(rel);
        q.lines[0].vat_code = "50".into();
        assert!(create(&conn, &p, &q).is_err());
        let mut q = quote(rel);
        q.title = " ".into();
        assert!(create(&conn, &p, &q).unwrap_err().contains("titel"));
        relaties::set_archived(&conn, &p, rel, true).unwrap();
        assert!(create(&conn, &p, &quote(rel)).unwrap_err().contains("gearchiveerd"));
    }

    #[test]
    fn status_flow_and_invoice() {
        let (conn, _d, p, rel) = setup();
        let q = create(&conn, &p, &quote(rel)).unwrap();
        // Concept aanpassen mag, daarna niet meer
        let mut changed = quote(rel);
        changed.lines.pop();
        assert_eq!(update(&conn, &p, q.id, &changed).unwrap().lines.len(), 1);
        assert!(to_invoice(&conn, &p, q.id).unwrap_err().contains("geaccepteerd"));
        set_status(&conn, &p, q.id, VERSTUURD).unwrap();
        assert!(update(&conn, &p, q.id, &quote(rel)).is_err());
        assert!(delete_concept(&conn, &p, q.id).is_err());
        assert!(set_status(&conn, &p, q.id, GEFACTUREERD).is_err());
        assert_eq!(open_total(&conn).unwrap(), (1, 145_200));
        set_status(&conn, &p, q.id, GEACCEPTEERD).unwrap();

        let inv = to_invoice(&conn, &p, q.id).unwrap();
        assert_eq!(inv.status, facturatie::CONCEPT);
        assert_eq!((inv.customer_name.as_str(), inv.customer_email.as_str()), ("Van Dijk Advies", "info@vandijk.nl"));
        assert_eq!(inv.totals.total_cents, 145_200);
        assert!(inv.notes.contains(&q.number));
        let q = get(&conn, q.id).unwrap();
        assert_eq!((q.status.as_str(), q.invoice_id), (GEFACTUREERD, Some(inv.id)));
        assert!(to_invoice(&conn, &p, q.id).is_err());
        // Conceptfactuur verwijderd → offerte weer geaccepteerd, opnieuw te factureren
        facturatie::delete_concept(&conn, &p, inv.id).unwrap();
        assert_eq!(get(&conn, q.id).unwrap().status, GEACCEPTEERD);
        assert!(to_invoice(&conn, &p, q.id).is_ok());
    }

    #[test]
    fn invoice_needs_customer_email() {
        let (conn, _d, p, _rel) = setup();
        let rel = relaties::create(&conn, &p, &RelationInput { kind: KLANT.into(), name: "Zonder mail".into(), payment_days: 14, ..Default::default() }).unwrap();
        let q = create(&conn, &p, &quote(rel.id)).unwrap();
        set_status(&conn, &p, q.id, GEACCEPTEERD).unwrap();
        assert!(to_invoice(&conn, &p, q.id).unwrap_err().contains("e-mailadres"));
    }

    #[test]
    fn expired_when_sent_and_past_validity() {
        let (conn, _d, p, rel) = setup();
        let q = create_on(&conn, &p, &quote(rel), NaiveDate::from_ymd_opt(2020, 1, 1).unwrap()).unwrap();
        assert!(!q.expired); // concept verloopt niet
        let q = set_status(&conn, &p, q.id, VERSTUURD).unwrap();
        assert!(q.expired);
        assert_eq!(open_total(&conn).unwrap(), (0, 0));
    }

    #[test]
    fn makes_a_pdf_when_the_font_is_there() {
        let (conn, _d, p, rel) = setup();
        let q = create(&conn, &p, &quote(rel)).unwrap();
        let bytes = pdf(&Settings::default(), &conn, q.id).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
    }

    #[test]
    fn reverse_charge_quote_needs_eu_vat_number_from_relations() {
        let (conn, _d, p, rel) = setup();
        let mut q = quote(rel);
        for l in &mut q.lines {
            l.vat_code = crate::boekhouding::VERLEGD.into();
        }
        assert!(create(&conn, &p, &q).unwrap_err().contains("Vul het btw-nummer van 'Van Dijk Advies' in bij Relaties"));
        let r = relaties::get(&conn, rel).unwrap();
        let mut input = RelationInput {
            kind: r.kind.clone(),
            name: r.name.clone(),
            contact: r.contact.clone(),
            email: r.email.clone(),
            address: r.address.clone(),
            payment_days: r.payment_days,
            vat_id: "BE0123456789".into(),
            ..Default::default()
        };
        relaties::update(&conn, &p, rel, &input).unwrap();
        let made = create(&conn, &p, &q).unwrap();
        assert_eq!(made.totals.total_cents, made.totals.net_cents, "geen btw");
        set_status(&conn, &p, made.id, VERSTUURD).unwrap();
        set_status(&conn, &p, made.id, GEACCEPTEERD).unwrap();
        let inv = to_invoice(&conn, &p, made.id).unwrap();
        assert_eq!(inv.customer_vat_id, "BE0123456789");
        assert!(inv.reverse_charge());
        // Een Nederlands btw-nummer kan niet verlegd worden
        input.vat_id = "NL123456789B01".into();
        relaties::update(&conn, &p, rel, &input).unwrap();
        assert!(create(&conn, &p, &q).unwrap_err().contains("ander EU-land"));
    }

    #[test]
    fn b435_vraagt_openstaande_offertes_and_summary() {
        assert!(vraagt_openstaande_offertes("Welke offertes staan nog open?"));
        assert!(vraagt_openstaande_offertes("Zijn er verlopen offertes?"));
        assert!(vraagt_openstaande_offertes("Show my quotes"));
        assert!(vraagt_openstaande_offertes("Which quotes are expired?"));
        assert!(!vraagt_openstaande_offertes("Maak een offerte voor Van Dijk"));
        assert!(!vraagt_openstaande_offertes("Wat moet er op een offerte staan?"));

        let (conn, _d, p, rel) = setup();
        let empty = open_quotes_summary(&conn).unwrap();
        assert!(open_quotes_text(&empty, false).contains("geen verstuurde offertes open"));

        let exp = create_on(&conn, &p, &quote(rel), NaiveDate::from_ymd_opt(2020, 1, 1).unwrap()).unwrap();
        set_status(&conn, &p, exp.id, VERSTUURD).unwrap();
        let open = create(&conn, &p, &quote(rel)).unwrap();
        set_status(&conn, &p, open.id, VERSTUURD).unwrap();
        let acc = create(&conn, &p, &quote(rel)).unwrap();
        set_status(&conn, &p, acc.id, GEACCEPTEERD).unwrap();
        let _draft = create(&conn, &p, &quote(rel)).unwrap();

        let s = open_quotes_summary(&conn).unwrap();
        assert_eq!((s.expired.len(), s.open_current.len(), s.accepted_uninvoiced.len(), s.concepts), (1, 1, 1, 1));
        let nl = open_quotes_text(&s, false);
        assert!(nl.contains("Verlopen (geldigheid voorbij)") && nl.contains("Openstaand (nog geldig)") && nl.contains("Geaccepteerd (klaar om te factureren)") && nl.contains("1 concept"), "{nl}");
        let en = open_quotes_text(&s, true);
        assert!(en.contains("Quotes overview") && en.contains("Expired (past validity date)"), "{en}");
    }
}
