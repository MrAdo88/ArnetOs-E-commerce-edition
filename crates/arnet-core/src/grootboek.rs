//! ARNET Administratie, fase 3 (B37): grootboek met dubbel boekhouden, balans en
//! winst-en-verliesrekening.
//!
//! Het grootboek wordt **afgeleid** van wat er al geboekt is, zodat niets dubbel wordt ingevoerd:
//! - kasboek (inkomsten/uitgaven): opbrengst- of kostenrekening + btw, tegenover Bank, Debiteuren
//!   (verstuurde facturen) of Te ontvangen van Shopify;
//! - betaalde facturen: Bank aan Debiteuren op de betaaldatum;
//! - memoriaalboekingen (beginbalans, privé, btw-betaling, lening, …): zelf ingevoerd, altijd in balans.
//!
//! Debet is altijd gelijk aan credit; de balans sluit dus vanzelf. Het rekeningschema is een
//! eenvoudige versie van wat Nederlandse boekhouders gebruiken (RGS-achtig).

use crate::boekhouding::{is_reverse_charge, HOOG, INKOMST, LAAG};
use crate::db::{err, euro, Cents};
use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ACTIVA: &str = "activa";
pub const PASSIVA: &str = "passiva";
pub const OPBRENGST: &str = "opbrengst";
pub const KOSTEN: &str = "kosten";

pub const BANK: &str = "1100";
pub const DEBITEUREN: &str = "1300";
pub const CREDITEUREN: &str = "1600";
pub const SHOPIFY: &str = "1350";
pub const VOORBELASTING: &str = "1510";
pub const BTW_TE_BETALEN: &str = "1500";
pub const BTW_VERLEGD: &str = "1520";
pub const BTW_BUITENLAND: &str = "1530";
pub const BTW_AANGIFTE: &str = "1540";
pub const EIGEN_VERMOGEN: &str = "0500";

/// Rekeningschema: (nummer, naam, soort).
pub const ACCOUNTS: [(&str, &str, &str); 32] = [
    ("0200", "Inventaris", ACTIVA),
    ("0210", "Vervoermiddelen", ACTIVA),
    ("1000", "Kas", ACTIVA),
    ("1100", "Bank", ACTIVA),
    ("1300", "Debiteuren", ACTIVA),
    ("1350", "Te ontvangen van Shopify", ACTIVA),
    ("1510", "Voorbelasting (te vorderen btw)", ACTIVA),
    ("3000", "Voorraad", ACTIVA),
    ("0500", "Eigen vermogen", PASSIVA),
    ("0510", "Privé (opnamen en stortingen)", PASSIVA),
    ("0700", "Lening", PASSIVA),
    ("1500", "Te betalen btw", PASSIVA),
    ("1520", "Btw verlegd", PASSIVA),
    ("1530", "Btw buitenland (OSS)", PASSIVA),
    ("1540", "Af te dragen btw (aangifte)", PASSIVA),
    ("1600", "Crediteuren", PASSIVA),
    ("1700", "Nog te betalen kosten", PASSIVA),
    ("4000", "Personeelskosten", KOSTEN),
    ("4100", "Huisvestingskosten", KOSTEN),
    ("4200", "Vervoerskosten", KOSTEN),
    ("4300", "Kantoorkosten", KOSTEN),
    ("4500", "Software en abonnementen", KOSTEN),
    ("4600", "Advertentiekosten", KOSTEN),
    ("4700", "Verzendkosten", KOSTEN),
    ("4800", "Afschrijvingen", KOSTEN),
    ("4900", "Bank- en betaalkosten", KOSTEN),
    ("4990", "Overige kosten", KOSTEN),
    ("7000", "Inkoopwaarde van de omzet", KOSTEN),
    ("8000", "Omzet webshop", OPBRENGST),
    ("8010", "Omzet facturen", OPBRENGST),
    ("8900", "Overige opbrengsten", OPBRENGST),
    ("9000", "Rente en financiële baten en lasten", KOSTEN),
];

pub fn account(code: &str) -> Option<(&'static str, &'static str, &'static str)> {
    ACCOUNTS.iter().find(|a| a.0 == code).copied()
}

pub fn account_name(code: &str) -> String {
    account(code).map(|a| a.1.to_string()).unwrap_or_else(|| format!("Onbekende rekening {code}"))
}

/// Kasboekcategorie → grootboekrekening.
pub fn category_account(category: &str) -> &'static str {
    match category {
        "Omzet webshop" => "8000",
        "Omzet facturen" => "8010",
        "Overige inkomsten" => "8900",
        "Inkoop" => "7000",
        "Advertenties" => "4600",
        "Verzendkosten" => "4700",
        "Software & abonnementen" => "4500",
        "Bank- en betaalkosten" => "4900",
        _ => "4990",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub account: String,
    #[serde(default)]
    pub debit_cents: Cents,
    #[serde(default)]
    pub credit_cents: Cents,
}

fn dr(account: &str, cents: Cents) -> Line {
    Line { account: account.into(), debit_cents: cents, credit_cents: 0 }
}

fn cr(account: &str, cents: Cents) -> Line {
    Line { account: account.into(), debit_cents: 0, credit_cents: cents }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry {
    pub day: String,
    pub description: String,
    /// kasboek | factuur-betaald | memoriaal | beginbalans | bank
    pub source: String,
    /// Bij memoriaal/beginbalans/bank: het id van de journaalpost (verwijderen kan alleen dan)
    pub journal_id: Option<i64>,
    pub lines: Vec<Line>,
    /// Voor de auditfile: herkomst van een kasboekregel (factuur, inkoop, shopify, bank, …) of
    /// hetzelfde als `source`
    #[serde(skip)]
    pub origin: String,
    /// Voor de auditfile: unieke verwijzing (bijv. "factuur:3:0", "inkoop:2", "kasboek:17")
    #[serde(skip)]
    pub reference: String,
    /// Voor de auditfile: btw-code en btw-bedrag van een kasboekregel
    #[serde(skip)]
    pub vat: Option<(String, Cents)>,
}

/// Grootboekregels van één kasboekregel.
fn from_cashbook(kind: &str, category: &str, gross: Cents, vat: Cents, code: &str, source: &str) -> Vec<Line> {
    let counter = match source {
        "factuur" => DEBITEUREN,
        "inkoop" => CREDITEUREN,
        "shopify" => SHOPIFY,
        _ => BANK,
    };
    let main = category_account(category);
    let mut lines = Vec::new();
    if kind == INKOMST {
        // Bedrag incl. btw binnen; btw apart naar de btw-rekening
        let vat_account = if code == HOOG || code == LAAG { BTW_TE_BETALEN } else { BTW_BUITENLAND };
        lines.push(dr(counter, gross));
        lines.push(cr(main, gross - vat));
        if vat != 0 {
            lines.push(cr(vat_account, vat));
        }
    } else if is_reverse_charge(code) {
        // Verlegd: het bedrag is zonder btw; je draagt de btw af én trekt hem af (per saldo 0)
        lines.push(dr(main, gross));
        lines.push(cr(counter, gross));
        if vat != 0 {
            lines.push(dr(VOORBELASTING, vat));
            lines.push(cr(BTW_VERLEGD, vat));
        }
    } else {
        lines.push(dr(main, gross - vat));
        if vat != 0 {
            lines.push(dr(VOORBELASTING, vat));
        }
        lines.push(cr(counter, gross));
    }
    lines
}

/// Alle grootboekposten tot en met een dag, op datum.
pub fn entries(conn: &Connection, until: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    // Kasboek
    let mut stmt = conn
        .prepare("SELECT day, kind, category, description, gross_cents, vat_cents, vat_code, source, COALESCE(source_ref, 'kasboek:' || id) FROM transactions WHERE day <= ?1")
        .map_err(err)?;
    let rows = stmt
        .query_map([until], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Cents>(4)?,
                r.get::<_, Cents>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
            ))
        })
        .map_err(err)?;
    for row in rows {
        let (day, kind, category, description, gross, vat, code, source, reference) = row.map_err(err)?;
        out.push(Entry {
            lines: from_cashbook(&kind, &category, gross, vat, &code, &source),
            day,
            description,
            source: "kasboek".into(),
            journal_id: None,
            origin: source,
            reference,
            vat: Some((code, vat)),
        });
    }
    // Betaalde facturen: Bank aan Debiteuren
    let mut stmt = conn
        .prepare("SELECT id, number, customer_name, substr(paid_at, 1, 10) FROM invoices WHERE status = 'betaald' AND paid_at IS NOT NULL AND substr(paid_at, 1, 10) <= ?1")
        .map_err(err)?;
    let paid: Vec<(i64, Option<String>, String, String)> =
        stmt.query_map([until], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    for (id, number, customer, day) in paid {
        let total: Cents = conn
            .query_row("SELECT COALESCE(SUM(gross_cents), 0) FROM transactions WHERE source = 'factuur' AND source_ref LIKE ?1", [format!("factuur:{id}:%")], |r| r.get(0))
            .map_err(err)?;
        if total != 0 {
            out.push(Entry {
                day,
                description: format!("Betaling factuur {} — {customer}", number.unwrap_or_default()),
                source: "factuur-betaald".into(),
                journal_id: None,
                lines: vec![dr(BANK, total), cr(DEBITEUREN, total)],
                origin: "factuur-betaald".into(),
                reference: format!("factuur:{id}"),
                vat: None,
            });
        }
    }
    // Betaalde inkoopfacturen: Crediteuren aan Bank
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.number, r.name, substr(p.paid_at, 1, 10), (SELECT COALESCE(SUM(net_cents + CASE WHEN vat_code IN ('verlegd', 'verlegd_buiten_eu') THEN 0 ELSE vat_cents END), 0) FROM purchase_lines l WHERE l.purchase_id = p.id) \
             FROM purchase_invoices p JOIN relations r ON r.id = p.relation_id WHERE p.paid_at IS NOT NULL AND substr(p.paid_at, 1, 10) <= ?1",
        )
        .map_err(err)?;
    let paid: Vec<(i64, String, String, String, Cents)> =
        stmt.query_map([until], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    for (id, number, supplier, day, total) in paid {
        if total != 0 {
            out.push(Entry {
                day,
                description: format!("Betaling inkoopfactuur {number} — {supplier}"),
                source: "inkoop-betaald".into(),
                journal_id: None,
                lines: vec![dr(CREDITEUREN, total), cr(BANK, total)],
                origin: "inkoop-betaald".into(),
                reference: format!("inkoop:{id}"),
                vat: None,
            });
        }
    }
    // Memoriaal
    let mut stmt = conn.prepare("SELECT id, day, description, source, COALESCE(source_ref, 'memoriaal:' || id) FROM journal WHERE day <= ?1").map_err(err)?;
    let journals: Vec<(i64, String, String, String, String)> =
        stmt.query_map([until], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut ls = conn.prepare("SELECT account, debit_cents, credit_cents FROM journal_lines WHERE journal_id = ?1 ORDER BY id").map_err(err)?;
    for (id, day, description, source, reference) in journals {
        let lines = ls
            .query_map([id], |r| Ok(Line { account: r.get(0)?, debit_cents: r.get(1)?, credit_cents: r.get(2)? }))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        out.push(Entry { day, description, origin: source.clone(), source, journal_id: Some(id), lines, reference, vat: None });
    }
    out.sort_by(|a, b| a.day.cmp(&b.day).then(a.source.cmp(&b.source)));
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AccountTotal {
    pub account: String,
    pub name: String,
    pub kind: String,
    pub debit_cents: Cents,
    pub credit_cents: Cents,
    /// Saldo in de "natuurlijke" richting: activa/kosten debet − credit, passiva/opbrengst credit − debet
    pub balance_cents: Cents,
}

fn natural(kind: &str, debit: Cents, credit: Cents) -> Cents {
    if kind == ACTIVA || kind == KOSTEN {
        debit - credit
    } else {
        credit - debit
    }
}

/// Totalen per rekening over een periode (van/tot en met; `from` leeg = vanaf het begin).
pub fn totals(conn: &Connection, from: &str, until: &str) -> Result<Vec<AccountTotal>, String> {
    let mut map: BTreeMap<String, (Cents, Cents)> = BTreeMap::new();
    for e in entries(conn, until)?.into_iter().filter(|e| from.is_empty() || e.day.as_str() >= from) {
        for l in e.lines {
            let t = map.entry(l.account).or_default();
            t.0 += l.debit_cents;
            t.1 += l.credit_cents;
        }
    }
    Ok(map
        .into_iter()
        .map(|(code, (d, c))| {
            let kind = account(&code).map(|a| a.2).unwrap_or(KOSTEN);
            AccountTotal { name: account_name(&code), kind: kind.into(), debit_cents: d, credit_cents: c, balance_cents: natural(kind, d, c), account: code }
        })
        .collect())
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProfitLoss {
    pub from: String,
    pub until: String,
    pub revenue: Vec<AccountTotal>,
    pub costs: Vec<AccountTotal>,
    pub revenue_cents: Cents,
    pub costs_cents: Cents,
    /// Winst (positief) of verlies (negatief)
    pub result_cents: Cents,
}

pub fn profit_loss(conn: &Connection, from: &str, until: &str) -> Result<ProfitLoss, String> {
    let t = totals(conn, from, until)?;
    let revenue: Vec<AccountTotal> = t.iter().filter(|a| a.kind == OPBRENGST && a.balance_cents != 0).cloned().collect();
    let costs: Vec<AccountTotal> = t.iter().filter(|a| a.kind == KOSTEN && a.balance_cents != 0).cloned().collect();
    let revenue_cents = revenue.iter().map(|a| a.balance_cents).sum();
    let costs_cents = costs.iter().map(|a| a.balance_cents).sum();
    Ok(ProfitLoss { from: from.into(), until: until.into(), revenue, costs, revenue_cents, costs_cents, result_cents: revenue_cents - costs_cents })
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BalanceSheet {
    pub at: String,
    pub activa: Vec<AccountTotal>,
    pub passiva: Vec<AccountTotal>,
    /// Resultaat tot nu toe (nog niet naar het eigen vermogen overgeboekt)
    pub result_cents: Cents,
    pub activa_cents: Cents,
    /// Passiva inclusief het resultaat; gelijk aan de activa
    pub passiva_cents: Cents,
}

pub fn balance_sheet(conn: &Connection, at: &str) -> Result<BalanceSheet, String> {
    let t = totals(conn, "", at)?;
    let activa: Vec<AccountTotal> = t.iter().filter(|a| a.kind == ACTIVA && a.balance_cents != 0).cloned().collect();
    let passiva: Vec<AccountTotal> = t.iter().filter(|a| a.kind == PASSIVA && a.balance_cents != 0).cloned().collect();
    let result_cents = t.iter().filter(|a| a.kind == OPBRENGST).map(|a| a.balance_cents).sum::<Cents>()
        - t.iter().filter(|a| a.kind == KOSTEN).map(|a| a.balance_cents).sum::<Cents>();
    let activa_cents = activa.iter().map(|a| a.balance_cents).sum();
    let passiva_cents = passiva.iter().map(|a| a.balance_cents).sum::<Cents>() + result_cents;
    Ok(BalanceSheet { at: at.into(), activa, passiva, result_cents, activa_cents, passiva_cents })
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CardLine {
    pub day: String,
    pub description: String,
    pub source: String,
    pub debit_cents: Cents,
    pub credit_cents: Cents,
    /// Saldo na deze regel (natuurlijke richting)
    pub balance_cents: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Card {
    pub account: String,
    pub name: String,
    pub opening_cents: Cents,
    pub lines: Vec<CardLine>,
    pub closing_cents: Cents,
}

/// Grootboekkaart: alle mutaties op één rekening in een periode, met lopend saldo.
pub fn card(conn: &Connection, code: &str, from: &str, until: &str) -> Result<Card, String> {
    let (_, name, kind) = account(code).ok_or("Onbekende grootboekrekening")?;
    let mut opening = 0;
    let mut lines = Vec::new();
    for e in entries(conn, until)? {
        for l in e.lines.iter().filter(|l| l.account == code) {
            let delta = natural(kind, l.debit_cents, l.credit_cents);
            if e.day.as_str() < from {
                opening += delta;
            } else {
                let balance = lines.last().map(|x: &CardLine| x.balance_cents).unwrap_or(opening) + delta;
                lines.push(CardLine {
                    day: e.day.clone(),
                    description: e.description.clone(),
                    source: e.source.clone(),
                    debit_cents: l.debit_cents,
                    credit_cents: l.credit_cents,
                    balance_cents: balance,
                });
            }
        }
    }
    let closing = lines.last().map(|l| l.balance_cents).unwrap_or(opening);
    Ok(Card { account: code.into(), name: name.into(), opening_cents: opening, lines, closing_cents: closing })
}

// ---------------------------------------------------------------- memoriaal

#[derive(Clone, Debug, Deserialize)]
pub struct NewJournal {
    pub day: String,
    pub description: String,
    pub lines: Vec<Line>,
}

fn validate(j: &NewJournal) -> Result<(), String> {
    chrono::NaiveDate::parse_from_str(&j.day, "%Y-%m-%d").map_err(|_| "Ongeldige datum".to_string())?;
    let d = j.description.trim();
    if d.is_empty() || d.chars().count() > 200 {
        return Err("Vul een omschrijving in (max. 200 tekens)".into());
    }
    if j.lines.len() < 2 || j.lines.len() > 30 {
        return Err("Een boeking heeft 2 tot 30 regels".into());
    }
    for l in &j.lines {
        if account(&l.account).is_none() {
            return Err(format!("Onbekende grootboekrekening {}", l.account));
        }
        if l.debit_cents < 0 || l.credit_cents < 0 || (l.debit_cents > 0) == (l.credit_cents > 0) {
            return Err("Elke regel heeft óf een debet- óf een creditbedrag (groter dan 0)".into());
        }
    }
    let debit: Cents = j.lines.iter().map(|l| l.debit_cents).sum();
    let credit: Cents = j.lines.iter().map(|l| l.credit_cents).sum();
    if debit != credit {
        return Err(format!("Debet ({}) en credit ({}) zijn niet gelijk", euro(debit), euro(credit)));
    }
    Ok(())
}

/// Memoriaalboeking toevoegen. `source`: memoriaal | beginbalans | bank. Met `source_ref` nooit dubbel.
pub fn add_journal(conn: &Connection, paths: &Paths, j: &NewJournal, source: &str, source_ref: Option<&str>) -> Result<i64, String> {
    validate(j)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    let n = tx
        .execute(
            "INSERT OR IGNORE INTO journal (day, description, source, source_ref, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![j.day, j.description.trim(), source, source_ref, now()],
        )
        .map_err(err)?;
    if n == 0 {
        return Err("Deze boeking bestaat al".into());
    }
    let id = tx.last_insert_rowid();
    for l in &j.lines {
        tx.execute(
            "INSERT INTO journal_lines (journal_id, account, debit_cents, credit_cents) VALUES (?1, ?2, ?3, ?4)",
            params![id, l.account, l.debit_cents, l.credit_cents],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    let total: Cents = j.lines.iter().map(|l| l.debit_cents).sum();
    append_log(paths, "gebruiker", "Memoriaalboeking", &format!("{} {} — {}", j.day, j.description.trim(), euro(total)))?;
    Ok(id)
}

pub fn delete_journal(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let (day, description, source): (String, String, String) = conn
        .query_row("SELECT day, description, source FROM journal WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|_| "Boeking niet gevonden".to_string())?;
    if source == "btw-aangifte" {
        return Err("Deze boeking hoort bij een ingediende btw-aangifte. Zet de aangifte terug bij Boekhouding → Btw-aangifte".into());
    }
    conn.execute("DELETE FROM journal_lines WHERE journal_id = ?1", [id]).map_err(err)?;
    conn.execute("DELETE FROM journal WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Memoriaalboeking verwijderd", &format!("{day} {description}"))
}

/// Memoriaalboekingen (nieuwste eerst).
pub fn journals(conn: &Connection) -> Result<Vec<Entry>, String> {
    let mut all: Vec<Entry> = entries(conn, "9999-12-31")?.into_iter().filter(|e| e.journal_id.is_some()).collect();
    all.reverse();
    Ok(all)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BankCheck {
    /// Saldo volgens het laatst ingelezen afschrift
    pub statement_cents: Option<Cents>,
    pub statement_day: Option<String>,
    /// Saldo van rekening 1100 Bank in het grootboek op die dag
    pub ledger_cents: Cents,
    /// Verschil (afschrift − grootboek); 0 = sluit aan
    pub difference_cents: Option<Cents>,
}

/// Aansluiting bank: klopt het saldo in het grootboek met het afschrift?
pub fn bank_check(conn: &Connection) -> Result<BankCheck, String> {
    let row: Option<(Option<Cents>, Option<String>)> = conn
        .query_row("SELECT SUM(balance_cents), MAX(balance_day) FROM bank_accounts WHERE balance_cents IS NOT NULL", [], |r| Ok(Some((r.get(0)?, r.get(1)?))))
        .map_err(err)?;
    let (statement_cents, statement_day) = row.unwrap_or((None, None));
    let day = statement_day.clone().unwrap_or_else(|| "9999-12-31".into());
    let ledger_cents = card(conn, BANK, "", &day)?.closing_cents;
    Ok(BankCheck { difference_cents: statement_cents.map(|s| s - ledger_cents), statement_cents, statement_day, ledger_cents })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boekhouding::{self, Manual};

    fn setup() -> (Connection, tempfile::TempDir, Paths) {
        let conn = crate::db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        (conn, dir, p)
    }

    fn manual(day: &str, kind: &str, desc: &str, gross: Cents, code: &str, cat: &str) -> Manual {
        Manual { day: day.into(), kind: kind.into(), description: desc.into(), gross_cents: gross, vat_code: code.into(), category: cat.into() }
    }

    fn balanced(conn: &Connection) {
        for e in entries(conn, "9999-12-31").unwrap() {
            let d: Cents = e.lines.iter().map(|l| l.debit_cents).sum();
            let c: Cents = e.lines.iter().map(|l| l.credit_cents).sum();
            assert_eq!(d, c, "boeking '{}' is niet in balans", e.description);
        }
    }

    #[test]
    fn chart_of_accounts_is_consistent() {
        let mut codes: Vec<&str> = ACCOUNTS.iter().map(|a| a.0).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), ACCOUNTS.len(), "dubbele rekeningnummers");
        for c in crate::boekhouding::CATEGORIES {
            assert!(account(category_account(c)).is_some(), "{c}");
        }
        for code in [BANK, DEBITEUREN, SHOPIFY, VOORBELASTING, BTW_TE_BETALEN, BTW_VERLEGD, BTW_BUITENLAND, EIGEN_VERMOGEN] {
            assert!(account(code).is_some(), "{code}");
        }
    }

    #[test]
    fn cashbook_becomes_double_entry() {
        // 121 incl. 21% → kosten 100, voorbelasting 21, bank −121
        let l = from_cashbook("uitgave", "Software & abonnementen", 12_100, 2_100, "hoog", "handmatig");
        assert_eq!(l, vec![dr("4500", 10_000), dr(VOORBELASTING, 2_100), cr(BANK, 12_100)]);
        // Factuur: debiteuren 1.210, omzet 1.000, btw 210
        let l = from_cashbook("inkomst", "Omzet facturen", 121_000, 21_000, "hoog", "factuur");
        assert_eq!(l, vec![dr(DEBITEUREN, 121_000), cr("8010", 100_000), cr(BTW_TE_BETALEN, 21_000)]);
        // Verlegd (Meta uit Ierland): kosten 100 zonder btw, btw-paar 21 / 21
        let l = from_cashbook("uitgave", "Advertenties", 10_000, 2_100, "verlegd", "agent");
        assert_eq!(l, vec![dr("4600", 10_000), cr(BANK, 10_000), dr(VOORBELASTING, 2_100), cr(BTW_VERLEGD, 2_100)]);
        // Shopify, 0% btw
        let l = from_cashbook("inkomst", "Omzet webshop", 5_000, 0, "nul", "shopify");
        assert_eq!(l, vec![dr(SHOPIFY, 5_000), cr("8000", 5_000)]);
    }

    #[test]
    fn reports_balance_and_add_up() {
        let (conn, _d, p) = setup();
        // Beginbalans: €5.000 op de bank, eigen vermogen
        add_journal(
            &conn,
            &p,
            &NewJournal { day: "2026-01-01".into(), description: "Beginbalans".into(), lines: vec![dr(BANK, 500_000), cr(EIGEN_VERMOGEN, 500_000)] },
            "beginbalans",
            None,
        )
        .unwrap();
        // Factuur €1.210 (incl. 21%) verstuurd en betaald
        let inv = crate::facturatie::create_concept(
            &conn,
            &p,
            &crate::facturatie::NewInvoice { customer_vat_id: String::new(),
                customer_name: "Klant".into(),
                customer_email: "a@b.nl".into(),
                customer_address: String::new(),
                notes: String::new(),
                lines: vec![crate::facturatie::Line { description: "Werk".into(), quantity: 1, unit_cents: 100_000, vat_code: "hoog".into() }],
            },
        )
        .unwrap();
        boekhouding::book_invoice(&conn, inv.id, "2026-03-01", "2026-0001", "Klant", &[("hoog", 121_000, 21_000)]).unwrap();
        conn.execute("UPDATE invoices SET status = 'betaald', number = '2026-0001', paid_at = '2026-03-10T09:00:00Z' WHERE id = ?1", [inv.id]).unwrap();
        // Kosten €121 incl. btw en bankkosten €10
        boekhouding::add_manual(&conn, &p, &manual("2026-03-05", "uitgave", "Software", 12_100, "hoog", "Software & abonnementen")).unwrap();
        boekhouding::add_manual(&conn, &p, &manual("2026-03-31", "uitgave", "Bankkosten", 1_000, "geen", "Bank- en betaalkosten")).unwrap();
        // Privé-opname €300
        add_journal(
            &conn,
            &p,
            &NewJournal { day: "2026-03-20".into(), description: "Privé-opname".into(), lines: vec![dr("0510", 30_000), cr(BANK, 30_000)] },
            "memoriaal",
            None,
        )
        .unwrap();
        balanced(&conn);

        let pl = profit_loss(&conn, "2026-01-01", "2026-12-31").unwrap();
        assert_eq!((pl.revenue_cents, pl.costs_cents, pl.result_cents), (100_000, 11_000, 89_000));

        let bs = balance_sheet(&conn, "2026-12-31").unwrap();
        assert_eq!(bs.activa_cents, bs.passiva_cents, "balans sluit niet");
        let get = |v: &[AccountTotal], c: &str| v.iter().find(|a| a.account == c).map(|a| a.balance_cents).unwrap_or(0);
        // Bank: 5.000 + 1.210 − 121 − 10 − 300 = 5.779
        assert_eq!(get(&bs.activa, BANK), 577_900);
        assert_eq!(get(&bs.activa, DEBITEUREN), 0, "factuur is betaald");
        assert_eq!(get(&bs.activa, VOORBELASTING), 2_100);
        assert_eq!(get(&bs.passiva, BTW_TE_BETALEN), 21_000);
        assert_eq!(get(&bs.passiva, "0510"), -30_000);
        assert_eq!(bs.result_cents, 89_000);

        // Vóór de betaling staat de factuur nog bij Debiteuren
        let before = balance_sheet(&conn, "2026-03-05").unwrap();
        assert_eq!(get(&before.activa, DEBITEUREN), 121_000);
        assert_eq!(before.activa_cents, before.passiva_cents);

        let c = card(&conn, BANK, "2026-03-01", "2026-03-31").unwrap();
        assert_eq!(c.opening_cents, 500_000);
        assert_eq!(c.lines.len(), 4);
        assert_eq!(c.closing_cents, 577_900);
    }

    #[test]
    fn journal_must_balance() {
        let (conn, _d, p) = setup();
        let mut j = NewJournal { day: "2026-05-01".into(), description: "Test".into(), lines: vec![dr(BANK, 100), cr(EIGEN_VERMOGEN, 90)] };
        assert!(add_journal(&conn, &p, &j, "memoriaal", None).unwrap_err().contains("niet gelijk"));
        j.lines = vec![dr("9999", 100), cr(EIGEN_VERMOGEN, 100)];
        assert!(add_journal(&conn, &p, &j, "memoriaal", None).unwrap_err().contains("Onbekende"));
        j.lines = vec![Line { account: BANK.into(), debit_cents: 100, credit_cents: 100 }, cr(EIGEN_VERMOGEN, 0)];
        assert!(add_journal(&conn, &p, &j, "memoriaal", None).is_err());
        j.lines = vec![dr(BANK, 100), cr(EIGEN_VERMOGEN, 100)];
        let id = add_journal(&conn, &p, &j, "bank", Some("bank:x")).unwrap();
        assert!(add_journal(&conn, &p, &j, "bank", Some("bank:x")).unwrap_err().contains("bestaat al"));
        assert_eq!(journals(&conn).unwrap().len(), 1);
        delete_journal(&conn, &p, id).unwrap();
        assert!(journals(&conn).unwrap().is_empty());
    }

    #[test]
    fn invoice_paid_via_bank_matches_the_statement() {
        let (conn, _d, p) = setup();
        add_journal(
            &conn,
            &p,
            &NewJournal { day: "2026-10-01".into(), description: "Beginbalans".into(), lines: vec![dr(BANK, 100_000), cr(EIGEN_VERMOGEN, 100_000)] },
            "beginbalans",
            None,
        )
        .unwrap();
        let inv = crate::facturatie::create_concept(
            &conn,
            &p,
            &crate::facturatie::NewInvoice { customer_vat_id: String::new(),
                customer_name: "Van Dijk Advies".into(),
                customer_email: "a@b.nl".into(),
                customer_address: String::new(),
                notes: String::new(),
                lines: vec![crate::facturatie::Line { description: "Werk".into(), quantity: 1, unit_cents: 190_000, vat_code: "hoog".into() }],
            },
        )
        .unwrap();
        boekhouding::book_invoice(&conn, inv.id, "2026-10-05", "2026-0001", "Van Dijk Advies", &[("hoog", 229_900, 39_900)]).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2026-0001' WHERE id = ?1", [inv.id]).unwrap();
        // Afschrift van 21 okt met de betaling (automatisch gekoppeld) en een uitgave
        let camt = include_str!("../tests/camt053-voorbeeld.xml");
        crate::bank::import(&conn, &p, camt.as_bytes()).unwrap();
        let t = crate::bank::list(&conn, false).unwrap().pop().unwrap();
        crate::bank::book(&conn, &p, t.id, "hoog", "Overige kosten", "").unwrap();
        balanced(&conn);
        // 1.000 + 2.299 − 73,70 = 3.225,30 = eindsaldo op het afschrift
        let c = bank_check(&conn).unwrap();
        assert_eq!((c.ledger_cents, c.difference_cents), (322_530, Some(0)));
        // Debiteuren is 0 (factuur betaald) en staat dus niet meer op de balans
        assert!(!balance_sheet(&conn, "2026-10-21").unwrap().activa.iter().any(|a| a.account == DEBITEUREN));
    }

    #[test]
    fn bank_check_compares_with_statement() {
        let (conn, _d, p) = setup();
        add_journal(
            &conn,
            &p,
            &NewJournal { day: "2026-01-01".into(), description: "Beginbalans".into(), lines: vec![dr(BANK, 100_000), cr(EIGEN_VERMOGEN, 100_000)] },
            "beginbalans",
            None,
        )
        .unwrap();
        assert_eq!(bank_check(&conn).unwrap().difference_cents, None);
        conn.execute("INSERT INTO bank_accounts (iban, balance_cents, balance_day, updated_at) VALUES ('NL91ABNA0417164300', 95_000, '2026-02-01', 'x')", [])
            .unwrap();
        let c = bank_check(&conn).unwrap();
        assert_eq!((c.ledger_cents, c.difference_cents), (100_000, Some(-5_000)));
        boekhouding::add_manual(&conn, &p, &manual("2026-01-15", "uitgave", "Kosten", 5_000, "geen", "Overige kosten")).unwrap();
        assert_eq!(bank_check(&conn).unwrap().difference_cents, Some(0));
    }
}
