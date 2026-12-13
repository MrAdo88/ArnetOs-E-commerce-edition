//! ARNET Administratie, fase 2 (B36): bankafschriften inlezen en betalingen koppelen aan facturen.
//!
//! Formaten: **CAMT.053** (XML, de Europese standaard; ING, Rabobank, ABN AMRO, bunq, Knab en
//! Triodos bieden het aan), de **CSV van ING** en de **CSV van Rabobank**. Er is geen verbinding met
//! de bank: je downloadt het afschrift zelf in je bankapp en leest het hier in. ARNET kan dus nooit
//! geld overmaken.
//!
//! Elke transactie krijgt een sleutel (hash van de gegevens), zodat hetzelfde afschrift twee keer
//! inlezen niets dubbel zet. Een binnenkomende betaling met precies het factuurbedrag én het
//! factuurnummer in de omschrijving wordt automatisch gekoppeld (factuur → betaald); bij alleen
//! hetzelfde bedrag doet ARNET een voorstel dat je zelf bevestigt.

use crate::boekhouding::{self, Manual, INKOMST, UITGAVE_KIND};
use crate::db::{err, euro, Cents};
use crate::facturatie::{self, Invoice, BETAALD, VERSTUURD};
use crate::inkoop;
use crate::store::{append_log, normalize_iban, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Eén transactie zoals hij uit een afschrift komt.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parsed {
    pub account: String,
    /// JJJJ-MM-DD
    pub day: String,
    /// Positief = bij, negatief = af
    pub amount_cents: Cents,
    pub counterparty: String,
    pub counterparty_iban: String,
    pub description: String,
    /// Betalingskenmerk of end-to-end-referentie
    pub reference: String,
    /// Saldo na deze transactie, als het afschrift dat geeft
    pub balance_after: Option<Cents>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Statement {
    /// camt053 | ing-csv | rabo-csv
    pub format: &'static str,
    pub transactions: Vec<Parsed>,
    /// Eindsaldo per rekening (CAMT): (rekening, dag, saldo)
    pub closing: Vec<(String, String, Cents)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BankTx {
    pub id: i64,
    pub account: String,
    pub day: String,
    pub amount_cents: Cents,
    pub counterparty: String,
    pub counterparty_iban: String,
    pub description: String,
    pub reference: String,
    pub source: String,
    pub invoice_id: Option<i64>,
    pub invoice_number: Option<String>,
    /// Gekoppelde inkoopfactuur (afschrijving)
    pub purchase_id: Option<i64>,
    /// "Leverancier factuurnummer"
    pub purchase_label: Option<String>,
    /// In het kasboek geboekt
    pub booked: bool,
}

impl BankTx {
    /// Gekoppeld aan een (inkoop)factuur of geboekt: vraagt geen aandacht meer.
    pub fn done(&self) -> bool {
        self.invoice_id.is_some() || self.purchase_id.is_some() || self.booked
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ImportReport {
    pub format: String,
    pub read: usize,
    pub new: usize,
    pub duplicates: usize,
    /// Automatisch gekoppeld: (factuurnummer, bedrag)
    pub matched: Vec<(String, Cents)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Account {
    pub iban: String,
    pub balance_cents: Option<Cents>,
    pub balance_day: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Summary {
    pub accounts: Vec<Account>,
    /// Binnenkomende betalingen zonder factuur en niet geboekt
    pub open_in: usize,
    /// Afschrijvingen die nog niet geboekt zijn
    pub open_out: usize,
    pub last_day: Option<String>,
}

// ---------------------------------------------------------------- inlezen

/// Bedrag "1.234,56", "-12,50", "+3,00" of "12.50" → centen.
pub fn parse_amount(s: &str) -> Option<Cents> {
    let t = s.trim().replace(['€', ' '], "");
    let (neg, t) = match t.strip_prefix('-') {
        Some(r) => (true, r.to_string()),
        None => (false, t.trim_start_matches('+').to_string()),
    };
    // Laatste komma of punt met 1-2 cijfers erna is het decimaalteken
    let (whole, frac) = match t.rfind([',', '.']) {
        Some(i) if (1..=2).contains(&(t.len() - i - 1)) => (t[..i].replace(['.', ','], ""), t[i + 1..].to_string()),
        _ => (t.replace(['.', ','], ""), String::new()),
    };
    if whole.is_empty() && frac.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let cents = whole.parse::<i64>().unwrap_or(0) * 100 + format!("{frac:0<2}").parse::<i64>().ok()?;
    Some(if neg { -cents } else { cents })
}

/// "20261022", "2026-10-22" of "22-10-2026" → "2026-10-22".
fn parse_day(s: &str) -> Option<String> {
    let t = s.trim();
    let d = if t.len() == 8 && t.chars().all(|c| c.is_ascii_digit()) {
        chrono::NaiveDate::parse_from_str(t, "%Y%m%d").ok()
    } else if t.len() >= 10 && t.as_bytes()[4] == b'-' {
        chrono::NaiveDate::parse_from_str(&t[..10], "%Y-%m-%d").ok()
    } else {
        chrono::NaiveDate::parse_from_str(t, "%d-%m-%Y").ok()
    };
    d.map(|d| d.format("%Y-%m-%d").to_string())
}

/// UTF-8, of anders Latin-1 (oude Rabobank-exports).
fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

/// Eenvoudige CSV-lezer (aanhalingstekens, "" binnen een veld, regeleinden in een veld).
fn csv_rows(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' {
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut field));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            if row.iter().any(|f| !f.trim().is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            field.push(c);
        }
    }
    row.push(field);
    if row.iter().any(|f| !f.trim().is_empty()) {
        rows.push(row);
    }
    rows
}

fn col(header: &[String], names: &[&str]) -> Option<usize> {
    header.iter().position(|h| names.iter().any(|n| h.trim().eq_ignore_ascii_case(n)))
}

fn clean_iban(s: &str) -> String {
    normalize_iban(s).unwrap_or_else(|| s.trim().to_uppercase())
}

/// ING: "Datum","Naam / Omschrijving","Rekening","Tegenrekening","Code","Af Bij","Bedrag (EUR)",
/// "Mutatiesoort","Mededelingen"[,"Saldo na mutatie","Tag"]; puntkomma of komma.
fn parse_ing(rows: &[Vec<String>]) -> Result<Vec<Parsed>, String> {
    let h = &rows[0];
    let need = |names: &[&str]| col(h, names).ok_or_else(|| format!("Kolom '{}' ontbreekt in de ING-export", names[0]));
    let (c_day, c_name, c_acc, c_cp, c_sign, c_amt) = (
        need(&["Datum"])?,
        need(&["Naam / Omschrijving"])?,
        need(&["Rekening"])?,
        need(&["Tegenrekening"])?,
        need(&["Af Bij"])?,
        need(&["Bedrag (EUR)"])?,
    );
    let c_msg = col(h, &["Mededelingen"]);
    let c_bal = col(h, &["Saldo na mutatie"]);
    let mut out = Vec::new();
    for (i, r) in rows.iter().enumerate().skip(1) {
        let get = |c: usize| r.get(c).map(|s| s.trim().to_string()).unwrap_or_default();
        let day = parse_day(&get(c_day)).ok_or_else(|| format!("Regel {}: onbekende datum '{}'", i + 1, get(c_day)))?;
        let amount = parse_amount(&get(c_amt)).ok_or_else(|| format!("Regel {}: onbekend bedrag '{}'", i + 1, get(c_amt)))?;
        let sign = if get(c_sign).eq_ignore_ascii_case("af") { -1 } else { 1 };
        let msg = c_msg.map(get).unwrap_or_default();
        out.push(Parsed {
            account: clean_iban(&get(c_acc)),
            day,
            amount_cents: sign * amount.abs(),
            counterparty: get(c_name),
            counterparty_iban: clean_iban(&get(c_cp)),
            reference: kenmerk(&msg),
            description: msg,
            balance_after: c_bal.and_then(|c| parse_amount(&get(c))),
        });
    }
    Ok(out)
}

/// Rabobank: "IBAN/BBAN","Munt",…,"Datum",…,"Bedrag","Saldo na trn","Tegenrekening IBAN/BBAN",
/// "Naam tegenpartij",…,"Betalingskenmerk","Omschrijving-1","Omschrijving-2","Omschrijving-3",…
fn parse_rabo(rows: &[Vec<String>]) -> Result<Vec<Parsed>, String> {
    let h = &rows[0];
    let need = |names: &[&str]| col(h, names).ok_or_else(|| format!("Kolom '{}' ontbreekt in de Rabobank-export", names[0]));
    let (c_acc, c_day, c_amt) = (need(&["IBAN/BBAN"])?, need(&["Datum"])?, need(&["Bedrag"])?);
    let c_cp = col(h, &["Tegenrekening IBAN/BBAN"]);
    let c_name = col(h, &["Naam tegenpartij"]);
    let c_bal = col(h, &["Saldo na trn"]);
    let c_ref = col(h, &["Betalingskenmerk"]);
    let c_desc: Vec<usize> = ["Omschrijving-1", "Omschrijving-2", "Omschrijving-3"].iter().filter_map(|n| col(h, &[n])).collect();
    let mut out = Vec::new();
    for (i, r) in rows.iter().enumerate().skip(1) {
        let get = |c: usize| r.get(c).map(|s| s.trim().to_string()).unwrap_or_default();
        let day = parse_day(&get(c_day)).ok_or_else(|| format!("Regel {}: onbekende datum '{}'", i + 1, get(c_day)))?;
        let amount = parse_amount(&get(c_amt)).ok_or_else(|| format!("Regel {}: onbekend bedrag '{}'", i + 1, get(c_amt)))?;
        let description = c_desc.iter().map(|&c| get(c)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
        let reference = c_ref.map(get).filter(|s| !s.is_empty()).unwrap_or_else(|| kenmerk(&description));
        out.push(Parsed {
            account: clean_iban(&get(c_acc)),
            day,
            amount_cents: amount,
            counterparty: c_name.map(get).unwrap_or_default(),
            counterparty_iban: c_cp.map(|c| clean_iban(&get(c))).unwrap_or_default(),
            description,
            reference,
            balance_after: c_bal.and_then(|c| parse_amount(&get(c))),
        });
    }
    Ok(out)
}

/// Betalingskenmerk uit een ING-omschrijving ("Kenmerk: 1234567890123456").
fn kenmerk(text: &str) -> String {
    for key in ["Kenmerk:", "Betalingskenm.:", "Betalingskenmerk:"] {
        if let Some(i) = text.find(key) {
            return text[i + key.len()..].split_whitespace().next().unwrap_or("").to_string();
        }
    }
    String::new()
}

/// CAMT.053 (ISO 20022). Leest per Stmt de rekening, het eindsaldo (CLBD) en de geboekte posten.
fn parse_camt(text: &str) -> Result<Statement, String> {
    use quick_xml::events::Event;
    use quick_xml::Reader;
    let mut reader = Reader::from_str(text);
    let mut path: Vec<String> = Vec::new();
    let mut st = Statement { format: "camt053", ..Default::default() };
    let mut account = String::new();
    // Saldo in opbouw
    let (mut bal_code, mut bal_amt, mut bal_sign, mut bal_day) = (String::new(), None::<Cents>, String::new(), String::new());
    // Post in opbouw
    let mut cur: Option<Parsed> = None;
    let mut sign = String::new();
    let mut status = String::new();
    let mut ustrd: Vec<String> = Vec::new();
    let mut addtl = String::new();
    let mut seen_root = false;
    // Tekst van het huidige element (tekst en entiteiten als &amp; komen in losse stukken)
    let mut buf = String::new();
    loop {
        match reader.read_event().map_err(|e| format!("Geen geldig CAMT-bestand: {e}"))? {
            Event::Start(e) => {
                let name = e.local_name().as_ref().to_string();
                if name == "BkToCstmrStmt" {
                    seen_root = true;
                }
                match name.as_str() {
                    "Ntry" => {
                        cur = Some(Parsed { account: account.clone(), ..Default::default() });
                        sign.clear();
                        status.clear();
                        ustrd.clear();
                        addtl.clear();
                    }
                    "Bal" => {
                        bal_code.clear();
                        bal_amt = None;
                        bal_sign.clear();
                        bal_day.clear();
                    }
                    _ => {}
                }
                path.push(name);
                buf.clear();
            }
            Event::Text(t) => buf.push_str(t.as_ref()),
            Event::CData(t) => buf.push_str(&t.into_inner()),
            Event::GeneralRef(r) => {
                if let Ok(Some(c)) = r.resolve_char_ref() {
                    buf.push(c);
                } else {
                    buf.push_str(match r.as_ref() {
                        "amp" => "&",
                        "lt" => "<",
                        "gt" => ">",
                        "quot" => "\"",
                        "apos" => "'",
                        _ => "",
                    });
                }
            }
            Event::End(_) => {
                let v = std::mem::take(&mut buf).trim().to_string();
                if !v.is_empty() {
                    let has = |suffix: &[&str]| path.len() >= suffix.len() && path[path.len() - suffix.len()..].iter().zip(suffix).all(|(a, b)| a == b);
                    let in_ntry = path.iter().any(|p| p == "Ntry");
                    let in_bal = path.iter().any(|p| p == "Bal");
                    if !in_ntry && !in_bal && has(&["Acct", "Id", "IBAN"]) {
                        account = clean_iban(&v);
                    } else if in_bal {
                        if has(&["Cd"]) && path.iter().any(|p| p == "Tp") {
                            bal_code = v;
                        } else if has(&["Bal", "Amt"]) {
                            bal_amt = parse_amount(&v);
                        } else if has(&["Bal", "CdtDbtInd"]) {
                            bal_sign = v;
                        } else if has(&["Dt", "Dt"]) || has(&["Dt", "DtTm"]) {
                            bal_day = parse_day(&v).unwrap_or_default();
                        }
                    } else if let Some(p) = cur.as_mut() {
                        let in_tx = path.iter().any(|p| p == "TxDtls");
                        if has(&["Ntry", "Amt"]) {
                            p.amount_cents = parse_amount(&v).ok_or_else(|| format!("Onbekend bedrag '{v}'"))?;
                        } else if has(&["Ntry", "CdtDbtInd"]) {
                            sign = v;
                        } else if has(&["Ntry", "Sts"]) || has(&["Sts", "Cd"]) {
                            status = v;
                        } else if (has(&["BookgDt", "Dt"]) || has(&["BookgDt", "DtTm"]) || has(&["ValDt", "Dt"]) || has(&["ValDt", "DtTm"]))
                            && p.day.is_empty()
                        {
                            // Boekdatum, of anders de valutadatum
                            p.day = parse_day(&v).unwrap_or_default();
                        } else if has(&["Ntry", "AddtlNtryInf"]) {
                            addtl = v;
                        } else if in_tx {
                            // Tegenpartij: bij bij-boekingen de betaler (Dbtr), bij af-boekingen de ontvanger (Cdtr)
                            let party = if sign == "DBIT" { "Cdtr" } else { "Dbtr" };
                            let acct = format!("{party}Acct");
                            if has(&["Nm"]) && path.iter().any(|x| x == party) && p.counterparty.is_empty() {
                                p.counterparty = v;
                            } else if has(&["IBAN"]) && path.contains(&acct) && p.counterparty_iban.is_empty() {
                                p.counterparty_iban = clean_iban(&v);
                            } else if has(&["RmtInf", "Ustrd"]) {
                                ustrd.push(v);
                            } else if has(&["CdtrRefInf", "Ref"])
                                || (has(&["Refs", "EndToEndId"]) && p.reference.is_empty() && v != "NOTPROVIDED")
                            {
                                p.reference = v;
                            }
                        }
                    }
                }
                let name = path.pop().unwrap_or_default();
                match name.as_str() {
                    "Ntry" => {
                        if let Some(mut p) = cur.take() {
                            // Alleen geboekte posten (geen "PDNG" = nog niet verwerkt)
                            if status.is_empty() || status == "BOOK" {
                                if sign == "DBIT" {
                                    p.amount_cents = -p.amount_cents.abs();
                                }
                                let text = if ustrd.is_empty() { addtl.clone() } else { ustrd.join(" ") };
                                p.description = text.split_whitespace().collect::<Vec<_>>().join(" ");
                                st.transactions.push(p);
                            }
                        }
                    }
                    "Bal" if bal_code == "CLBD" => {
                        if let Some(a) = bal_amt {
                            let a = if bal_sign == "DBIT" { -a } else { a };
                            st.closing.push((account.clone(), bal_day.clone(), a));
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !seen_root {
        return Err("Dit XML-bestand is geen bankafschrift (CAMT.053)".into());
    }
    if let Some(bad) = st.transactions.iter().find(|t| t.day.is_empty()) {
        return Err(format!("Post zonder boekdatum ({})", euro(bad.amount_cents)));
    }
    Ok(st)
}

/// Herkent het formaat en leest het afschrift.
pub fn parse(bytes: &[u8]) -> Result<Statement, String> {
    let text = decode(bytes);
    let trimmed = text.trim_start();
    if trimmed.starts_with('<') {
        return parse_camt(trimmed);
    }
    let first = trimmed.lines().next().unwrap_or("");
    let sep = if first.matches(';').count() > first.matches(',').count() { ';' } else { ',' };
    let rows = csv_rows(trimmed, sep);
    if rows.len() < 2 {
        return Err("Het bestand bevat geen transacties".into());
    }
    let header = rows[0].join("|").to_lowercase();
    if header.contains("af bij") && header.contains("naam / omschrijving") {
        Ok(Statement { format: "ing-csv", transactions: parse_ing(&rows)?, closing: Vec::new() })
    } else if header.contains("iban/bban") && header.contains("volgnr") {
        Ok(Statement { format: "rabo-csv", transactions: parse_rabo(&rows)?, closing: Vec::new() })
    } else {
        Err("Onbekend formaat. Download het afschrift als CAMT.053 (XML), of als CSV van ING of Rabobank".into())
    }
}

// ---------------------------------------------------------------- opslaan en koppelen

fn key_of(p: &Parsed, occurrence: usize) -> String {
    let raw = format!(
        "{}|{}|{}|{}|{}|{}|{}",
        p.account, p.day, p.amount_cents, p.counterparty_iban, p.reference, p.description, occurrence
    );
    let hash = Sha256::digest(raw.as_bytes());
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Factuurnummer in een tekst, ook met andere scheidingstekens ("2026 0041", "20260041").
fn mentions(text: &str, number: &str) -> bool {
    let norm = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
    let n = norm(number);
    !n.is_empty() && norm(text).contains(&n)
}

fn open_invoices(conn: &Connection) -> Result<Vec<Invoice>, String> {
    Ok(facturatie::list(conn, 1000)?.into_iter().filter(|i| i.status == VERSTUURD).collect())
}

/// Leest een afschrift in: nieuwe transacties opslaan, saldo bijwerken, zeker herkende betalingen koppelen.
pub fn import(conn: &Connection, paths: &Paths, bytes: &[u8]) -> Result<ImportReport, String> {
    let st = parse(bytes)?;
    let read = st.transactions.len();
    let mut new = 0;
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let tx = conn.unchecked_transaction().map_err(err)?;
    let imported = now();
    for p in &st.transactions {
        let base = key_of(p, 0);
        let n = seen.entry(base).or_insert(0);
        let key = key_of(p, *n);
        *n += 1;
        new += tx
            .execute(
                "INSERT OR IGNORE INTO bank_transactions (key, account, day, amount_cents, counterparty, counterparty_iban, description, reference, source, imported_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![key, p.account, p.day, p.amount_cents, p.counterparty, p.counterparty_iban, p.description, p.reference, st.format, imported],
            )
            .map_err(err)?;
    }
    // Saldo: eindsaldo uit CAMT, anders het saldo na de laatste transactie (CSV)
    let mut balances = st.closing.clone();
    for acct in st.transactions.iter().map(|t| t.account.clone()).collect::<std::collections::BTreeSet<_>>() {
        if balances.iter().any(|b| b.0 == acct) {
            continue;
        }
        if let Some(last) = st.transactions.iter().filter(|t| t.account == acct && t.balance_after.is_some()).max_by(|a, b| a.day.cmp(&b.day)) {
            balances.push((acct, last.day.clone(), last.balance_after.unwrap_or_default()));
        }
    }
    for acct in st.transactions.iter().map(|t| t.account.clone()).collect::<std::collections::BTreeSet<_>>() {
        tx.execute("INSERT OR IGNORE INTO bank_accounts (iban, updated_at) VALUES (?1, ?2)", params![acct, imported]).map_err(err)?;
    }
    for (acct, day, cents) in balances {
        // Alleen bijwerken als dit saldo nieuwer is dan wat er al staat
        tx.execute(
            "INSERT INTO bank_accounts (iban, balance_cents, balance_day, updated_at) VALUES (?1, ?2, ?3, ?4) \
             ON CONFLICT (iban) DO UPDATE SET balance_cents = excluded.balance_cents, balance_day = excluded.balance_day, updated_at = excluded.updated_at \
             WHERE bank_accounts.balance_day IS NULL OR bank_accounts.balance_day <= excluded.balance_day",
            params![acct, cents, day, imported],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    let matched = auto_match(conn, paths)?;
    append_log(paths, "gebruiker", "Bankafschrift ingelezen", &format!("{}: {read} transacties, {new} nieuw, {} factuur/facturen gekoppeld", st.format, matched.len()))?;
    Ok(ImportReport { format: st.format.into(), read, new, duplicates: read - new, matched })
}

/// Zelfde als `import`, met het bestand als base64 (zo komt het uit de interface). Max. 20 MB.
pub fn import_base64(conn: &Connection, paths: &Paths, data: &str) -> Result<ImportReport, String> {
    use base64::Engine;
    if data.len() > 28_000_000 {
        return Err("Het bestand is te groot (max. 20 MB)".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(|_| "Het bestand kon niet gelezen worden".to_string())?;
    import(conn, paths, &bytes)
}

/// Koppelt binnenkomende betalingen met precies het factuurbedrag én het factuurnummer in de omschrijving.
pub fn auto_match(conn: &Connection, paths: &Paths) -> Result<Vec<(String, Cents)>, String> {
    let mut matched = Vec::new();
    let mut invoices = open_invoices(conn)?;
    for t in list(conn, false)?.into_iter().filter(|t| t.amount_cents > 0) {
        let text = format!("{} {}", t.description, t.reference);
        let hits: Vec<usize> = invoices
            .iter()
            .enumerate()
            .filter(|(_, i)| i.totals.total_cents == t.amount_cents && i.number.as_deref().is_some_and(|n| mentions(&text, n)))
            .map(|(k, _)| k)
            .collect();
        if hits.len() == 1 {
            let inv = invoices.remove(hits[0]);
            link(conn, paths, t.id, inv.id)?;
            matched.push((inv.number.unwrap_or_default(), t.amount_cents));
        }
    }
    // Afschrijvingen: inkoopfactuur met precies dat bedrag én het factuurnummer in de omschrijving
    let mut purchases = inkoop::list(conn, true)?;
    for t in list(conn, false)?.into_iter().filter(|t| t.amount_cents < 0) {
        let text = format!("{} {}", t.description, t.reference);
        let hits: Vec<usize> = purchases
            .iter()
            .enumerate()
            .filter(|(_, p)| p.total_cents == -t.amount_cents && mentions(&text, &p.number))
            .map(|(k, _)| k)
            .collect();
        if hits.len() == 1 {
            let p = purchases.remove(hits[0]);
            link_purchase(conn, paths, t.id, p.id)?;
            matched.push((format!("{} {}", p.supplier, p.number), t.amount_cents));
        }
    }
    Ok(matched)
}

/// Inkoopfacturen die bij een afschrijving kunnen horen: open en hetzelfde bedrag; eerst die met
/// het nummer in de omschrijving, dan het IBAN of de naam van de leverancier.
pub fn purchase_suggestions(conn: &Connection, id: i64) -> Result<Vec<inkoop::Purchase>, String> {
    let t = get(conn, id)?;
    if t.amount_cents >= 0 || t.done() {
        return Ok(Vec::new());
    }
    let text = format!("{} {}", t.description, t.reference);
    let cp = t.counterparty.to_lowercase();
    let score = |p: &inkoop::Purchase| -> i64 {
        let mut s = 0;
        if mentions(&text, &p.number) {
            s += 10;
        }
        if !p.supplier_iban.is_empty() && p.supplier_iban == t.counterparty_iban {
            s += 6;
        }
        if p.supplier.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| w.len() > 2 && cp.contains(w)) {
            s += 5;
        }
        s
    };
    let mut hits: Vec<inkoop::Purchase> = inkoop::list(conn, true)?.into_iter().filter(|p| p.total_cents == -t.amount_cents).collect();
    hits.sort_by_key(|p| -score(p));
    Ok(hits)
}

/// Koppelt een afschrijving aan een inkoopfactuur: die gaat op betaald op de boekdatum.
pub fn link_purchase(conn: &Connection, paths: &Paths, id: i64, purchase_id: i64) -> Result<(), String> {
    let t = get(conn, id)?;
    if t.done() {
        return Err("Deze transactie is al gekoppeld of geboekt".into());
    }
    if t.amount_cents >= 0 {
        return Err("Alleen een afschrijving kan bij een inkoopfactuur horen".into());
    }
    let p = inkoop::get(conn, purchase_id)?;
    if p.total_cents != -t.amount_cents {
        return Err(format!(
            "Het bedrag ({}) is niet gelijk aan de inkoopfactuur ({}). Deelbetalingen koppelt ARNET nog niet",
            euro(-t.amount_cents),
            euro(p.total_cents)
        ));
    }
    inkoop::mark_paid(conn, paths, purchase_id, &t.day)?;
    conn.execute("UPDATE bank_transactions SET purchase_id = ?1 WHERE id = ?2", params![purchase_id, id]).map_err(err)?;
    append_log(paths, "gebruiker", "Betaling gekoppeld", &format!("{} {} → inkoopfactuur {} {}", t.day, euro(t.amount_cents), p.supplier, p.number))
}

const SELECT: &str = "SELECT t.id, t.account, t.day, t.amount_cents, t.counterparty, t.counterparty_iban, t.description, t.reference, t.source, \
     (SELECT i.id FROM invoices i WHERE i.id = t.invoice_id), (SELECT i.number FROM invoices i WHERE i.id = t.invoice_id), \
     (EXISTS (SELECT 1 FROM transactions b WHERE b.source_ref = 'bank:' || t.key) \
      OR EXISTS (SELECT 1 FROM journal j WHERE j.source_ref = 'bank:' || t.key)), \
     (SELECT p.id FROM purchase_invoices p WHERE p.id = t.purchase_id), \
     (SELECT r.name || ' ' || p.number FROM purchase_invoices p JOIN relations r ON r.id = p.relation_id WHERE p.id = t.purchase_id) \
     FROM bank_transactions t";

fn from_row(r: &rusqlite::Row) -> rusqlite::Result<BankTx> {
    Ok(BankTx {
        id: r.get(0)?,
        account: r.get(1)?,
        day: r.get(2)?,
        amount_cents: r.get(3)?,
        counterparty: r.get(4)?,
        counterparty_iban: r.get(5)?,
        description: r.get(6)?,
        reference: r.get(7)?,
        source: r.get(8)?,
        invoice_id: r.get(9)?,
        invoice_number: r.get(10)?,
        booked: r.get(11)?,
        purchase_id: r.get(12)?,
        purchase_label: r.get(13)?,
    })
}

/// Transacties, nieuwste eerst; `all = false` geeft alleen wat nog aandacht nodig heeft.
pub fn list(conn: &Connection, all: bool) -> Result<Vec<BankTx>, String> {
    let mut stmt = conn.prepare(&format!("{SELECT} ORDER BY t.day DESC, t.id DESC")).map_err(err)?;
    let rows: Vec<BankTx> = stmt.query_map([], from_row).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    Ok(if all { rows } else { rows.into_iter().filter(|t| !t.done()).collect() })
}

pub fn get(conn: &Connection, id: i64) -> Result<BankTx, String> {
    conn.query_row(&format!("{SELECT} WHERE t.id = ?1"), [id], from_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Banktransactie niet gevonden".to_string())
}

/// Facturen die bij een binnenkomende betaling kunnen horen: openstaand en hetzelfde bedrag;
/// eerst die met het nummer in de omschrijving, dan die met een gelijkende naam.
pub fn suggestions(conn: &Connection, id: i64) -> Result<Vec<Invoice>, String> {
    let t = get(conn, id)?;
    if t.amount_cents <= 0 || t.invoice_id.is_some() {
        return Ok(Vec::new());
    }
    let text = format!("{} {}", t.description, t.reference);
    let words = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2).map(str::to_string).collect::<Vec<_>>();
    let cp = words(&t.counterparty);
    let score = |i: &Invoice| -> i64 {
        let mut s = 0;
        if i.number.as_deref().is_some_and(|n| mentions(&text, n)) {
            s += 10;
        }
        if words(&i.customer_name).iter().any(|w| cp.contains(w)) {
            s += 5;
        }
        s
    };
    let mut hits: Vec<Invoice> = open_invoices(conn)?.into_iter().filter(|i| i.totals.total_cents == t.amount_cents).collect();
    hits.sort_by_key(|i| -score(i));
    Ok(hits)
}

/// Koppelt een betaling aan een factuur: de factuur gaat op betaald (stopt de herinneringen).
pub fn link(conn: &Connection, paths: &Paths, id: i64, invoice_id: i64) -> Result<(), String> {
    let t = get(conn, id)?;
    if t.done() {
        return Err("Deze transactie is al gekoppeld of geboekt".into());
    }
    let inv = facturatie::get(conn, invoice_id)?;
    if inv.status != VERSTUURD {
        return Err("Alleen een verstuurde, nog niet betaalde factuur kan gekoppeld worden".into());
    }
    if t.amount_cents != inv.totals.total_cents {
        return Err(format!(
            "Het bedrag ({}) is niet gelijk aan de factuur ({}). Deelbetalingen koppelt ARNET nog niet",
            euro(t.amount_cents),
            euro(inv.totals.total_cents)
        ));
    }
    // Betaaldatum = boekdatum op het afschrift (niet het moment van koppelen), zodat grootboek en bank aansluiten
    facturatie::mark_paid_at(conn, paths, invoice_id, &format!("{}T12:00:00Z", t.day))?;
    conn.execute("UPDATE bank_transactions SET invoice_id = ?1 WHERE id = ?2", params![invoice_id, id]).map_err(err)?;
    append_log(paths, "gebruiker", "Betaling gekoppeld", &format!("{} {} → factuur {}", t.day, euro(t.amount_cents), inv.number.unwrap_or_default()))
}

/// Koppeling ongedaan maken: de factuur staat weer open.
pub fn unlink(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let t = get(conn, id)?;
    if let Some(pid) = t.purchase_id {
        inkoop::mark_unpaid(conn, paths, pid)?;
        return append_log(paths, "gebruiker", "Koppeling betaling verwijderd", &format!("{} {}", t.day, euro(t.amount_cents)));
    }
    let invoice_id = t.invoice_id.ok_or("Deze transactie is niet gekoppeld")?;
    if facturatie::get(conn, invoice_id)?.status == BETAALD {
        facturatie::reopen_paid(conn, paths, invoice_id)?;
    }
    conn.execute("UPDATE bank_transactions SET invoice_id = NULL WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Koppeling betaling verwijderd", &format!("{} {}", t.day, euro(t.amount_cents)))
}

/// Een transactie zonder factuur in het kasboek boeken (bijv. bankkosten of een leverancier).
pub fn book(conn: &Connection, paths: &Paths, id: i64, vat_code: &str, category: &str, description: &str) -> Result<(), String> {
    let t = get(conn, id)?;
    if t.invoice_id.is_some() || t.purchase_id.is_some() {
        return Err("Deze betaling hoort bij een factuur; die is al geboekt".into());
    }
    if t.booked {
        return Err("Deze transactie is al geboekt".into());
    }
    let key: String = conn.query_row("SELECT key FROM bank_transactions WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
    let text = if description.trim().is_empty() {
        let d = format!("{} {}", t.counterparty, t.description);
        d.trim().chars().take(200).collect()
    } else {
        description.trim().to_string()
    };
    let m = Manual {
        day: t.day.clone(),
        kind: if t.amount_cents > 0 { INKOMST } else { UITGAVE_KIND }.into(),
        description: text,
        gross_cents: t.amount_cents.abs(),
        vat_code: vat_code.into(),
        category: category.into(),
    };
    if !boekhouding::add_with_source(conn, paths, &m, "bank", Some(&format!("bank:{key}")))? {
        return Err("Deze transactie is al geboekt".into());
    }
    Ok(())
}

/// Een transactie rechtstreeks op een grootboekrekening boeken (bijv. btw-betaling, privé-opname,
/// lening): Bank tegenover die rekening, als memoriaalboeking die nooit dubbel kan.
pub fn book_to_account(conn: &Connection, paths: &Paths, id: i64, account: &str, description: &str) -> Result<(), String> {
    use crate::grootboek::{self, Line, NewJournal, BANK};
    let t = get(conn, id)?;
    if t.done() {
        return Err("Deze transactie is al verwerkt".into());
    }
    if account == BANK {
        return Err("Kies een andere rekening dan Bank".into());
    }
    let key: String = conn.query_row("SELECT key FROM bank_transactions WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
    let amount = t.amount_cents.abs();
    let (bank, other) = if t.amount_cents > 0 {
        (Line { account: BANK.into(), debit_cents: amount, credit_cents: 0 }, Line { account: account.into(), debit_cents: 0, credit_cents: amount })
    } else {
        (Line { account: BANK.into(), debit_cents: 0, credit_cents: amount }, Line { account: account.into(), debit_cents: amount, credit_cents: 0 })
    };
    let text = if description.trim().is_empty() { format!("{} {}", t.counterparty, t.description) } else { description.to_string() };
    let j = NewJournal { day: t.day.clone(), description: text.trim().chars().take(200).collect(), lines: vec![bank, other] };
    grootboek::add_journal(conn, paths, &j, "bank", Some(&format!("bank:{key}")))?;
    Ok(())
}

pub fn summary(conn: &Connection) -> Result<Summary, String> {
    let mut stmt = conn.prepare("SELECT iban, balance_cents, balance_day FROM bank_accounts ORDER BY iban").map_err(err)?;
    let accounts =
        stmt.query_map([], |r| Ok(Account { iban: r.get(0)?, balance_cents: r.get(1)?, balance_day: r.get(2)? })).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let open = list(conn, false)?;
    let last_day: Option<String> = conn.query_row("SELECT MAX(day) FROM bank_transactions", [], |r| r.get(0)).map_err(err)?;
    Ok(Summary {
        accounts,
        open_in: open.iter().filter(|t| t.amount_cents > 0).count(),
        open_out: open.iter().filter(|t| t.amount_cents < 0).count(),
        last_day,
    })
}

/// B461: herkent directe chatvragen naar het bankoverzicht / onverwerkte bankmutaties (0 tokens, alleen lezen).
pub fn vraagt_bank_overzicht(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "importeer", "inlezen", "lees in", "upload", "koppel", "boek een", "betaal", "maak over", "overmaken",
        "hoe werkt", "wat is een", "wat zijn", "uitleg", "import", "link a", "pay ", "transfer", "how does", "what is a",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "hoe staat mijn bank",
        "hoe staat de bank",
        "bankoverzicht",
        "bank overzicht",
        "banksaldo",
        "bank saldo",
        "onverwerkte bankmutaties",
        "openstaande bankmutaties",
        "onverwerkte banktransacties",
        "openstaande banktransacties",
        "welke bankmutaties",
        "welke banktransacties",
        "zijn er onverwerkte bank",
        "zijn er openstaande bank",
        "bank overview",
        "bank summary",
        "bank balance",
        "unbooked bank",
        "unmatched bank",
        "open bank transactions",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B461: kant-en-klaar alleen-lezen bankoverzicht uit SQLite voor ARIA (0 tokens).
pub fn summary_text(s: &Summary, english: bool) -> String {
    if s.accounts.is_empty() && s.open_in == 0 && s.open_out == 0 && s.last_day.is_none() {
        return if english {
            "No bank statements have been imported yet. Download a CAMT.053 or CSV statement from your bank and import it under Money → Bank (ARNET never transfers money automatically).".into()
        } else {
            "Er zijn nog geen bankafschriften ingelezen. Download een CAMT.053- of CSV-afschrift bij je bank en lees het in via Geld → Bank (ARNET maakt nooit zelf geld over).".into()
        };
    }
    let mut lines = vec![if english {
        "Bank overview (read-only):".to_string()
    } else {
        "Bankoverzicht (alleen gelezen):".to_string()
    }];
    lines.push(String::new());
    if !s.accounts.is_empty() {
        for a in &s.accounts {
            let bal = match (a.balance_cents, a.balance_day.as_deref()) {
                (Some(c), Some(d)) if !d.is_empty() => {
                    if english {
                        format!("{} (as of {d})", euro(c))
                    } else {
                        format!("{} (op {d})", euro(c))
                    }
                }
                (Some(c), _) => euro(c),
                _ => {
                    if english {
                        "balance unknown".to_string()
                    } else {
                        "saldo onbekend".to_string()
                    }
                }
            };
            lines.push(format!("- **{}:** {bal}", a.iban));
        }
    }
    let open_total = s.open_in + s.open_out;
    if open_total == 0 {
        lines.push(if english {
            "- **Unprocessed transactions:** none (everything is matched or booked)".into()
        } else {
            "- **Onverwerkte mutaties:** geen (alles is gekoppeld of geboekt)".into()
        });
    } else {
        lines.push(if english {
            format!("- **Unprocessed transactions:** {open_total} ({} incoming, {} outgoing)", s.open_in, s.open_out)
        } else {
            format!("- **Onverwerkte mutaties:** {open_total} ({} bij, {} af)", s.open_in, s.open_out)
        });
    }
    if let Some(day) = s.last_day.as_deref().filter(|d| !d.is_empty()) {
        lines.push(if english {
            format!("- **Latest statement date:** {day}")
        } else {
            format!("- **Laatste afschriftdatum:** {day}")
        });
    }
    lines.push(String::new());
    lines.push(if english {
        "Open Money → Bank to match payments to invoices or book expenses. ARNET never transfers money automatically.".into()
    } else {
        "Open Geld → Bank om betalingen aan facturen te koppelen of kosten te boeken. ARNET maakt nooit zelf geld over.".into()
    });
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facturatie::{Line, NewInvoice};

    const CAMT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
  <BkToCstmrStmt>
    <GrpHdr><MsgId>1</MsgId><CreDtTm>2026-10-22T08:00:00</CreDtTm></GrpHdr>
    <Stmt>
      <Id>1</Id>
      <Acct><Id><IBAN>NL91ABNA0417164300</IBAN></Id><Ccy>EUR</Ccy></Acct>
      <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">1000.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-10-20</Dt></Dt></Bal>
      <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">3225.30</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-10-21</Dt></Dt></Bal>
      <Ntry>
        <Amt Ccy="EUR">2299.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Sts>BOOK</Sts>
        <BookgDt><Dt>2026-10-21</Dt></BookgDt>
        <NtryDtls><TxDtls>
          <Refs><EndToEndId>NOTPROVIDED</EndToEndId></Refs>
          <RltdPties><Dbtr><Nm>VAN DIJK ADVIES BV</Nm></Dbtr><DbtrAcct><Id><IBAN>NL02RABO0123456789</IBAN></Id></DbtrAcct></RltdPties>
          <RmtInf><Ustrd>Factuur 2026-0001 strategiesessie</Ustrd></RmtInf>
        </TxDtls></NtryDtls>
      </Ntry>
      <Ntry>
        <Amt Ccy="EUR">73.70</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>BOOK</Sts>
        <BookgDt><Dt>2026-10-21</Dt></BookgDt>
        <NtryDtls><TxDtls>
          <RltdPties><Cdtr><Nm>Kantoorhuis &amp; Co</Nm></Cdtr><CdtrAcct><Id><IBAN>NL20INGB0001234567</IBAN></Id></CdtrAcct></RltdPties>
          <RmtInf><Strd><CdtrRefInf><Ref>1234567890123456</Ref></CdtrRefInf></Strd></RmtInf>
        </TxDtls></NtryDtls>
        <AddtlNtryInf>Kantoorartikelen oktober</AddtlNtryInf>
      </Ntry>
      <Ntry>
        <Amt Ccy="EUR">5.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>PDNG</Sts>
        <BookgDt><Dt>2026-10-22</Dt></BookgDt>
      </Ntry>
    </Stmt>
  </BkToCstmrStmt>
</Document>"#;

    const ING: &str = "\"Datum\";\"Naam / Omschrijving\";\"Rekening\";\"Tegenrekening\";\"Code\";\"Af Bij\";\"Bedrag (EUR)\";\"Mutatiesoort\";\"Mededelingen\";\"Saldo na mutatie\";\"Tag\"\n\
\"20261021\";\"Bakkerij De Molen\";\"NL69INGB0123456789\";\"NL02RABO0123456789\";\"OV\";\"Bij\";\"181,50\";\"Overschrijving\";\"Naam: Bakkerij De Molen Omschrijving: factuur 2026 0002 IBAN: NL02RABO0123456789\";\"1.681,50\";\"\"\n\
\"20261022\";\"KPN B.V.\";\"NL69INGB0123456789\";\"NL25ABNA0123456789\";\"IC\";\"Af\";\"45,00\";\"Incasso\";\"Naam: KPN Kenmerk: 99887766554433\";\"1.636,50\";\"\"\n";

    const RABO: &str = "\"IBAN/BBAN\",\"Munt\",\"BIC\",\"Volgnr\",\"Datum\",\"Rentedatum\",\"Bedrag\",\"Saldo na trn\",\"Tegenrekening IBAN/BBAN\",\"Naam tegenpartij\",\"Naam uiteindelijke partij\",\"Naam initi\u{eb}rende partij\",\"BIC tegenpartij\",\"Code\",\"Batch ID\",\"Transactiereferentie\",\"Machtigingskenmerk\",\"Incassant ID\",\"Betalingskenmerk\",\"Omschrijving-1\",\"Omschrijving-2\",\"Omschrijving-3\",\"Reden retour\",\"Oorspr bedrag\",\"Oorspr munt\",\"Koers\"\n\
\"NL02RABO0123456789\",\"EUR\",\"RABONL2U\",\"000000000000007301\",\"2026-10-20\",\"2026-10-20\",\"-1.250,00\",\"+3.750,00\",\"NL20INGB0001234567\",\"Verhuur Kantoor BV\",\"\",\"\",\"INGBNL2A\",\"bg\",\"\",\"\",\"\",\"\",\"\",\"Huur november\",\"\",\"\",\"\",\"\",\"\",\"\"\n";

    fn setup() -> (Connection, tempfile::TempDir, Paths) {
        let conn = crate::db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        (conn, dir, p)
    }

    /// Verstuurde factuur zonder echt te mailen: concept → nummer en status direct zetten.
    fn sent_invoice(conn: &Connection, p: &Paths, customer: &str, number: &str, net: Cents) -> i64 {
        let inv = facturatie::create_concept(
            conn,
            p,
            &NewInvoice { customer_vat_id: String::new(),
                customer_name: customer.into(),
                customer_email: "info@klant.nl".into(),
                customer_address: String::new(),
                notes: String::new(),
                lines: vec![Line { description: "Werk".into(), quantity: 1, unit_cents: net, vat_code: "hoog".into() }],
            },
        )
        .unwrap();
        conn.execute("UPDATE invoices SET number = ?1, status = 'verstuurd', issue_date = '2026-10-01', due_date = '2026-10-15' WHERE id = ?2", params![number, inv.id]).unwrap();
        inv.id
    }

    #[test]
    fn amounts_and_days() {
        assert_eq!(parse_amount("1.234,56"), Some(123_456));
        assert_eq!(parse_amount("-12,50"), Some(-1_250));
        assert_eq!(parse_amount("+3.750,00"), Some(375_000));
        assert_eq!(parse_amount("2299.00"), Some(229_900));
        assert_eq!(parse_amount("73.7"), Some(7_370));
        assert_eq!(parse_amount("1,234.56"), Some(123_456));
        assert_eq!(parse_amount("45"), Some(4_500));
        assert_eq!(parse_amount("abc"), None);
        assert_eq!(parse_day("20261021").as_deref(), Some("2026-10-21"));
        assert_eq!(parse_day("2026-10-21T10:00:00").as_deref(), Some("2026-10-21"));
        assert_eq!(parse_day("21-10-2026").as_deref(), Some("2026-10-21"));
    }

    #[test]
    fn reads_camt053() {
        let st = parse(CAMT.as_bytes()).unwrap();
        assert_eq!(st.format, "camt053");
        assert_eq!(st.transactions.len(), 2, "niet-geboekte post (PDNG) hoort er niet bij");
        let a = &st.transactions[0];
        assert_eq!((a.account.as_str(), a.day.as_str(), a.amount_cents), ("NL91ABNA0417164300", "2026-10-21", 229_900));
        assert_eq!((a.counterparty.as_str(), a.counterparty_iban.as_str()), ("VAN DIJK ADVIES BV", "NL02RABO0123456789"));
        assert_eq!(a.description, "Factuur 2026-0001 strategiesessie");
        assert_eq!(a.reference, "", "NOTPROVIDED telt niet als kenmerk");
        let b = &st.transactions[1];
        assert_eq!((b.amount_cents, b.counterparty.as_str(), b.reference.as_str()), (-7_370, "Kantoorhuis & Co", "1234567890123456"));
        assert_eq!(b.description, "Kantoorartikelen oktober");
        assert_eq!(st.closing, vec![("NL91ABNA0417164300".to_string(), "2026-10-21".to_string(), 322_530)]);
    }

    #[test]
    fn reads_ing_and_rabobank_csv() {
        let ing = parse(ING.as_bytes()).unwrap();
        assert_eq!(ing.format, "ing-csv");
        assert_eq!(ing.transactions[0].amount_cents, 18_150);
        assert_eq!(ing.transactions[1].amount_cents, -4_500);
        assert_eq!(ing.transactions[1].reference, "99887766554433");
        assert_eq!(ing.transactions[0].balance_after, Some(168_150));
        let rabo = parse(RABO.as_bytes()).unwrap();
        assert_eq!(rabo.format, "rabo-csv");
        let r = &rabo.transactions[0];
        assert_eq!((r.amount_cents, r.counterparty.as_str(), r.description.as_str()), (-125_000, "Verhuur Kantoor BV", "Huur november"));
        assert_eq!(r.balance_after, Some(375_000));
        // Latin-1 (oude Rabobank-export) wordt ook gelezen
        let latin1: Vec<u8> = RABO.chars().map(|c| c as u32 as u8).collect();
        assert_eq!(parse(&latin1).unwrap().transactions.len(), 1);
    }

    #[test]
    fn refuses_unknown_files() {
        assert!(parse(b"Datum,Bedrag\n2026-10-01,5\n").unwrap_err().contains("Onbekend formaat"));
        assert!(parse(b"<html><body>hallo</body></html>").unwrap_err().contains("geen bankafschrift"));
        assert!(parse(b"").is_err());
    }

    #[test]
    fn import_is_idempotent_and_matches_invoices() {
        let (conn, _d, p) = setup();
        // 1.900 + 21% = 2.299,00 met nummer in de omschrijving → automatisch
        let a = sent_invoice(&conn, &p, "Van Dijk Advies", "2026-0001", 190_000);
        let r = import(&conn, &p, CAMT.as_bytes()).unwrap();
        assert_eq!((r.read, r.new, r.duplicates), (2, 2, 0));
        assert_eq!(r.matched, vec![("2026-0001".to_string(), 229_900)]);
        let paid = facturatie::get(&conn, a).unwrap();
        assert_eq!(paid.status, BETAALD);
        assert_eq!(paid.paid_at.as_deref(), Some("2026-10-21T12:00:00Z"), "betaaldatum = boekdatum op het afschrift");
        // Nog eens inlezen: niets dubbel
        let again = import(&conn, &p, CAMT.as_bytes()).unwrap();
        assert_eq!((again.new, again.duplicates), (0, 2));
        assert_eq!(list(&conn, true).unwrap().len(), 2);
        let s = summary(&conn).unwrap();
        assert_eq!(s.accounts[0].balance_cents, Some(322_530));
        assert_eq!((s.open_in, s.open_out), (0, 1));
    }

    #[test]
    fn same_amount_without_number_is_only_a_suggestion() {
        let (conn, _d, p) = setup();
        // 150 + 21% = 181,50; ING-omschrijving "factuur 2026 0002" met spatie → toch herkend
        let molen = sent_invoice(&conn, &p, "Bakkerij De Molen", "2026-0002", 15_000);
        let other = sent_invoice(&conn, &p, "Jansen", "2026-0003", 15_000);
        let r = import(&conn, &p, ING.as_bytes()).unwrap();
        assert_eq!(r.matched.len(), 1);
        assert_eq!(facturatie::get(&conn, molen).unwrap().status, BETAALD);
        assert_eq!(facturatie::get(&conn, other).unwrap().status, VERSTUURD);

        // Ontkoppelen → factuur weer open; dan zelf koppelen via de voorstellen
        let t = list(&conn, true).unwrap().into_iter().find(|t| t.amount_cents == 18_150).unwrap();
        unlink(&conn, &p, t.id).unwrap();
        assert_eq!(facturatie::get(&conn, molen).unwrap().status, VERSTUURD);
        let sug = suggestions(&conn, t.id).unwrap();
        assert_eq!(sug.iter().map(|i| i.id).collect::<Vec<_>>(), vec![molen, other], "nummer en naam eerst");
        assert!(link(&conn, &p, t.id, other).is_ok());
        assert!(link(&conn, &p, t.id, molen).unwrap_err().contains("al gekoppeld"));
    }

    #[test]
    fn wrong_amount_cannot_be_linked() {
        let (conn, _d, p) = setup();
        let inv = sent_invoice(&conn, &p, "Bakkerij De Molen", "2026-0002", 10_000);
        import(&conn, &p, ING.as_bytes()).unwrap();
        let t = list(&conn, true).unwrap().into_iter().find(|t| t.amount_cents == 18_150).unwrap();
        assert!(link(&conn, &p, t.id, inv).unwrap_err().contains("Deelbetalingen"));
    }

    #[test]
    fn book_on_a_ledger_account() {
        let (conn, _d, p) = setup();
        import(&conn, &p, RABO.as_bytes()).unwrap();
        let t = list(&conn, false).unwrap().pop().unwrap();
        assert!(book_to_account(&conn, &p, t.id, "1100", "").is_err());
        book_to_account(&conn, &p, t.id, "0510", "Privé-opname").unwrap();
        assert!(get(&conn, t.id).unwrap().booked);
        assert!(book_to_account(&conn, &p, t.id, "0510", "").is_err());
        assert!(book(&conn, &p, t.id, "geen", "Overige kosten", "").unwrap_err().contains("al geboekt"));
        let c = crate::grootboek::card(&conn, "0510", "", "2026-12-31").unwrap();
        assert_eq!(c.closing_cents, -125_000, "privé-opname staat debet op 0510");
    }

    #[test]
    fn expenses_are_booked_once() {
        let (conn, _d, p) = setup();
        import(&conn, &p, RABO.as_bytes()).unwrap();
        let t = list(&conn, false).unwrap().pop().unwrap();
        book(&conn, &p, t.id, "geen", "Overige kosten", "").unwrap();
        assert!(book(&conn, &p, t.id, "geen", "Overige kosten", "").unwrap_err().contains("al geboekt"));
        assert!(get(&conn, t.id).unwrap().booked);
        assert!(list(&conn, false).unwrap().is_empty());
        let (kind, gross, desc): (String, Cents, String) =
            conn.query_row("SELECT kind, gross_cents, description FROM transactions WHERE source = 'bank'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
        assert_eq!((kind.as_str(), gross, desc.as_str()), ("uitgave", 125_000, "Verhuur Kantoor BV Huur november"));
    }

    fn supplier(conn: &Connection, p: &Paths, name: &str, iban: &str) -> i64 {
        crate::relaties::create(
            conn,
            p,
            &crate::relaties::RelationInput { kind: crate::relaties::LEVERANCIER.into(), name: name.into(), iban: iban.into(), payment_days: 30, ..Default::default() },
        )
        .unwrap()
        .id
    }

    fn purchase(conn: &Connection, p: &Paths, rel: i64, number: &str, net: Cents, code: &str) -> i64 {
        inkoop::create(
            conn,
            p,
            &inkoop::NewPurchase {
                relation_id: rel,
                number: number.into(),
                invoice_date: "2026-10-01".into(),
                due_date: None,
                description: String::new(),
                lines: vec![inkoop::LineInput { description: "x".into(), category: "Overige kosten".into(), net_cents: net, vat_code: code.into(), vat_cents: None }],
                attachment: None,
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn payments_to_suppliers() {
        let (conn, _d, p) = setup();
        let kh = supplier(&conn, &p, "Kantoorhuis & Co", "NL20INGB0001234567");
        let other = purchase(&conn, &p, kh, "KH-70", 6_091, "hoog");
        let right = purchase(&conn, &p, kh, "KH-77", 6_091, "hoog"); // 60,91 + 12,79 = 73,70
        let kpn = supplier(&conn, &p, "KPN B.V.", "");
        let kpn_inv = purchase(&conn, &p, kpn, "99887766554433", 4_500, "nul");

        // ING: de KPN-incasso noemt het factuurnummer en heeft het bedrag → automatisch gekoppeld
        let r = import(&conn, &p, ING.as_bytes()).unwrap();
        assert!(r.matched.contains(&("KPN B.V. 99887766554433".to_string(), -4_500)), "{:?}", r.matched);
        assert!(inkoop::get(&conn, kpn_inv).unwrap().paid_at.as_deref().unwrap().starts_with("2026-10-22"));

        // CAMT: 73,70 aan Kantoorhuis zonder nummer → twee kandidaten, niet automatisch
        import(&conn, &p, CAMT.as_bytes()).unwrap();
        let t = list(&conn, false).unwrap().into_iter().find(|t| t.amount_cents == -7_370).unwrap();
        let sug = purchase_suggestions(&conn, t.id).unwrap();
        assert_eq!(sug.len(), 2);
        assert!(link_purchase(&conn, &p, t.id, kpn_inv).is_err(), "ander bedrag / al betaald");
        link_purchase(&conn, &p, t.id, right).unwrap();
        let t = get(&conn, t.id).unwrap();
        assert_eq!(t.purchase_label.as_deref(), Some("Kantoorhuis & Co KH-77"));
        assert!(t.done() && book(&conn, &p, t.id, "geen", "Overige kosten", "").is_err());
        assert!(inkoop::get(&conn, other).unwrap().paid_at.is_none());

        // Grootboek: Crediteuren = alleen de nog open factuur, balans sluit
        let cred = crate::grootboek::card(&conn, "1600", "", "2026-12-31").unwrap();
        assert_eq!(cred.closing_cents, 7_370);
        let bs = crate::grootboek::balance_sheet(&conn, "2026-12-31").unwrap();
        assert_eq!(bs.activa_cents, bs.passiva_cents);

        unlink(&conn, &p, t.id).unwrap();
        assert!(inkoop::get(&conn, right).unwrap().paid_at.is_none());
        assert!(get(&conn, t.id).unwrap().purchase_id.is_none());
    }

    #[test]
    fn b461_chat_vraag_en_bank_overzicht() {
        assert!(vraagt_bank_overzicht("Hoe staat mijn bank?"));
        assert!(vraagt_bank_overzicht("Zijn er onverwerkte bankmutaties?"));
        assert!(vraagt_bank_overzicht("Toon mijn bankoverzicht"));
        assert!(vraagt_bank_overzicht("Show my bank overview"));
        assert!(!vraagt_bank_overzicht("Importeer bankafschrift van ING"));
        assert!(!vraagt_bank_overzicht("Maak 100 euro over via de bank"));
        assert!(!vraagt_bank_overzicht("Hoe werkt een bankafschrift?"));

        let (conn, _d, p) = setup();
        let empty = summary(&conn).unwrap();
        assert!(summary_text(&empty, false).contains("nog geen bankafschriften"));
        assert!(summary_text(&empty, true).contains("No bank statements"));

        import(&conn, &p, CAMT.as_bytes()).unwrap();
        let s = summary(&conn).unwrap();
        let nl = summary_text(&s, false);
        assert!(nl.contains("NL91ABNA0417164300") && nl.contains("€3.225,30"), "{nl}");
        assert!(nl.contains("2 (1 bij, 1 af)"), "{nl}");
        assert!(nl.contains("ARNET maakt nooit zelf geld over"), "{nl}");

        let en = summary_text(&s, true);
        assert!(en.contains("Bank overview (read-only)") && en.contains("2 (1 incoming, 1 outgoing)"), "{en}");
    }
}
