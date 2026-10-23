//! ARNET Administratie, fase 5 (B39): de auditfile financieel (XAF 3.2) voor de accountant of de
//! Belastingdienst. Eén boekjaar: bedrijfsgegevens, relaties, rekeningschema, btw-codes, perioden,
//! beginbalans (alles van vóór het jaar) en alle journaalposten van het jaar, per dagboek.
//!
//! Gemaakt uit hetzelfde grootboek als de balans en de winst-en-verliesrekening, dus altijd in
//! balans. Gecontroleerd tegen het officiële XSD-schema (zie tests/xaf/).

use crate::boekhouding::{self, BUITENLAND, GEEN, HOOG, LAAG, NUL, VERLEGD, VERLEGD_BUITEN_EU};
use crate::db::{err, Cents};
use crate::grootboek::{self, Entry, ACCOUNTS, ACTIVA, BANK, CREDITEUREN, DEBITEUREN, EIGEN_VERMOGEN, KOSTEN, OPBRENGST, PASSIVA};
use crate::relaties;
use crate::store::{append_log, Paths, Settings};
use chrono::{Datelike, NaiveDate};
use rusqlite::Connection;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const NAMESPACE: &str = "http://www.auditfiles.nl/XAF/3.2";

/// Dagboeken: (id, omschrijving, XAF-soort). S verkoop, P inkoop, B bank, O beginbalans, Z overig.
const JOURNALS: [(&str, &str, &str); 7] = [
    ("BEG", "Beginbalans", "O"),
    ("VK", "Verkoopboek (facturen)", "S"),
    ("WEB", "Webshop (Shopify)", "S"),
    ("IK", "Inkoopboek (inkoopfacturen)", "P"),
    ("BNK", "Bank", "B"),
    ("KAS", "Kasboek (overige inkomsten en uitgaven)", "Z"),
    ("MEM", "Memoriaal", "Z"),
];

/// Btw-code: (code, omschrijving, percentage, af te dragen op, te vorderen op).
type VatCode = (&'static str, &'static str, &'static str, Option<&'static str>, Option<&'static str>);

const VAT: [VatCode; 7] = [
    (HOOG, "Btw hoog tarief 21%", "21.000", Some("1500"), Some("1510")),
    (LAAG, "Btw laag tarief 9%", "9.000", Some("1500"), Some("1510")),
    (NUL, "0% of niet bij u belast", "0.000", None, None),
    (BUITENLAND, "Buitenlands tarief (OSS)", "0.000", Some("1530"), None),
    (VERLEGD, "Btw verlegd binnen de EU", "21.000", Some("1520"), Some("1510")),
    (VERLEGD_BUITEN_EU, "Btw verlegd van buiten de EU", "21.000", Some("1520"), Some("1510")),
    (GEEN, "Geen btw", "0.000", None, None),
];

/// EU- en buurlanden die als landcode van een btw-nummer voorkomen (alle staan in de XSD-lijst).
const VAT_COUNTRIES: [&str; 30] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GB", "GR", "HR", "HU", "IE", "IT", "LT", "LU", "LV", "MT", "NL", "PL",
    "PT", "RO", "SE", "SI", "SK", "CH", "NO",
];

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Stuurtekens mogen niet in XML 1.0
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Ingekort tot een maximum aantal tekens (XSD-lengtes), zonder spaties aan de rand.
fn cut(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect::<String>().trim().to_string()
}

fn amount(c: Cents) -> String {
    let a = c.abs();
    format!("{}.{:02}", a / 100, a % 100)
}

fn el(out: &mut String, indent: usize, name: &str, value: &str) {
    let _ = writeln!(out, "{}<{name}>{}</{name}>", "  ".repeat(indent), esc(value));
}

fn el_opt(out: &mut String, indent: usize, name: &str, value: &str, max: usize) {
    let v = cut(value, max);
    if !v.is_empty() {
        el(out, indent, name, &v);
    }
}

fn open(out: &mut String, indent: usize, name: &str) {
    let _ = writeln!(out, "{}<{name}>", "  ".repeat(indent));
}

fn close(out: &mut String, indent: usize, name: &str) {
    let _ = writeln!(out, "{}</{name}>", "  ".repeat(indent));
}

/// Adres "Straat 12a\n1234 AB Plaats" → (straat, huisnummer, postcode, plaats). Wat niet herkend
/// wordt, komt als straatnaam mee.
fn split_address(address: &str) -> (String, String, String, String) {
    let lines: Vec<&str> = address.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let (mut street, mut number, mut postal, mut city) = (String::new(), String::new(), String::new(), String::new());
    for l in &lines {
        let compact: String = l.chars().filter(|c| !c.is_whitespace()).collect();
        let is_postal = compact.len() >= 6
            && compact.chars().take(4).all(|c| c.is_ascii_digit())
            && compact.chars().skip(4).take(2).all(|c| c.is_ascii_alphabetic());
        if is_postal && postal.is_empty() {
            postal = format!("{} {}", &compact[..4], compact[4..6].to_uppercase());
            // Plaats = alles na de letters van de postcode
            let mut seen = 0;
            let rest: String = l
                .chars()
                .skip_while(|c| {
                    if !c.is_whitespace() {
                        seen += 1;
                    }
                    seen <= 6
                })
                .collect();
            city = rest.trim().to_string();
        } else if street.is_empty() {
            match l.rsplit_once(' ') {
                Some((s, n)) if n.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                    street = s.trim().to_string();
                    number = n.to_string();
                }
                _ => street = l.to_string(),
            }
        }
    }
    (street, number, postal, city)
}

fn address(out: &mut String, indent: usize, raw: &str) {
    let (street, number, postal, city) = split_address(raw);
    if street.is_empty() && postal.is_empty() && city.is_empty() {
        return;
    }
    open(out, indent, "streetAddress");
    el_opt(out, indent + 1, "streetname", &street, 999);
    el_opt(out, indent + 1, "number", &number, 15);
    el_opt(out, indent + 1, "city", &city, 50);
    el_opt(out, indent + 1, "postalCode", &postal, 10);
    close(out, indent, "streetAddress");
}

fn vat_country(vat_id: &str) -> Option<&'static str> {
    let cc: String = vat_id.chars().take(2).collect::<String>().to_uppercase();
    VAT_COUNTRIES.iter().find(|c| **c == cc).copied()
}

/// Dagboek van een grootboekpost.
fn journal_of(e: &Entry) -> &'static str {
    match (e.source.as_str(), e.origin.as_str()) {
        ("beginbalans", _) => "BEG",
        ("factuur-betaald" | "inkoop-betaald" | "bank", _) => "BNK",
        ("kasboek", "factuur") => "VK",
        ("kasboek", "shopify") => "WEB",
        ("kasboek", "inkoop") => "IK",
        ("kasboek", "bank") => "BNK",
        ("kasboek", _) => "KAS",
        _ => "MEM",
    }
}

/// Klant of leverancier bij een post (alleen als die als relatie bekend is).
struct Parties {
    by_name: HashMap<String, i64>,
    invoice_customer: HashMap<i64, String>,
    purchase_supplier: HashMap<i64, i64>,
    invoice_number: HashMap<i64, String>,
    purchase_number: HashMap<i64, String>,
}

impl Parties {
    fn load(conn: &Connection, relations: &[relaties::Relation]) -> Result<Self, String> {
        let by_name = relations.iter().map(|r| (r.name.to_lowercase(), r.id)).collect();
        let mut invoice_customer = HashMap::new();
        let mut invoice_number = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, customer_name, number FROM invoices").map_err(err)?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?))).map_err(err)? {
            let (id, customer, number) = row.map_err(err)?;
            invoice_customer.insert(id, customer);
            if let Some(n) = number {
                invoice_number.insert(id, n);
            }
        }
        let mut purchase_supplier = HashMap::new();
        let mut purchase_number = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, relation_id, number FROM purchase_invoices").map_err(err)?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?))).map_err(err)? {
            let (id, rel, number) = row.map_err(err)?;
            purchase_supplier.insert(id, rel);
            purchase_number.insert(id, number);
        }
        Ok(Parties { by_name, invoice_customer, purchase_supplier, invoice_number, purchase_number })
    }

    /// Documentnummer zoals de accountant het kent: het factuurnummer, anders de eigen verwijzing.
    fn doc_ref(&self, reference: &str) -> String {
        let mut parts = reference.split(':');
        let number = match (parts.next(), parts.next().and_then(|i| i.parse::<i64>().ok())) {
            (Some("factuur"), Some(id)) => self.invoice_number.get(&id),
            (Some("inkoop"), Some(id)) => self.purchase_number.get(&id),
            _ => None,
        };
        cut(number.map(String::as_str).unwrap_or(reference), 999)
    }

    /// "factuur:3:0" / "factuur:3" → klant; "inkoop:2:1" / "inkoop:2" → leverancier.
    fn of(&self, reference: &str) -> Option<String> {
        let mut parts = reference.split(':');
        let kind = parts.next()?;
        let id: i64 = parts.next()?.parse().ok()?;
        let rel = match kind {
            "factuur" => self.by_name.get(&self.invoice_customer.get(&id)?.to_lowercase()).copied(),
            "inkoop" => self.purchase_supplier.get(&id).copied(),
            _ => None,
        }?;
        Some(format!("R{rel}"))
    }
}

/// Bouwt de auditfile (XML) van een boekjaar.
pub fn build(conn: &Connection, settings: &Settings, year: i32, created: NaiveDate) -> Result<String, String> {
    let mut missing = Vec::new();
    if settings.company_name.trim().is_empty() {
        missing.push("bedrijfsnaam");
    }
    if settings.company_vat_id.trim().is_empty() {
        missing.push("btw-nummer");
    }
    if !missing.is_empty() {
        return Err(format!("Vul eerst je {} in bij Instellingen → „Facturen: bedrijfsgegevens en e-mail”; die staan verplicht in de auditfile", missing.join(" en ")));
    }
    let start = NaiveDate::from_ymd_opt(year, 1, 1).ok_or("Ongeldig jaar")?;
    let end = NaiveDate::from_ymd_opt(year, 12, 31).ok_or("Ongeldig jaar")?;
    let (from, until) = (start.format("%Y-%m-%d").to_string(), end.format("%Y-%m-%d").to_string());
    let relations = relaties::list(conn, true)?;
    let parties = Parties::load(conn, &relations)?;

    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(x, "<auditfile xmlns=\"{NAMESPACE}\">");
    open(&mut x, 1, "header");
    el(&mut x, 2, "fiscalYear", &year.to_string());
    el(&mut x, 2, "startDate", &from);
    el(&mut x, 2, "endDate", &until);
    el(&mut x, 2, "curCode", "EUR");
    el(&mut x, 2, "dateCreated", &created.format("%Y-%m-%d").to_string());
    el(&mut x, 2, "softwareDesc", "ARNET OS Command Center");
    el(&mut x, 2, "softwareVersion", env!("CARGO_PKG_VERSION"));
    close(&mut x, 1, "header");

    open(&mut x, 1, "company");
    el_opt(&mut x, 2, "companyIdent", &settings.company_kvk, 35);
    el(&mut x, 2, "companyName", &cut(&settings.company_name, 999));
    el(&mut x, 2, "taxRegistrationCountry", vat_country(&settings.company_vat_id).unwrap_or("NL"));
    el(&mut x, 2, "taxRegIdent", &cut(&settings.company_vat_id, 30));
    address(&mut x, 2, &settings.company_address);

    // Relaties
    if !relations.is_empty() {
        open(&mut x, 2, "customersSuppliers");
        for r in &relations {
            open(&mut x, 3, "customerSupplier");
            el(&mut x, 4, "custSupID", &format!("R{}", r.id));
            el_opt(&mut x, 4, "custSupName", &r.name, 50);
            el_opt(&mut x, 4, "contact", &r.contact, 50);
            el_opt(&mut x, 4, "telephone", &r.phone, 30);
            el_opt(&mut x, 4, "eMail", &r.email, 200);
            el_opt(&mut x, 4, "commerceNr", &r.kvk, 999);
            if let Some(cc) = vat_country(&r.vat_id) {
                el(&mut x, 4, "taxRegistrationCountry", cc);
            }
            el_opt(&mut x, 4, "taxRegIdent", &r.vat_id, 30);
            let tp = match r.kind.as_str() {
                relaties::KLANT => "C",
                relaties::LEVERANCIER => "S",
                relaties::BEIDE => "B",
                _ => "O",
            };
            el(&mut x, 4, "custSupTp", tp);
            address(&mut x, 4, &r.address);
            if !r.iban.is_empty() {
                open(&mut x, 4, "bankAccount");
                el(&mut x, 5, "bankAccNr", &cut(&r.iban, 35));
                close(&mut x, 4, "bankAccount");
            }
            close(&mut x, 3, "customerSupplier");
        }
        close(&mut x, 2, "customersSuppliers");
    }

    // Rekeningschema
    open(&mut x, 2, "generalLedger");
    for (code, name, kind) in ACCOUNTS {
        open(&mut x, 3, "ledgerAccount");
        el(&mut x, 4, "accID", code);
        el(&mut x, 4, "accDesc", name);
        el(&mut x, 4, "accTp", if kind == ACTIVA || kind == PASSIVA { "B" } else { "P" });
        close(&mut x, 3, "ledgerAccount");
    }
    close(&mut x, 2, "generalLedger");

    open(&mut x, 2, "vatCodes");
    for (id, desc, _, pay, claim) in VAT {
        open(&mut x, 3, "vatCode");
        el(&mut x, 4, "vatID", id);
        el(&mut x, 4, "vatDesc", desc);
        if let Some(a) = pay {
            el(&mut x, 4, "vatToPayAccID", a);
        }
        if let Some(a) = claim {
            el(&mut x, 4, "vatToClaimAccID", a);
        }
        close(&mut x, 3, "vatCode");
    }
    close(&mut x, 2, "vatCodes");

    open(&mut x, 2, "periods");
    for m in 1..=12u32 {
        let first = NaiveDate::from_ymd_opt(year, m, 1).ok_or("Ongeldige datum")?;
        let last = if m == 12 { end } else { NaiveDate::from_ymd_opt(year, m + 1, 1).ok_or("Ongeldige datum")? - chrono::Duration::days(1) };
        open(&mut x, 3, "period");
        el(&mut x, 4, "periodNumber", &m.to_string());
        el(&mut x, 4, "periodDesc", &first.format("%m-%Y").to_string());
        el(&mut x, 4, "startDatePeriod", &first.format("%Y-%m-%d").to_string());
        el(&mut x, 4, "endDatePeriod", &last.format("%Y-%m-%d").to_string());
        close(&mut x, 3, "period");
    }
    close(&mut x, 2, "periods");

    // Beginbalans: alles van vóór dit jaar; het resultaat van eerdere jaren naar het eigen vermogen
    let before = (start - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
    let prior = grootboek::totals(conn, "", &before)?;
    let mut ob: Vec<(String, Cents)> = Vec::new(); // (rekening, debet − credit)
    let mut result: Cents = 0;
    for t in &prior {
        let net = t.debit_cents - t.credit_cents;
        if t.kind == OPBRENGST || t.kind == KOSTEN {
            result += net;
        } else if net != 0 {
            ob.push((t.account.clone(), net));
        }
    }
    if result != 0 {
        match ob.iter_mut().find(|(a, _)| a == EIGEN_VERMOGEN) {
            Some(e) => e.1 += result,
            None => ob.push((EIGEN_VERMOGEN.into(), result)),
        }
        ob.retain(|(_, n)| *n != 0);
    }
    if !ob.is_empty() {
        let debit: Cents = ob.iter().filter(|o| o.1 > 0).map(|o| o.1).sum();
        let credit: Cents = ob.iter().filter(|o| o.1 < 0).map(|o| -o.1).sum();
        open(&mut x, 2, "openingBalance");
        el(&mut x, 3, "opBalDate", &from);
        el(&mut x, 3, "opBalDesc", &format!("Beginbalans {year}"));
        el(&mut x, 3, "linesCount", &ob.len().to_string());
        el(&mut x, 3, "totalDebit", &amount(debit));
        el(&mut x, 3, "totalCredit", &amount(credit));
        for (i, (acc, net)) in ob.iter().enumerate() {
            open(&mut x, 3, "obLine");
            el(&mut x, 4, "nr", &(i + 1).to_string());
            el(&mut x, 4, "accID", acc);
            el(&mut x, 4, "amnt", &amount(*net));
            el(&mut x, 4, "amntTp", if *net > 0 { "D" } else { "C" });
            close(&mut x, 3, "obLine");
        }
        close(&mut x, 2, "openingBalance");
    }

    // Journaalposten van het jaar, per dagboek
    let entries: Vec<Entry> = grootboek::entries(conn, &until)?.into_iter().filter(|e| e.day >= from).collect();
    let lines_count: usize = entries.iter().map(|e| e.lines.len()).sum();
    let total_debit: Cents = entries.iter().flat_map(|e| &e.lines).map(|l| l.debit_cents).sum();
    let total_credit: Cents = entries.iter().flat_map(|e| &e.lines).map(|l| l.credit_cents).sum();
    if total_debit != total_credit {
        return Err("Het grootboek is niet in balans; de auditfile wordt niet gemaakt".into());
    }
    open(&mut x, 2, "transactions");
    el(&mut x, 3, "linesCount", &lines_count.to_string());
    el(&mut x, 3, "totalDebit", &amount(total_debit));
    el(&mut x, 3, "totalCredit", &amount(total_credit));
    for (jid, jdesc, jtp) in JOURNALS {
        let posts: Vec<&Entry> = entries.iter().filter(|e| journal_of(e) == jid).collect();
        if posts.is_empty() {
            continue;
        }
        open(&mut x, 3, "journal");
        el(&mut x, 4, "jrnID", jid);
        el(&mut x, 4, "desc", jdesc);
        el(&mut x, 4, "jrnTp", jtp);
        if jid == "BNK" {
            el(&mut x, 4, "offsetAccID", BANK);
        }
        for (n, e) in posts.iter().enumerate() {
            let day = NaiveDate::parse_from_str(&e.day, "%Y-%m-%d").map_err(|_| format!("Ongeldige datum {}", e.day))?;
            let desc = cut(&e.description, 999);
            let party = parties.of(&e.reference);
            let doc_ref = parties.doc_ref(&e.reference);
            open(&mut x, 4, "transaction");
            el(&mut x, 5, "nr", &format!("{jid}{:05}", n + 1));
            el(&mut x, 5, "desc", &desc);
            el(&mut x, 5, "periodNumber", &day.month().to_string());
            el(&mut x, 5, "trDt", &e.day);
            el(&mut x, 5, "amnt", &amount(e.lines.iter().map(|l| l.debit_cents).sum()));
            el(&mut x, 5, "amntTp", "D");
            el(&mut x, 5, "sourceID", "ARNET");
            // Btw hoort bij de omzet- of kostenregel (de eerste regel op een resultatenrekening)
            let main = e.lines.iter().position(|l| grootboek::account(&l.account).is_some_and(|a| a.2 == OPBRENGST || a.2 == KOSTEN));
            for (i, l) in e.lines.iter().enumerate() {
                let (amnt, tp) = if l.debit_cents > 0 { (l.debit_cents, "D") } else { (l.credit_cents, "C") };
                open(&mut x, 5, "trLine");
                el(&mut x, 6, "nr", &(i + 1).to_string());
                el(&mut x, 6, "accID", &l.account);
                el(&mut x, 6, "docRef", &doc_ref);
                el(&mut x, 6, "effDate", &e.day);
                el(&mut x, 6, "desc", &desc);
                el(&mut x, 6, "amnt", &amount(amnt));
                el(&mut x, 6, "amntTp", tp);
                if let Some(p) = party.as_ref().filter(|_| l.account == DEBITEUREN || l.account == CREDITEUREN) {
                    el(&mut x, 6, "custSupID", p);
                }
                if let (Some(m), Some((code, vat))) = (main, e.vat.as_ref()) {
                    if m == i && *vat != 0 {
                        let perc = VAT.iter().find(|v| v.0 == code).map(|v| v.2).unwrap_or("0.000");
                        open(&mut x, 6, "vat");
                        el(&mut x, 7, "vatID", code);
                        el(&mut x, 7, "vatPerc", perc);
                        el(&mut x, 7, "vatAmnt", &amount(*vat));
                        el(&mut x, 7, "vatAmntTp", tp);
                        close(&mut x, 6, "vat");
                    }
                }
                close(&mut x, 5, "trLine");
            }
            close(&mut x, 4, "transaction");
        }
        close(&mut x, 3, "journal");
    }
    close(&mut x, 2, "transactions");
    close(&mut x, 1, "company");
    x.push_str("</auditfile>\n");
    Ok(x)
}

/// Auditfile opslaan als `auditfile-<jaar>.xaf`; bestaat hij al, dan wordt hij vervangen (het is
/// altijd een momentopname van de administratie).
pub fn export(conn: &Connection, paths: &Paths, settings: &Settings, year: i32, dir: &Path) -> Result<PathBuf, String> {
    let xml = build(conn, settings, year, chrono::Local::now().date_naive())?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", dir.display()))?;
    let path = dir.join(format!("auditfile-{year}.xaf"));
    std::fs::write(&path, xml).map_err(|e| format!("Kan {} niet opslaan: {e}", path.display()))?;
    append_log(paths, "gebruiker", "Auditfile gemaakt", &path.display().to_string())?;
    Ok(path)
}

pub fn default_dir() -> PathBuf {
    boekhouding::default_export_dir()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boekhouding::{add_manual, Manual, INKOMST, UITGAVE_KIND};
    use crate::grootboek::{Line, NewJournal};
    use crate::relaties::RelationInput;

    fn setup() -> (Connection, tempfile::TempDir, Paths, Settings) {
        let conn = crate::db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        let s = Settings {
            company_name: "Atelier <De Vries> & Zn".into(),
            company_vat_id: "NL123456789B01".into(),
            company_kvk: "12345678".into(),
            company_address: "Keizersgracht 12a\n1015 CJ Amsterdam".into(),
            ..Default::default()
        };
        (conn, dir, p, s)
    }

    fn manual(day: &str, kind: &str, desc: &str, gross: Cents, code: &str, cat: &str) -> Manual {
        Manual { day: day.into(), kind: kind.into(), description: desc.into(), gross_cents: gross, vat_code: code.into(), category: cat.into() }
    }

    /// Een vol jaar: beginbalans (vorig jaar), verkoop, inkoopfactuur met betaling, verlegde btw,
    /// memoriaal en een ingediende btw-aangifte.
    fn scenario(conn: &Connection, p: &Paths) {
        add_manual(conn, p, &manual("2025-11-03", INKOMST, "Verkoop vorig jaar", 12_100, HOOG, "Overige inkomsten")).unwrap();
        let open = NewJournal {
            day: "2026-01-01".into(),
            description: "Storting".into(),
            lines: vec![Line { account: "1100".into(), debit_cents: 50_000, credit_cents: 0 }, Line { account: "0510".into(), debit_cents: 0, credit_cents: 50_000 }],
        };
        grootboek::add_journal(conn, p, &open, "memoriaal", None).unwrap();
        add_manual(conn, p, &manual("2026-02-10", INKOMST, "Workshop", 24_200, HOOG, "Overige inkomsten")).unwrap();
        add_manual(conn, p, &manual("2026-02-11", UITGAVE_KIND, "Meta-advertenties", 10_000, VERLEGD, "Advertenties")).unwrap();
        add_manual(conn, p, &manual("2026-02-12", INKOMST, "Ontwerp voor klant in Duitsland", 50_000, VERLEGD, "Overige inkomsten")).unwrap();
        let rel = relaties::create(
            conn,
            p,
            &RelationInput { kind: relaties::LEVERANCIER.into(), name: "Kantoorhuis & Co".into(), iban: "NL20INGB0001234567".into(), vat_id: "DE123456789".into(), address: "Hauptstraße 5\nBerlin".into(), payment_days: 30, ..Default::default() },
        )
        .unwrap();
        let inv = crate::inkoop::create(
            conn,
            p,
            &crate::inkoop::NewPurchase {
                relation_id: rel.id,
                number: "KH-1".into(),
                invoice_date: "2026-03-01".into(),
                due_date: None,
                description: String::new(),
                lines: vec![crate::inkoop::LineInput { description: "Papier".into(), category: "Overige kosten".into(), net_cents: 10_000, vat_code: HOOG.into(), vat_cents: None }],
                attachment: None,
            },
        )
        .unwrap();
        crate::inkoop::mark_paid(conn, p, inv.id, "2026-03-20").unwrap();
        crate::btwaangifte::mark_filed(conn, p, "2026-Q1", NaiveDate::from_ymd_opt(2026, 4, 2).unwrap()).unwrap();
    }

    #[test]
    fn builds_a_complete_balanced_file() {
        let (conn, _d, p, s) = setup();
        scenario(&conn, &p);
        let xml = build(&conn, &s, 2026, NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()).unwrap();
        assert!(xml.contains("<companyName>Atelier &lt;De Vries&gt; &amp; Zn</companyName>"));
        assert!(xml.contains("<streetname>Keizersgracht</streetname>") && xml.contains("<number>12a</number>"));
        assert!(xml.contains("<postalCode>1015 CJ</postalCode>") && xml.contains("<city>Amsterdam</city>"));
        assert!(xml.contains("<taxRegistrationCountry>DE</taxRegistrationCountry>"));
        // Beginbalans: verkoop van 2025 → bank 121 debet, btw 21 credit, resultaat 100 in eigen vermogen
        assert!(xml.contains("<opBalDate>2026-01-01</opBalDate>"));
        assert!(xml.contains("<totalDebit>121.00</totalDebit>"));
        // Dagboeken
        for j in ["<jrnID>KAS</jrnID>", "<jrnID>IK</jrnID>", "<jrnID>BNK</jrnID>", "<jrnID>MEM</jrnID>"] {
            assert!(xml.contains(j), "{j}");
        }
        assert!(!xml.contains("<jrnID>VK</jrnID>"), "lege dagboeken weglaten");
        // Inkoop: crediteurenregel heeft de leverancier
        assert!(xml.contains("<custSupID>R1</custSupID>"));
        assert!(xml.contains("<docRef>KH-1</docRef>"), "factuurnummer van de leverancier als documentnummer");
        assert!(xml.contains("<vatID>hoog</vatID>") && xml.contains("<vatPerc>21.000</vatPerc>"));
        // Totalen kloppen met de regels
        let debit: Cents = grootboek::entries(&conn, "2026-12-31").unwrap().iter().filter(|e| e.day.as_str() >= "2026-01-01").flat_map(|e| e.lines.clone()).map(|l| l.debit_cents).sum();
        assert!(xml.contains(&format!("<totalDebit>{}</totalDebit>", amount(debit))));
        assert!(xml.contains(&format!("<totalCredit>{}</totalCredit>", amount(debit))));
    }

    #[test]
    fn needs_company_name_and_vat_number() {
        let (conn, _d, _p, mut s) = setup();
        s.company_vat_id.clear();
        assert!(build(&conn, &s, 2026, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()).unwrap_err().contains("btw-nummer"));
        s.company_name.clear();
        assert!(build(&conn, &s, 2026, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()).unwrap_err().contains("bedrijfsnaam en btw-nummer"));
    }

    #[test]
    fn addresses() {
        assert_eq!(split_address("Keizersgracht 12a\n1015CJ Amsterdam"), ("Keizersgracht".into(), "12a".into(), "1015 CJ".into(), "Amsterdam".into()));
        assert_eq!(split_address("Postbus 99"), ("Postbus".into(), "99".into(), String::new(), String::new()));
        assert_eq!(split_address(""), (String::new(), String::new(), String::new(), String::new()));
        assert_eq!(cut("  abc  ", 2), "ab");
        assert_eq!(amount(-1_205), "12.05");
    }

    /// De verwijzingen die het XSD zelf niet afdwingt (de keyrefs gebruiken XPath zonder namespace en
    /// raken daardoor niets): elke rekening, relatie, btw-code en periode in de boekingen bestaat, en
    /// elke boeking is in balans.
    #[test]
    fn references_are_consistent() {
        use quick_xml::events::Event;
        let (conn, _d, p, s) = setup();
        scenario(&conn, &p);
        let xml = build(&conn, &s, 2026, NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()).unwrap();
        let mut reader = quick_xml::Reader::from_str(&xml);
        let mut path: Vec<String> = Vec::new();
        let mut found: HashMap<String, Vec<String>> = HashMap::new();
        let (mut d, mut c, mut tp, mut amnt) = (0i64, 0i64, String::new(), 0i64);
        loop {
            match reader.read_event().unwrap() {
                Event::Start(e) => path.push(e.local_name().as_ref().to_string()),
                Event::End(_) => {
                    let name = path.pop().unwrap();
                    if name == "trLine" {
                        if tp == "D" { d += amnt } else { c += amnt }
                    }
                    if name == "transaction" {
                        assert_eq!(d, c, "boeking niet in balans");
                        d = 0;
                        c = 0;
                    }
                }
                Event::Text(t) => {
                    let v = t.as_ref().to_string();
                    let key = path[path.len().saturating_sub(2)..].join("/");
                    if key == "trLine/amntTp" {
                        tp = v.clone();
                    }
                    if key == "trLine/amnt" {
                        amnt = (v.parse::<f64>().unwrap() * 100.0).round() as i64;
                    }
                    found.entry(key).or_default().push(v);
                }
                Event::Eof => break,
                _ => {}
            }
        }
        let set = |k: &str| found.get(k).cloned().unwrap_or_default();
        let subset = |used: &str, known: &str| {
            let known = set(known);
            assert!(!set(used).is_empty(), "{used} komt niet voor");
            for u in set(used) {
                assert!(known.contains(&u), "{used} {u} bestaat niet in {known:?}");
            }
        };
        subset("trLine/accID", "ledgerAccount/accID");
        subset("obLine/accID", "ledgerAccount/accID");
        subset("trLine/custSupID", "customerSupplier/custSupID");
        subset("vat/vatID", "vatCode/vatID");
        subset("vatCode/vatToPayAccID", "ledgerAccount/accID");
        subset("transaction/periodNumber", "period/periodNumber");
        let nrs = set("transaction/nr");
        let unique: std::collections::HashSet<_> = nrs.iter().collect();
        assert_eq!(unique.len(), nrs.len(), "boekingsnummers uniek");
    }

    /// Controle tegen het officiële XSD van XAF 3.2 (als xmllint er is, zoals in ARNET OS en CI).
    #[test]
    fn valid_against_the_official_xsd() {
        if std::process::Command::new("xmllint").arg("--version").output().is_err() {
            eprintln!("xmllint ontbreekt: XSD-controle overgeslagen");
            return;
        }
        let (conn, d, p, s) = setup();
        scenario(&conn, &p);
        let file = export(&conn, &p, &s, 2026, d.path()).unwrap();
        let xsd = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/xaf/XmlAuditfileFinancieel3.2.xsd");
        let out = std::process::Command::new("xmllint").arg("--noout").arg("--schema").arg(&xsd).arg(&file).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        // Ook een leeg jaar (zonder boekingen) is geldig
        let empty = d.path().join("leeg");
        let file = export(&conn, &p, &s, 2030, &empty).unwrap();
        let out = std::process::Command::new("xmllint").arg("--noout").arg("--schema").arg(&xsd).arg(&file).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
}
