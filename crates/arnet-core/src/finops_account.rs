//! FinOps C4: separate read-only daily ORGANIZATION cost reports for OpenAI and
//! Anthropic. An organization statement is not a per-ARNET-agent receipt; never
//! deduct from/restore EUR budgets, never infer that a provider row belongs to
//! ARNET, and do not silently convert USD into EUR.
//!
//! The only network calls are explicitly requested by the user, read-only GETs
//! on two fixed official HTTPS endpoints using independent admin keyring entries.
//! No prompts, agent keys or API content are transmitted.

use crate::db::err;
use crate::secrets;
use crate::store::now;
use chrono::{NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;

const OPENAI_COSTS: &str = "https://api.openai.com/v1/organization/costs";
const ANTHROPIC_COSTS: &str = "https://api.anthropic.com/v1/organizations/analytics/cost";
const MAX_RESPONSE_BYTES: u64 = 512_000;
const MAX_MICROUSD: i64 = 10_000_000_000_000; // 10M USD/day, conservative parser limit

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AccountCostSnapshot {
    pub id: i64,
    pub provider: String,
    pub utc_day: String,
    pub amount_microusd: i64,
    pub source: String,
    pub source_refreshed_at: String,
    pub coverage: String,
    pub captured_at: String,
    pub revision_detected: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AccountCostCapture {
    pub snapshot: AccountCostSnapshot,
    pub previously_reported_microusd: Option<i64>,
    pub delta_microusd: Option<i64>,
    pub stored_new: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Report {
    provider: &'static str,
    utc_day: String,
    amount_microusd: i64,
    source: &'static str,
    source_refreshed_at: String,
    coverage: &'static str,
}

fn provider_key(provider: &str) -> Result<&'static str, String> {
    match provider {
        "openai" => Ok("openai_admin_api_key"),
        "anthropic" => Ok("anthropic_admin_api_key"),
        _ => Err("Alleen OpenAI en Anthropic organisatiekosten worden ondersteund".into()),
    }
}

fn requested_day(provider: &str, utc_day: &str) -> Result<(NaiveDate, NaiveDate), String> {
    provider_key(provider)?;
    if utc_day.len() != 10 || !utc_day.bytes().enumerate().all(|(i,b)| {
        if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }
    }) {
        return Err("Geef een geldige UTC-datum in YYYY-MM-DD op".into());
    }
    let start = NaiveDate::parse_from_str(utc_day, "%Y-%m-%d")
        .map_err(|_| "UTC-datum bestaat niet")?;
    if start > Utc::now().date_naive() {
        return Err("Organisatiekosten voor de toekomst zijn niet beschikbaar".into());
    }
    if provider == "anthropic" && start < NaiveDate::from_ymd_opt(2026, 1, 1).expect("valid date") {
        return Err("Anthropic Analytics ondersteunt alleen datums vanaf 2026".into());
    }
    let end = start.succ_opt().ok_or("UTC-datumbereik is ongeldig")?;
    Ok((start, end))
}

/// Exact decimal rounding UP to precision p; rejects scientific notation, sign,
/// large amounts, non-numeric and overflow. Providers have different units:
/// OpenAI dollars -> 6 decimals; Anthropic cents -> 4 decimals for USD micro-units.
fn decimal_ceil(raw: &str, precision: usize) -> Result<i64, String> {
    if raw.is_empty() || raw.len() > 32 || !raw.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err("Providerbedrag is geen veilige positieve decimale waarde".into());
    }
    let mut bits = raw.split('.');
    let whole = bits.next().unwrap_or_default();
    let fractional = bits.next();
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit())
        || fractional.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
        || bits.next().is_some() {
        return Err("Providerbedrag heeft een ongeldige decimale notatie".into());
    }
    let factor = 10_i128.pow(u32::try_from(precision).map_err(|_| "Onbekende precisie")?);
    let main: i128 = whole.parse().map_err(|_| "Providerbedrag is te groot")?;
    let mut result = main.checked_mul(factor).ok_or("Providerbedrag is te groot")?;
    if let Some(f) = fractional {
        let kept = &f[..f.len().min(precision)];
        let extra = &f[f.len().min(precision)..];
        let fraction: i128 = kept.parse().map_err(|_| "Ongeldige providerprecisie")?;
        let pad = u32::try_from(precision - kept.len()).map_err(|_| "Ongeldige precisie")?;
        result = result.checked_add(fraction * 10_i128.pow(pad)).ok_or("Providerbedrag is te groot")?;
        if extra.bytes().any(|b| b != b'0') {
            result = result.checked_add(1).ok_or("Providerbedrag is te groot")?;
        }
    }
    let amount = i64::try_from(result).map_err(|_| "Providerbedrag is te groot")?;
    if amount > MAX_MICROUSD {
        return Err("Providerbedrag overschrijdt het veilige dagmaximum".into());
    }
    Ok(amount)
}

fn parse_openai_cost(payload: &Value, utc_day: &str, start_ts: i64, end_ts: i64) -> Result<Report, String> {
    if payload["has_more"].as_bool() != Some(false) || !payload["next_page"].is_null() {
        return Err("OpenAI-kostenpagina is onvolledig: geen gedeeltelijke rapporten opslaan".into());
    }
    let buckets = payload["data"].as_array().ok_or("OpenAI gaf geen kostenlijst")?;
    if buckets.len() != 1 {
        return Err("OpenAI gaf niet exact één UTC-dag terug".into());
    }
    let bucket = &buckets[0];
    if bucket["start_time"].as_i64() != Some(start_ts) || bucket["end_time"].as_i64() != Some(end_ts) {
        return Err("OpenAI-rapport behoort bij een ander UTC-dagvenster".into());
    }
    let costs = bucket["results"].as_array().ok_or("OpenAI-kostenregels ontbreken")?;
    let mut sum = 0_i64;
    for row in costs {
        if row["amount"]["currency"].as_str() != Some("usd") {
            return Err("OpenAI rapporteert een andere of onbekende valuta".into());
        }
        let price = row["amount"]["value"].as_number()
            .map(ToString::to_string)
            .or_else(|| row["amount"]["value"].as_str().map(str::to_string))
            .ok_or("OpenAI-bedrag ontbreekt")?;
        let amount = decimal_ceil(&price, 6)?;
        sum = sum.checked_add(amount).ok_or("OpenAI-totaal is te groot")?;
        if sum > MAX_MICROUSD { return Err("OpenAI-totaal overschrijdt de limiet".into()); }
    }
    Ok(Report {
        provider: "openai", utc_day: utc_day.to_string(), amount_microusd: sum,
        source: OPENAI_COSTS, source_refreshed_at: "not_provided".into(),
        coverage: "unknown", // OpenAI endpoint does not publish a freshness timestamp.
    })
}

fn parse_anthropic_cost(payload: &Value, utc_day: &str, end_ts: i64) -> Result<Report, String> {
    if payload["has_more"].as_bool() != Some(false) || !payload["next_page"].is_null() {
        return Err("Claude Analytics heeft nog een pagina; geen gedeeltelijk totaal opslaan".into());
    }
    let data = payload["data"].as_array().ok_or("Claude gaf geen kostenlijst")?;
    let refreshed = payload["data_refreshed_at"].as_str().ok_or(
        "Claude Analytics heeft geen bekende dataversheid: onvolledig rapport",
    )?;
    let refreshed_date = chrono::DateTime::parse_from_rfc3339(refreshed)
        .map_err(|_| "Ongeldige verversingsdatum in Claude Analytics")?;
    let start_time = format!("{utc_day}T00:00:00Z");
    let expected_end = chrono::DateTime::from_timestamp(end_ts, 0)
        .ok_or("UTC-rapportdatum kan niet worden gelezen")?.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut sum = 0_i64;
    for row in data {
        if row["starting_at"].as_str() != Some(start_time.as_str())
            || row["ending_at"].as_str() != Some(expected_end.as_str()) {
            return Err("Claude-rapport bevat kosten buiten de gevraagde UTC-dag".into());
        }
        if row["cost"]["currency"].as_str() != Some("USD") {
            return Err("Claude rapporteert een andere of onbekende valuta".into());
        }
        let price_cents = row["cost"]["amount"].as_str()
            .ok_or("Claude-kosten ontbreken of zijn niet exact als cents weergegeven")?;
        let amount = decimal_ceil(price_cents, 4)?;
        sum = sum.checked_add(amount).ok_or("Claude-dagtotaal is te groot")?;
        if sum > MAX_MICROUSD { return Err("Claude-totaal overschrijdt de limiet".into()); }
    }
    let coverage = if refreshed_date.timestamp() < end_ts { "partial" } else { "reported" };
    Ok(Report {
        provider: "anthropic", utc_day: utc_day.to_string(), amount_microusd: sum,
        source: ANTHROPIC_COSTS, source_refreshed_at: refreshed.into(), coverage,
    })
}

fn fetch_json(endpoint: &str, api_key: &str, anthropic: bool) -> Result<Value, String> {
    let client = crate::http::agent_with(|b| b.timeout(Duration::from_secs(20)).redirects(0));
    let mut request = client.get(endpoint).set("Accept", "application/json");
    request = if anthropic {
        request.set("x-api-key", api_key)
            .set("anthropic-version", "2026-10-21")
            .set("anthropic-beta", "analytics-usage-cost-2026-08-24")
    } else {
        request.set("Authorization", &format!("Bearer {api_key}"))
    };
    let response = request.call()
        .map_err(|_| "Organisatiekosten konden niet worden gelezen: controleer admin-sleutel en toegangsrechten")?;
    let mut body = Vec::new();
    response.into_reader().take(MAX_RESPONSE_BYTES + 1).read_to_end(&mut body)
        .map_err(|_| "Organisatiekosten konden niet veilig worden gelezen")?;
    if body.len() as u64 > MAX_RESPONSE_BYTES {
        return Err("Organisatiekostenrapport is groter dan toegestaan".into());
    }
    serde_json::from_slice(&body).map_err(|_| "Provider gaf geen geldig kostenrapport".into())
}

fn fetch_report(provider: &str, utc_day: &str) -> Result<Report, String> {
    let (start, end) = requested_day(provider, utc_day)?;
    let start_ts = start.and_hms_opt(0, 0, 0).ok_or("UTC-datum is ongeldig")?.and_utc().timestamp();
    let end_ts = end.and_hms_opt(0, 0, 0).ok_or("UTC-einddatum is ongeldig")?.and_utc().timestamp();
    // Admin keys are separate from inference keys and never persisted in SQLite.
    let key = secrets::get(provider_key(provider)?)?
        .ok_or("Sla eerst een aparte organisatie-admin-sleutel op via de bestaande Sleutels-pagina")?;
    match provider {
        "openai" => {
            let url = format!("{OPENAI_COSTS}?start_time={start_ts}&end_time={end_ts}&bucket_width=1d&limit=1");
            parse_openai_cost(&fetch_json(&url, &key, false)?, utc_day, start_ts, end_ts)
        }
        "anthropic" => {
            let url = format!("{ANTHROPIC_COSTS}?starting_at={utc_day}T00:00:00Z&ending_at={end}T00:00:00Z&time_bucket_width=1d&limit=1000");
            parse_anthropic_cost(&fetch_json(&url, &key, true)?, utc_day, end_ts)
        }
        _ => Err("Onbekende provider".into()),
    }
}

fn snapshot(conn: &Connection, id: i64) -> Result<AccountCostSnapshot, String> {
    conn.query_row(
        "SELECT id, provider, utc_day, amount_microusd, source, source_refreshed_at,
                coverage, captured_at,
                EXISTS(SELECT 1 FROM ai_finops_account_cost_snapshots old
                       WHERE old.provider = current.provider AND old.utc_day = current.utc_day
                         AND old.amount_microusd != current.amount_microusd)
         FROM ai_finops_account_cost_snapshots current WHERE id = ?1",
        [id], |r| Ok(AccountCostSnapshot {
            id: r.get(0)?, provider: r.get(1)?, utc_day: r.get(2)?,
            amount_microusd: r.get(3)?, source: r.get(4)?,
            source_refreshed_at: r.get(5)?, coverage: r.get(6)?,
            captured_at: r.get(7)?, revision_detected: r.get(8)?,
        }),
    ).map_err(err)
}

fn save_report(conn: &Connection, report: &Report) -> Result<AccountCostCapture, String> {
    provider_key(report.provider)?;
    if report.amount_microusd < 0 || report.amount_microusd > MAX_MICROUSD {
        return Err("Ongeldig providerkostentotaal".into());
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Immediate).map_err(err)?;
    let previous: Option<i64> = tx.query_row(
        "SELECT amount_microusd FROM ai_finops_account_cost_snapshots
         WHERE provider = ?1 AND utc_day = ?2 ORDER BY id DESC LIMIT 1",
        params![report.provider, report.utc_day], |r| r.get(0),
    ).optional().map_err(err)?;
    let stored_new = tx.execute(
        "INSERT OR IGNORE INTO ai_finops_account_cost_snapshots
         (provider, utc_day, amount_microusd, source, source_refreshed_at, coverage, captured_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![report.provider, report.utc_day, report.amount_microusd,
                report.source, report.source_refreshed_at, report.coverage, now()],
    ).map_err(err)? == 1;
    let id: i64 = tx.query_row(
        "SELECT id FROM ai_finops_account_cost_snapshots
         WHERE provider = ?1 AND utc_day = ?2 AND amount_microusd = ?3
               AND source_refreshed_at = ?4",
        params![report.provider, report.utc_day, report.amount_microusd, report.source_refreshed_at],
        |r| r.get(0),
    ).map_err(err)?;
    let snapshot = snapshot(&tx, id)?;
    tx.commit().map_err(err)?;
    let delta_microusd = if stored_new { previous.map(|v| report.amount_microusd - v) } else { None };
    Ok(AccountCostCapture { snapshot, previously_reported_microusd: previous, delta_microusd, stored_new })
}

pub fn capture(conn: &Connection, provider: &str, utc_day: &str) -> Result<AccountCostCapture, String> {
    // Network first, DB transaction only for the brief atomic write.
    let report = fetch_report(provider, utc_day)?;
    save_report(conn, &report)
}

/// Return latest known report per provider/UTC day. Revision history remains in the DB.
pub fn latest(conn: &Connection) -> Result<Vec<AccountCostSnapshot>, String> {
    let mut q = conn.prepare(
        "SELECT MAX(id) FROM ai_finops_account_cost_snapshots
         GROUP BY provider, utc_day ORDER BY MAX(id) DESC LIMIT 60",
    ).map_err(err)?;
    let ids = q.query_map([], |r| r.get::<_, i64>(0)).map_err(err)?
        .collect::<Result<Vec<_>, _>>().map_err(err)?;
    ids.into_iter().map(|id| snapshot(conn, id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ts(day: &str) -> (i64, i64) {
        let d = NaiveDate::parse_from_str(day, "%Y-%m-%d").unwrap();
        (d.and_hms_opt(0,0,0).unwrap().and_utc().timestamp(),
         d.succ_opt().unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp())
    }

    #[test]
    fn exact_decimal_units_and_rounding() {
        assert_eq!(decimal_ceil("0.06", 6).unwrap(), 60_000); // 6 cents USD
        assert_eq!(decimal_ceil("0.00000001", 6).unwrap(), 1); // conservatively round UP
        assert_eq!(decimal_ceil("41280.000000", 4).unwrap(), 412_800_000); // Anthropic cents = $412.80
        assert_eq!(decimal_ceil("0.000001", 4).unwrap(), 1);
        for bad in ["", "-1", "+2", "1e-4", "1.2.3", "0.", "NaN", "10000000000"] {
            assert!(decimal_ceil(bad, 6).is_err(), "{bad}");
        }
    }

    #[test]
    fn openai_requires_exact_day_usd_and_full_page() {
        let (a,b)=ts("2026-11-01");
        let mut response=json!({"data":[{
            "start_time":a, "end_time":b,
            "results":[{"amount":{"currency":"usd","value":0.06}}]
        }],"has_more":false,"next_page":null});
        let report=parse_openai_cost(&response,"2026-11-01",a,b).unwrap();
        assert_eq!(report.amount_microusd,60_000);
        assert_eq!(report.coverage,"unknown");
        response["has_more"]=json!(true);
        assert!(parse_openai_cost(&response,"2026-11-01",a,b).is_err());
        response["has_more"]=json!(false);
        response["data"][0]["results"][0]["amount"]["currency"]=json!("eur");
        assert!(parse_openai_cost(&response,"2026-11-01",a,b).is_err());
        response["data"][0]["results"][0]["amount"]["currency"]=json!("usd");
        response["data"][0]["end_time"]=json!(b+1);
        assert!(parse_openai_cost(&response,"2026-11-01",a,b).is_err());
    }

    #[test]
    fn anthropic_cents_freshness_pagination_and_strict_utc_day() {
        let (_,b)=ts("2026-11-01");
        let mut v=json!({"data":[{
            "starting_at":"2026-11-01T00:00:00Z","ending_at":"2026-11-02T00:00:00Z",
            "cost":{"currency":"USD","amount":"1.230000"}
        }],"has_more":false,"next_page":null,
           "data_refreshed_at":"2026-11-03T12:00:00Z"});
        assert_eq!(parse_anthropic_cost(&v,"2026-11-01",b).unwrap().amount_microusd,12_300);
        v["data_refreshed_at"]=json!("2026-11-01T01:00:00Z");
        assert_eq!(parse_anthropic_cost(&v,"2026-11-01",b).unwrap().coverage,"partial");
        v["has_more"]=json!(true);
        assert!(parse_anthropic_cost(&v,"2026-11-01",b).is_err());
        v["has_more"]=json!(false);
        v["data"][0]["starting_at"]=json!("2026-11-02T00:00:00Z");
        assert!(parse_anthropic_cost(&v,"2026-11-01",b).is_err());
    }

    #[test]
    fn account_snapshots_append_only_idempotent_and_alert_on_revisions() {
        let conn=crate::db::open_in_memory().unwrap();
        let a=Report{provider:"openai",utc_day:"2026-11-01".into(),
            amount_microusd:60_000,source:OPENAI_COSTS,
            source_refreshed_at:"not_provided".into(),coverage:"unknown"};
        let first=save_report(&conn,&a).unwrap();
        assert!(first.stored_new);
        assert_eq!(first.delta_microusd,None);
        assert!(!save_report(&conn,&a).unwrap().stored_new);
        let mut b=a.clone();
        b.amount_microusd=70_000;
        let revised=save_report(&conn,&b).unwrap();
        assert_eq!(revised.delta_microusd,Some(10_000));
        assert!(revised.snapshot.revision_detected);
        assert_eq!(latest(&conn).unwrap().len(),1);
        assert_eq!(latest(&conn).unwrap()[0].amount_microusd,70_000);
        let n:i64=conn.query_row(
            "SELECT COUNT(*) FROM ai_finops_account_cost_snapshots",[],
            |r|r.get(0)).unwrap();
        assert_eq!(n,2);
        let usage:i64=conn.query_row("SELECT COUNT(*) FROM ai_usage",[],|r|r.get(0)).unwrap();
        assert_eq!(usage,0,"snapshot refresh must never rewrite EUR usage");
    }

    #[test]
    fn invalid_date_or_provider_stops_before_keyring_or_network() {
        assert!(requested_day("unknown","2026-11-01").is_err());
        assert!(requested_day("openai","2026-13-01").is_err());
        assert!(requested_day("openai","2026-02-30").is_err());
        assert!(requested_day("anthropic","2025-12-31").is_err());
    }
}
