//! ARNET Administratie, fase 4 (B38): inkoopfacturen en crediteuren.
//!
//! Een inkoopfactuur (van een leverancier) wordt geboekt in het kasboek (herkomst "inkoop"), dus
//! telt mee in het btw-overzicht als voorbelasting, en in het grootboek op Crediteuren tot hij
//! betaald is. De betaling komt van het bankafschrift (automatisch gekoppeld bij bedrag + nummer)
//! of je zet hem zelf op betaald. ARNET betaalt nooit zelf.
//!
//! Een PDF van de factuur kan erbij bewaard worden. ARNET leest de tekst (pdftotext) en stelt
//! factuurnummer, datum, totaal en IBAN voor; de gebruiker controleert dat altijd.

use crate::boekhouding::{self, is_reverse_charge, HOOG, LAAG, NUL, VERLEGD, VERLEGD_BUITEN_EU};
use crate::db::{err, euro, today, Cents};
use crate::relaties;
use crate::store::{append_log, normalize_iban, now, Paths};
use chrono::{Duration, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Kostencategorieën die op een inkoopfactuur mogen (geen omzet).
pub const COST_CATEGORIES: [&str; 6] =
    ["Inkoop", "Advertenties", "Verzendkosten", "Software & abonnementen", "Bank- en betaalkosten", "Overige kosten"];
pub const VAT_CODES: [&str; 6] = [HOOG, LAAG, NUL, VERLEGD, VERLEGD_BUITEN_EU, boekhouding::GEEN];

#[derive(Clone, Debug, Deserialize)]
pub struct LineInput {
    pub description: String,
    pub category: String,
    /// Bedrag zonder btw
    pub net_cents: Cents,
    pub vat_code: String,
    /// Btw zoals op de factuur; leeg = ARNET rekent hem uit
    #[serde(default)]
    pub vat_cents: Option<Cents>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewPurchase {
    pub relation_id: i64,
    pub number: String,
    pub invoice_date: String,
    /// Leeg = factuurdatum + betaaltermijn van de leverancier
    #[serde(default)]
    pub due_date: Option<String>,
    #[serde(default)]
    pub description: String,
    pub lines: Vec<LineInput>,
    /// PDF van de factuur (base64), optioneel
    #[serde(default)]
    pub attachment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PurchaseLine {
    pub description: String,
    pub category: String,
    pub net_cents: Cents,
    pub vat_code: String,
    pub vat_cents: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Purchase {
    pub id: i64,
    pub relation_id: i64,
    pub supplier: String,
    pub supplier_iban: String,
    pub number: String,
    pub invoice_date: String,
    pub due_date: String,
    pub description: String,
    pub has_attachment: bool,
    pub paid_at: Option<String>,
    pub lines: Vec<PurchaseLine>,
    pub net_cents: Cents,
    pub vat_cents: Cents,
    /// Te betalen (bij verlegde btw zonder die btw)
    pub total_cents: Cents,
    pub overdue: bool,
}

/// Btw bij een nettobedrag.
pub fn vat_on(net: Cents, code: &str) -> Cents {
    let pct = match code {
        HOOG | VERLEGD | VERLEGD_BUITEN_EU => 21,
        LAAG => 9,
        _ => 0,
    };
    (net * pct + 50).div_euclid(100)
}

fn to_pay(l: &PurchaseLine) -> Cents {
    if is_reverse_charge(&l.vat_code) {
        l.net_cents
    } else {
        l.net_cents + l.vat_cents
    }
}

fn day_ok(d: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| format!("Ongeldige datum '{d}'"))
}

pub fn attachment_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("inkoop")
}

pub fn create(conn: &Connection, paths: &Paths, p: &NewPurchase) -> Result<Purchase, String> {
    let rel = relaties::get(conn, p.relation_id)?;
    if rel.archived {
        return Err("Deze leverancier is gearchiveerd".into());
    }
    if rel.kind == relaties::KLANT {
        return Err(format!("'{}' staat als klant, niet als leverancier. Pas dat aan bij Relaties", rel.name));
    }
    let number = p.number.trim();
    if number.is_empty() || number.chars().count() > 60 {
        return Err("Vul het factuurnummer van de leverancier in".into());
    }
    let date = day_ok(&p.invoice_date)?;
    let due = match p.due_date.as_deref().filter(|d| !d.trim().is_empty()) {
        Some(d) => day_ok(d)?,
        None => date + Duration::days(rel.payment_days),
    };
    if due < date {
        return Err("De vervaldatum ligt vóór de factuurdatum".into());
    }
    if p.lines.is_empty() || p.lines.len() > 30 {
        return Err("Een inkoopfactuur heeft 1 tot 30 regels".into());
    }
    let mut lines = Vec::new();
    for l in &p.lines {
        if !COST_CATEGORIES.contains(&l.category.as_str()) {
            return Err(format!("Onbekende kostencategorie '{}'", l.category));
        }
        if !VAT_CODES.contains(&l.vat_code.as_str()) {
            return Err("Kies 21%, 9%, 0%, verlegd (EU of buiten de EU) of geen btw".into());
        }
        if l.net_cents <= 0 {
            return Err("Elk bedrag moet groter zijn dan 0".into());
        }
        let vat = l.vat_cents.unwrap_or_else(|| vat_on(l.net_cents, &l.vat_code));
        if vat < 0 || ((l.vat_code == NUL || l.vat_code == boekhouding::GEEN) && vat != 0) {
            return Err("Het btw-bedrag past niet bij het tarief".into());
        }
        // Afwijking van meer dan een paar cent t.o.v. het tarief → waarschijnlijk een typfout
        if (vat - vat_on(l.net_cents, &l.vat_code)).abs() > 2 + l.net_cents / 10_000 {
            return Err(format!("Het btw-bedrag ({}) klopt niet bij {} over {}", euro(vat), l.vat_code, euro(l.net_cents)));
        }
        let description = if l.description.trim().is_empty() { l.category.clone() } else { l.description.trim().chars().take(120).collect() };
        lines.push(PurchaseLine { description, category: l.category.clone(), net_cents: l.net_cents, vat_code: l.vat_code.clone(), vat_cents: vat });
    }
    let pdf = match p.attachment.as_deref().filter(|a| !a.trim().is_empty()) {
        Some(a) => Some(decode_pdf(a)?),
        None => None,
    };

    let tx = conn.unchecked_transaction().map_err(err)?;
    let exists: bool = tx
        .query_row("SELECT COUNT(*) FROM purchase_invoices WHERE relation_id = ?1 AND number = ?2", params![rel.id, number], |r| r.get::<_, i64>(0))
        .map_err(err)?
        > 0;
    if exists {
        return Err(format!("Factuur {number} van {} staat er al in", rel.name));
    }
    tx.execute(
        "INSERT INTO purchase_invoices (relation_id, number, invoice_date, due_date, description, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![rel.id, number, p.invoice_date, due.format("%Y-%m-%d").to_string(), p.description.trim(), now()],
    )
    .map_err(err)?;
    let id = tx.last_insert_rowid();
    for (i, l) in lines.iter().enumerate() {
        tx.execute(
            "INSERT INTO purchase_lines (purchase_id, description, category, net_cents, vat_code, vat_cents) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, l.description, l.category, l.net_cents, l.vat_code, l.vat_cents],
        )
        .map_err(err)?;
        // Kasboek: bij verlegd is het bedrag zonder btw (zoals de rest van ARNET het boekt)
        let gross = if is_reverse_charge(&l.vat_code) { l.net_cents } else { l.net_cents + l.vat_cents };
        boekhouding::add_exact(
            &tx,
            &p.invoice_date,
            &l.category,
            &format!("Inkoopfactuur {number} — {}: {}", rel.name, l.description),
            gross,
            l.vat_cents,
            &l.vat_code,
            "inkoop",
            &format!("inkoop:{id}:{i}"),
        )?;
    }
    if let Some(bytes) = pdf {
        let dir = attachment_dir(paths);
        std::fs::create_dir_all(&dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", dir.display()))?;
        let file = dir.join(format!("{id}.pdf"));
        std::fs::write(&file, bytes).map_err(|e| format!("PDF bewaren mislukt: {e}"))?;
        tx.execute("UPDATE purchase_invoices SET attachment = ?1 WHERE id = ?2", params![file.display().to_string(), id]).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    let purchase = get(conn, id)?;
    append_log(paths, "gebruiker", "Inkoopfactuur geboekt", &format!("{} {number} — {}", rel.name, euro(purchase.total_cents)))?;
    Ok(purchase)
}

fn decode_pdf(data: &str) -> Result<Vec<u8>, String> {
    use base64::Engine;
    if data.len() > 28_000_000 {
        return Err("De PDF is te groot (max. 20 MB)".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(|_| "De PDF kon niet gelezen worden".to_string())?;
    if !bytes.starts_with(b"%PDF") {
        return Err("Dit bestand is geen PDF".into());
    }
    Ok(bytes)
}

const SELECT: &str = "SELECT p.id, p.relation_id, r.name, r.iban, p.number, p.invoice_date, p.due_date, p.description, p.attachment IS NOT NULL, p.paid_at \
     FROM purchase_invoices p JOIN relations r ON r.id = p.relation_id";

fn read(conn: &Connection, where_sql: &str, arg: Option<i64>) -> Result<Vec<Purchase>, String> {
    let mut stmt = conn.prepare(&format!("{SELECT} {where_sql} ORDER BY p.due_date, p.id")).map_err(err)?;
    let map = |r: &rusqlite::Row| -> rusqlite::Result<Purchase> {
        Ok(Purchase {
            id: r.get(0)?,
            relation_id: r.get(1)?,
            supplier: r.get(2)?,
            supplier_iban: r.get(3)?,
            number: r.get(4)?,
            invoice_date: r.get(5)?,
            due_date: r.get(6)?,
            description: r.get(7)?,
            has_attachment: r.get(8)?,
            paid_at: r.get(9)?,
            lines: Vec::new(),
            net_cents: 0,
            vat_cents: 0,
            total_cents: 0,
            overdue: false,
        })
    };
    let mut list: Vec<Purchase> = match arg {
        Some(a) => stmt.query_map([a], map).map_err(err)?.collect::<Result<_, _>>().map_err(err)?,
        None => stmt.query_map([], map).map_err(err)?.collect::<Result<_, _>>().map_err(err)?,
    };
    let today = today();
    let mut ls = conn
        .prepare("SELECT description, category, net_cents, vat_code, vat_cents FROM purchase_lines WHERE purchase_id = ?1 ORDER BY id")
        .map_err(err)?;
    for p in &mut list {
        p.lines = ls
            .query_map([p.id], |r| {
                Ok(PurchaseLine { description: r.get(0)?, category: r.get(1)?, net_cents: r.get(2)?, vat_code: r.get(3)?, vat_cents: r.get(4)? })
            })
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        p.net_cents = p.lines.iter().map(|l| l.net_cents).sum();
        p.vat_cents = p.lines.iter().map(|l| l.vat_cents).sum();
        p.total_cents = p.lines.iter().map(to_pay).sum();
        p.overdue = p.paid_at.is_none() && p.due_date < today;
    }
    Ok(list)
}

pub fn get(conn: &Connection, id: i64) -> Result<Purchase, String> {
    read(conn, "WHERE p.id = ?1", Some(id))?.pop().ok_or_else(|| "Inkoopfactuur niet gevonden".to_string())
}

/// Alle inkoopfacturen (`open_only`: alleen onbetaalde), op vervaldatum.
pub fn list(conn: &Connection, open_only: bool) -> Result<Vec<Purchase>, String> {
    read(conn, if open_only { "WHERE p.paid_at IS NULL" } else { "" }, None)
}

pub fn attachment(conn: &Connection, id: i64) -> Result<Option<String>, String> {
    conn.query_row("SELECT attachment FROM purchase_invoices WHERE id = ?1", [id], |r| r.get(0)).optional().map_err(err).map(Option::flatten)
}

/// Verwijderen kan alleen zolang hij niet betaald is; de kasboekregels gaan mee weg.
pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let p = get(conn, id)?;
    if p.paid_at.is_some() {
        return Err("Een betaalde inkoopfactuur kan niet verwijderd worden".into());
    }
    let file = attachment(conn, id)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM transactions WHERE source = 'inkoop' AND source_ref LIKE ?1", [format!("inkoop:{id}:%")]).map_err(err)?;
    tx.execute("UPDATE bank_transactions SET purchase_id = NULL WHERE purchase_id = ?1", [id]).map_err(err)?;
    tx.execute("DELETE FROM purchase_lines WHERE purchase_id = ?1", [id]).map_err(err)?;
    tx.execute("DELETE FROM purchase_invoices WHERE id = ?1", [id]).map_err(err)?;
    tx.commit().map_err(err)?;
    if let Some(f) = file {
        let _ = std::fs::remove_file(f);
    }
    append_log(paths, "gebruiker", "Inkoopfactuur verwijderd", &format!("{} {}", p.supplier, p.number))
}

/// Betaald op een dag (JJJJ-MM-DD), bijv. de boekdatum op het bankafschrift.
pub fn mark_paid(conn: &Connection, paths: &Paths, id: i64, day: &str) -> Result<(), String> {
    day_ok(day)?;
    let p = get(conn, id)?;
    if p.paid_at.is_some() {
        return Err("Deze inkoopfactuur is al betaald".into());
    }
    conn.execute("UPDATE purchase_invoices SET paid_at = ?1 WHERE id = ?2", params![format!("{day}T12:00:00Z"), id]).map_err(err)?;
    append_log(paths, "gebruiker", "Inkoopfactuur betaald", &format!("{} {} — {}", p.supplier, p.number, euro(p.total_cents)))
}

pub fn mark_unpaid(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let p = get(conn, id)?;
    conn.execute("UPDATE purchase_invoices SET paid_at = NULL WHERE id = ?1", [id]).map_err(err)?;
    conn.execute("UPDATE bank_transactions SET purchase_id = NULL WHERE purchase_id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Inkoopfactuur weer open", &format!("{} {}", p.supplier, p.number))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Summary {
    pub open_count: usize,
    pub open_cents: Cents,
    pub overdue_count: usize,
    pub overdue_cents: Cents,
    /// Vervalt binnen 7 dagen (nog niet te laat)
    pub due_soon_count: usize,
    pub due_soon_cents: Cents,
    /// Ouderdom van openstaande facturen t.o.v. de factuurdatum: 0–30, 31–60, 61–90, ouder
    pub aging_cents: [Cents; 4],
}

pub fn summary_today(conn: &Connection) -> Result<Summary, String> {
    summary(conn, chrono::Local::now().date_naive())
}

pub fn summary(conn: &Connection, today: NaiveDate) -> Result<Summary, String> {
    let open = list(conn, true)?;
    let t = today.format("%Y-%m-%d").to_string();
    let soon = (today + Duration::days(7)).format("%Y-%m-%d").to_string();
    let mut aging = [0; 4];
    for p in &open {
        let age = NaiveDate::parse_from_str(&p.invoice_date, "%Y-%m-%d").map(|d| (today - d).num_days()).unwrap_or(0);
        let i = match age {
            ..=30 => 0,
            31..=60 => 1,
            61..=90 => 2,
            _ => 3,
        };
        aging[i] += p.total_cents;
    }
    let overdue: Vec<&Purchase> = open.iter().filter(|p| p.due_date < t).collect();
    let due_soon: Vec<&Purchase> = open.iter().filter(|p| p.due_date >= t && p.due_date <= soon).collect();
    Ok(Summary {
        open_count: open.len(),
        open_cents: open.iter().map(|p| p.total_cents).sum(),
        overdue_count: overdue.len(),
        overdue_cents: overdue.iter().map(|p| p.total_cents).sum(),
        due_soon_count: due_soon.len(),
        due_soon_cents: due_soon.iter().map(|p| p.total_cents).sum(),
        aging_cents: aging,
    })
}

/// B461: herkent directe chatvragen naar openstaande of te late inkoopfacturen / crediteuren (0 tokens, alleen lezen).
pub fn vraagt_inkoopfacturen(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "maak een", "boek een", "voeg een", "betaal de", "betaal mijn", "betaal factuur", "betaal leverancier",
        "maak over", "overmaken", "hoe maak", "hoe boek", "hoe werkt", "wat is een", "wat zijn", "uitleg",
        "create a", "book a", "pay the", "pay my", "pay supplier", "how do i", "how does",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "openstaande inkoopfacturen",
        "te late inkoopfacturen",
        "vervallen inkoopfacturen",
        "onbetaalde inkoopfacturen",
        "inkoopfacturen zijn te laat",
        "inkoopfacturen te laat",
        "inkoopfacturen staan open",
        "inkoopfacturen staan nog open",
        "inkoopfacturen moet ik betalen",
        "inkoopfacturen nog betalen",
        "inkoopfacturen nog niet betaald",
        "mijn inkoopfacturen",
        "overzicht inkoopfacturen",
        "inkoopoverzicht",
        "crediteurenoverzicht",
        "crediteuren overzicht",
        "openstaande crediteuren",
        "welke leveranciers moet ik betalen",
        "overdue supplier invoices",
        "unpaid supplier invoices",
        "open supplier invoices",
        "unpaid bills",
        "overdue bills",
        "which bills are overdue",
        "my purchase invoices",
        "accounts payable",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B461: kant-en-klaar alleen-lezen overzicht van openstaande/te late inkoopfacturen voor ARIA (0 tokens).
pub fn open_purchases_text(conn: &Connection, english: bool) -> Result<String, String> {
    let open = list(conn, true)?;
    if open.is_empty() {
        return Ok(if english {
            "There are currently no unpaid supplier invoices open. Open Money → Purchases to view all supplier invoices.".into()
        } else {
            "Er staan op dit moment geen onbetaalde inkoopfacturen open. Open Geld → Inkoop om alle inkoopfacturen te bekijken.".into()
        });
    }
    let today_date = chrono::Local::now().date_naive();
    let t = today_date.format("%Y-%m-%d").to_string();
    let soon = (today_date + Duration::days(7)).format("%Y-%m-%d").to_string();
    let overdue: Vec<&Purchase> = open.iter().filter(|p| p.due_date < t).collect();
    let due_soon: Vec<&Purchase> = open.iter().filter(|p| p.due_date >= t && p.due_date <= soon).collect();
    let later: Vec<&Purchase> = open.iter().filter(|p| p.due_date > soon).collect();
    let open_total: Cents = open.iter().map(|p| p.total_cents).sum();
    let overdue_total: Cents = overdue.iter().map(|p| p.total_cents).sum();
    let due_soon_total: Cents = due_soon.iter().map(|p| p.total_cents).sum();

    let mut lines = vec![if english {
        format!("Open supplier invoices ({}, total {}, read-only):", open.len(), euro(open_total))
    } else {
        format!("Openstaande inkoopfacturen ({}, totaal {}, alleen gelezen):", open.len(), euro(open_total))
    }];
    if !overdue.is_empty() {
        lines.push(String::new());
        lines.push(if english {
            format!("**Overdue ({}, {}):**", overdue.len(), euro(overdue_total))
        } else {
            format!("**Te laat ({}, {}):**", overdue.len(), euro(overdue_total))
        });
        for p in overdue.iter().take(8) {
            lines.push(if english {
                format!("- **{}** · {} · {} (due {})", p.supplier, p.number, euro(p.total_cents), p.due_date)
            } else {
                format!("- **{}** · {} · {} (vervaldatum {})", p.supplier, p.number, euro(p.total_cents), p.due_date)
            });
        }
        if overdue.len() > 8 {
            lines.push(if english {
                format!("- … and {} more overdue", overdue.len() - 8)
            } else {
                format!("- … en nog {} te laat", overdue.len() - 8)
            });
        }
    }
    if !due_soon.is_empty() {
        lines.push(String::new());
        lines.push(if english {
            format!("**Due within 7 days ({}, {}):**", due_soon.len(), euro(due_soon_total))
        } else {
            format!("**Vervalt binnen 7 dagen ({}, {}):**", due_soon.len(), euro(due_soon_total))
        });
        for p in due_soon.iter().take(5) {
            lines.push(if english {
                format!("- **{}** · {} · {} (due {})", p.supplier, p.number, euro(p.total_cents), p.due_date)
            } else {
                format!("- **{}** · {} · {} (vervaldatum {})", p.supplier, p.number, euro(p.total_cents), p.due_date)
            });
        }
        if due_soon.len() > 5 {
            lines.push(if english {
                format!("- … and {} more due soon", due_soon.len() - 5)
            } else {
                format!("- … en nog {} binnen 7 dagen", due_soon.len() - 5)
            });
        }
    }
    if !later.is_empty() {
        lines.push(String::new());
        lines.push(if english {
            format!("**Other open ({}):**", later.len())
        } else {
            format!("**Overig openstaand ({}):**", later.len())
        });
        for p in later.iter().take(5) {
            lines.push(if english {
                format!("- **{}** · {} · {} (due {})", p.supplier, p.number, euro(p.total_cents), p.due_date)
            } else {
                format!("- **{}** · {} · {} (vervaldatum {})", p.supplier, p.number, euro(p.total_cents), p.due_date)
            });
        }
        if later.len() > 5 {
            lines.push(if english {
                format!("- … and {} more", later.len() - 5)
            } else {
                format!("- … en nog {} overige", later.len() - 5)
            });
        }
    }
    lines.push(String::new());
    lines.push(if english {
        "ARNET never pays supplier invoices automatically. Verify and pay them via your bank and update them under Money → Purchases.".into()
    } else {
        "ARNET betaalt inkoopfacturen nooit zelf. Controleer en betaal ze zelf via je bank en werk ze bij onder Geld → Inkoop.".into()
    });
    Ok(lines.join("\n"))
}

// ---------------------------------------------------------------- PDF lezen

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Suggestion {
    pub number: Option<String>,
    pub invoice_date: Option<String>,
    pub due_date: Option<String>,
    pub total_cents: Option<Cents>,
    pub vat_cents: Option<Cents>,
    pub iban: Option<String>,
    /// Leverancier gevonden op IBAN (of naam)
    pub relation_id: Option<i64>,
}

const MONTHS: [&str; 12] = ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"];

/// Datum in een tekst: 22-10-2026, 22/10/2026, 2026-10-22 of 22 oktober 2026.
fn find_date(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        let w = w.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        for fmt in ["%d-%m-%Y", "%d/%m/%Y", "%Y-%m-%d", "%d.%m.%Y"] {
            if let Ok(d) = NaiveDate::parse_from_str(w, fmt) {
                return Some(d.format("%Y-%m-%d").to_string());
            }
        }
        if let (Some(m), Some(y)) = (words.get(i + 1), words.get(i + 2)) {
            let m = m.to_lowercase();
            if let (Ok(day), Some(month), Ok(year)) =
                (w.parse::<u32>(), MONTHS.iter().position(|x| m.starts_with(&x[..3])), y.trim_matches(|c: char| !c.is_ascii_digit()).parse::<i32>())
            {
                if let Some(d) = NaiveDate::from_ymd_opt(year, month as u32 + 1, day) {
                    return Some(d.format("%Y-%m-%d").to_string());
                }
            }
        }
    }
    None
}

/// Alle bedragen op een regel (1.234,56 / 1234.56 / € 12,50).
fn amounts(line: &str) -> Vec<Cents> {
    line.split(|c: char| c.is_whitespace() || c == '€')
        .filter(|w| w.chars().any(|c| c.is_ascii_digit()) && (w.contains(',') || w.contains('.')))
        .filter_map(|w| crate::bank::parse_amount(w.trim_end_matches(|c: char| !c.is_ascii_digit())))
        .filter(|a| *a > 0)
        .collect()
}

/// Waarde na een label op dezelfde regel, bijv. "Factuurnummer: F-2026-118".
fn after_label(line: &str, labels: &[&str]) -> Option<String> {
    let lower = line.to_lowercase();
    for l in labels {
        if let Some(i) = lower.find(l) {
            let rest = line[i + l.len()..].trim_start_matches(|c: char| c == ':' || c == '.' || c == '#' || c.is_whitespace());
            let v: String = rest.split_whitespace().next().unwrap_or("").trim_matches(|c: char| c == ',' || c == ';').to_string();
            if !v.is_empty() && v.chars().any(|c| c.is_ascii_digit()) {
                return Some(v);
            }
        }
    }
    None
}

/// Voorstel uit de tekst van een factuur. Alles is een gok: de gebruiker controleert het.
pub fn suggest(text: &str) -> Suggestion {
    let mut s = Suggestion::default();
    let mut totals: Vec<Cents> = Vec::new();
    for line in text.lines() {
        let lower = line.to_lowercase();
        if s.number.is_none() {
            s.number = after_label(line, &["factuurnummer", "factuurnr", "factuur nr", "invoice number", "invoice no", "factuur:"]);
        }
        if s.invoice_date.is_none() && (lower.contains("factuurdatum") || lower.contains("invoice date") || lower.starts_with("datum")) {
            s.invoice_date = find_date(line);
        }
        if s.due_date.is_none() && (lower.contains("vervaldatum") || lower.contains("due date") || lower.contains("uiterlijk")) {
            s.due_date = find_date(line);
        }
        let is_total = lower.contains("totaal") || lower.contains("te betalen") || lower.contains("total");
        if is_total && !lower.contains("subtotaal") && !lower.contains("subtotal") && !lower.contains("excl") {
            totals.extend(amounts(line));
        }
        if s.vat_cents.is_none() && (lower.contains("btw") || lower.contains("vat")) && !lower.contains("btw-nummer") && !lower.contains("btw nr") {
            // "Btw 21% over € 100,00   € 21,00" → het laatste bedrag
            s.vat_cents = amounts(line).last().copied();
        }
        if s.iban.is_none() {
            let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
            let mut i = 0;
            while i + 18 <= compact.len() {
                if compact.is_char_boundary(i) && compact[i..].starts_with("NL") {
                    if let Some(iban) = compact.get(i..i + 18).and_then(normalize_iban) {
                        s.iban = Some(iban);
                        break;
                    }
                }
                i += 1;
            }
        }
    }
    s.total_cents = totals.into_iter().max();
    if s.invoice_date.is_none() {
        s.invoice_date = find_date(text);
    }
    s
}

/// Tekst uit een PDF met `pdftotext` (poppler-utils, staat in ARNET OS).
pub fn pdf_text(bytes: &[u8]) -> Result<String, String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = dir.path().join("factuur.pdf");
    std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
    let out = crate::proces::stil("pdftotext")
        .arg("-layout")
        .arg(&file)
        .arg("-")
        .output()
        .map_err(|_| "pdftotext ontbreekt; vul de gegevens zelf in".to_string())?;
    if !out.status.success() {
        return Err("Deze PDF kon niet gelezen worden; vul de gegevens zelf in".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Voorstel uit een PDF (base64), met de leverancier erbij als zijn IBAN of naam bekend is.
pub fn suggest_from_pdf(conn: &Connection, data: &str) -> Result<Suggestion, String> {
    let bytes = decode_pdf(data)?;
    let text = pdf_text(&bytes)?;
    if text.trim().is_empty() {
        return Err("Er staat geen tekst in deze PDF (een scan?). Maak hem doorzoekbaar met OCRmyPDF, of vul de gegevens zelf in".into());
    }
    let mut s = suggest(&text);
    let suppliers: Vec<relaties::Relation> = relaties::list(conn, false)?.into_iter().filter(|r| r.kind != relaties::KLANT).collect();
    s.relation_id = s
        .iban
        .as_ref()
        .and_then(|iban| suppliers.iter().find(|r| &r.iban == iban))
        .or_else(|| suppliers.iter().find(|r| r.name.len() > 2 && text.to_lowercase().contains(&r.name.to_lowercase())))
        .map(|r| r.id);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relaties::{RelationInput, LEVERANCIER};

    fn setup() -> (Connection, tempfile::TempDir, Paths, i64) {
        let conn = crate::db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        let rel = relaties::create(
            &conn,
            &p,
            &RelationInput { kind: LEVERANCIER.into(), name: "Kantoorhuis & Co".into(), iban: "NL20INGB0001234567".into(), payment_days: 30, ..Default::default() },
        )
        .unwrap();
        (conn, dir, p, rel.id)
    }

    fn line(net: Cents, code: &str) -> LineInput {
        LineInput { description: "Kantoorartikelen".into(), category: "Overige kosten".into(), net_cents: net, vat_code: code.into(), vat_cents: None }
    }

    fn purchase(rel: i64, number: &str, lines: Vec<LineInput>) -> NewPurchase {
        NewPurchase { relation_id: rel, number: number.into(), invoice_date: "2026-10-01".into(), due_date: None, description: String::new(), lines, attachment: None }
    }

    #[test]
    fn books_into_cashbook_and_ledger() {
        let (conn, _d, p, rel) = setup();
        let inv = create(&conn, &p, &purchase(rel, "F-118", vec![line(10_000, HOOG), line(5_000, VERLEGD)])).unwrap();
        assert_eq!(inv.due_date, "2026-10-31", "betaaltermijn van de leverancier");
        // 100 + 21 btw + 50 verlegd (btw 10,50 wordt niet betaald) = 171
        assert_eq!((inv.net_cents, inv.vat_cents, inv.total_cents), (15_000, 3_150, 17_100));
        // Kasboek: twee uitgaven met herkomst inkoop
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM transactions WHERE source = 'inkoop'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 2);
        // Grootboek: Crediteuren 171 tot de betaling
        let cred = crate::grootboek::card(&conn, "1600", "", "2026-12-31").unwrap();
        assert_eq!(cred.closing_cents, 17_100);
        mark_paid(&conn, &p, inv.id, "2026-10-20").unwrap();
        assert_eq!(crate::grootboek::card(&conn, "1600", "", "2026-12-31").unwrap().closing_cents, 0);
        let bs = crate::grootboek::balance_sheet(&conn, "2026-12-31").unwrap();
        assert_eq!(bs.activa_cents, bs.passiva_cents);
        assert!(delete(&conn, &p, inv.id).unwrap_err().contains("betaalde"));
        mark_unpaid(&conn, &p, inv.id).unwrap();
        delete(&conn, &p, inv.id).unwrap();
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM transactions WHERE source = 'inkoop'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0, "kasboekregels gaan mee weg");
    }

    #[test]
    fn refuses_wrong_input() {
        let (conn, _d, p, rel) = setup();
        let klant = relaties::create(&conn, &p, &RelationInput { kind: relaties::KLANT.into(), name: "Klant".into(), payment_days: 14, ..Default::default() }).unwrap();
        assert!(create(&conn, &p, &purchase(klant.id, "1", vec![line(100, HOOG)])).unwrap_err().contains("klant"));
        assert!(create(&conn, &p, &purchase(rel, " ", vec![line(100, HOOG)])).is_err());
        assert!(create(&conn, &p, &purchase(rel, "1", vec![])).is_err());
        let mut l = line(100, HOOG);
        l.category = "Omzet facturen".into();
        assert!(create(&conn, &p, &purchase(rel, "1", vec![l])).unwrap_err().contains("kostencategorie"));
        let mut l = line(10_000, HOOG);
        l.vat_cents = Some(900);
        assert!(create(&conn, &p, &purchase(rel, "1", vec![l])).unwrap_err().contains("klopt niet"));
        let mut l = line(10_000, HOOG);
        l.vat_cents = Some(2_101); // 1 cent afrondingsverschil mag
        create(&conn, &p, &purchase(rel, "1", vec![l])).unwrap();
        assert!(create(&conn, &p, &purchase(rel, "1", vec![line(100, HOOG)])).unwrap_err().contains("staat er al in"));
        let mut np = purchase(rel, "2", vec![line(100, HOOG)]);
        np.due_date = Some("2026-09-01".into());
        assert!(create(&conn, &p, &np).unwrap_err().contains("vervaldatum"));
        np.due_date = None;
        np.attachment = Some("aGFsbG8=".into()); // "hallo"
        assert!(create(&conn, &p, &np).unwrap_err().contains("geen PDF"));
    }

    #[test]
    fn summary_and_aging() {
        let (conn, _d, p, rel) = setup();
        let mut a = purchase(rel, "A", vec![line(10_000, NUL)]);
        a.invoice_date = "2026-07-01".into(); // > 90 dagen, te laat
        create(&conn, &p, &a).unwrap();
        let mut b = purchase(rel, "B", vec![line(5_000, NUL)]);
        b.invoice_date = "2026-10-15".into();
        b.due_date = Some("2026-10-25".into()); // binnen 7 dagen
        create(&conn, &p, &b).unwrap();
        let s = summary(&conn, NaiveDate::from_ymd_opt(2026, 10, 22).unwrap()).unwrap();
        assert_eq!((s.open_count, s.open_cents), (2, 15_000));
        assert_eq!((s.overdue_count, s.overdue_cents), (1, 10_000));
        assert_eq!((s.due_soon_count, s.due_soon_cents), (1, 5_000));
        assert_eq!(s.aging_cents, [5_000, 0, 0, 10_000]);
    }

    #[test]
    fn reads_an_invoice_text() {
        let text = "Kantoorhuis & Co B.V.\nKvK 12345678  BTW-nummer NL123456789B01\nIBAN: NL20 INGB 0001 2345 67\n\n\
                    Factuurnummer: F-2026-118\nFactuurdatum: 1 oktober 2026\nVervaldatum: 31-10-2026\n\n\
                    Printpapier A4 (5 dozen)        € 100,00\nSubtotaal                       € 100,00\nBtw 21% over € 100,00           € 21,00\n\
                    Totaal te betalen               € 121,00\n";
        let s = suggest(text);
        assert_eq!(s.number.as_deref(), Some("F-2026-118"));
        assert_eq!(s.invoice_date.as_deref(), Some("2026-10-01"));
        assert_eq!(s.due_date.as_deref(), Some("2026-10-31"));
        assert_eq!(s.total_cents, Some(12_100));
        assert_eq!(s.vat_cents, Some(2_100));
        assert_eq!(s.iban.as_deref(), Some("NL20INGB0001234567"));
        let empty = suggest("Geen bruikbare tekst");
        assert_eq!(empty, Suggestion::default());
    }

    #[test]
    fn reads_a_real_pdf_when_pdftotext_is_there() {
        if crate::proces::stil("pdftotext").arg("-v").output().is_err() {
            return;
        }
        let (conn, _d, _p, rel) = setup();
        // Een echte PDF maken met dezelfde PDF-maker als de facturen
        let inv = crate::facturatie::Invoice { customer_vat_id: String::new(),
            id: 1,
            number: Some("F-2026-118".into()),
            customer_name: "Mijn bedrijf".into(),
            customer_email: String::new(),
            customer_address: String::new(),
            notes: String::new(),
            issue_date: None,
            due_date: None,
            status: "verstuurd".into(),
            sent_at: None,
            paid_at: None,
            reminders: 0,
            error: None,
            created_at: String::new(),
            lines: vec![crate::facturatie::Line { description: "Printpapier".into(), quantity: 1, unit_cents: 10_000, vat_code: "hoog".into() }],
            totals: crate::facturatie::totals(&[crate::facturatie::Line { description: "Printpapier".into(), quantity: 1, unit_cents: 10_000, vat_code: "hoog".into() }]),
        };
        let settings = crate::store::Settings {
            company_name: "Kantoorhuis & Co".into(),
            company_iban: "NL20INGB0001234567".into(),
            ..Default::default()
        };
        let pdf = crate::facturatie::pdf(&settings, &inv, "F-2026-118", "2026-10-01", "2026-10-31").unwrap();
        use base64::Engine;
        let s = suggest_from_pdf(&conn, &base64::engine::general_purpose::STANDARD.encode(pdf)).unwrap();
        assert_eq!(s.number.as_deref(), Some("F-2026-118"));
        assert_eq!(s.invoice_date.as_deref(), Some("2026-10-01"));
        assert_eq!(s.total_cents, Some(12_100));
        assert_eq!(s.iban.as_deref(), Some("NL20INGB0001234567"));
        assert_eq!(s.relation_id, Some(rel), "leverancier herkend op IBAN");
    }

    #[test]
    fn b461_chat_vraag_en_open_inkoopfacturen_overzicht() {
        assert!(vraagt_inkoopfacturen("Welke inkoopfacturen zijn te laat?"));
        assert!(vraagt_inkoopfacturen("Welke inkoopfacturen moet ik betalen?"));
        assert!(vraagt_inkoopfacturen("Toon mijn openstaande crediteuren"));
        assert!(vraagt_inkoopfacturen("Which bills are overdue?"));
        assert!(!vraagt_inkoopfacturen("Betaal de inkoopfactuur van Kantoorhuis"));
        assert!(!vraagt_inkoopfacturen("Boek een inkoopfactuur van 100 euro"));
        assert!(!vraagt_inkoopfacturen("Wat zijn inkoopfacturen?"));
        assert!(!crate::facturatie::vraagt_openstaande_facturen("Welke inkoopfacturen zijn te laat?"));

        let (conn, _d, p, rel) = setup();
        assert!(open_purchases_text(&conn, false).unwrap().contains("geen onbetaalde inkoopfacturen"));
        assert!(open_purchases_text(&conn, true).unwrap().contains("no unpaid supplier invoices"));

        let today_d = chrono::Local::now().date_naive();
        let mut late = purchase(rel, "KH-01", vec![line(10_000, HOOG)]);
        late.invoice_date = (today_d - Duration::days(45)).format("%Y-%m-%d").to_string();
        late.due_date = Some((today_d - Duration::days(10)).format("%Y-%m-%d").to_string());
        create(&conn, &p, &late).unwrap();

        let mut soon = purchase(rel, "KH-02", vec![line(5_000, NUL)]);
        soon.invoice_date = today_d.format("%Y-%m-%d").to_string();
        soon.due_date = Some((today_d + Duration::days(3)).format("%Y-%m-%d").to_string());
        create(&conn, &p, &soon).unwrap();

        let nl = open_purchases_text(&conn, false).unwrap();
        assert!(nl.contains("Te laat (1, €121,00)") && nl.contains("KH-01"), "{nl}");
        assert!(nl.contains("Vervalt binnen 7 dagen (1, €50,00)") && nl.contains("KH-02"), "{nl}");
        assert!(nl.contains("ARNET betaalt inkoopfacturen nooit zelf"), "{nl}");

        let en = open_purchases_text(&conn, true).unwrap();
        assert!(en.contains("Overdue (1, €121,00)") && en.contains("Due within 7 days (1, €50,00)"), "{en}");
    }
}
