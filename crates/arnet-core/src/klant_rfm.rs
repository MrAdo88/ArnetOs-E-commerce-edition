//! Klant-RFM & Win-Back Radar:
//!
//! Analyseert uitsluitend echte lokale factuur- en relatiegegevens om te tonen:
//! - Wie je beste terugkerende VIP-klanten zijn (`kampioen`, `loyaal`, `groeier`)
//! - Welke waardevolle klanten te lang stil zijn (`risico` > 45 dagen, `slapend` > 90 dagen)
//! - Herhaalaankooppercentage en concentratierisico (% omzet uit grootste klant)
//! - 1-klik veilig Win-Back of VIP-voorstel klaarzetten via `approvals.rs` (nooit direct mailen).

use crate::approvals::{self, Request, ACTIE};
use crate::db::{euro, Cents};
use crate::facturatie;
use crate::offertes;
use crate::relaties;
use crate::store::{append_log, Paths};
use crate::tasks;
use chrono::{Local, NaiveDate};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const ACTOR: &str = "Klant-RFM Radar";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CustomerRfm {
    pub key: String,
    pub relation_id: Option<i64>,
    pub name: String,
    pub email: String,
    pub orders_count: usize,
    pub total_revenue_cents: Cents,
    pub avg_order_cents: Cents,
    pub last_order_date: String,
    pub days_since_last: i64,
    pub open_invoices_count: usize,
    pub open_deals_count: usize,
    /// RFM-scores 1 t/m 5
    pub r_score: u8,
    pub f_score: u8,
    pub m_score: u8,
    /// "kampioen" | "loyaal" | "groeier" | "risico" | "slapend" | "nieuw"
    pub segment: String,
    pub segment_label: String,
    pub recommended_action: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SegmentSummary {
    pub segment: String,
    pub label: String,
    pub count: usize,
    pub revenue_cents: Cents,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CustomerRadarOverview {
    pub generated_date: String,
    pub total_customers: usize,
    pub repeat_customers: usize,
    /// Percentage terugkerende klanten (`None` als er nog geen klanten met omzet zijn).
    pub repeat_rate_pct: Option<i64>,
    pub total_revenue_cents: Cents,
    /// Percentage van de omzet uit de grootste klant (concentratierisico).
    pub top_customer_share_pct: Option<i64>,
    pub at_risk_count: usize,
    pub at_risk_revenue_cents: Cents,
    pub segments: Vec<SegmentSummary>,
    pub customers: Vec<CustomerRfm>,
}

fn norm_key(name: &str, email: &str) -> String {
    let e = email.trim().to_lowercase();
    if !e.is_empty() {
        return format!("email:{e}");
    }
    let n: String = name
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("name:{n}")
}

fn recency_score(days: i64) -> u8 {
    match days {
        ..=14 => 5,
        15..=30 => 4,
        31..=60 => 3,
        61..=120 => 2,
        _ => 1,
    }
}

fn frequency_score(orders: usize) -> u8 {
    match orders {
        5.. => 5,
        3..=4 => 4,
        2 => 3,
        1 => 2,
        _ => 1,
    }
}

fn monetary_score(cents: Cents, max_cents: Cents) -> u8 {
    if max_cents <= 0 || cents <= 0 {
        return 1;
    }
    let pct = (cents * 100) / max_cents;
    match pct {
        70.. => 5,
        40..=69 => 4,
        20..=39 => 3,
        8..=19 => 2,
        _ => 1,
    }
}

fn classify(r: u8, f: u8, m: u8, days: i64, orders: usize) -> (&'static str, &'static str, &'static str) {
    if r >= 4 && f >= 4 && m >= 4 {
        ("kampioen", "Kampioen (VIP)", "Bedank persoonlijk of bied exclusieve voorrang / VIP-aanbod aan.")
    } else if r >= 3 && f >= 3 {
        ("loyaal", "Loyale klant", "Vraag om een review of stel een passend vervolg- of bundelaanbod voor.")
    } else if days > 90 {
        ("slapend", "Slapend", "Stuur een vriendelijke 'lang niet gezien'-check-in met een concreet haakje.")
    } else if days > 45 && (f >= 3 || m >= 3) {
        ("risico", "Dreigt weg te vallen", "Neem deze week proactief contact op voordat deze klant naar een concurrent gaat.")
    } else if orders == 1 && days <= 30 {
        ("nieuw", "Nieuwe klant", "Stuur een korte onboarding/check-in zodat de 1e aankoop leidt tot een 2e.")
    } else {
        ("groeier", "Potentiële VIP", "Bouw de relatie uit met een gerichte vervolgofferte of periodieke afspraak.")
    }
}

pub fn overview(conn: &Connection) -> Result<CustomerRadarOverview, String> {
    overview_at(conn, Local::now().date_naive())
}

pub fn overview_at(conn: &Connection, today: NaiveDate) -> Result<CustomerRadarOverview, String> {
    let today_s = today.format("%Y-%m-%d").to_string();
    let relations = relaties::list(conn, true)?;
    let quotes = offertes::list(conn)?;
    let invoices = facturatie::list(conn, 5_000)?;

    struct Acc {
        relation_id: Option<i64>,
        name: String,
        email: String,
        orders: usize,
        revenue: Cents,
        last_date: String,
        open_invoices: usize,
    }

    let mut map: BTreeMap<String, Acc> = BTreeMap::new();
    for inv in invoices
        .into_iter()
        .filter(|i| i.status == facturatie::VERSTUURD || i.status == facturatie::BETAALD)
    {
        let key = norm_key(&inv.customer_name, &inv.customer_email);
        if key == "name:" {
            continue;
        }
        let date = inv
            .issue_date
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| inv.created_at.chars().take(10).collect());
        let entry = map.entry(key).or_insert_with(|| Acc {
            relation_id: None,
            name: inv.customer_name.trim().to_string(),
            email: inv.customer_email.trim().to_string(),
            orders: 0,
            revenue: 0,
            last_date: date.clone(),
            open_invoices: 0,
        });
        entry.orders += 1;
        entry.revenue += inv.totals.total_cents;
        if inv.status == facturatie::VERSTUURD {
            entry.open_invoices += 1;
        }
        if date > entry.last_date {
            entry.last_date = date;
        }
        if entry.email.is_empty() && !inv.customer_email.trim().is_empty() {
            entry.email = inv.customer_email.trim().to_string();
        }
    }

    // Koppel relatie-ID's op e-mail of genormaliseerde naam
    for rel in &relations {
        let k_email = norm_key(&rel.name, &rel.email);
        let k_name = norm_key(&rel.name, "");
        let matched = if map.contains_key(&k_email) {
            Some(k_email)
        } else if map.contains_key(&k_name) {
            Some(k_name)
        } else {
            None
        };
        if let Some(k) = matched {
            if let Some(acc) = map.get_mut(&k) {
                acc.relation_id = Some(rel.id);
                if acc.email.is_empty() && !rel.email.is_empty() {
                    acc.email = rel.email.clone();
                }
            }
        }
    }

    let max_rev = map.values().map(|a| a.revenue).max().unwrap_or(0);
    let mut customers = Vec::with_capacity(map.len());
    for (key, acc) in map {
        let last_nd = NaiveDate::parse_from_str(&acc.last_date, "%Y-%m-%d").unwrap_or(today);
        let days = (today - last_nd).num_days().max(0);
        let r = recency_score(days);
        let f = frequency_score(acc.orders);
        let m = monetary_score(acc.revenue, max_rev);
        let (segment, label, action) = classify(r, f, m, days, acc.orders);
        let open_deals = quotes
            .iter()
            .filter(|q| {
                matches!(q.status.as_str(), "concept" | "verstuurd" | "geaccepteerd")
                    && (acc.relation_id.is_some_and(|rid| q.relation_id == rid)
                        || norm_key(&q.relation_name, "") == key)
            })
            .count();
        customers.push(CustomerRfm {
            key,
            relation_id: acc.relation_id,
            name: acc.name,
            email: acc.email,
            orders_count: acc.orders,
            total_revenue_cents: acc.revenue,
            avg_order_cents: if acc.orders > 0 { acc.revenue / acc.orders as Cents } else { 0 },
            last_order_date: acc.last_date,
            days_since_last: days,
            open_invoices_count: acc.open_invoices,
            open_deals_count: open_deals,
            r_score: r,
            f_score: f,
            m_score: m,
            segment: segment.into(),
            segment_label: label.into(),
            recommended_action: action.into(),
        });
    }

    customers.sort_by(|a, b| b.total_revenue_cents.cmp(&a.total_revenue_cents).then(a.name.cmp(&b.name)));

    let total_customers = customers.len();
    let repeat_customers = customers.iter().filter(|c| c.orders_count >= 2).count();
    let repeat_rate_pct = (total_customers > 0).then(|| ((repeat_customers as i64 * 100) + (total_customers as i64 / 2)) / total_customers as i64);
    let total_revenue_cents: Cents = customers.iter().map(|c| c.total_revenue_cents).sum();
    let top_customer_share_pct = (total_revenue_cents > 0)
        .then(|| customers.first().map(|c| (c.total_revenue_cents * 100 + total_revenue_cents / 2) / total_revenue_cents))
        .flatten();
    let at_risk_count = customers.iter().filter(|c| c.segment == "risico" || c.segment == "slapend").count();
    let at_risk_revenue_cents: Cents = customers
        .iter()
        .filter(|c| c.segment == "risico" || c.segment == "slapend")
        .map(|c| c.total_revenue_cents)
        .sum();

    let order = [
        ("kampioen", "Kampioenen (VIP)"),
        ("loyaal", "Loyale klanten"),
        ("groeier", "Potentiële VIP"),
        ("nieuw", "Nieuwe klanten"),
        ("risico", "Dreigt weg te vallen"),
        ("slapend", "Slapend"),
    ];
    let segments = order
        .into_iter()
        .map(|(seg, label)| {
            let matching: Vec<&CustomerRfm> = customers.iter().filter(|c| c.segment == seg).collect();
            SegmentSummary {
                segment: seg.into(),
                label: label.into(),
                count: matching.len(),
                revenue_cents: matching.iter().map(|c| c.total_revenue_cents).sum(),
            }
        })
        .collect();

    Ok(CustomerRadarOverview {
        generated_date: today_s,
        total_customers,
        repeat_customers,
        repeat_rate_pct,
        total_revenue_cents,
        top_customer_share_pct,
        at_risk_count,
        at_risk_revenue_cents,
        segments,
        customers,
    })
}

/// Zet een persoonlijk Win-Back of VIP-actievoorstel klaar bij Goedkeuringen (verstuurt NOOIT zelf).
pub fn propose_action(conn: &Connection, paths: &Paths, customer_name: &str, segment: &str, note: &str) -> Result<approvals::Approval, String> {
    let name = customer_name.trim();
    if name.is_empty() {
        return Err("Geen klantnaam opgegeven".into());
    }
    let kind_label = match segment {
        "risico" | "slapend" => "Win-Back actie",
        "kampioen" => "VIP-waardering",
        _ => "Klantopvolging",
    };
    let draft = if note.trim().is_empty() {
        match segment {
            "risico" | "slapend" => format!(
                "Beste {name},\n\nHet is even geleden sinds onze laatste samenwerking. Ik was benieuwd hoe het gaat en of we ergens bij kunnen helpen met een nieuw voorstel.\n\nMet vriendelijke groet,\n[Jouw naam]"
            ),
            "kampioen" => format!(
                "Beste {name},\n\nHartelijk dank voor het vertrouwen en de fijne samenwerking. Als vaste klant geven we je graag als eerste toegang tot [jouw voordeel/nieuwe aanbod].\n\nMet vriendelijke groet,\n[Jouw naam]"
            ),
            _ => format!(
                "Beste {name},\n\nBedankt voor je recente opdracht! Laat het gerust weten als we ergens mee kunnen meedenken voor een volgende stap.\n\nMet vriendelijke groet,\n[Jouw naam]"
            ),
        }
    } else {
        note.trim().chars().take(1500).collect()
    };

    let title = format!("{kind_label} voor {name}");
    let t = tasks::create(conn, "klantenservice", &title, &draft, false)?;
    let approval = approvals::request(
        conn,
        paths,
        Request {
            task_id: t.id,
            agent_id: "klantenservice",
            kind: ACTIE,
            title: &title,
            detail: &format!("Conceptbericht (wordt pas verstuurd na jouw akkoord):\n\n{draft}"),
            amount_cents: None,
            platform: None,
        },
    )?;
    append_log(paths, ACTOR, "Klantactie voorgesteld", &format!("{title} (goedkeuring #{})", approval.id))?;
    Ok(approval)
}

pub fn summary_text(conn: &Connection) -> Result<String, String> {
    let o = overview(conn)?;
    if o.total_customers == 0 {
        return Ok("Nog geen verstuurde of betaalde facturen om klant-RFM mee te berekenen.".into());
    }
    let mut lines = vec![format!(
        "Klant-RFM Radar ({}): {} klanten, totale omzet {}, {} terugkerend ({}%).",
        o.generated_date,
        o.total_customers,
        euro(o.total_revenue_cents),
        o.repeat_customers,
        o.repeat_rate_pct.unwrap_or(0)
    )];
    if let Some(share) = o.top_customer_share_pct {
        lines.push(format!("- Grootste klant aandeel: {share}% van totale factuuromzet."));
    }
    if o.at_risk_count > 0 {
        lines.push(format!(
            "- Aandacht: {} klant(en) dreigen weg te vallen of slapen (historische waarde {}).",
            o.at_risk_count,
            euro(o.at_risk_revenue_cents)
        ));
    }
    lines.push("Topklanten:".into());
    for c in o.customers.iter().take(5) {
        lines.push(format!(
            "• {} [{}] — {} ({} facturen, {} dagen geleden, RFM {}/{}/{})",
            c.name,
            c.segment_label,
            euro(c.total_revenue_cents),
            c.orders_count,
            c.days_since_last,
            c.r_score,
            c.f_score,
            c.m_score
        ));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::store::Paths;

    fn test_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("cfg"), data_dir: dir.path().join("data") };
        (dir, p)
    }

    #[test]
    fn computes_rfm_segments_and_creates_safe_winback_approval() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let today = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();

        // Klant A: Kampioen (3 facturen recent, hoge omzet)
        for (id, date, amt) in [(1, "2026-09-10", 200_000), (2, "2026-10-15", 200_000), (3, "2026-11-12", 200_000)] {
            conn.execute(
                "INSERT INTO invoices (id, number, customer_name, customer_email, customer_address, notes, issue_date, due_date, status, created_at)
                 VALUES (?1, ?2, 'TopKlant BV', 'top@klant.nl', '', '', ?3, ?3, 'betaald', ?3)",
                rusqlite::params![id, format!("2026-{id:04}"), date],
            ).unwrap();
            conn.execute(
                "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code) VALUES (?1, 'Retainer', 1, ?2, 'hoog')",
                rusqlite::params![id, amt],
            ).unwrap();
        }
        // Klant B: Slapend (120 dagen geleden)
        conn.execute(
            "INSERT INTO invoices (id, number, customer_name, customer_email, customer_address, notes, issue_date, due_date, status, created_at)
             VALUES (4, '2026-0004', 'OudeKlant', 'oud@klant.nl', '', '', '2026-07-01', '2026-07-15', 'betaald', '2026-07-01T10:00:00Z')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code) VALUES (4, 'Project', 1, 100000, 'hoog')",
            [],
        ).unwrap();

        let o = overview_at(&conn, today).unwrap();
        assert_eq!(o.total_customers, 2);
        assert_eq!(o.repeat_customers, 1);
        assert_eq!(o.repeat_rate_pct, Some(50));
        assert_eq!(o.at_risk_count, 1);
        assert_eq!(o.customers[0].name, "TopKlant BV");
        assert_eq!(o.customers[0].segment, "kampioen");
        assert_eq!(o.customers[1].name, "OudeKlant");
        assert_eq!(o.customers[1].segment, "slapend");

        let ap = propose_action(&conn, &paths, "OudeKlant", "slapend", "").unwrap();
        assert_eq!(ap.status, approvals::WACHT);
        assert!(ap.title.contains("Win-Back"));
        assert!(summary_text(&conn).unwrap().contains("TopKlant BV"));
    }
}
