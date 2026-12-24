//! ARNET Cashflow & Liquiditeitsradar:
//!
//! Brengt bestaande lokale gegevens samen tot één eerlijk liquiditeitsoverzicht:
//! - Actueel banksaldo uit `bank_accounts` (nooit verzonnen; zonder afschrift = `None`)
//! - Openstaande verkoopfacturen (`invoices`, status `verstuurd`)
//! - Openstaande inkoopfacturen (`purchases`, onbetaald)
//! - BTW-spaarpot van het lopende kwartaal (`btwaangifte::get`)
//! - Terugkerende vaste lasten en inkomsten (`recurring_cashflow`) + herkenning uit bankafschriften
//! - Gewogen CRM-pijplijn (`crm_deals`, apart getoond als mogelijk extra — nooit als zeker geld)
//! - 30/60/90-dagen weekvoorspelling, runway/burn-rate en Wat-als scenario-simulator.
//!
//! Veiligheid: deze module rekent en plant uitsluitend lokaal. Er worden nooit betalingen gedaan
//! en nooit externe API's aangeroepen. Alle bedragen zijn gehele eurocenten (`Cents = i64`).

use crate::bank;
use crate::boekhouding;
use crate::btwaangifte;
use crate::db::{err, euro, Cents};
use crate::facturatie;
use crate::inkoop;
use crate::offertes;
use crate::store::{append_log, now, Paths};
use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const KINDS: [&str; 2] = ["uitgave", "inkomst"];
pub const FREQUENCIES: [&str; 3] = ["maandelijks", "kwartaal", "jaarlijks"];
pub const DEFAULT_BUFFER_CENTS: Cents = 100_000; // €1.000,00 waarschuwingsgrens
const ACTOR: &str = "Cashflow-radar";

#[derive(Clone, Debug, Deserialize)]
pub struct NewRecurringItem {
    pub title: String,
    /// "uitgave" of "inkomst"
    pub kind: String,
    #[serde(default = "default_category")]
    pub category: String,
    pub amount_cents: Cents,
    /// "maandelijks", "kwartaal" of "jaarlijks"
    #[serde(default = "default_frequency")]
    pub frequency: String,
    #[serde(default = "default_day")]
    pub day_of_month: u8,
    #[serde(default)]
    pub notes: String,
}

fn default_category() -> String {
    "Software & abonnementen".into()
}

fn default_frequency() -> String {
    "maandelijks".into()
}

fn default_day() -> u8 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RecurringItem {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub category: String,
    pub amount_cents: Cents,
    /// Omgerekend naar maandelijks bedrag in gehele centen.
    pub monthly_cents: Cents,
    pub frequency: String,
    pub day_of_month: u8,
    pub active: bool,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BankSuggestion {
    pub counterparty: String,
    /// "uitgave" of "inkomst"
    pub kind: String,
    pub avg_amount_cents: Cents,
    pub occurrences: usize,
    pub months_seen: usize,
    pub typical_day: u8,
    pub last_day: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VatReserve {
    pub quarter: String,
    pub deadline: String,
    /// Positief = af te dragen aan Belastingdienst, negatief = terug te ontvangen.
    pub payable_cents: Cents,
    pub filed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CrmPipelineSummary {
    pub open_deals: usize,
    pub total_cents: Cents,
    pub weighted_cents: Cents,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CashflowEvent {
    pub date: String,
    pub label: String,
    /// "inkomst" of "uitgave"
    pub kind: String,
    /// "factuur" | "inkoop" | "btw" | "vast"
    pub source: String,
    pub amount_cents: Cents,
    pub overdue: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CashflowPeriod {
    pub label: String,
    pub from_date: String,
    pub to_date: String,
    pub in_cents: Cents,
    pub out_cents: Cents,
    pub net_cents: Cents,
    /// Verwacht eindsaldo van deze week (`None` als er geen banksaldo bekend is).
    pub closing_balance_cents: Option<Cents>,
    pub events: Vec<CashflowEvent>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CashflowAlert {
    /// "gevaar" | "waarschuwing" | "info"
    pub severity: String,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CashflowOverview {
    pub horizon_days: i64,
    pub generated_date: String,
    /// Totaal banksaldo over bekende rekeningen; `None` als nog geen afschrift met saldo is ingelezen.
    pub bank_balance_cents: Option<Cents>,
    pub bank_balance_day: Option<String>,
    pub open_receivables_cents: Cents,
    pub open_receivables_count: usize,
    pub overdue_receivables_cents: Cents,
    pub overdue_receivables_count: usize,
    pub open_payables_cents: Cents,
    pub open_payables_count: usize,
    pub overdue_payables_cents: Cents,
    pub overdue_payables_count: usize,
    pub vat_reserve: VatReserve,
    /// Banksaldo minus openstaande inkoop en nog niet ingediende te betalen BTW (`None` zonder banksaldo).
    pub free_cash_cents: Option<Cents>,
    pub monthly_fixed_in_cents: Cents,
    pub monthly_fixed_out_cents: Cents,
    pub monthly_net_fixed_cents: Cents,
    /// Aantal maanden vooruit bij huidige netto vaste lasten (`None` als netto vaste cashflow >= 0 of zonder banksaldo).
    pub runway_months: Option<f64>,
    pub projected_in_cents: Cents,
    pub projected_out_cents: Cents,
    pub projected_net_cents: Cents,
    pub projected_end_balance_cents: Option<Cents>,
    pub lowest_balance_cents: Option<Cents>,
    pub lowest_balance_date: Option<String>,
    pub periods: Vec<CashflowPeriod>,
    pub alerts: Vec<CashflowAlert>,
    pub recurring: Vec<RecurringItem>,
    pub bank_suggestions: Vec<BankSuggestion>,
    pub crm_pipeline: CrmPipelineSummary,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WhatIfInput {
    #[serde(default = "default_horizon")]
    pub horizon_days: i64,
    #[serde(default)]
    pub extra_monthly_cost_cents: Cents,
    #[serde(default)]
    pub extra_monthly_income_cents: Cents,
    #[serde(default)]
    pub one_time_cost_cents: Cents,
    /// Procentuele wijziging op verwachte factuur-/inkomsteninstroom (-100 tot +200).
    #[serde(default)]
    pub receivables_pct_delta: i64,
}

fn default_horizon() -> i64 {
    60
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WhatIfResult {
    pub horizon_days: i64,
    pub baseline_end_balance_cents: Option<Cents>,
    pub simulated_end_balance_cents: Option<Cents>,
    pub baseline_lowest_cents: Option<Cents>,
    pub simulated_lowest_cents: Option<Cents>,
    pub baseline_net_cents: Cents,
    pub simulated_net_cents: Cents,
    pub delta_net_cents: Cents,
    pub baseline_runway_months: Option<f64>,
    pub simulated_runway_months: Option<f64>,
    pub goes_negative: bool,
    pub summary: String,
}

pub fn monthly_equivalent(amount_cents: Cents, frequency: &str) -> Cents {
    match frequency {
        "kwartaal" => (amount_cents + 1) / 3,
        "jaarlijks" => (amount_cents + 6) / 12,
        _ => amount_cents,
    }
}

fn normalize_horizon(days: i64) -> i64 {
    if [30, 60, 90].contains(&days) { days } else { 60 }
}

fn normalize_name(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn map_recurring(r: &rusqlite::Row) -> rusqlite::Result<RecurringItem> {
    let amount_cents: Cents = r.get(4)?;
    let frequency: String = r.get(5)?;
    let monthly_cents = monthly_equivalent(amount_cents, &frequency);
    Ok(RecurringItem {
        id: r.get(0)?,
        title: r.get(1)?,
        kind: r.get(2)?,
        category: r.get(3)?,
        amount_cents,
        monthly_cents,
        frequency,
        day_of_month: r.get::<_, i64>(6)?.clamp(1, 31) as u8,
        active: r.get::<_, i64>(7)? != 0,
        notes: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

pub fn list_recurring(conn: &Connection) -> Result<Vec<RecurringItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, kind, category, amount_cents, frequency, day_of_month, active, notes, created_at, updated_at
             FROM recurring_cashflow
             ORDER BY active DESC, kind ASC, amount_cents DESC, id DESC",
        )
        .map_err(err)?;
    let rows = stmt.query_map([], map_recurring).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn get_recurring(conn: &Connection, id: i64) -> Result<RecurringItem, String> {
    conn.query_row(
        "SELECT id, title, kind, category, amount_cents, frequency, day_of_month, active, notes, created_at, updated_at
         FROM recurring_cashflow WHERE id = ?1",
        [id],
        map_recurring,
    )
    .optional()
    .map_err(err)?
    .ok_or_else(|| format!("Terugkerende post #{id} bestaat niet"))
}

pub fn create_recurring(conn: &Connection, paths: &Paths, input: &NewRecurringItem) -> Result<RecurringItem, String> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 100 {
        return Err("Vul een omschrijving in (1 tot 100 tekens)".into());
    }
    let kind = input.kind.trim();
    if !KINDS.contains(&kind) {
        return Err("Kies 'uitgave' of 'inkomst'".into());
    }
    if input.amount_cents <= 0 {
        return Err("Het bedrag moet groter dan €0,00 zijn".into());
    }
    let frequency = if input.frequency.trim().is_empty() { "maandelijks" } else { input.frequency.trim() };
    if !FREQUENCIES.contains(&frequency) {
        return Err("Kies maandelijks, kwartaal of jaarlijks".into());
    }
    if !(1..=31).contains(&input.day_of_month) {
        return Err("Kies een dag van de maand tussen 1 en 31".into());
    }
    let category = if input.category.trim().is_empty() {
        default_category()
    } else {
        input.category.trim().chars().take(60).collect()
    };
    let notes: String = input.notes.trim().chars().take(300).collect();
    let ts = now();
    conn.execute(
        "INSERT INTO recurring_cashflow (title, kind, category, amount_cents, frequency, day_of_month, active, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8, ?8)",
        params![title, kind, category, input.amount_cents, frequency, input.day_of_month as i64, notes, ts],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(
        paths,
        ACTOR,
        "Terugkerende post toegevoegd",
        &format!("{title} ({kind}, {}, {frequency}, dag {})", euro(input.amount_cents), input.day_of_month),
    )?;
    get_recurring(conn, id)
}

pub fn toggle_recurring(conn: &Connection, paths: &Paths, id: i64, active: bool) -> Result<RecurringItem, String> {
    let old = get_recurring(conn, id)?;
    conn.execute(
        "UPDATE recurring_cashflow SET active = ?1, updated_at = ?2 WHERE id = ?3",
        params![if active { 1 } else { 0 }, now(), id],
    )
    .map_err(err)?;
    append_log(
        paths,
        ACTOR,
        if active { "Terugkerende post hervat" } else { "Terugkerende post gepauzeerd" },
        &old.title,
    )?;
    get_recurring(conn, id)
}

pub fn delete_recurring(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let old = get_recurring(conn, id)?;
    conn.execute("DELETE FROM recurring_cashflow WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, ACTOR, "Terugkerende post verwijderd", &format!("{} ({})", old.title, euro(old.amount_cents)))
}

/// Herkent terugkerende afschrijvingen of bijboekingen in `bank_transactions`
/// (minstens 2 verschillende maanden, vergelijkbaar bedrag binnen ±20%, nog niet als vaste post opgeslagen).
pub fn detect_recurring_from_bank(conn: &Connection) -> Result<Vec<BankSuggestion>, String> {
    let existing: HashSet<String> = list_recurring(conn)?
        .into_iter()
        .map(|r| normalize_name(&r.title))
        .collect();

    let mut stmt = conn
        .prepare(
            "SELECT counterparty, day, amount_cents
             FROM bank_transactions
             WHERE TRIM(counterparty) <> '' AND amount_cents <> 0
             ORDER BY day DESC
             LIMIT 2000",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Cents>(2)?)))
        .map_err(err)?;

    struct Group {
        display: String,
        kind: &'static str,
        amounts: Vec<Cents>,
        months: HashSet<String>,
        days: Vec<u8>,
        last_day: String,
    }

    let mut groups: BTreeMap<(String, &'static str), Group> = BTreeMap::new();
    for row in rows {
        let (party, day, amount) = row.map_err(err)?;
        let norm = normalize_name(&party);
        if norm.is_empty() || existing.contains(&norm) {
            continue;
        }
        let Some(date) = NaiveDate::parse_from_str(&day, "%Y-%m-%d").ok() else { continue };
        let kind = if amount < 0 { "uitgave" } else { "inkomst" };
        let abs = amount.abs();
        let ym = format!("{:04}-{:02}", date.year(), date.month());
        let g = groups.entry((norm, kind)).or_insert_with(|| Group {
            display: party.trim().to_string(),
            kind,
            amounts: Vec::new(),
            months: HashSet::new(),
            days: Vec::new(),
            last_day: day.clone(),
        });
        g.amounts.push(abs);
        g.months.insert(ym);
        g.days.push(date.day() as u8);
        if day > g.last_day {
            g.last_day = day;
        }
    }

    let mut out = Vec::new();
    for (_, mut g) in groups {
        if g.months.len() < 2 || g.amounts.len() < 2 {
            continue;
        }
        g.amounts.sort_unstable();
        let median = g.amounts[g.amounts.len() / 2];
        if median <= 0 {
            continue;
        }
        // Controleer dat de bedragen stabiel genoeg zijn (binnen ±20% van de mediaan).
        let stable = g.amounts.iter().all(|&a| (a - median).abs() * 100 <= median * 20);
        if !stable {
            continue;
        }
        let sum: i64 = g.amounts.iter().sum();
        let avg = sum / g.amounts.len() as i64;
        g.days.sort_unstable();
        let typical_day = g.days[g.days.len() / 2];
        out.push(BankSuggestion {
            counterparty: g.display,
            kind: g.kind.into(),
            avg_amount_cents: avg,
            occurrences: g.amounts.len(),
            months_seen: g.months.len(),
            typical_day,
            last_day: g.last_day,
        });
    }
    out.sort_by(|a, b| b.avg_amount_cents.cmp(&a.avg_amount_cents).then(a.counterparty.cmp(&b.counterparty)));
    out.truncate(12);
    Ok(out)
}

fn last_day_of_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28)
}

/// Geeft alle datums waarop een terugkerende post valt binnen `[start, end]` (inclusief).
fn recurring_dates(item: &RecurringItem, start: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
    let anchor = NaiveDate::parse_from_str(item.created_at.get(..10).unwrap_or(""), "%Y-%m-%d").unwrap_or(start);
    let anchor_month = anchor.month();
    let step: u32 = match item.frequency.as_str() {
        "kwartaal" => 3,
        "jaarlijks" => 12,
        _ => 1,
    };
    let mut dates = Vec::new();
    let mut y = start.year();
    let mut m = start.month();
    while (y, m) <= (end.year(), end.month()) {
        let month_matches = match step {
            1 => true,
            3 => (m + 12 - anchor_month) % 3 == 0,
            12 => m == anchor_month,
            _ => true,
        };
        if month_matches {
            let day = u32::from(item.day_of_month).min(last_day_of_month(y, m));
            if let Some(d) = NaiveDate::from_ymd_opt(y, m, day) {
                if d >= start && d <= end {
                    dates.push(d);
                }
            }
        }
        if m == 12 {
            y += 1;
            m = 1;
        } else {
            m += 1;
        }
    }
    dates
}

fn crm_pipeline_summary(conn: &Connection) -> Result<CrmPipelineSummary, String> {
    let quotes = offertes::list(conn)?;
    let mut open_deals = 0usize;
    let mut total_cents: Cents = 0;
    let mut weighted_cents: Cents = 0;
    for q in quotes {
        let weight = match q.status.as_str() {
            "concept" => 20,
            "verstuurd" => 50,
            "geaccepteerd" => 85,
            _ => continue,
        };
        let val = q.totals.total_cents;
        open_deals += 1;
        total_cents += val;
        weighted_cents += (val * weight + 50) / 100;
    }
    Ok(CrmPipelineSummary { open_deals, total_cents, weighted_cents })
}

fn calc_runway(free_or_bank: Option<Cents>, monthly_net_fixed: Cents) -> Option<f64> {
    let cash = free_or_bank?;
    if monthly_net_fixed >= 0 {
        return None;
    }
    if cash <= 0 {
        return Some(0.0);
    }
    let burn = (-monthly_net_fixed) as f64;
    Some(((cash as f64 / burn) * 10.0).round() / 10.0)
}

pub fn overview(conn: &Connection, horizon_days: i64) -> Result<CashflowOverview, String> {
    overview_at(conn, horizon_days, Local::now().date_naive())
}

pub fn overview_at(conn: &Connection, horizon_days: i64, today: NaiveDate) -> Result<CashflowOverview, String> {
    let horizon_days = normalize_horizon(horizon_days);
    let end_date = today + Duration::days(horizon_days - 1);
    let today_str = today.format("%Y-%m-%d").to_string();

    // 1. Banksaldo uit echte afschriften (nooit verzinnen: zonder bekend saldo = None).
    let bank_summary = bank::summary(conn)?;
    let known_accounts: Vec<&bank::Account> = bank_summary.accounts.iter().filter(|a| a.balance_cents.is_some()).collect();
    let bank_balance_cents = (!known_accounts.is_empty())
        .then(|| known_accounts.iter().filter_map(|a| a.balance_cents).sum::<Cents>());
    let bank_balance_day = known_accounts
        .iter()
        .filter_map(|a| a.balance_day.clone())
        .max();

    // 2. Openstaande verkoopfacturen (verstuurd, nog niet betaald).
    let invoices = facturatie::list(conn, 2_000)?;
    let mut open_receivables_cents: Cents = 0;
    let mut open_receivables_count = 0usize;
    let mut overdue_receivables_cents: Cents = 0;
    let mut overdue_receivables_count = 0usize;
    let mut events: Vec<CashflowEvent> = Vec::new();

    for inv in invoices.into_iter().filter(|i| i.status == facturatie::VERSTUURD) {
        let amt = inv.totals.total_cents;
        open_receivables_cents += amt;
        open_receivables_count += 1;
        let due = inv
            .due_date
            .as_deref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .unwrap_or(today + Duration::days(14));
        let overdue = due < today;
        if overdue {
            overdue_receivables_cents += amt;
            overdue_receivables_count += 1;
        }
        if due <= end_date {
            let label = match &inv.number {
                Some(nr) if !nr.is_empty() => format!("Factuur {nr} ({})", inv.customer_name),
                _ => format!("Factuur {}", inv.customer_name),
            };
            events.push(CashflowEvent {
                date: if overdue { today_str.clone() } else { due.format("%Y-%m-%d").to_string() },
                label,
                kind: "inkomst".into(),
                source: "factuur".into(),
                amount_cents: amt,
                overdue,
            });
        }
    }

    // 3. Openstaande inkoopfacturen (onbetaald).
    let open_purchases = inkoop::list(conn, true)?;
    let mut open_payables_cents: Cents = 0;
    let mut open_payables_count = 0usize;
    let mut overdue_payables_cents: Cents = 0;
    let mut overdue_payables_count = 0usize;
    for p in open_purchases {
        open_payables_cents += p.total_cents;
        open_payables_count += 1;
        let due = NaiveDate::parse_from_str(&p.due_date, "%Y-%m-%d").unwrap_or(today);
        let overdue = due < today;
        if overdue {
            overdue_payables_cents += p.total_cents;
            overdue_payables_count += 1;
        }
        if due <= end_date {
            events.push(CashflowEvent {
                date: if overdue { today_str.clone() } else { due.format("%Y-%m-%d").to_string() },
                label: format!("Inkoop {} ({})", p.supplier, p.number),
                kind: "uitgave".into(),
                source: "inkoop".into(),
                amount_cents: p.total_cents,
                overdue,
            });
        }
    }

    // 4. BTW-spaarpot voor het actuele kwartaal (en het vorige als dat nog openstaat en de deadline binnen horizon valt).
    let quarter = boekhouding::quarter_of(today);
    let vat_now = btwaangifte::get(conn, &quarter, today)?;
    let vat_reserve = VatReserve {
        quarter: vat_now.quarter.clone(),
        deadline: vat_now.deadline.clone(),
        payable_cents: vat_now.payable_cents,
        filed: vat_now.filed.is_some(),
    };
    // Voeg niet-ingediende BTW-verplichting van huidig én vorig kwartaal toe als de deadline binnen de horizon valt.
    let mut vat_quarters = vec![vat_now];
    if let Ok(prev_q) = boekhouding::previous_quarter(&quarter) {
        if let Ok(prev_vat) = btwaangifte::get(conn, &prev_q, today) {
            if prev_vat.filed.is_none() && prev_vat.payable_cents != 0 {
                vat_quarters.push(prev_vat);
            }
        }
    }
    let mut reserved_vat_payable: Cents = 0;
    for v in &vat_quarters {
        if v.filed.is_none() && v.payable_cents > 0 {
            reserved_vat_payable += v.payable_cents;
        }
        if v.filed.is_none() && v.payable_cents != 0 {
            if let Ok(dl) = NaiveDate::parse_from_str(&v.deadline, "%Y-%m-%d") {
                if dl <= end_date {
                    let overdue = dl < today;
                    events.push(CashflowEvent {
                        date: if overdue { today_str.clone() } else { v.deadline.clone() },
                        label: format!("BTW-aangifte {}", v.quarter),
                        kind: if v.payable_cents > 0 { "uitgave".into() } else { "inkomst".into() },
                        source: "btw".into(),
                        amount_cents: v.payable_cents.abs(),
                        overdue,
                    });
                }
            }
        }
    }

    // 5. Terugkerende vaste lasten & inkomsten.
    let recurring = list_recurring(conn)?;
    let mut monthly_fixed_in_cents: Cents = 0;
    let mut monthly_fixed_out_cents: Cents = 0;
    for item in recurring.iter().filter(|i| i.active) {
        if item.kind == "inkomst" {
            monthly_fixed_in_cents += item.monthly_cents;
        } else {
            monthly_fixed_out_cents += item.monthly_cents;
        }
        for d in recurring_dates(item, today, end_date) {
            events.push(CashflowEvent {
                date: d.format("%Y-%m-%d").to_string(),
                label: item.title.clone(),
                kind: item.kind.clone(),
                source: "vast".into(),
                amount_cents: item.amount_cents,
                overdue: false,
            });
        }
    }
    let monthly_net_fixed_cents = monthly_fixed_in_cents - monthly_fixed_out_cents;

    // 6. Week-voor-week tijdlijn opbouwen.
    events.sort_by(|a, b| a.date.cmp(&b.date).then(a.kind.cmp(&b.kind)).then(b.amount_cents.cmp(&a.amount_cents)));
    let num_weeks = ((horizon_days + 6) / 7) as usize;
    let mut periods = Vec::with_capacity(num_weeks);
    let mut running = bank_balance_cents;
    let mut lowest_balance_cents = bank_balance_cents;
    let mut lowest_balance_date = bank_balance_cents.map(|_| today_str.clone());
    let mut projected_in_cents: Cents = 0;
    let mut projected_out_cents: Cents = 0;

    for w in 0..num_weeks {
        let from = today + Duration::days((w as i64) * 7);
        let to = (from + Duration::days(6)).min(end_date);
        let from_s = from.format("%Y-%m-%d").to_string();
        let to_s = to.format("%Y-%m-%d").to_string();
        let week_events: Vec<CashflowEvent> = events
            .iter()
            .filter(|e| e.date >= from_s && e.date <= to_s)
            .cloned()
            .collect();
        let in_cents: Cents = week_events.iter().filter(|e| e.kind == "inkomst").map(|e| e.amount_cents).sum();
        let out_cents: Cents = week_events.iter().filter(|e| e.kind == "uitgave").map(|e| e.amount_cents).sum();
        let net_cents = in_cents - out_cents;
        projected_in_cents += in_cents;
        projected_out_cents += out_cents;
        if let Some(bal) = running.as_mut() {
            *bal += net_cents;
            if lowest_balance_cents.is_none_or(|low| *bal < low) {
                lowest_balance_cents = Some(*bal);
                lowest_balance_date = Some(to_s.clone());
            }
        }
        periods.push(CashflowPeriod {
            label: format!("Week {}", w + 1),
            from_date: from_s,
            to_date: to_s,
            in_cents,
            out_cents,
            net_cents,
            closing_balance_cents: running,
            events: week_events,
        });
    }

    let free_cash_cents = bank_balance_cents.map(|b| b - open_payables_cents - reserved_vat_payable);
    let runway_months = calc_runway(free_cash_cents.or(bank_balance_cents), monthly_net_fixed_cents);
    let bank_suggestions = detect_recurring_from_bank(conn)?;
    let crm_pipeline = crm_pipeline_summary(conn)?;

    // 7. Eerlijke, concrete signalen.
    let mut alerts = Vec::new();
    if bank_balance_cents.is_none() {
        alerts.push(CashflowAlert {
            severity: "info".into(),
            title: "Nog geen banksaldo bekend".into(),
            detail: "Lees een bankafschrift (CAMT.053 of CSV) in bij Bank om je echte vrije saldo en runway te berekenen.".into(),
        });
    }
    if let (Some(low), Some(ref low_date)) = (lowest_balance_cents, &lowest_balance_date) {
        if low < 0 {
            alerts.push(CashflowAlert {
                severity: "gevaar".into(),
                title: format!("Liquiditeitstekort dreigt ({})", euro(low)),
                detail: format!("Rond {low_date} zakt je verwachte saldo onder €0,00. Stuur open facturen achteraan of schuif uitgaven op."),
            });
        } else if low < DEFAULT_BUFFER_CENTS {
            alerts.push(CashflowAlert {
                severity: "waarschuwing".into(),
                title: format!("Saldo zakt onder veiligheidsbuffer ({})", euro(low)),
                detail: format!("Rond {low_date} komt je verwachte saldo onder {}.", euro(DEFAULT_BUFFER_CENTS)),
            });
        }
    }
    if overdue_receivables_count > 0 {
        alerts.push(CashflowAlert {
            severity: "waarschuwing".into(),
            title: format!("{} vervallen verkoopfactu(u)r(en): {}", overdue_receivables_count, euro(overdue_receivables_cents)),
            detail: "Klanten hebben deze facturen na de vervaldatum nog niet betaald. Bekijk ze bij Facturen.".into(),
        });
    }
    if overdue_payables_count > 0 {
        alerts.push(CashflowAlert {
            severity: "waarschuwing".into(),
            title: format!("{} vervallen inkoopfactu(u)r(en): {}", overdue_payables_count, euro(overdue_payables_cents)),
            detail: "Deze leveranciersfacturen zijn over de vervaldatum. Controleer ze bij Inkoop.".into(),
        });
    }
    if reserved_vat_payable > 0 {
        alerts.push(CashflowAlert {
            severity: "info".into(),
            title: format!("BTW-spaarpot: zet {} apart", euro(reserved_vat_payable)),
            detail: format!("Voor kwartaal {} (uiterlijk {}) — al afgetrokken van je vrij besteedbare saldo.", vat_reserve.quarter, vat_reserve.deadline),
        });
    }

    Ok(CashflowOverview {
        horizon_days,
        generated_date: today_str,
        bank_balance_cents,
        bank_balance_day,
        open_receivables_cents,
        open_receivables_count,
        overdue_receivables_cents,
        overdue_receivables_count,
        open_payables_cents,
        open_payables_count,
        overdue_payables_cents,
        overdue_payables_count,
        vat_reserve,
        free_cash_cents,
        monthly_fixed_in_cents,
        monthly_fixed_out_cents,
        monthly_net_fixed_cents,
        runway_months,
        projected_in_cents,
        projected_out_cents,
        projected_net_cents: projected_in_cents - projected_out_cents,
        projected_end_balance_cents: running,
        lowest_balance_cents,
        lowest_balance_date,
        periods,
        alerts,
        recurring,
        bank_suggestions,
        crm_pipeline,
    })
}

pub fn simulate(conn: &Connection, input: &WhatIfInput) -> Result<WhatIfResult, String> {
    simulate_at(conn, input, Local::now().date_naive())
}

pub fn simulate_at(conn: &Connection, input: &WhatIfInput, today: NaiveDate) -> Result<WhatIfResult, String> {
    if input.extra_monthly_cost_cents < 0 || input.extra_monthly_income_cents < 0 || input.one_time_cost_cents < 0 {
        return Err("Bedragen in de simulator kunnen niet negatief zijn".into());
    }
    let pct_delta = input.receivables_pct_delta.clamp(-100, 200);
    let base = overview_at(conn, input.horizon_days, today)?;
    let num_weeks = base.periods.len().max(1) as i64;
    let months_in_horizon = base.horizon_days as f64 / 30.0;

    // Extra maandelijkse netto-impact evenredig over de weken verdelen (gehele centen).
    let extra_monthly_net = input.extra_monthly_income_cents - input.extra_monthly_cost_cents;
    let total_extra_monthly = ((extra_monthly_net as f64) * months_in_horizon).round() as Cents;
    let weekly_extra = total_extra_monthly / num_weeks;
    let weekly_remainder = total_extra_monthly - weekly_extra * num_weeks;

    let mut running = base.bank_balance_cents;
    let mut lowest = base.bank_balance_cents;
    let mut sim_net_total: Cents = 0;

    for (idx, p) in base.periods.iter().enumerate() {
        let invoice_in: Cents = p
            .events
            .iter()
            .filter(|e| e.kind == "inkomst" && e.source == "factuur")
            .map(|e| e.amount_cents)
            .sum();
        let invoice_delta = (invoice_in * pct_delta) / 100;
        let one_time = if idx == 0 { -input.one_time_cost_cents } else { 0 };
        let rem = if idx == 0 { weekly_remainder } else { 0 };
        let week_net = p.net_cents + invoice_delta + weekly_extra + rem + one_time;
        sim_net_total += week_net;
        if let Some(bal) = running.as_mut() {
            *bal += week_net;
            if lowest.is_none_or(|low| *bal < low) {
                lowest = Some(*bal);
            }
        }
    }

    let new_monthly_net = base.monthly_net_fixed_cents + extra_monthly_net;
    let sim_free = base.free_cash_cents.or(base.bank_balance_cents).map(|c| c - input.one_time_cost_cents);
    let simulated_runway_months = calc_runway(sim_free, new_monthly_net);
    let delta_net_cents = sim_net_total - base.projected_net_cents;
    let goes_negative = lowest.is_some_and(|l| l < 0);

    let summary = match (base.projected_end_balance_cents, running) {
        (Some(b_end), Some(s_end)) => format!(
            "Over {} dagen verandert je eindsaldo van {} naar {} (verschil {}).{}",
            base.horizon_days,
            euro(b_end),
            euro(s_end),
            euro(delta_net_cents),
            if goes_negative {
                " Let op: in dit scenario zakt je saldo onder €0,00."
            } else {
                " Je saldo blijft in dit scenario positief."
            }
        ),
        _ => format!(
            "Over {} dagen verandert je verwachte netto cashflow van {} naar {} (verschil {}). Lees een bankafschrift in om het exacte eindsaldo te zien.",
            base.horizon_days,
            euro(base.projected_net_cents),
            euro(sim_net_total),
            euro(delta_net_cents),
        ),
    };

    Ok(WhatIfResult {
        horizon_days: base.horizon_days,
        baseline_end_balance_cents: base.projected_end_balance_cents,
        simulated_end_balance_cents: running,
        baseline_lowest_cents: base.lowest_balance_cents,
        simulated_lowest_cents: lowest,
        baseline_net_cents: base.projected_net_cents,
        simulated_net_cents: sim_net_total,
        delta_net_cents,
        baseline_runway_months: base.runway_months,
        simulated_runway_months,
        goes_negative,
        summary,
    })
}

/// Korte, eerlijke samenvatting voor ARIA en agents (`financien.cashflow` / `gegevens.vraag`).
pub fn summary_text(conn: &Connection, horizon_days: i64) -> Result<String, String> {
    let o = overview(conn, horizon_days)?;
    let mut lines = vec![format!("Cashflow-radar (komende {} dagen, peildatum {}):", o.horizon_days, o.generated_date)];
    match o.bank_balance_cents {
        Some(b) => lines.push(format!(
            "- Banksaldo: {} (per {}), vrij besteedbaar na open inkoop & BTW-spaarpot: {}",
            euro(b),
            o.bank_balance_day.as_deref().unwrap_or("onbekend"),
            o.free_cash_cents.map(euro).unwrap_or_else(|| "onbekend".into())
        )),
        None => lines.push("- Banksaldo: nog geen bankafschrift ingelezen (onbekend, niet €0).".into()),
    }
    lines.push(format!(
        "- Openstaande verkoopfacturen: {} ({} stuks, waarvan {} vervallen: {})",
        euro(o.open_receivables_cents),
        o.open_receivables_count,
        o.overdue_receivables_count,
        euro(o.overdue_receivables_cents)
    ));
    lines.push(format!(
        "- Openstaande inkoopfacturen: {} ({} stuks, waarvan {} vervallen: {})",
        euro(o.open_payables_cents),
        o.open_payables_count,
        o.overdue_payables_count,
        euro(o.overdue_payables_cents)
    ));
    lines.push(format!(
        "- BTW-spaarpot ({}, deadline {}): {} ({})",
        o.vat_reserve.quarter,
        o.vat_reserve.deadline,
        euro(o.vat_reserve.payable_cents),
        if o.vat_reserve.filed { "ingediend" } else { "nog niet ingediend" }
    ));
    lines.push(format!(
        "- Vaste lasten/inkomsten per maand: +{} in / -{} uit (netto {})",
        euro(o.monthly_fixed_in_cents),
        euro(o.monthly_fixed_out_cents),
        euro(o.monthly_net_fixed_cents)
    ));
    if let Some(m) = o.runway_months {
        lines.push(format!("- Geschatte runway op vaste netto uitstroom: {m:.1} maanden"));
    }
    lines.push(format!(
        "- Prognose {} dagen: +{} in / -{} uit (netto {}){}",
        o.horizon_days,
        euro(o.projected_in_cents),
        euro(o.projected_out_cents),
        euro(o.projected_net_cents),
        o.lowest_balance_cents
            .map(|l| format!(", laagste punt: {} rond {}", euro(l), o.lowest_balance_date.as_deref().unwrap_or("-")))
            .unwrap_or_default()
    ));
    if o.crm_pipeline.open_deals > 0 {
        lines.push(format!(
            "- CRM-pijplijn (apart, geen zeker geld): {} open deals, totaal {}, gewogen {}",
            o.crm_pipeline.open_deals,
            euro(o.crm_pipeline.total_cents),
            euro(o.crm_pipeline.weighted_cents)
        ));
    }
    if !o.alerts.is_empty() {
        lines.push("Aandachtspunten:".into());
        for a in &o.alerts {
            lines.push(format!("• [{}] {} — {}", a.severity, a.title, a.detail));
        }
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::relaties::{self, RelationInput};
    use crate::store::Paths;

    fn test_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths {
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
        };
        (dir, p)
    }

    #[test]
    fn empty_database_is_honest_never_invents_bank_balance() {
        let conn = db::open_in_memory().unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 11, 10).unwrap();
        let o = overview_at(&conn, 60, today).unwrap();
        assert_eq!(o.bank_balance_cents, None, "geen afschrift = None, nooit 0");
        assert_eq!(o.free_cash_cents, None);
        assert_eq!(o.runway_months, None);
        assert_eq!(o.projected_end_balance_cents, None);
        assert_eq!(o.periods.len(), 9, "60 dagen = 9 weekblokken");
        assert!(o.alerts.iter().any(|a| a.title.contains("Nog geen banksaldo")));
    }

    #[test]
    fn recurring_crud_validation_and_monthly_conversion() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        assert!(create_recurring(&conn, &paths, &NewRecurringItem {
            title: "".into(),
            kind: "uitgave".into(),
            category: "Software".into(),
            amount_cents: 1000,
            frequency: "maandelijks".into(),
            day_of_month: 5,
            notes: "".into(),
        }).is_err());
        assert!(create_recurring(&conn, &paths, &NewRecurringItem {
            title: "Test".into(),
            kind: "uitgave".into(),
            category: "Software".into(),
            amount_cents: 0,
            frequency: "maandelijks".into(),
            day_of_month: 5,
            notes: "".into(),
        }).is_err());

        let m = create_recurring(&conn, &paths, &NewRecurringItem {
            title: "Hetzner Server".into(),
            kind: "uitgave".into(),
            category: "Software & abonnementen".into(),
            amount_cents: 4_900,
            frequency: "maandelijks".into(),
            day_of_month: 15,
            notes: "VPS".into(),
        }).unwrap();
        assert_eq!(m.monthly_cents, 4_900);

        let q = create_recurring(&conn, &paths, &NewRecurringItem {
            title: "Boekhouder kwartaal".into(),
            kind: "uitgave".into(),
            category: "Overige kosten".into(),
            amount_cents: 30_000,
            frequency: "kwartaal".into(),
            day_of_month: 1,
            notes: "".into(),
        }).unwrap();
        assert_eq!(q.monthly_cents, 10_000);

        let paused = toggle_recurring(&conn, &paths, m.id, false).unwrap();
        assert!(!paused.active);
        delete_recurring(&conn, &paths, q.id).unwrap();
        assert_eq!(list_recurring(&conn).unwrap().len(), 1);
    }

    #[test]
    fn full_cashflow_combines_bank_invoices_purchases_vat_and_recurring() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let today = NaiveDate::from_ymd_opt(2026, 11, 10).unwrap();

        // Banksaldo: €3.000,00
        conn.execute(
            "INSERT INTO bank_accounts (iban, balance_cents, balance_day, updated_at) VALUES ('NL91ABNA0417164300', 300000, '2026-11-09', '2026-11-09T12:00:00Z')",
            [],
        ).unwrap();

        // Openstaande verkoopfactuur van €1.210,00 (vervalt 2026-11-20)
        conn.execute(
            "INSERT INTO invoices (id, number, customer_name, customer_email, customer_address, notes, issue_date, due_date, status, created_at)
             VALUES (1, '2026-0001', 'Klant BV', 'klant@example.com', '', '', '2026-11-01', '2026-11-20', 'verstuurd', '2026-11-01T10:00:00Z')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code)
             VALUES (1, 'Webshop advies', 1, 100000, 'hoog')",
            [],
        ).unwrap();

        // Openstaande inkoopfactuur van €1.210,00 (vervallen 2026-11-05)
        let sup = relaties::create(&conn, &paths, &RelationInput {
            kind: relaties::LEVERANCIER.into(),
            name: "Groothandel NL".into(),
            email: "sup@example.com".into(),
            payment_days: 14,
            ..RelationInput::default()
        }).unwrap();
        inkoop::create(&conn, &paths, &inkoop::NewPurchase {
            relation_id: sup.id,
            number: "INK-1".into(),
            invoice_date: "2026-10-20".into(),
            due_date: Some("2026-11-05".into()),
            description: "Voorraad".into(),
            lines: vec![inkoop::LineInput {
                description: "Dozen".into(),
                category: "Inkoop".into(),
                net_cents: 100_000,
                vat_code: boekhouding::HOOG.into(),
                vat_cents: None,
            }],
            attachment: None,
        }).unwrap();

        // Vaste last: €1.000,00/mnd op dag 25
        create_recurring(&conn, &paths, &NewRecurringItem {
            title: "Kantoorhuur".into(),
            kind: "uitgave".into(),
            category: "Overige kosten".into(),
            amount_cents: 100_000,
            frequency: "maandelijks".into(),
            day_of_month: 25,
            notes: "".into(),
        }).unwrap();

        let o = overview_at(&conn, 60, today).unwrap();
        assert_eq!(o.bank_balance_cents, Some(300_000));
        assert_eq!(o.open_receivables_cents, 121_000);
        assert_eq!(o.open_payables_cents, 121_000);
        assert_eq!(o.overdue_payables_count, 1);
        assert_eq!(o.monthly_fixed_out_cents, 100_000);
        assert_eq!(o.monthly_net_fixed_cents, -100_000);
        assert!(o.free_cash_cents.is_some());
        assert!(o.runway_months.is_some());
        // Over 60 dagen valt Kantoorhuur twee keer (25 nov en 25 dec) + €1.210 inkoop - €1.210 factuur => netto -€2.000
        assert_eq!(o.projected_net_cents, -200_000);
        assert_eq!(o.projected_end_balance_cents, Some(100_000));

        // Wat-als simulator: +€600/mnd extra advertentiebudget + €500 eenmalig -> saldo zakt onder €0
        let sim = simulate_at(&conn, &WhatIfInput {
            horizon_days: 60,
            extra_monthly_cost_cents: 60_000,
            extra_monthly_income_cents: 0,
            one_time_cost_cents: 50_000,
            receivables_pct_delta: 0,
        }, today).unwrap();
        assert!(sim.goes_negative);
        assert_eq!(sim.delta_net_cents, -170_000);
        assert_eq!(sim.simulated_end_balance_cents, Some(-70_000));
    }

    #[test]
    fn detects_recurring_expenses_from_bank_transactions_and_skips_saved() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let txs = [
            ("k1", "2026-09-03", -2900, "Shopify Billing"),
            ("k2", "2026-10-03", -2900, "Shopify Billing"),
            ("k3", "2026-11-03", -2950, "Shopify Billing"),
            // Eenmalige boeking -> geen suggestie
            ("k4", "2026-11-04", -49900, "Coolblue"),
            // Sterk wisselend bedrag -> geen vaste last
            ("k5", "2026-09-10", -5000, "Meta Ads"),
            ("k6", "2026-10-10", -25000, "Meta Ads"),
        ];
        for (k, d, amt, party) in txs {
            conn.execute(
                "INSERT INTO bank_transactions (key, account, day, amount_cents, counterparty, counterparty_iban, description, reference, source, imported_at)
                 VALUES (?1, 'NL91ABNA0417164300', ?2, ?3, ?4, '', 'afschrift', '', 'ing-csv', '2026-11-10T00:00:00Z')",
                params![k, d, amt, party],
            ).unwrap();
        }
        let found = detect_recurring_from_bank(&conn).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].counterparty, "Shopify Billing");
        assert_eq!(found[0].kind, "uitgave");
        assert_eq!(found[0].months_seen, 3);
        assert_eq!(found[0].typical_day, 3);

        // Na opslaan verdwijnt de suggestie.
        create_recurring(&conn, &paths, &NewRecurringItem {
            title: "Shopify Billing".into(),
            kind: "uitgave".into(),
            category: "Software & abonnementen".into(),
            amount_cents: found[0].avg_amount_cents,
            frequency: "maandelijks".into(),
            day_of_month: found[0].typical_day,
            notes: "".into(),
        }).unwrap();
        assert!(detect_recurring_from_bank(&conn).unwrap().is_empty());
    }

    #[test]
    fn aria_tool_and_summary_text_report_honest_cashflow() {
        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        assert!(crate::werk::tool("financien.cashflow").is_some(), "gereedschap geregistreerd in werk::TOOLS");
        let text = summary_text(&conn, 60).unwrap();
        assert!(text.contains("Cashflow-radar"));
        assert!(text.contains("nog geen bankafschrift ingelezen"));
        let ans = crate::opdracht::answer_question(&conn, &paths, &crate::store::Settings::default(), "cashflow", "").unwrap();
        assert!(ans.contains("Cashflow-radar"));
    }
}
