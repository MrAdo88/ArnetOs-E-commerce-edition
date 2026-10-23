//! ARNET Administratie, fase 5 (B39): de btw-aangifte per rubriek, zoals op het formulier van de
//! Belastingdienst.
//!
//! ARNET dient **nooit** zelf een aangifte in: de gebruiker neemt de bedragen over in Mijn
//! Belastingdienst Zakelijk (of laat dat de boekhouder doen) en zet daarna in ARNET "ingediend".
//! ARNET bewaart dan wat er is aangegeven, boekt de btw in het grootboek over naar 1540 "Af te
//! dragen btw" en laat zien als er later nog iets verandert in dat kwartaal (correctie nodig).
//!
//! Afronden zoals de Belastingdienst toestaat: op hele euro's in je eigen voordeel — omzet en
//! verschuldigde btw naar beneden, voorbelasting naar boven.

use crate::boekhouding::{self, VatOverview};
use crate::db::{err, euro, Cents};
use crate::grootboek::{self, Line, NewJournal, BTW_AANGIFTE, BTW_TE_BETALEN, BTW_VERLEGD, VOORBELASTING};
use crate::store::{append_log, now, Paths};
use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Correcties boven dit bedrag (in euro's btw) moeten met een aparte suppletie.
pub const SUPPLETIE_GRENS: i64 = 1_000;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rubriek {
    /// Bijv. "1a"
    pub code: &'static str,
    pub label: &'static str,
    /// Omzet/grondslag in hele euro's zoals je hem invult (None = dit vak staat niet op het formulier)
    pub base: Option<i64>,
    /// Btw in hele euro's (None = geen btw-vak bij deze rubriek)
    pub vat: Option<i64>,
    /// Exacte bedragen in centen, ter controle
    pub base_cents: Cents,
    pub vat_cents: Cents,
    /// false = ARNET boekt dit (nog) niet; vul zelf aan als het voor jou geldt
    pub tracked: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Filed {
    pub filed_at: String,
    /// Totaal te betalen (negatief = terug) in hele euro's, zoals aangegeven
    pub payable: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Change {
    pub code: String,
    /// "omzet" of "btw"
    pub what: String,
    pub filed: i64,
    pub now: i64,
}

/// Eén regel van de opgaaf intracommunautaire prestaties (ICP): wat je een EU-ondernemer met
/// verlegde btw hebt gefactureerd. Die opgaaf doe je apart bij de Belastingdienst.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IcpLine {
    pub vat_id: String,
    pub name: String,
    /// Hele euro's (naar beneden, zoals rubriek 3b)
    pub amount: i64,
    pub amount_cents: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VatReturn {
    pub quarter: String,
    pub from: String,
    pub until: String,
    pub deadline: String,
    /// Het kwartaal is voorbij: de aangifte kan gedaan worden
    pub ended: bool,
    pub rubrieken: Vec<Rubriek>,
    /// 5a verschuldigde btw, 5b voorbelasting, 5c subtotaal (= totaal; KOR en schattingen doet ARNET niet)
    pub r5a: i64,
    pub r5b: i64,
    pub r5c: i64,
    /// Exact te betalen in centen (zonder afronding)
    pub payable_cents: Cents,
    pub warnings: Vec<String>,
    pub filed: Option<Filed>,
    /// Verschillen tussen wat is aangegeven en hoe het nu in de boeken staat
    pub changes: Vec<Change>,
    /// Verschil in het totaal sinds het indienen (positief = je moet meer betalen)
    pub correction: i64,
    /// Correctie groter dan €1.000: aparte suppletie verplicht
    pub suppletie_required: bool,
    /// ICP-opgaaf: per btw-nummer, uit facturen met verlegde btw
    pub icp: Vec<IcpLine>,
}

/// Naar beneden afronden op hele euro's (ook bij negatieve bedragen: in je voordeel).
fn down(c: Cents) -> i64 {
    c.div_euclid(100)
}

/// Naar boven afronden op hele euro's.
fn up(c: Cents) -> i64 {
    -(-c).div_euclid(100)
}

fn rubrieken(o: &VatOverview) -> Vec<Rubriek> {
    let full = |code, label, l: &boekhouding::Line| Rubriek {
        code,
        label,
        base: Some(down(l.base_cents)),
        vat: Some(down(l.vat_cents)),
        base_cents: l.base_cents,
        vat_cents: l.vat_cents,
        tracked: true,
    };
    let base_only = |code, label, l: &boekhouding::Line| Rubriek {
        code,
        label,
        base: Some(down(l.base_cents)),
        vat: None,
        base_cents: l.base_cents,
        vat_cents: 0,
        tracked: true,
    };
    let empty = |code, label, with_vat: bool| Rubriek {
        code,
        label,
        base: Some(0),
        vat: with_vat.then_some(0),
        base_cents: 0,
        vat_cents: 0,
        tracked: false,
    };
    vec![
        full("1a", "Leveringen/diensten belast met hoog tarief", &o.r1a),
        full("1b", "Leveringen/diensten belast met laag tarief", &o.r1b),
        empty("1c", "Leveringen/diensten belast met overige tarieven, behalve 0%", true),
        empty("1d", "Privégebruik", true),
        base_only("1e", "Leveringen/diensten belast met 0% of niet bij u belast", &o.r1e),
        empty("2a", "Leveringen/diensten waarbij de btw naar u is verlegd (binnenland)", true),
        empty("3a", "Leveringen naar landen buiten de EU (uitvoer)", false),
        base_only("3b", "Leveringen naar of diensten in landen binnen de EU", &o.r3b),
        empty("3c", "Installatie/afstandsverkopen binnen de EU", false),
        full("4a", "Leveringen/diensten uit landen buiten de EU", &o.r4a),
        full("4b", "Leveringen/diensten uit landen binnen de EU", &o.r4b),
    ]
}

fn snapshot_map(rs: &[Rubriek], r5b: i64) -> BTreeMap<String, i64> {
    let mut m = BTreeMap::new();
    for r in rs {
        if let Some(b) = r.base {
            m.insert(format!("{}:omzet", r.code), b);
        }
        if let Some(v) = r.vat {
            m.insert(format!("{}:btw", r.code), v);
        }
    }
    m.insert("5b:btw".into(), r5b);
    m
}

pub fn get(conn: &Connection, quarter: &str, today: NaiveDate) -> Result<VatReturn, String> {
    let o = boekhouding::vat_overview(conn, quarter)?;
    let rs = rubrieken(&o);
    let r5a: i64 = rs.iter().filter_map(|r| r.vat).sum();
    let r5b = up(o.r5b);
    let r5c = r5a - r5b;

    let mut warnings = Vec::new();
    if o.foreign.base_cents != 0 {
        warnings.push(format!(
            "Verkopen met een buitenlands btw-tarief ({} omzet, {} btw) horen niet in deze aangifte maar in de OSS-aangifte (éénloketsysteem). Controleer dit met je boekhouder.",
            euro(o.foreign.base_cents),
            euro(o.foreign.vat_cents)
        ));
    }
    if o.unchecked_expenses > 0 {
        warnings.push(format!(
            "{} uitgave(n) zonder btw. Staat er op de factuur wel btw, pas het tarief dan aan: dat scheelt je geld (voorbelasting).",
            o.unchecked_expenses
        ));
    }
    if o.other_currency > 0 {
        warnings.push(format!(
            "{} boeking(en) in {} tellen niet mee. Reken ze om naar euro's en boek ze zelf.",
            o.other_currency,
            o.other_currency_code.clone().unwrap_or_else(|| "een andere valuta".into())
        ));
    }

    let stored: Option<(String, i64, String)> = conn
        .query_row("SELECT filed_at, payable, snapshot FROM vat_returns WHERE quarter = ?1", [quarter], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?;
    let mut changes = Vec::new();
    let mut correction = 0;
    let filed = match stored {
        Some((filed_at, payable, snapshot)) => {
            let then: BTreeMap<String, i64> = serde_json::from_str(&snapshot).map_err(|e| e.to_string())?;
            let now_map = snapshot_map(&rs, r5b);
            for (key, value) in &now_map {
                let before = then.get(key).copied().unwrap_or(0);
                if before != *value {
                    let (code, what) = key.split_once(':').unwrap_or((key, ""));
                    changes.push(Change { code: code.into(), what: what.into(), filed: before, now: *value });
                }
            }
            correction = r5c - payable;
            Some(Filed { filed_at, payable })
        }
        None => None,
    };

    let icp = icp_lines(conn, &o.from, &o.until)?;
    let unlinked = o.r3b.base_cents - icp.iter().map(|l| l.amount_cents).sum::<Cents>();
    if unlinked != 0 {
        warnings.push(format!(
            "{} omzet in 3b komt niet van een ARNET-factuur met verlegde btw. Zet die zelf op de ICP-opgaaf, met het btw-nummer van de klant.",
            euro(unlinked)
        ));
    }
    if !icp.is_empty() {
        warnings.push("Je hebt verkopen met verlegde btw aan EU-ondernemers: doe naast deze aangifte ook de opgaaf ICP (intracommunautaire prestaties), met dezelfde termijn.".into());
    }

    let ended = today.format("%Y-%m-%d").to_string() > o.until;
    Ok(VatReturn {
        quarter: o.quarter.clone(),
        from: o.from.clone(),
        until: o.until.clone(),
        deadline: o.deadline.clone(),
        ended,
        rubrieken: rs,
        r5a,
        r5b,
        r5c,
        payable_cents: o.payable_cents,
        warnings,
        filed,
        suppletie_required: correction.abs() > SUPPLETIE_GRENS,
        changes,
        correction,
        icp,
    })
}

/// ICP-regels van een periode: verstuurde facturen met verlegde btw, per btw-nummer van de klant.
pub fn icp_lines(conn: &Connection, from: &str, until: &str) -> Result<Vec<IcpLine>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT i.customer_vat_id, MAX(i.customer_name), SUM(t.gross_cents) FROM transactions t \
             JOIN invoices i ON t.source_ref = 'factuur:' || i.id || ':verlegd' \
             WHERE t.source = 'factuur' AND t.kind = 'inkomst' AND t.vat_code = 'verlegd' AND t.currency = 'EUR' AND t.day BETWEEN ?1 AND ?2 \
             GROUP BY i.customer_vat_id ORDER BY i.customer_vat_id",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![from, until], |r| {
            let cents: Cents = r.get(2)?;
            Ok(IcpLine { vat_id: r.get(0)?, name: r.get(1)?, amount: down(cents), amount_cents: cents })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn get_today(conn: &Connection, quarter: &str) -> Result<VatReturn, String> {
    get(conn, quarter, chrono::Local::now().date_naive())
}

/// Debet (positief) of credit (negatief) op een rekening; 0 wordt overgeslagen.
fn push(lines: &mut Vec<Line>, account: &str, debit: Cents) {
    if debit > 0 {
        lines.push(Line { account: account.into(), debit_cents: debit, credit_cents: 0 });
    } else if debit < 0 {
        lines.push(Line { account: account.into(), debit_cents: 0, credit_cents: -debit });
    }
}

/// De gebruiker heeft de aangifte zelf ingediend: bewaar wat er is aangegeven en boek de btw van
/// het kwartaal over naar 1540 Af te dragen btw (afrondingsverschil naar de resultatenrekening).
pub fn mark_filed(conn: &Connection, paths: &Paths, quarter: &str, today: NaiveDate) -> Result<VatReturn, String> {
    let r = get(conn, quarter, today)?;
    if !r.ended {
        return Err(format!("Het kwartaal {quarter} is nog niet voorbij; de aangifte kan pas daarna"));
    }
    if r.filed.is_some() {
        return Err(format!("De aangifte over {quarter} staat al op ingediend"));
    }
    let o = boekhouding::vat_overview(conn, quarter)?;
    let snapshot = serde_json::to_string(&snapshot_map(&r.rubrieken, r.r5b)).map_err(|e| e.to_string())?;

    // Overboeking van de btw-rekeningen naar 1540, met de exacte bedragen van dit kwartaal
    let due_dutch = o.r1a.vat_cents + o.r1b.vat_cents;
    let reverse = o.r4a.vat_cents + o.r4b.vat_cents;
    let mut lines = Vec::new();
    push(&mut lines, BTW_TE_BETALEN, due_dutch);
    push(&mut lines, BTW_VERLEGD, reverse);
    push(&mut lines, VOORBELASTING, -o.r5b);
    push(&mut lines, BTW_AANGIFTE, -(r.r5c * 100));
    // Wat overblijft is het afrondingsverschil (meestal in je voordeel)
    let rest = due_dutch + reverse - o.r5b - r.r5c * 100;
    push(&mut lines, if rest > 0 { "8900" } else { "4990" }, -rest);

    conn.execute("INSERT INTO vat_returns (quarter, filed_at, payable, snapshot) VALUES (?1, ?2, ?3, ?4)", params![quarter, now(), r.r5c, snapshot])
        .map_err(err)?;
    if lines.len() >= 2 {
        let j = NewJournal { day: r.until.clone(), description: format!("Btw-aangifte {quarter}"), lines };
        if let Err(e) = grootboek::add_journal(conn, paths, &j, "btw-aangifte", Some(&format!("btw:{quarter}"))) {
            // Niets half laten staan
            conn.execute("DELETE FROM vat_returns WHERE quarter = ?1", [quarter]).map_err(err)?;
            return Err(e);
        }
    }
    let what = if r.r5c >= 0 { format!("te betalen €{}", r.r5c) } else { format!("terug te krijgen €{}", -r.r5c) };
    append_log(paths, "gebruiker", "Btw-aangifte ingediend (door gebruiker)", &format!("{quarter}: {what}"))?;
    get(conn, quarter, today)
}

pub fn mark_filed_today(conn: &Connection, paths: &Paths, quarter: &str) -> Result<VatReturn, String> {
    mark_filed(conn, paths, quarter, chrono::Local::now().date_naive())
}

/// Terugzetten (bijv. per ongeluk op ingediend gezet): de overboeking gaat ook weg.
pub fn unmark_filed(conn: &Connection, paths: &Paths, quarter: &str) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    let n = tx.execute("DELETE FROM vat_returns WHERE quarter = ?1", [quarter]).map_err(err)?;
    if n == 0 {
        return Err("Deze aangifte staat niet op ingediend".into());
    }
    let r = format!("btw:{quarter}");
    tx.execute("DELETE FROM journal_lines WHERE journal_id IN (SELECT id FROM journal WHERE source_ref = ?1)", [&r]).map_err(err)?;
    tx.execute("DELETE FROM journal WHERE source_ref = ?1", [&r]).map_err(err)?;
    tx.commit().map_err(err)?;
    append_log(paths, "gebruiker", "Btw-aangifte teruggezet", quarter)
}

/// Kwartalen die al op ingediend staan.
pub fn filed_quarters(conn: &Connection) -> Result<Vec<String>, String> {
    let mut stmt = conn.prepare("SELECT quarter FROM vat_returns ORDER BY quarter").map_err(err)?;
    let rows = stmt.query_map([], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boekhouding::{add_manual, Manual, HOOG, INKOMST, LAAG, NUL, UITGAVE_KIND, VERLEGD, VERLEGD_BUITEN_EU};

    fn setup() -> (Connection, tempfile::TempDir, Paths) {
        let conn = crate::db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        (conn, dir, p)
    }

    #[allow(clippy::too_many_arguments)]
    fn book(conn: &Connection, p: &Paths, day: &str, kind: &str, desc: &str, gross: Cents, code: &str, category: &str) {
        add_manual(conn, p, &Manual { day: day.into(), kind: kind.into(), description: desc.into(), gross_cents: gross, vat_code: code.into(), category: category.into() }).unwrap();
    }

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn quarter(conn: &Connection, p: &Paths) {
        book(conn, p, "2026-07-10", INKOMST, "Advies", 12_150, HOOG, "Overige inkomsten"); // 100,41 + 21,09
        book(conn, p, "2026-07-11", INKOMST, "Boek", 10_950, LAAG, "Overige inkomsten"); // 100,46 + 9,04
        book(conn, p, "2026-07-12", INKOMST, "Workshop export", 5_000, NUL, "Overige inkomsten");
        book(conn, p, "2026-07-13", INKOMST, "Website voor klant in België", 80_000, VERLEGD, "Overige inkomsten");
        book(conn, p, "2026-08-01", UITGAVE_KIND, "Google Ads", 20_000, VERLEGD, "Advertenties"); // 42,00
        book(conn, p, "2026-08-02", UITGAVE_KIND, "Hosting uit de VS", 1_999, VERLEGD_BUITEN_EU, "Software & abonnementen"); // 4,20
        book(conn, p, "2026-08-03", UITGAVE_KIND, "Laptop", 121_000, HOOG, "Overige kosten"); // 210,00
    }

    #[test]
    fn all_boxes_rounded_in_your_favour() {
        let (conn, _d, p) = setup();
        quarter(&conn, &p);
        let r = get(&conn, "2026-Q3", day("2026-10-05")).unwrap();
        let b = |c: &str| r.rubrieken.iter().find(|x| x.code == c).unwrap().clone();
        assert_eq!((b("1a").base, b("1a").vat), (Some(100), Some(21)), "100,41 / 21,09 naar beneden");
        assert_eq!((b("1b").base, b("1b").vat), (Some(100), Some(9)));
        assert_eq!((b("1e").base, b("1e").vat), (Some(50), None));
        assert_eq!((b("3b").base, b("3b").vat), (Some(800), None), "verlegd naar de EU-klant, geen btw");
        assert_eq!((b("4a").base, b("4a").vat), (Some(19), Some(4)));
        assert_eq!((b("4b").base, b("4b").vat), (Some(200), Some(42)));
        assert!(!b("2a").tracked && b("1a").tracked);
        assert_eq!(r.rubrieken.len(), 11);
        // 5a = 21 + 9 + 4 + 42 = 76; 5b = 42 + 4,20 + 210 = 256,20 → 257 (naar boven)
        assert_eq!((r.r5a, r.r5b, r.r5c), (76, 257, -181));
        assert!(r.ended && r.filed.is_none() && r.changes.is_empty());
        assert!(!get(&conn, "2026-Q3", day("2026-09-30")).unwrap().ended);
    }

    #[test]
    fn filing_books_to_1540_and_shows_later_changes() {
        let (conn, _d, p) = setup();
        quarter(&conn, &p);
        assert!(mark_filed(&conn, &p, "2026-Q3", day("2026-09-30")).unwrap_err().contains("nog niet voorbij"));
        let r = mark_filed(&conn, &p, "2026-Q3", day("2026-10-05")).unwrap();
        assert_eq!(r.filed.as_ref().unwrap().payable, -181);
        assert!(mark_filed(&conn, &p, "2026-Q3", day("2026-10-05")).unwrap_err().contains("al op ingediend"));
        // Grootboek: btw-rekeningen van het kwartaal leeg, 1540 = −181 (terug te krijgen), balans sluit
        let at = "2026-09-30";
        let bal = |a: &str| grootboek::card(&conn, a, "", at).unwrap().closing_cents;
        assert_eq!((bal("1500"), bal("1510"), bal("1520")), (0, 0, 0));
        assert_eq!(bal("1540"), -18_100);
        let bs = grootboek::balance_sheet(&conn, at).unwrap();
        assert_eq!(bs.activa_cents, bs.passiva_cents);
        // De overboeking kan niet los verwijderd worden
        let jid = grootboek::journals(&conn).unwrap().into_iter().find(|j| j.source == "btw-aangifte").unwrap().journal_id.unwrap();
        assert!(grootboek::delete_journal(&conn, &p, jid).unwrap_err().contains("btw-aangifte"));

        // Later nog een verkoop in Q3 geboekt → verschil zichtbaar, kleiner dan €1.000
        book(&conn, &p, "2026-09-15", INKOMST, "Vergeten factuur", 60_500, HOOG, "Overige inkomsten"); // 500 + 105
        let r = get(&conn, "2026-Q3", day("2026-10-20")).unwrap();
        assert!(r.changes.iter().any(|c| c.code == "1a" && c.what == "btw" && c.filed == 21 && c.now == 126));
        assert_eq!(r.correction, 105);
        assert!(!r.suppletie_required);
        book(&conn, &p, "2026-09-16", INKOMST, "Grote opdracht", 605_000, HOOG, "Overige inkomsten"); // + 1.050 btw
        assert!(get(&conn, "2026-Q3", day("2026-10-20")).unwrap().suppletie_required);

        unmark_filed(&conn, &p, "2026-Q3").unwrap();
        assert!(grootboek::journals(&conn).unwrap().iter().all(|j| j.source != "btw-aangifte"));
        assert!(get(&conn, "2026-Q3", day("2026-10-20")).unwrap().filed.is_none());
        assert!(unmark_filed(&conn, &p, "2026-Q3").is_err());
        assert_eq!(filed_quarters(&conn).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn rounding_difference_goes_to_the_result() {
        let (conn, _d, p) = setup();
        book(&conn, &p, "2026-04-02", INKOMST, "Verkoop", 12_199, HOOG, "Overige inkomsten"); // btw 21,17 → 21
        mark_filed(&conn, &p, "2026-Q2", day("2026-07-01")).unwrap();
        let bal = |a: &str| grootboek::card(&conn, a, "", "2026-06-30").unwrap().closing_cents;
        assert_eq!((bal("1500"), bal("1540"), bal("8900")), (0, 2_100, 10_082 + 17));
        // Leeg kwartaal: ingediend zonder boeking
        mark_filed(&conn, &p, "2026-Q1", day("2026-07-01")).unwrap();
        assert_eq!(filed_quarters(&conn).unwrap(), vec!["2026-Q1".to_string(), "2026-Q2".to_string()]);
    }
}
