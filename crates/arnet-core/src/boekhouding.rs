//! Boekhouding-agent: boekt verkopen en uitgaven in een lokaal kasboek, deelt ze in
//! categorieën in en maakt per kwartaal een btw-overzicht volgens de Nederlandse aangifte.
//!
//! De agent boekt alleen. Hij dient NOOIT zelf een aangifte in en betaalt niets; het
//! overzicht is een hulpmiddel voor de ondernemer of de boekhouder.

use crate::approvals::{AUTOMATISCH, GOEDGEKEURD, UITGAVE};
use crate::db::{err, euro, Cents};
use crate::store::{append_log, now, Paths};
use crate::tasks;
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const AGENT_ID: &str = "boekhouding";

pub const INKOMST: &str = "inkomst";
pub const UITGAVE_KIND: &str = "uitgave";

/// Btw-codes. `buitenland` = verkoop met een niet-Nederlands tarief (mogelijk OSS);
/// `verlegd` bij een uitgave = dienst uit een ander EU-land, de btw is naar jou verlegd (rubriek 4b);
/// `verlegd` bij een inkomst = dienst/levering aan een ondernemer in een ander EU-land (rubriek 3b);
/// `verlegd_buiten_eu` = dienst van buiten de EU, de btw is naar jou verlegd (rubriek 4a).
pub const HOOG: &str = "hoog";
pub const LAAG: &str = "laag";
pub const NUL: &str = "nul";
pub const BUITENLAND: &str = "buitenland";
pub const VERLEGD: &str = "verlegd";
pub const VERLEGD_BUITEN_EU: &str = "verlegd_buiten_eu";
pub const GEEN: &str = "geen";
pub const VAT_CODES: [&str; 7] = [HOOG, LAAG, NUL, BUITENLAND, VERLEGD, VERLEGD_BUITEN_EU, GEEN];

/// Btw naar jou verlegd: het bedrag is zonder btw, je geeft de btw aan én trekt hem af.
pub fn is_reverse_charge(code: &str) -> bool {
    code == VERLEGD || code == VERLEGD_BUITEN_EU
}

pub const CATEGORIES: [&str; 9] = [
    "Omzet webshop",
    "Omzet facturen",
    "Overige inkomsten",
    "Inkoop",
    "Advertenties",
    "Verzendkosten",
    "Software & abonnementen",
    "Bank- en betaalkosten",
    "Overige kosten",
];

/// Advertentieplatforms factureren vanuit Ierland: btw verlegd.
const AD_PLATFORMS: [&str; 3] = ["meta_ads", "google_ads", "tiktok_ads"];

fn rate_pct(code: &str) -> Cents {
    match code {
        HOOG | VERLEGD | VERLEGD_BUITEN_EU => 21,
        LAAG => 9,
        _ => 0,
    }
}

fn round_div(a: Cents, b: Cents) -> Cents {
    (a * 2 + b) / (b * 2)
}

/// Btw-bedrag bij een bedrag: inclusief btw (hoog/laag) of, bij verlegd, over het netto bedrag.
pub fn vat_for(gross: Cents, code: &str) -> Cents {
    match code {
        HOOG | LAAG => round_div(gross * rate_pct(code), 100 + rate_pct(code)),
        VERLEGD | VERLEGD_BUITEN_EU => round_div(gross * 21, 100),
        _ => 0,
    }
}

/// Stelt een categorie voor op basis van de omschrijving.
pub fn suggest_category(description: &str, kind: &str) -> &'static str {
    let d = description.to_lowercase();
    let words: Vec<&str> = d.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // Lange woorden mogen in een woord voorkomen; korte (bijv. "ing", "ups") moeten een heel woord zijn.
    let has = |parts: &[&str]| parts.iter().any(|p| if p.len() <= 4 { words.contains(p) } else { d.contains(p) });
    if kind == INKOMST {
        return if has(&["shopify", "bestelling", "webshop", "order"]) {
            "Omzet webshop"
        } else if has(&["factuur"]) {
            "Omzet facturen"
        } else {
            "Overige inkomsten"
        };
    }
    if has(&["meta", "facebook", "instagram", "google ads", "tiktok", "advertentie"]) {
        "Advertenties"
    } else if has(&["postnl", "dhl", "dpd", "ups", "gls", "sendcloud", "verzend"]) {
        "Verzendkosten"
    } else if has(&["shopify", "abonnement", "software", "licentie", "hosting", "domein"]) {
        "Software & abonnementen"
    } else if has(&["bank", "ing", "rabobank", "abn", "bunq", "mollie", "stripe", "paypal", "transactiekosten"]) {
        "Bank- en betaalkosten"
    } else if has(&["inkoop", "leverancier", "voorraad", "groothandel", "aliexpress"]) {
        "Inkoop"
    } else {
        "Overige kosten"
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Transaction {
    pub id: i64,
    pub day: String,
    pub kind: String,
    pub category: String,
    pub description: String,
    pub gross_cents: Cents,
    pub vat_cents: Cents,
    pub vat_code: String,
    pub currency: String,
    /// shopify | agent | handmatig
    pub source: String,
}

struct NewTx<'a> {
    day: &'a str,
    kind: &'a str,
    category: &'a str,
    description: &'a str,
    gross: Cents,
    vat: Cents,
    code: &'a str,
    currency: &'a str,
    source: &'a str,
    source_ref: Option<&'a str>,
}

/// Boekt één transactie. Met een bron-sleutel wordt niets dubbel geboekt (true = nieuw).
fn insert(conn: &Connection, t: NewTx) -> Result<bool, String> {
    let n = conn
        .execute(
            "INSERT OR IGNORE INTO transactions
             (day, kind, category, description, gross_cents, vat_cents, vat_code, currency, source, source_ref, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![t.day, t.kind, t.category, t.description, t.gross, t.vat, t.code, t.currency, t.source, t.source_ref, now()],
        )
        .map_err(err)?;
    Ok(n == 1)
}

/// Splitst een bestelling in delen per btw-tarief: (code, bedrag incl. btw, btw).
/// Wat overblijft zonder btw (bijv. onbelaste verzendkosten) wordt een 0%-deel.
pub fn split_order(total: Cents, tax_lines: &str) -> Vec<(&'static str, Cents, Cents)> {
    let mut parts: Vec<(&'static str, Cents, Cents)> = Vec::new();
    for line in tax_lines.split(';').filter(|l| !l.is_empty()) {
        let Some((rate, tax)) = line.split_once(':') else { continue };
        let (Ok(rate), Ok(tax)) = (rate.parse::<Cents>(), tax.parse::<Cents>()) else { continue };
        if rate <= 0 || tax <= 0 {
            continue;
        }
        let code = match rate {
            21 => HOOG,
            9 => LAAG,
            _ => BUITENLAND,
        };
        parts.push((code, round_div(tax * 100, rate) + tax, tax));
    }
    let booked: Cents = parts.iter().map(|p| p.1).sum();
    let rest = total - booked;
    // Shopify rondt btw af op centen; terugrekenen naar het bedrag zonder btw kan daardoor per
    // regel ongeveer 100/tarief cent afwijken (21% → 4 cent, 9% → 11 cent). Zo'n klein verschil
    // hoort bij het btw-deel; pas daarboven is het echt onbelast (bijv. verzendkosten zonder btw).
    let tolerance: Cents = tax_lines
        .split(';')
        .filter_map(|l| l.split_once(':')?.0.parse::<Cents>().ok())
        .filter(|r| *r > 0)
        .map(|r| 100 / r + 1)
        .sum();
    if rest.abs() > tolerance || parts.is_empty() {
        parts.push((NUL, rest, 0));
    } else if let Some(first) = parts.first_mut() {
        first.1 += rest; // afrondingsverschil van een cent
    }
    parts.retain(|p| p.1 != 0 || p.2 != 0);
    parts
}

/// Boekt de (niet-geannuleerde) Shopify-bestellingen uit de momentopname. Een bestelling
/// die later geannuleerd is, wordt weer uit het kasboek gehaald. Geeft (nieuw, teruggedraaid).
pub fn import_shopify(conn: &Connection, paths: &Paths) -> Result<(usize, usize), String> {
    let currency: String = conn
        .query_row("SELECT currency FROM shopify_sync WHERE id = 1", [], |r| r.get::<_, Option<String>>(0))
        .optional()
        .map_err(err)?
        .flatten()
        .unwrap_or_else(|| "EUR".into());
    let mut stmt = conn
        .prepare("SELECT id, name, day, cancelled, total_cents, tax_lines FROM shopify_orders")
        .map_err(err)?;
    let orders = stmt
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, bool>(3)?, r.get::<_, Cents>(4)?, r.get::<_, String>(5)?))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let (mut new, mut reversed) = (0, 0);
    for (id, name, day, cancelled, total, tax_lines) in orders {
        if cancelled {
            let n = conn
                .execute("DELETE FROM transactions WHERE source = 'shopify' AND source_ref LIKE ?1", [format!("shopify:{id}:%")])
                .map_err(err)?;
            if n > 0 {
                reversed += 1;
                append_log(paths, "Boekhouding", "Boeking teruggedraaid", &format!("Bestelling {name} is geannuleerd"))?;
            }
            continue;
        }
        let mut added = false;
        for (code, gross, vat) in split_order(total, &tax_lines) {
            let source_ref = format!("shopify:{id}:{code}");
            let description = format!("Bestelling {name}");
            added |= insert(
                conn,
                NewTx {
                    day: &day,
                    kind: INKOMST,
                    category: "Omzet webshop",
                    description: &description,
                    gross,
                    vat,
                    code,
                    currency: &currency,
                    source: "shopify",
                    source_ref: Some(&source_ref),
                },
            )?;
        }
        new += added as usize;
    }
    Ok((new, reversed))
}

/// Boekt een verstuurde factuur als inkomst, per btw-tarief (code, bedrag incl. btw, btw).
pub fn book_invoice(conn: &Connection, invoice_id: i64, day: &str, number: &str, customer: &str, parts: &[(&str, Cents, Cents)]) -> Result<(), String> {
    let description = format!("Factuur {number} — {customer}");
    for (code, gross, vat) in parts {
        let source_ref = format!("factuur:{invoice_id}:{code}");
        insert(
            conn,
            NewTx {
                day,
                kind: INKOMST,
                category: "Omzet facturen",
                description: &description,
                gross: *gross,
                vat: *vat,
                code,
                currency: "EUR",
                source: "factuur",
                source_ref: Some(&source_ref),
            },
        )?;
    }
    Ok(())
}

/// Boekt goedgekeurde échte uitgaven van de agents (demo telt niet mee).
pub fn import_spending(conn: &Connection) -> Result<usize, String> {
    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.day, a.title, g.name, a.amount_cents, a.platform
             FROM approvals a JOIN tasks t ON t.id = a.task_id JOIN agents g ON g.id = a.agent_id
             WHERE t.demo = 0 AND a.kind = ?1 AND a.status IN (?2, ?3) AND a.amount_cents IS NOT NULL",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![UITGAVE, GOEDGEKEURD, AUTOMATISCH], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, Cents>(4)?, r.get::<_, Option<String>>(5)?))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut new = 0;
    for (id, day, title, agent, amount, platform) in rows {
        let platform = platform.unwrap_or_default();
        let (category, code) = if AD_PLATFORMS.contains(&platform.as_str()) {
            ("Advertenties", VERLEGD)
        } else if platform == "leveranciers" {
            ("Inkoop", GEEN) // btw onbekend tot de factuur er is: geen voorbelasting aannemen
        } else {
            (suggest_category(&title, UITGAVE_KIND), GEEN)
        };
        let source_ref = format!("approval:{id}");
        let description = format!("{agent}: {title}");
        new += insert(
            conn,
            NewTx {
                day: &day,
                kind: UITGAVE_KIND,
                category,
                description: &description,
                gross: amount,
                vat: vat_for(amount, code),
                code,
                currency: "EUR",
                source: "agent",
                source_ref: Some(&source_ref),
            },
        )? as usize;
    }
    Ok(new)
}

/// Ronde van de Boekhouding-agent: nieuwe verkopen en uitgaven boeken.
/// Alleen als er iets nieuws is, komt er een taak en een regel in het logboek.
pub fn book(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let (sales, reversed) = import_shopify(conn, paths)?;
    let spending = import_spending(conn)?;
    let total = sales + spending;
    if total > 0 {
        let text = format!("{sales} bestelling(en) en {spending} uitgave(n) geboekt{}", if reversed > 0 { format!(", {reversed} teruggedraaid") } else { String::new() });
        let task = tasks::create(conn, AGENT_ID, "Transacties boeken", "Verkopen en goedgekeurde uitgaven in het kasboek", false)?;
        tasks::set_status(conn, task.id, tasks::KLAAR, Some(&text))?;
        append_log(paths, &task.agent_name, "Transacties geboekt", &text)?;
    }
    Ok(total)
}

#[derive(Clone, Debug, Deserialize)]
pub struct Manual {
    pub day: String,
    pub kind: String,
    pub description: String,
    pub gross_cents: Cents,
    pub vat_code: String,
    pub category: String,
}

/// Kasboekregel met een vast btw-bedrag (zoals op de factuur van een leverancier), voor
/// inkoopfacturen. Dezelfde `source_ref` wordt nooit twee keer geboekt.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_exact(
    conn: &Connection,
    day: &str,
    category: &str,
    description: &str,
    gross: Cents,
    vat: Cents,
    code: &str,
    source: &str,
    source_ref: &str,
) -> Result<bool, String> {
    insert(
        conn,
        NewTx { day, kind: UITGAVE_KIND, category, description, gross, vat, code, currency: "EUR", source, source_ref: Some(source_ref) },
    )
}

/// Een eigen boeking toevoegen (bijv. een factuur van een leverancier of bankkosten).
pub fn add_manual(conn: &Connection, paths: &Paths, m: &Manual) -> Result<(), String> {
    add_with_source(conn, paths, m, "handmatig", None).map(|_| ())
}

/// Boeking met een herkomst (bijv. "bank" met de sleutel van de banktransactie): dezelfde
/// herkomst wordt nooit twee keer geboekt. Geeft false als hij al geboekt was.
pub fn add_with_source(conn: &Connection, paths: &Paths, m: &Manual, source: &str, source_ref: Option<&str>) -> Result<bool, String> {
    NaiveDate::parse_from_str(&m.day, "%Y-%m-%d").map_err(|_| "Ongeldige datum")?;
    if m.kind != INKOMST && m.kind != UITGAVE_KIND {
        return Err("Kies inkomst of uitgave".into());
    }
    let description = m.description.trim();
    if description.is_empty() || description.len() > 200 {
        return Err("Vul een korte omschrijving in (max. 200 tekens)".into());
    }
    if m.gross_cents <= 0 {
        return Err("Het bedrag moet groter zijn dan 0".into());
    }
    if !VAT_CODES.contains(&m.vat_code.as_str()) {
        return Err("Onbekend btw-tarief".into());
    }
    if m.kind == INKOMST && m.vat_code == VERLEGD_BUITEN_EU {
        return Err("Btw verlegd van buiten de EU geldt alleen voor uitgaven".into());
    }
    if m.kind == UITGAVE_KIND && m.vat_code == BUITENLAND {
        return Err("Een buitenlands tarief geldt alleen voor verkopen".into());
    }
    if !CATEGORIES.contains(&m.category.as_str()) {
        return Err("Onbekende categorie".into());
    }
    insert(
        conn,
        NewTx {
            day: &m.day,
            kind: &m.kind,
            category: &m.category,
            description,
            gross: m.gross_cents,
            // Verkoop met verlegde btw (EU-ondernemer): de klant geeft de btw aan, jij rekent niets
            vat: if m.kind == INKOMST && m.vat_code == VERLEGD { 0 } else { vat_for(m.gross_cents, &m.vat_code) },
            code: &m.vat_code,
            currency: "EUR",
            source,
            source_ref,
        },
    )
    .and_then(|added| {
        if added {
            append_log(paths, "gebruiker", "Boeking toegevoegd", &format!("{} {description}: {}", m.kind, euro(m.gross_cents)))?;
        }
        Ok(added)
    })
}

pub fn delete_manual(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let desc: String = conn
        .query_row("SELECT description FROM transactions WHERE id = ?1 AND source = 'handmatig'", [id], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or("Alleen eigen boekingen kunnen verwijderd worden")?;
    conn.execute("DELETE FROM transactions WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Boeking verwijderd", &desc)
}

pub fn set_category(conn: &Connection, paths: &Paths, id: i64, category: &str) -> Result<(), String> {
    if !CATEGORIES.contains(&category) {
        return Err("Onbekende categorie".into());
    }
    let desc: String = conn
        .query_row("SELECT description FROM transactions WHERE id = ?1", [id], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or("Boeking niet gevonden")?;
    conn.execute("UPDATE transactions SET category = ?2 WHERE id = ?1", params![id, category]).map_err(err)?;
    append_log(paths, "gebruiker", "Categorie gewijzigd", &format!("{desc} → {category}"))
}

// --- Kwartalen ---

/// "2026-Q4" voor een datum.
pub fn quarter_of(date: NaiveDate) -> String {
    format!("{}-Q{}", date.year(), (date.month() - 1) / 3 + 1)
}

pub fn current_quarter() -> String {
    quarter_of(Local::now().date_naive())
}

/// Het kwartaal ervoor: "2026-Q1" → "2025-Q4".
pub fn previous_quarter(quarter: &str) -> Result<String, String> {
    let (first, _) = quarter_range(quarter)?;
    Ok(quarter_of(first - chrono::Duration::days(1)))
}

/// Eerste en laatste dag van een kwartaal.
pub fn quarter_range(quarter: &str) -> Result<(NaiveDate, NaiveDate), String> {
    let bad = || format!("Ongeldig kwartaal: {quarter}");
    let (year, q) = quarter.split_once("-Q").ok_or_else(bad)?;
    let (year, q): (i32, u32) = (year.parse().map_err(|_| bad())?, q.parse().map_err(|_| bad())?);
    if !(1..=4).contains(&q) {
        return Err(bad());
    }
    let first = NaiveDate::from_ymd_opt(year, (q - 1) * 3 + 1, 1).ok_or_else(bad)?;
    let next = if q == 4 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, q * 3 + 1, 1) }.ok_or_else(bad)?;
    Ok((first, next - chrono::Duration::days(1)))
}

/// Uiterste datum van de aangifte: de laatste dag van de maand na het kwartaal.
pub fn deadline(quarter: &str) -> Result<NaiveDate, String> {
    let (_, last) = quarter_range(quarter)?;
    let next_month = |y: i32, m: u32| if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let (y, m) = next_month(last.year(), last.month()); // de maand na het kwartaal
    let (y, m) = next_month(y, m); // en de eerste dag van de maand daarna, min één dag
    NaiveDate::from_ymd_opt(y, m, 1).map(|d| d - chrono::Duration::days(1)).ok_or_else(|| "Ongeldige datum".into())
}

// --- Btw-overzicht ---

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Line {
    /// Omzet of bedrag exclusief btw.
    pub base_cents: Cents,
    pub vat_cents: Cents,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CategoryTotal {
    pub kind: String,
    pub category: String,
    pub gross_cents: Cents,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VatOverview {
    pub quarter: String,
    pub from: String,
    pub until: String,
    pub deadline: String,
    /// 1a: leveringen/diensten belast met hoog tarief
    pub r1a: Line,
    /// 1b: laag tarief
    pub r1b: Line,
    /// 1e: 0% of niet bij jou belast
    pub r1e: Line,
    /// Verkopen met een buitenlands tarief: niet in 1a/1b, mogelijk via OSS aangeven.
    pub foreign: Line,
    /// 3b: leveringen/diensten aan ondernemers in andere EU-landen (btw verlegd naar de klant)
    pub r3b: Line,
    /// 4a: diensten van buiten de EU (verlegd)
    pub r4a: Line,
    /// 4b: diensten uit andere EU-landen (verlegd)
    pub r4b: Line,
    /// 5b: voorbelasting
    pub r5b: Cents,
    /// Te betalen (positief) of terug te krijgen (negatief).
    pub payable_cents: Cents,
    pub categories: Vec<CategoryTotal>,
    /// Uitgaven met btw-code "geen": controleer de factuur, misschien is er voorbelasting.
    pub unchecked_expenses: i64,
    /// Boekingen in een andere valuta dan euro tellen niet mee.
    pub other_currency: i64,
    pub other_currency_code: Option<String>,
}

pub fn vat_overview(conn: &Connection, quarter: &str) -> Result<VatOverview, String> {
    let (first, last) = quarter_range(quarter)?;
    let (from, until) = (first.format("%Y-%m-%d").to_string(), last.format("%Y-%m-%d").to_string());
    let sum = |kind: &str, code: &str| -> Result<Line, String> {
        conn.query_row(
            "SELECT COALESCE(SUM(gross_cents - CASE WHEN vat_code IN ('verlegd', 'verlegd_buiten_eu') THEN 0 ELSE vat_cents END), 0), COALESCE(SUM(vat_cents), 0)
             FROM transactions WHERE currency = 'EUR' AND kind = ?1 AND vat_code = ?2 AND day BETWEEN ?3 AND ?4",
            params![kind, code, from, until],
            |r| Ok(Line { base_cents: r.get(0)?, vat_cents: r.get(1)? }),
        )
        .map_err(err)
    };
    let r1a = sum(INKOMST, HOOG)?;
    let r1b = sum(INKOMST, LAAG)?;
    let r1e = sum(INKOMST, NUL)?;
    let foreign = sum(INKOMST, BUITENLAND)?;
    let r3b = sum(INKOMST, VERLEGD)?;
    let r4a = sum(UITGAVE_KIND, VERLEGD_BUITEN_EU)?;
    let r4b = sum(UITGAVE_KIND, VERLEGD)?;
    let r5b = sum(UITGAVE_KIND, HOOG)?.vat_cents + sum(UITGAVE_KIND, LAAG)?.vat_cents + r4a.vat_cents + r4b.vat_cents;
    let payable_cents = r1a.vat_cents + r1b.vat_cents + r4a.vat_cents + r4b.vat_cents - r5b;

    let mut stmt = conn
        .prepare(
            "SELECT kind, category, SUM(gross_cents), COUNT(*) FROM transactions
             WHERE currency = 'EUR' AND day BETWEEN ?1 AND ?2 GROUP BY kind, category ORDER BY kind, SUM(gross_cents) DESC",
        )
        .map_err(err)?;
    let categories = stmt
        .query_map(params![from, until], |r| Ok(CategoryTotal { kind: r.get(0)?, category: r.get(1)?, gross_cents: r.get(2)?, count: r.get(3)? }))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let count = |sql: &str| -> Result<i64, String> { conn.query_row(sql, params![from, until], |r| r.get(0)).map_err(err) };
    let unchecked_expenses = count("SELECT COUNT(*) FROM transactions WHERE kind = 'uitgave' AND vat_code = 'geen' AND currency = 'EUR' AND day BETWEEN ?1 AND ?2")?;
    let other_currency = count("SELECT COUNT(*) FROM transactions WHERE currency != 'EUR' AND day BETWEEN ?1 AND ?2")?;
    let other_currency_code = conn
        .query_row("SELECT currency FROM transactions WHERE currency != 'EUR' AND day BETWEEN ?1 AND ?2 LIMIT 1", params![from, until], |r| r.get(0))
        .optional()
        .map_err(err)?;

    Ok(VatOverview {
        quarter: quarter.into(),
        deadline: deadline(quarter)?.format("%Y-%m-%d").to_string(),
        from,
        until,
        r1a,
        r1b,
        r1e,
        foreign,
        r3b,
        r4a,
        r4b,
        r5b,
        payable_cents,
        categories,
        unchecked_expenses,
        other_currency,
        other_currency_code,
    })
}

/// B457: herkent directe chatvragen naar het eigen btw-overzicht (0 tokens, alleen lezen).
/// Algemene vragen over btw-tarieven, vrijstellingen of losse rekensommen gaan bewust door (B442 / Fase 5).
pub fn vraagt_btw_overzicht(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "tarief", "tarieven", "op kleding", "op boeken", "op eten", "hoe werkt", "wat is een", "wat is het btw",
        "uitleg", "regels", "bereken", "reken", "vrijstelling", "how does", "what is the vat rate", "vat rate", "calculate",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "mijn btw overzicht",
        "mijn btw",
        "btw overzicht",
        "hoe staat mijn btw",
        "hoeveel btw moet ik betalen",
        "hoeveel btw krijg ik terug",
        "wat is mijn btw",
        "toon mijn btw",
        "btw dit kwartaal",
        "btw vorig kwartaal",
        "btw aangifte overzicht",
        "my vat overview",
        "my vat summary",
        "show my vat",
        "how much vat do i owe",
        "vat this quarter",
        "vat last quarter",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B457: kiest vorig kwartaal als de vraag daarom vraagt, anders het lopende kwartaal.
pub fn gevraagd_kwartaal(text: &str) -> String {
    let t = crate::intentie::normalize(text);
    let cur = current_quarter();
    if ["vorig kwartaal", "vorige kwartaal", "last quarter", "previous quarter"].iter().any(|p| t.contains(p)) {
        previous_quarter(&cur).unwrap_or(cur)
    } else {
        cur
    }
}

/// B457: leesbaar 0-token btw-overzicht uit het kasboek voor de ARIA-chat.
pub fn vat_overview_text(o: &VatOverview, english: bool) -> String {
    let has_rows = !o.categories.is_empty()
        || o.r1a.base_cents != 0
        || o.r1b.base_cents != 0
        || o.r1e.base_cents != 0
        || o.r3b.base_cents != 0
        || o.r4a.base_cents != 0
        || o.r4b.base_cents != 0
        || o.r5b != 0;
    if !has_rows {
        return if english {
            format!(
                "No EUR bookkeeping entries are recorded yet for {} ({} to {}; filing deadline {}). Add or import entries under Money → Bookkeeping.",
                o.quarter, o.from, o.until, o.deadline
            )
        } else {
            format!(
                "Er staan voor {} ({} t/m {}; aangiftedatum {}) nog geen boekingen in euro in je kasboek. Voeg boekingen toe of importeer ze bij Geld → Boekhouding.",
                o.quarter, o.from, o.until, o.deadline
            )
        };
    }
    let mut lines = Vec::new();
    lines.push(if english {
        format!("VAT overview {} ({} to {}, deadline {}, read-only):", o.quarter, o.from, o.until, o.deadline)
    } else {
        format!("Btw-overzicht {} ({} t/m {}, uiterlijk {}, alleen gelezen):", o.quarter, o.from, o.until, o.deadline)
    });
    lines.push(String::new());
    if o.r1a.base_cents != 0 || o.r1a.vat_cents != 0 {
        lines.push(if english {
            format!("- **1a (standard rate):** base {} · VAT {}", euro(o.r1a.base_cents), euro(o.r1a.vat_cents))
        } else {
            format!("- **1a (hoog tarief):** omzet {} · btw {}", euro(o.r1a.base_cents), euro(o.r1a.vat_cents))
        });
    }
    if o.r1b.base_cents != 0 || o.r1b.vat_cents != 0 {
        lines.push(if english {
            format!("- **1b (reduced rate):** base {} · VAT {}", euro(o.r1b.base_cents), euro(o.r1b.vat_cents))
        } else {
            format!("- **1b (laag tarief):** omzet {} · btw {}", euro(o.r1b.base_cents), euro(o.r1b.vat_cents))
        });
    }
    if o.r1e.base_cents != 0 {
        lines.push(if english {
            format!("- **1e (0% / not taxed here):** {}", euro(o.r1e.base_cents))
        } else {
            format!("- **1e (0% / niet bij jou belast):** {}", euro(o.r1e.base_cents))
        });
    }
    if o.r3b.base_cents != 0 {
        lines.push(if english {
            format!("- **3b (EU B2B reverse charge):** {}", euro(o.r3b.base_cents))
        } else {
            format!("- **3b (leveringen/diensten EU, btw verlegd):** {}", euro(o.r3b.base_cents))
        });
    }
    if o.r4a.base_cents != 0 || o.r4a.vat_cents != 0 {
        lines.push(format!("- **4a (verlegd buiten EU):** {} · btw {}", euro(o.r4a.base_cents), euro(o.r4a.vat_cents)));
    }
    if o.r4b.base_cents != 0 || o.r4b.vat_cents != 0 {
        lines.push(format!("- **4b (verlegd binnen EU):** {} · btw {}", euro(o.r4b.base_cents), euro(o.r4b.vat_cents)));
    }
    lines.push(if english {
        format!("- **5b (input VAT deductible):** {}", euro(o.r5b))
    } else {
        format!("- **5b (voorbelasting):** {}", euro(o.r5b))
    });
    let saldo = if o.payable_cents >= 0 {
        if english {
            format!("**Estimated payable:** {}", euro(o.payable_cents))
        } else {
            format!("**Saldo te betalen:** {}", euro(o.payable_cents))
        }
    } else if english {
        format!("**Estimated reclaimable:** {}", euro(-o.payable_cents))
    } else {
        format!("**Saldo terug te krijgen:** {}", euro(-o.payable_cents))
    };
    lines.push(String::new());
    lines.push(saldo);
    if o.unchecked_expenses > 0 {
        lines.push(if english {
            format!("Note: {} expense(s) have VAT code 'geen' — double-check whether input VAT applies.", o.unchecked_expenses)
        } else {
            format!("Let op: {} uitgave(n) staan op btw-code 'geen' — controleer de factuur op eventuele voorbelasting.", o.unchecked_expenses)
        });
    }
    if o.foreign.base_cents != 0 {
        lines.push(if english {
            format!("Note: {} in foreign-VAT sales (excluded from 1a/1b; check OSS).", euro(o.foreign.base_cents))
        } else {
            format!("Let op: {} aan verkopen met buitenlands btw-tarief (buiten 1a/1b; controleer OSS).", euro(o.foreign.base_cents))
        });
    }
    if o.other_currency > 0 {
        lines.push(if english {
            format!("Note: {} entry/entries in non-EUR currency are excluded.", o.other_currency)
        } else {
            format!("Let op: {} boeking(en) in vreemde valuta tellen niet mee.", o.other_currency)
        });
    }
    lines.push(String::new());
    lines.push(if english {
        "ARNET prepares this overview from your ledger only; always verify figures under Money → Bookkeeping before filing.".into()
    } else {
        "Dit overzicht komt rechtstreeks uit je kasboek; controleer altijd de bedragen bij Geld → Boekhouding voordat je aangifte doet.".into()
    });
    lines.join("\n")
}

pub fn transactions(conn: &Connection, quarter: &str) -> Result<Vec<Transaction>, String> {
    let (first, last) = quarter_range(quarter)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, day, kind, category, description, gross_cents, vat_cents, vat_code, currency, source
             FROM transactions WHERE day BETWEEN ?1 AND ?2 ORDER BY day DESC, id DESC",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![first.format("%Y-%m-%d").to_string(), last.format("%Y-%m-%d").to_string()], |r| {
            Ok(Transaction {
                id: r.get(0)?,
                day: r.get(1)?,
                kind: r.get(2)?,
                category: r.get(3)?,
                description: r.get(4)?,
                gross_cents: r.get(5)?,
                vat_cents: r.get(6)?,
                vat_code: r.get(7)?,
                currency: r.get(8)?,
                source: r.get(9)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Map voor exports: ~/Documenten/ARNET (of ~/ARNET als er geen documentenmap is).
pub fn default_export_dir() -> PathBuf {
    dirs::document_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from(".")).join("ARNET")
}

/// De laatste vier kwartalen, nieuwste eerst.
pub fn recent_quarters() -> Vec<String> {
    let mut q = current_quarter();
    let mut out = Vec::new();
    for _ in 0..4 {
        out.push(q.clone());
        q = previous_quarter(&q).unwrap_or_default();
    }
    out
}

/// Bedrag voor CSV in Nederlandse notatie zonder valutateken: 1234,56
fn csv_amount(cents: Cents) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}{},{:02}", cents.abs() / 100, cents.abs() % 100)
}

fn csv_text(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// Schrijft de boekingen en het btw-overzicht van een kwartaal als CSV (puntkomma's, voor Excel).
pub fn export_csv(conn: &Connection, paths: &Paths, quarter: &str, dir: &Path) -> Result<PathBuf, String> {
    let o = vat_overview(conn, quarter)?;
    let mut out = String::from("Datum;Soort;Categorie;Omschrijving;Bedrag incl. btw;Btw;Btw-code;Valuta;Bron\n");
    for t in transactions(conn, quarter)?.iter().rev() {
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{}\n",
            t.day,
            t.kind,
            csv_text(&t.category),
            csv_text(&t.description),
            csv_amount(t.gross_cents),
            csv_amount(t.vat_cents),
            t.vat_code,
            t.currency,
            t.source
        ));
    }
    out.push_str(&format!("\nBtw-overzicht {} ({} t/m {}), alleen boekingen in euro\nRubriek;Omzet/bedrag;Btw\n", o.quarter, o.from, o.until));
    for (name, l) in [("1a Hoog tarief", &o.r1a), ("1b Laag tarief", &o.r1b), ("1e 0% of niet bij u belast", &o.r1e), ("3b Naar ondernemers in EU-landen (verlegd)", &o.r3b), ("4a Diensten van buiten de EU (verlegd)", &o.r4a), ("4b Diensten uit EU (verlegd)", &o.r4b), ("Buitenlands tarief (controleer OSS)", &o.foreign)] {
        out.push_str(&format!("{name};{};{}\n", csv_amount(l.base_cents), csv_amount(l.vat_cents)));
    }
    out.push_str(&format!("5b Voorbelasting;;{}\nTe betalen (negatief = terug);;{}\n", csv_amount(o.r5b), csv_amount(o.payable_cents)));
    out.push_str("\nLet op: dit overzicht is een hulpmiddel van ARNET OS, geen officiële aangifte. Laat het controleren.\n");

    fs::create_dir_all(dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", dir.display()))?;
    let path = dir.join(format!("arnet-btw-{quarter}.csv"));
    fs::write(&path, out).map_err(|e| format!("Kan {} niet opslaan: {e}", path.display()))?;
    append_log(paths, "gebruiker", "Btw-overzicht geëxporteerd", &path.display().to_string())?;
    Ok(path)
}

/// Tekst voor de herinnering van de Executive Assistant, in de maand na het kwartaal.
/// None als het nog niet de maand is of als er niets geboekt is.
pub fn reminder(conn: &Connection) -> Result<Option<(String, String)>, String> {
    reminder_at(conn, Local::now().date_naive())
}

pub fn reminder_at(conn: &Connection, today: NaiveDate) -> Result<Option<(String, String)>, String> {
    let current = quarter_of(today);
    let (first_of_current, _) = quarter_range(&current)?;
    if today.month() != first_of_current.month() {
        return Ok(None);
    }
    let prev = previous_quarter(&current)?;
    let o = vat_overview(conn, &prev)?;
    if o.categories.is_empty() {
        return Ok(None);
    }
    let amount = if o.payable_cents >= 0 {
        format!("te betalen volgens ARNET: {}", euro(o.payable_cents))
    } else {
        format!("terug te krijgen volgens ARNET: {}", euro(-o.payable_cents))
    };
    let deadline = deadline(&prev)?.format("%d-%m-%Y");
    Ok(Some((
        format!("btw:{prev}"),
        format!("Btw-aangifte {prev} moet uiterlijk {deadline} binnen zijn ({amount}). Het overzicht staat klaar bij Boekhouding."),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tests::serve;
    use crate::approvals::{self, Request};
    use crate::db::open_in_memory;
    use crate::shopify::{self, tests::{orders_body, products_body, shop_body}};
    use crate::store::read_log;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn synced() -> (tempfile::TempDir, Paths, Connection) {
        let (d, p, conn) = setup();
        let (url, h) = serve(vec![("200 OK", shop_body()), ("200 OK", products_body()), ("200 OK", orders_body())]);
        shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        (d, p, conn)
    }

    fn manual(day: &str, kind: &str, desc: &str, cents: Cents, code: &str) -> Manual {
        Manual { day: day.into(), kind: kind.into(), description: desc.into(), gross_cents: cents, vat_code: code.into(), category: suggest_category(desc, kind).into() }
    }

    #[test]
    fn vat_amounts_and_rounding() {
        assert_eq!(vat_for(12_100, HOOG), 2_100);
        assert_eq!(vat_for(10_900, LAAG), 900);
        assert_eq!(vat_for(10_000, VERLEGD), 2_100);
        assert_eq!(vat_for(5_000, NUL), 0);
        assert_eq!(vat_for(4_990, HOOG), 866);
    }

    #[test]
    fn orders_are_split_per_vat_rate() {
        // €49,90 met €8,66 btw (21%) → één deel hoog.
        assert_eq!(split_order(4_990, "21:866"), vec![(HOOG, 4_990, 866)]);
        // €100 met 21% (€13,54) en 9% (€1,81); 6 cent afrondingsverschil hoort bij het btw-deel.
        assert_eq!(split_order(10_000, "21:1354;9:181"), vec![(HOOG, 7_808, 1_354), (LAAG, 2_192, 181)]);
        // €24,95 met €4,33 btw: terugrekenen geeft €24,95 — geen 0%-deel.
        assert_eq!(split_order(2_495, "21:433"), vec![(HOOG, 2_495, 433)]);
        // Echt onbelaste verzendkosten (€4,95) blijven een 0%-deel.
        assert_eq!(split_order(2_990, "21:433"), vec![(HOOG, 2_495, 433), (NUL, 495, 0)]);
        assert_eq!(split_order(2_000, ""), vec![(NUL, 2_000, 0)]);
        assert_eq!(split_order(11_900, "19:1900"), vec![(BUITENLAND, 11_900, 1_900)]);
    }

    #[test]
    fn categories_are_suggested() {
        assert_eq!(suggest_category("PostNL verzendlabels oktober", UITGAVE_KIND), "Verzendkosten");
        assert_eq!(suggest_category("Shopify Basic abonnement", UITGAVE_KIND), "Software & abonnementen");
        assert_eq!(suggest_category("Mollie transactiekosten", UITGAVE_KIND), "Bank- en betaalkosten");
        assert_eq!(suggest_category("Meta advertenties", UITGAVE_KIND), "Advertenties");
        assert_eq!(suggest_category("Lunch", UITGAVE_KIND), "Overige kosten");
        assert_eq!(suggest_category("Lunch meeting", UITGAVE_KIND), "Overige kosten", "'ing' alleen als heel woord");
        assert_eq!(suggest_category("ING zakelijke rekening", UITGAVE_KIND), "Bank- en betaalkosten");
        assert_eq!(suggest_category("Verkoop op markt", INKOMST), "Overige inkomsten");
    }

    #[test]
    fn shopify_orders_are_booked_once_and_cancelled_ones_reversed() {
        let (_d, p, conn) = synced();
        assert_eq!(import_shopify(&conn, &p).unwrap(), (2, 0), "#1003 en #1001; #1002 is geannuleerd");
        assert_eq!(import_shopify(&conn, &p).unwrap(), (0, 0), "niet dubbel");
        let q = current_quarter();
        let tx = transactions(&conn, &q).unwrap();
        let total: Cents = tx.iter().map(|t| t.gross_cents).sum();
        assert!(tx.iter().all(|t| t.kind == INKOMST && t.category == "Omzet webshop" && t.source == "shopify"));
        // Bij een kwartaalwissel kan gisteren in het vorige kwartaal vallen.
        let yesterday_in_q = quarter_of(Local::now().date_naive() - chrono::Duration::days(1)) == q;
        assert_eq!(total, if yesterday_in_q { 14_990 } else { 4_990 });

        // #1003 wordt later geannuleerd → boeking teruggedraaid.
        conn.execute("UPDATE shopify_orders SET cancelled = 1 WHERE name = '#1003'", []).unwrap();
        assert_eq!(import_shopify(&conn, &p).unwrap(), (0, 1));
        assert!(read_log(&p, 5).unwrap().iter().any(|e| e.action == "Boeking teruggedraaid"));
    }

    #[test]
    fn real_ad_spending_is_booked_with_reverse_charge() {
        let (_d, p, conn) = setup();
        crate::agents::set_limits(&conn, &p, "marketing", 50_000, Some(50_000)).unwrap();
        for (demo, platform) in [(true, "meta_ads"), (false, "meta_ads"), (false, "leveranciers")] {
            let t = tasks::create(&conn, "marketing", "Campagne", "", demo).unwrap();
            let req = Request { task_id: t.id, agent_id: "marketing", kind: UITGAVE, title: "Najaarsactie", detail: "", amount_cents: Some(10_000), platform: Some(platform) };
            approvals::request(&conn, &p, req).unwrap();
        }
        assert_eq!(import_spending(&conn).unwrap(), 2, "demo telt niet mee");
        let tx = transactions(&conn, &current_quarter()).unwrap();
        let ads = tx.iter().find(|t| t.category == "Advertenties").unwrap();
        assert_eq!((ads.vat_code.as_str(), ads.vat_cents), (VERLEGD, 2_100));
        let buy = tx.iter().find(|t| t.category == "Inkoop").unwrap();
        assert_eq!((buy.vat_code.as_str(), buy.vat_cents), (GEEN, 0));
    }

    #[test]
    fn vat_overview_follows_dutch_return() {
        let (_d, p, conn) = setup();
        let day = "2026-08-15";
        add_manual(&conn, &p, &manual(day, INKOMST, "Verkoop beurs", 12_100, HOOG)).unwrap(); // 1a: 100 + 21
        add_manual(&conn, &p, &manual(day, INKOMST, "Boekjes", 10_900, LAAG)).unwrap(); // 1b: 100 + 9
        add_manual(&conn, &p, &manual(day, INKOMST, "Export buiten EU", 5_000, NUL)).unwrap(); // 1e: 50
        add_manual(&conn, &p, &manual(day, UITGAVE_KIND, "PostNL verzendlabels", 6_050, HOOG)).unwrap(); // 5b: 10,50
        add_manual(&conn, &p, &manual(day, UITGAVE_KIND, "Google Ads september", 20_000, VERLEGD)).unwrap(); // 4b: 200 + 42; 5b: 42
        add_manual(&conn, &p, &manual("2026-10-01", INKOMST, "Volgend kwartaal", 12_100, HOOG)).unwrap();

        let o = vat_overview(&conn, "2026-Q3").unwrap();
        assert_eq!((o.from.as_str(), o.until.as_str(), o.deadline.as_str()), ("2026-07-01", "2026-09-30", "2026-10-31"));
        assert_eq!(o.r1a, Line { base_cents: 10_000, vat_cents: 2_100 });
        assert_eq!(o.r1b, Line { base_cents: 10_000, vat_cents: 900 });
        assert_eq!(o.r1e, Line { base_cents: 5_000, vat_cents: 0 });
        assert_eq!(o.r4b, Line { base_cents: 20_000, vat_cents: 4_200 });
        assert_eq!(o.r5b, 1_050 + 4_200);
        // 21 + 9 + 42 − 52,50 = 19,50
        assert_eq!(o.payable_cents, 1_950);
        assert!(o.categories.iter().any(|c| c.category == "Verzendkosten" && c.gross_cents == 6_050));
    }

    #[test]
    fn manual_bookings_are_validated_and_logged() {
        let (_d, p, conn) = setup();
        assert!(add_manual(&conn, &p, &manual("2026-13-01", UITGAVE_KIND, "x", 100, HOOG)).is_err());
        assert!(add_manual(&conn, &p, &manual("2026-08-01", UITGAVE_KIND, " ", 100, HOOG)).is_err());
        assert!(add_manual(&conn, &p, &manual("2026-08-01", UITGAVE_KIND, "x", 0, HOOG)).is_err());
        assert!(add_manual(&conn, &p, &manual("2026-08-01", INKOMST, "x", 100, VERLEGD_BUITEN_EU)).is_err());
        add_manual(&conn, &p, &manual("2026-08-01", UITGAVE_KIND, "Shopify abonnement", 3_900, HOOG)).unwrap();
        let t = transactions(&conn, "2026-Q3").unwrap().remove(0);
        assert_eq!((t.category.as_str(), t.vat_cents), ("Software & abonnementen", 677));
        set_category(&conn, &p, t.id, "Overige kosten").unwrap();
        assert!(set_category(&conn, &p, t.id, "Vakantie").is_err());
        delete_manual(&conn, &p, t.id).unwrap();
        let log = read_log(&p, 10).unwrap();
        assert!(["Boeking toegevoegd", "Categorie gewijzigd", "Boeking verwijderd"].iter().all(|a| log.iter().any(|e| e.action == *a)));
    }

    #[test]
    fn shop_bookings_cannot_be_deleted() {
        let (_d, p, conn) = synced();
        import_shopify(&conn, &p).unwrap();
        let id: i64 = conn.query_row("SELECT id FROM transactions LIMIT 1", [], |r| r.get(0)).unwrap();
        assert!(delete_manual(&conn, &p, id).is_err());
    }

    #[test]
    fn other_currencies_are_kept_out_of_the_return() {
        let (_d, p, conn) = synced();
        conn.execute("UPDATE shopify_sync SET currency = 'USD'", []).unwrap();
        import_shopify(&conn, &p).unwrap();
        let o = vat_overview(&conn, &current_quarter()).unwrap();
        assert!(o.other_currency > 0);
        assert_eq!(o.other_currency_code.as_deref(), Some("USD"));
        assert_eq!(o.r1a.vat_cents, 0);
    }

    #[test]
    fn quarters_and_deadlines() {
        assert_eq!(quarter_range("2026-Q1").unwrap(), (NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), NaiveDate::from_ymd_opt(2026, 3, 31).unwrap()));
        assert_eq!(previous_quarter("2026-Q1").unwrap(), "2025-Q4");
        assert_eq!(deadline("2026-Q4").unwrap(), NaiveDate::from_ymd_opt(2027, 1, 31).unwrap());
        assert_eq!(deadline("2026-Q2").unwrap(), NaiveDate::from_ymd_opt(2026, 7, 31).unwrap());
        assert!(quarter_range("2026-Q5").is_err() && quarter_range("bla").is_err());
    }

    #[test]
    fn tax_reminder_in_the_month_after_the_quarter() {
        let (_d, p, conn) = setup();
        let day = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert!(reminder_at(&conn, day("2026-10-05")).unwrap().is_none(), "niets geboekt: geen herinnering");
        add_manual(&conn, &p, &manual("2026-08-15", INKOMST, "Verkoop beurs", 12_100, HOOG)).unwrap();
        let (key, text) = reminder_at(&conn, day("2026-10-05")).unwrap().unwrap();
        assert_eq!(key, "btw:2026-Q3");
        assert_eq!(text, "Btw-aangifte 2026-Q3 moet uiterlijk 31-10-2026 binnen zijn (te betalen volgens ARNET: €21,00). Het overzicht staat klaar bij Boekhouding.");
        assert!(reminder_at(&conn, day("2026-11-05")).unwrap().is_none());
    }

    #[test]
    fn csv_export_for_the_bookkeeper() {
        let (d, p, conn) = setup();
        add_manual(&conn, &p, &manual("2026-08-15", UITGAVE_KIND, "Leverancier \"Groot\" BV", 12_100, HOOG)).unwrap();
        let path = export_csv(&conn, &p, "2026-Q3", &d.path().join("docs")).unwrap();
        let csv = fs::read_to_string(&path).unwrap();
        assert!(path.ends_with("arnet-btw-2026-Q3.csv"));
        assert!(csv.contains("2026-08-15;uitgave;\"Inkoop\";\"Leverancier \"\"Groot\"\" BV\";121,00;21,00;hoog;EUR;handmatig"), "{csv}");
        assert!(csv.contains("5b Voorbelasting;;21,00"));
        assert!(csv.contains("Te betalen (negatief = terug);;-21,00"));
    }

    #[test]
    fn b457_vraagt_btw_overzicht_guards_general_tax_questions_and_formats_ledger() {
        assert!(vraagt_btw_overzicht("Hoe staat mijn btw dit kwartaal?"));
        assert!(vraagt_btw_overzicht("Toon mijn btw-overzicht"));
        assert!(vraagt_btw_overzicht("Hoeveel btw moet ik betalen?"));
        assert!(vraagt_btw_overzicht("What is my VAT overview?"));
        assert!(!vraagt_btw_overzicht("Hoeveel btw betaal ik in Nederland op kleding?"));
        assert!(!vraagt_btw_overzicht("Wat is het btw-tarief op boeken?"));
        assert!(!vraagt_btw_overzicht("Bereken 21% btw op €49,95"));
        assert!(!vraagt_btw_overzicht("Hoe werkt de btw-aangifte?"));
        assert_eq!(gevraagd_kwartaal("Mijn btw vorig kwartaal"), previous_quarter(&current_quarter()).unwrap());

        let (_d, p, conn) = setup();
        let empty = vat_overview(&conn, "2026-Q3").unwrap();
        assert!(vat_overview_text(&empty, false).contains("nog geen boekingen"));

        add_manual(&conn, &p, &manual("2026-08-15", INKOMST, "Verkoop webshop", 12_100, HOOG)).unwrap();
        add_manual(&conn, &p, &manual("2026-08-16", UITGAVE_KIND, "Verpakkingen", 6_050, HOOG)).unwrap();
        let o = vat_overview(&conn, "2026-Q3").unwrap();
        let nl = vat_overview_text(&o, false);
        assert!(nl.contains("Btw-overzicht 2026-Q3") && nl.contains("1a (hoog tarief)") && nl.contains("Saldo te betalen:** €10,50"), "{nl}");
        let en = vat_overview_text(&o, true);
        assert!(en.contains("VAT overview 2026-Q3") && en.contains("Estimated payable:** €10,50"), "{en}");
    }
}
