//! ARNET Administratie, fase 1 (B35): relaties — klanten en leveranciers met hun gegevens
//! (contactpersoon, adres, KvK, btw-nummer, IBAN, betaaltermijn). Offertes en facturen gebruiken
//! deze gegevens, zodat je ze niet steeds opnieuw intypt. Alles lokaal.
//!
//! Een relatie wordt nooit echt verwijderd, alleen gearchiveerd: facturen en offertes blijven
//! naar haar verwijzen (bewaarplicht).

use crate::db::err;
use crate::store::{append_log, normalize_iban, now, valid_email, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

pub const KLANT: &str = "klant";
pub const LEVERANCIER: &str = "leverancier";
pub const BEIDE: &str = "beide";
pub const KINDS: [&str; 3] = [KLANT, LEVERANCIER, BEIDE];

#[derive(Clone, Debug, Default, Deserialize)]
pub struct RelationInput {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub contact: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub kvk: String,
    #[serde(default)]
    pub vat_id: String,
    #[serde(default)]
    pub iban: String,
    #[serde(default = "default_payment_days")]
    pub payment_days: i64,
    #[serde(default)]
    pub notes: String,
}

fn default_payment_days() -> i64 {
    14
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Relation {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub contact: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub kvk: String,
    pub vat_id: String,
    pub iban: String,
    pub payment_days: i64,
    pub notes: String,
    pub archived: bool,
}

impl Relation {
    pub fn is_customer(&self) -> bool {
        self.kind == KLANT || self.kind == BEIDE
    }
}

/// Landcodes van btw-nummers in de andere EU-landen (Griekenland = EL, Noord-Ierland = XI voor goederen).
pub const EU_VAT_PREFIXES: [&str; 27] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "EL", "ES", "FI", "FR", "HR", "HU", "IE", "IT", "LT", "LU", "LV", "MT", "PL", "PT",
    "RO", "SE", "SI", "SK", "XI",
];

/// Btw-nummer van een ondernemer in een ander EU-land (voor verlegde btw)?
pub fn is_other_eu_vat_id(v: &str) -> bool {
    normalize_vat_id(v).is_some_and(|n| EU_VAT_PREFIXES.contains(&&n[..2]))
}

/// Btw-nummer: twee letters (landcode) en 2 tot 13 tekens, bijv. NL123456789B01 (spaties en
/// punten mogen). Nederlandse nummers worden precies gecontroleerd: NL + 9 cijfers + B + 2 cijfers.
pub fn normalize_vat_id(s: &str) -> Option<String> {
    let v: String = s.chars().filter(|c| !c.is_whitespace() && *c != '.').collect::<String>().to_uppercase();
    if v.len() < 4 || v.len() > 15 || !v[..2].chars().all(|c| c.is_ascii_alphabetic()) || !v[2..].chars().all(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }
    if v.starts_with("NL") {
        let b = v.as_bytes();
        let ok = v.len() == 14 && b[2..11].iter().all(u8::is_ascii_digit) && b[11] == b'B' && b[12..].iter().all(u8::is_ascii_digit);
        return ok.then_some(v);
    }
    Some(v)
}

fn clean(s: &str, max: usize, what: &str) -> Result<String, String> {
    let t = s.trim();
    if t.chars().count() > max {
        return Err(format!("{what} is te lang (max. {max} tekens)"));
    }
    Ok(t.to_string())
}

/// Controleert en normaliseert de invoer (IBAN en btw-nummer zonder spaties, in hoofdletters).
fn validate(r: &RelationInput) -> Result<RelationInput, String> {
    if !KINDS.contains(&r.kind.as_str()) {
        return Err("Kies klant, leverancier of beide".into());
    }
    let name = clean(&r.name, 120, "De naam")?;
    if name.is_empty() {
        return Err("Vul de naam in".into());
    }
    let email = clean(&r.email, 254, "Het e-mailadres")?;
    if !email.is_empty() && !valid_email(&email) {
        return Err("Ongeldig e-mailadres".into());
    }
    let kvk: String = r.kvk.chars().filter(|c| !c.is_whitespace()).collect();
    if !kvk.is_empty() && !(kvk.len() == 8 && kvk.chars().all(|c| c.is_ascii_digit())) {
        return Err("Een KvK-nummer heeft 8 cijfers".into());
    }
    let vat_id = if r.vat_id.trim().is_empty() {
        String::new()
    } else {
        normalize_vat_id(&r.vat_id).ok_or("Ongeldig btw-nummer (bijv. NL123456789B01)")?
    };
    let iban = if r.iban.trim().is_empty() {
        String::new()
    } else {
        normalize_iban(&r.iban).ok_or("Ongeldig IBAN (controlecijfers kloppen niet)")?
    };
    if !(0..=120).contains(&r.payment_days) {
        return Err("De betaaltermijn is 0 tot 120 dagen".into());
    }
    Ok(RelationInput {
        kind: r.kind.clone(),
        name,
        contact: clean(&r.contact, 120, "De contactpersoon")?,
        email,
        phone: clean(&r.phone, 40, "Het telefoonnummer")?,
        address: clean(&r.address, 300, "Het adres")?,
        kvk,
        vat_id,
        iban,
        payment_days: r.payment_days,
        notes: clean(&r.notes, 2000, "De notitie")?,
    })
}

const COLUMNS: &str = "id, kind, name, contact, email, phone, address, kvk, vat_id, iban, payment_days, notes, archived";

fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Relation> {
    Ok(Relation {
        id: r.get(0)?,
        kind: r.get(1)?,
        name: r.get(2)?,
        contact: r.get(3)?,
        email: r.get(4)?,
        phone: r.get(5)?,
        address: r.get(6)?,
        kvk: r.get(7)?,
        vat_id: r.get(8)?,
        iban: r.get(9)?,
        payment_days: r.get(10)?,
        notes: r.get(11)?,
        archived: r.get::<_, i64>(12)? != 0,
    })
}

fn name_taken(conn: &Connection, name: &str, except: i64) -> Result<bool, String> {
    conn.query_row("SELECT COUNT(*) FROM relations WHERE name = ?1 COLLATE NOCASE AND id != ?2", params![name, except], |r| {
        r.get::<_, i64>(0)
    })
    .map(|n| n > 0)
    .map_err(err)
}

pub fn create(conn: &Connection, paths: &Paths, input: &RelationInput) -> Result<Relation, String> {
    let r = validate(input)?;
    if name_taken(conn, &r.name, 0)? {
        return Err(format!("Er is al een relatie met de naam '{}'", r.name));
    }
    conn.execute(
        "INSERT INTO relations (kind, name, contact, email, phone, address, kvk, vat_id, iban, payment_days, notes, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![r.kind, r.name, r.contact, r.email, r.phone, r.address, r.kvk, r.vat_id, r.iban, r.payment_days, r.notes, now()],
    )
    .map_err(err)?;
    let rel = get(conn, conn.last_insert_rowid())?;
    append_log(paths, "gebruiker", "Relatie toegevoegd", &format!("{} ({})", rel.name, rel.kind))?;
    Ok(rel)
}

pub fn update(conn: &Connection, paths: &Paths, id: i64, input: &RelationInput) -> Result<Relation, String> {
    get(conn, id)?;
    let r = validate(input)?;
    if name_taken(conn, &r.name, id)? {
        return Err(format!("Er is al een relatie met de naam '{}'", r.name));
    }
    conn.execute(
        "UPDATE relations SET kind = ?1, name = ?2, contact = ?3, email = ?4, phone = ?5, address = ?6, kvk = ?7, vat_id = ?8, \
         iban = ?9, payment_days = ?10, notes = ?11 WHERE id = ?12",
        params![r.kind, r.name, r.contact, r.email, r.phone, r.address, r.kvk, r.vat_id, r.iban, r.payment_days, r.notes, id],
    )
    .map_err(err)?;
    let rel = get(conn, id)?;
    append_log(paths, "gebruiker", "Relatie gewijzigd", &rel.name)?;
    Ok(rel)
}

/// Archiveren (of terughalen). Gearchiveerde relaties verschijnen niet meer in keuzelijsten.
pub fn set_archived(conn: &Connection, paths: &Paths, id: i64, archived: bool) -> Result<(), String> {
    let rel = get(conn, id)?;
    conn.execute("UPDATE relations SET archived = ?1 WHERE id = ?2", params![archived as i64, id]).map_err(err)?;
    append_log(paths, "gebruiker", if archived { "Relatie gearchiveerd" } else { "Relatie teruggehaald" }, &rel.name)?;
    Ok(())
}

pub fn get(conn: &Connection, id: i64) -> Result<Relation, String> {
    conn.query_row(&format!("SELECT {COLUMNS} FROM relations WHERE id = ?1"), [id], from_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Relatie niet gevonden".to_string())
}

pub fn find_by_name(conn: &Connection, name: &str) -> Result<Option<Relation>, String> {
    conn.query_row(&format!("SELECT {COLUMNS} FROM relations WHERE name = ?1 COLLATE NOCASE"), [name.trim()], from_row)
        .optional()
        .map_err(err)
}

/// Alle relaties op naam, zonder gearchiveerde (tenzij gevraagd).
pub fn list(conn: &Connection, include_archived: bool) -> Result<Vec<Relation>, String> {
    let filter = if include_archived { "" } else { "WHERE archived = 0" };
    let mut stmt = conn.prepare(&format!("SELECT {COLUMNS} FROM relations {filter} ORDER BY name COLLATE NOCASE")).map_err(err)?;
    let rows = stmt.query_map([], from_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Maakt van klanten op bestaande facturen een relatie (als die er nog niet is). Geeft het aantal nieuwe.
pub fn import_from_invoices(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let mut stmt = conn
        .prepare("SELECT customer_name, customer_email, customer_address FROM invoices ORDER BY id DESC")
        .map_err(err)?;
    let customers: Vec<(String, String, String)> =
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut added = 0;
    for (name, email, address) in customers {
        if name.trim().is_empty() || find_by_name(conn, &name)?.is_some() {
            continue;
        }
        let input = RelationInput { kind: KLANT.into(), name, email, address, payment_days: 14, ..Default::default() };
        if create(conn, paths, &input).is_ok() {
            added += 1;
        }
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        (dir, p)
    }

    fn input(name: &str) -> RelationInput {
        RelationInput { kind: KLANT.into(), name: name.into(), payment_days: 14, ..Default::default() }
    }

    #[test]
    fn vat_ids_are_checked() {
        assert_eq!(normalize_vat_id("nl 1234.56.789 b01").as_deref(), Some("NL123456789B01"));
        assert_eq!(normalize_vat_id("BE0123456789").as_deref(), Some("BE0123456789"));
        assert_eq!(normalize_vat_id("NL123456789"), None);
        assert_eq!(normalize_vat_id("NL12345678XB01"), None);
        assert_eq!(normalize_vat_id("123"), None);
    }

    #[test]
    fn creates_and_normalizes_a_relation() {
        let conn = crate::db::open_in_memory().unwrap();
        let (_d, p) = paths();
        let mut i = input("  Van Dijk Advies ");
        i.email = "info@vandijk.nl".into();
        i.kvk = "1234 5678".into();
        i.vat_id = "nl123456789b01".into();
        i.iban = "nl91 abna 0417 1643 00".into();
        i.payment_days = 30;
        let r = create(&conn, &p, &i).unwrap();
        assert_eq!(r.name, "Van Dijk Advies");
        assert_eq!((r.kvk.as_str(), r.vat_id.as_str(), r.iban.as_str()), ("12345678", "NL123456789B01", "NL91ABNA0417164300"));
        assert!(r.is_customer() && !r.archived);
        // Dubbele naam (ook met andere hoofdletters) geweigerd
        assert!(create(&conn, &p, &input("van dijk advies")).unwrap_err().contains("al een relatie"));
    }

    #[test]
    fn refuses_invalid_data() {
        let conn = crate::db::open_in_memory().unwrap();
        let (_d, p) = paths();
        let bad = |f: &dyn Fn(&mut RelationInput)| {
            let mut i = input("X");
            f(&mut i);
            create(&conn, &p, &i).unwrap_err()
        };
        assert!(bad(&|i| i.kind = "vriend".into()).contains("klant"));
        assert!(bad(&|i| i.name = " ".into()).contains("naam"));
        assert!(bad(&|i| i.email = "geen-email".into()).contains("e-mail"));
        assert!(bad(&|i| i.kvk = "123".into()).contains("KvK"));
        assert!(bad(&|i| i.vat_id = "NL123".into()).contains("btw"));
        assert!(bad(&|i| i.iban = "NL00ABNA0417164300".into()).contains("IBAN"));
        assert!(bad(&|i| i.payment_days = 365).contains("betaaltermijn"));
    }

    #[test]
    fn update_archive_and_list() {
        let conn = crate::db::open_in_memory().unwrap();
        let (_d, p) = paths();
        let a = create(&conn, &p, &input("Bakkerij")).unwrap();
        let b = create(&conn, &p, &input("Aannemer")).unwrap();
        let mut i = input("Aannemer Kok");
        i.kind = LEVERANCIER.into();
        let b2 = update(&conn, &p, b.id, &i).unwrap();
        assert_eq!((b2.name.as_str(), b2.is_customer()), ("Aannemer Kok", false));
        assert!(update(&conn, &p, b.id, &input("bakkerij")).is_err());
        assert_eq!(list(&conn, false).unwrap().iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["Aannemer Kok", "Bakkerij"]);
        set_archived(&conn, &p, a.id, true).unwrap();
        assert_eq!(list(&conn, false).unwrap().len(), 1);
        assert_eq!(list(&conn, true).unwrap().len(), 2);
        assert_eq!(find_by_name(&conn, "BAKKERIJ").unwrap().unwrap().id, a.id);
    }

    #[test]
    fn imports_customers_from_existing_invoices() {
        let conn = crate::db::open_in_memory().unwrap();
        let (_d, p) = paths();
        let line = crate::facturatie::Line { description: "Werk".into(), quantity: 1, unit_cents: 10_000, vat_code: "hoog".into() };
        for (name, email) in [("Molen", "a@molen.nl"), ("Molen", "a@molen.nl"), ("Jansen", "j@jansen.nl")] {
            let inv = crate::facturatie::NewInvoice { customer_vat_id: String::new(),
                customer_name: name.into(),
                customer_email: email.into(),
                customer_address: "Dorpsstraat 1".into(),
                notes: String::new(),
                lines: vec![line.clone()],
            };
            crate::facturatie::create_concept(&conn, &p, &inv).unwrap();
        }
        create(&conn, &p, &input("Jansen")).unwrap();
        assert_eq!(import_from_invoices(&conn, &p).unwrap(), 1);
        let molen = find_by_name(&conn, "Molen").unwrap().unwrap();
        assert_eq!((molen.email.as_str(), molen.address.as_str()), ("a@molen.nl", "Dorpsstraat 1"));
        assert_eq!(import_from_invoices(&conn, &p).unwrap(), 0);
    }
}
