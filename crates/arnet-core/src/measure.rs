//! Growth Commander, fase 10.3: meten met Google Analytics 4 en Search Console (alleen lezen).
//!
//! - Koppelen met hetzelfde Google Cloud-project als YouTube, maar een eigen toegang met alleen
//!   leesrechten (`analytics.readonly`, `webmasters.readonly`). De vernieuwingssleutel staat in de keyring.
//! - Per ronde: verkeer per bron/medium/campagne (UTM) en paginaweergaven over 28 dagen, totalen van
//!   de laatste 7 dagen (zelfde dagen als Meta), en zoekprestaties uit Search Console.
//! - Cijfers van verschillende bronnen worden naast elkaar getoond en nooit opgeteld: de winkel,
//!   Meta en GA4 tellen aankopen elk op hun eigen manier.

use crate::db::{err, Cents};
use crate::shopify::parse_money;
use crate::store::{append_log, now, Paths, Settings};
use crate::youtube;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

pub const ANALYTICS_BASE: &str = "https://analyticsdata.googleapis.com";
pub const SCOPES: &str = "https://www.googleapis.com/auth/analytics.readonly https://www.googleapis.com/auth/webmasters.readonly";
pub const DAYS: i64 = 28;
/// Search Console loopt een paar dagen achter.
const GSC_LAG_DAYS: i64 = 3;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).build()
}

fn google_error(service: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = body["error"]["message"].as_str().unwrap_or("onbekende fout");
            match code {
                401 => format!("{service}: de toegang is verlopen of ingetrokken — koppel opnieuw"),
                403 => format!("{service} weigert: dit Google-account heeft geen toegang tot deze property/dit eigendom ({msg})"),
                404 => format!("{service}: niet gevonden — controleer het ID of de naam van het eigendom"),
                429 => format!("{service}: te veel verzoeken, probeer het later opnieuw"),
                _ => format!("{service} gaf foutcode {code}: {msg}"),
            }
        }
        ureq::Error::Transport(t) => format!("{service} is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
    }
}

fn day(back: i64) -> String {
    (chrono::Local::now() - chrono::Duration::days(back)).format("%Y-%m-%d").to_string()
}

fn int(v: &Value) -> i64 {
    v.as_str().and_then(|s| s.parse::<f64>().ok()).map(|f| f.round() as i64).or(v.as_i64()).unwrap_or(0)
}

// --- GA4 ---

/// Eén GA4-rij: (dimensies, metingen).
type ReportRow = (Vec<String>, Vec<Value>);

fn run_report(base: &str, token: &str, property: &str, body: Value) -> Result<Vec<ReportRow>, String> {
    let r: Value = agent()
        .post(&format!("{base}/v1beta/properties/{property}:runReport"))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(body)
        .map_err(|e| google_error("Google Analytics", e))?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(r["rows"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            let dims = row["dimensionValues"].as_array().cloned().unwrap_or_default().iter().map(|d| d["value"].as_str().unwrap_or("").to_string()).collect();
            let mets = row["metricValues"].as_array().cloned().unwrap_or_default().iter().map(|m| m["value"].clone()).collect();
            (dims, mets)
        })
        .collect())
}

fn money_value(v: &Value) -> Cents {
    v.as_str().and_then(parse_money).unwrap_or(0)
}

#[derive(Debug)]
pub struct GaReport {
    pub traffic: usize,
    pub pages: usize,
}

pub fn sync_ga4(conn: &Connection, base: &str, token: &str, property: &str) -> Result<GaReport, String> {
    let (from, to) = (day(DAYS), day(1));
    let range = json!([{ "startDate": from, "endDate": to }]);
    let traffic = run_report(
        base,
        token,
        property,
        json!({
            "dateRanges": range,
            "dimensions": [{ "name": "sessionSource" }, { "name": "sessionMedium" }, { "name": "sessionCampaignName" }],
            "metrics": [{ "name": "sessions" }, { "name": "engagedSessions" }, { "name": "ecommercePurchases" }, { "name": "purchaseRevenue" }],
            "orderBys": [{ "metric": { "metricName": "sessions" }, "desc": true }],
            "limit": 200
        }),
    )?;
    let pages = run_report(
        base,
        token,
        property,
        json!({
            "dateRanges": range,
            "dimensions": [{ "name": "pagePath" }],
            "metrics": [{ "name": "screenPageViews" }, { "name": "sessions" }],
            "limit": 1000
        }),
    )?;
    let (p7_from, p7_to) = (day(7), day(1));
    let totals = run_report(
        base,
        token,
        property,
        json!({
            "dateRanges": [{ "startDate": p7_from, "endDate": p7_to }],
            "metrics": [{ "name": "sessions" }, { "name": "ecommercePurchases" }, { "name": "purchaseRevenue" }]
        }),
    )?;
    // Experimentlinks (utm_campaign begint met arnet-exp-) vanaf de start van het oudste lopende
    // experiment: los opgevraagd, zodat ze niet wegvallen achter de 200 drukste bronnen.
    let exp_from: Option<String> = conn
        .query_row("SELECT MIN(start_day) FROM growth_experiments WHERE status = 'loopt'", [], |r| r.get(0))
        .map_err(err)?;
    let experiments = match &exp_from {
        Some(start) => Some(run_report(
            base,
            token,
            property,
            json!({
                "dateRanges": [{ "startDate": start.as_str().max(day(365).as_str()), "endDate": "today" }],
                "dimensions": [{ "name": "sessionCampaignName" }],
                "metrics": [{ "name": "sessions" }, { "name": "ecommercePurchases" }],
                "dimensionFilter": { "filter": { "fieldName": "sessionCampaignName", "stringFilter": { "matchType": "BEGINS_WITH", "value": crate::growth_auto::CAMPAIGN_PREFIX } } },
                "limit": 500
            }),
        )?),
        None => None,
    };
    let tx = conn.unchecked_transaction().map_err(err)?;
    if let Some(rows) = &experiments {
        tx.execute("DELETE FROM ga_experiments", []).map_err(err)?;
        tx.execute("INSERT INTO ga_sync (id, exp_sync) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET exp_sync = ?1", [now()]).map_err(err)?;
        for (d, m) in rows {
            tx.execute(
                "INSERT OR REPLACE INTO ga_experiments (campaign, sessions, purchases) VALUES (?1, ?2, ?3)",
                params![d.first().map(|c| c.to_lowercase()), int(&m[0]), int(&m[1])],
            )
            .map_err(err)?;
        }
    }
    tx.execute("DELETE FROM ga_traffic", []).map_err(err)?;
    for (d, m) in &traffic {
        tx.execute(
            "INSERT INTO ga_traffic (source, medium, campaign, sessions, engaged, purchases, revenue_cents) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![d.first(), d.get(1), d.get(2), int(&m[0]), int(&m[1]), int(&m[2]), money_value(&m[3])],
        )
        .map_err(err)?;
    }
    tx.execute("DELETE FROM ga_pages", []).map_err(err)?;
    for (d, m) in &pages {
        tx.execute(
            "INSERT OR REPLACE INTO ga_pages (path, views, sessions) VALUES (?1, ?2, ?3)",
            params![d.first().map(|p| normalize_path(p)), int(&m[0]), int(&m[1])],
        )
        .map_err(err)?;
    }
    let t = totals.first().map(|(_, m)| (int(&m[0]), int(&m[1]), money_value(&m[2]))).unwrap_or((0, 0, 0));
    tx.execute(
        "INSERT INTO ga_sync (id, last_sync, last_error, period_from, period_to, p7_from, p7_to, p7_sessions, p7_purchases, p7_revenue_cents)
         VALUES (1, ?1, NULL, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET last_sync = ?1, last_error = NULL, period_from = ?2, period_to = ?3, p7_from = ?4, p7_to = ?5,
         p7_sessions = ?6, p7_purchases = ?7, p7_revenue_cents = ?8",
        params![now(), from, to, p7_from, p7_to, t.0, t.1, t.2],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(GaReport { traffic: traffic.len(), pages: pages.len() })
}

/// "/products/hoes/?ref=x" → "/products/hoes"
pub fn normalize_path(p: &str) -> String {
    let p = p.split(['?', '#']).next().unwrap_or("");
    let p = p.trim_end_matches('/');
    if p.is_empty() {
        "/".into()
    } else {
        p.to_lowercase()
    }
}

/// Pad van een productlink: "https://winkel.nl/products/hoes?x" → "/products/hoes"
pub fn path_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    Some(normalize_path(rest.find('/').map(|i| &rest[i..]).unwrap_or("/")))
}

// --- Search Console ---

pub fn sync_search_console(conn: &Connection, base: &str, token: &str, site: &str) -> Result<usize, String> {
    let (from, to) = (day(DAYS + GSC_LAG_DAYS), day(GSC_LAG_DAYS));
    let url = format!("{base}/webmasters/v3/sites/{}/searchAnalytics/query", crate::utm::encode(site));
    let query = |dim: &str, limit: i64, from: &str, to: &str| -> Result<Vec<Value>, String> {
        let r: Value = agent()
            .post(&url)
            .set("Authorization", &format!("Bearer {token}"))
            .send_json(json!({ "startDate": from, "endDate": to, "dimensions": [dim], "rowLimit": limit }))
            .map_err(|e| google_error("Search Console", e))?
            .into_json()
            .map_err(|e| e.to_string())?;
        Ok(r["rows"].as_array().cloned().unwrap_or_default())
    };
    let pages = query("page", 500, &from, &to)?;
    let queries = query("query", 50, &from, &to)?;
    // Dezelfde periode ervoor, voor de trendradar (stijgende en dalende zoekwoorden). Ruimer (250),
    // zodat een zoekwoord dat nu in de top 50 staat ook ervoor gevonden wordt als het er al was.
    let (prev_from, prev_to) = (day(2 * DAYS + GSC_LAG_DAYS), day(DAYS + GSC_LAG_DAYS + 1));
    let prev = query("query", 250, &prev_from, &prev_to)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM gsc_pages", []).map_err(err)?;
    tx.execute("DELETE FROM gsc_queries", []).map_err(err)?;
    tx.execute("DELETE FROM gsc_queries_prev", []).map_err(err)?;
    for (table, rows) in [("gsc_pages", &pages), ("gsc_queries", &queries), ("gsc_queries_prev", &prev)] {
        for r in rows {
            let key = r["keys"][0].as_str().unwrap_or_default();
            let key = if table == "gsc_pages" { normalize_url(key) } else { key.to_string() };
            tx.execute(
                &format!("INSERT OR REPLACE INTO {table} VALUES (?1, ?2, ?3, ?4)"),
                params![key, int(&r["clicks"]), int(&r["impressions"]), r["position"].as_f64().unwrap_or(0.0)],
            )
            .map_err(err)?;
        }
    }
    tx.execute(
        "INSERT INTO ga_sync (id, gsc_from, gsc_to, last_sync, gsc_prev_from, gsc_prev_to) VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET gsc_from = ?1, gsc_to = ?2, last_sync = ?3, gsc_prev_from = ?4, gsc_prev_to = ?5",
        params![from, to, now(), prev_from, prev_to],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(pages.len())
}

/// "https://Winkel.nl/products/hoes/" → "https://winkel.nl/products/hoes"
pub fn normalize_url(u: &str) -> String {
    u.split(['?', '#']).next().unwrap_or("").trim_end_matches('/').to_lowercase()
}

// --- Koppelen en ophalen ---

pub fn is_configured(settings: &Settings) -> bool {
    !settings.ga4_property_id.is_empty() || !settings.search_console_site.is_empty()
}

/// Elke zoveel uur opnieuw ophalen (GA4 en Search Console veranderen per dag).
pub const SYNC_HOURS: i64 = 6;

/// Na een poging (gelukt of niet) pas na SYNC_HOURS opnieuw: geen eindeloze herhaling bij fouten.
pub fn sync_due(conn: &Connection) -> Result<bool, String> {
    let last: Option<String> = conn.query_row("SELECT last_attempt FROM ga_sync WHERE id = 1", [], |r| r.get(0)).optional().map_err(err)?.flatten();
    let limit = (chrono::Utc::now() - chrono::Duration::hours(SYNC_HOURS)).format("%Y-%m-%dT%H:%M:%S").to_string();
    Ok(last.map_or(true, |l| l < limit))
}

pub fn mark_attempt(conn: &Connection) -> Result<(), String> {
    let t = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    conn.execute("INSERT INTO ga_sync (id, last_attempt) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_attempt = ?1", [t]).map_err(err)?;
    Ok(())
}

pub fn connected(conn: &Connection) -> Result<bool, String> {
    Ok(conn.query_row("SELECT connected_at IS NOT NULL FROM ga_sync WHERE id = 1", [], |r| r.get(0)).optional().map_err(err)?.unwrap_or(false))
}

pub fn mark_connected(conn: &Connection, paths: &Paths) -> Result<(), String> {
    conn.execute("INSERT INTO ga_sync (id, connected_at) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET connected_at = ?1", [now()]).map_err(err)?;
    append_log(paths, "gebruiker", "Google Analytics/Search Console gekoppeld", "alleen lezen")
}

/// Koppelen via de browser (zelfde Google Cloud-project als YouTube, alleen leesrechten).
pub fn connect(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, open_browser: &dyn Fn(&str) -> Result<(), String>) -> Result<(), String> {
    if settings.youtube_client_id.is_empty() {
        return Err("Vul eerst het client-ID van je Google Cloud-project in (Groei → YouTube koppelen)".into());
    }
    let secret = crate::secrets::get("youtube_client_secret")?.ok_or("Sla eerst het client-secret van je Google Cloud-project op")?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let (verifier, challenge) = youtube::pkce();
    let state = youtube::pkce().0;
    open_browser(&youtube::auth_url_scopes(&settings.youtube_client_id, &redirect, &challenge, &state, SCOPES))?;
    let code = youtube::wait_for_code(&listener, &state, youtube::LOGIN_TIMEOUT)?;
    let refresh = youtube::exchange_code(&endpoints.google_token, &settings.youtube_client_id, &secret, &code, &verifier, &redirect)?;
    crate::secrets::set("google_measure_refresh_token", &refresh)?;
    mark_connected(conn, paths)
}

pub fn disconnect(conn: &Connection, paths: &Paths, endpoints: &crate::ai::Endpoints) -> Result<(), String> {
    if let Ok(Some(refresh)) = crate::secrets::get("google_measure_refresh_token") {
        let _ = youtube::revoke(&endpoints.google_token, &refresh);
    }
    let _ = crate::secrets::delete("google_measure_refresh_token");
    conn.execute("UPDATE ga_sync SET connected_at = NULL WHERE id = 1", []).map_err(err)?;
    append_log(paths, "gebruiker", "Google Analytics/Search Console ontkoppeld", "toegang ingetrokken")
}

/// Haalt GA4 en Search Console op (wat ingesteld is). Fouten worden bewaard en gemeld.
pub fn sync(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, token: &str) -> Result<String, String> {
    let mut parts = Vec::new();
    let mut errors = Vec::new();
    if !settings.ga4_property_id.is_empty() {
        match sync_ga4(conn, &endpoints.analytics, token, &settings.ga4_property_id) {
            Ok(r) => parts.push(format!("GA4: {} bronnen, {} pagina's", r.traffic, r.pages)),
            Err(e) => errors.push(e),
        }
    }
    if !settings.search_console_site.is_empty() {
        match sync_search_console(conn, &endpoints.youtube, token, settings.search_console_site.trim()) {
            Ok(n) => parts.push(format!("Search Console: {n} pagina's")),
            Err(e) => errors.push(e),
        }
    }
    if !errors.is_empty() {
        let e = errors.join(" · ");
        conn.execute("INSERT INTO ga_sync (id, last_error) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_error = ?1", [&e]).map_err(err)?;
        append_log(paths, crate::growth::AGENT_ID, "Meetgegevens ophalen mislukt", &e)?;
        return Err(e);
    }
    let text = parts.join(" · ");
    append_log(paths, crate::growth::AGENT_ID, "Meetgegevens opgehaald", &text)?;
    Ok(text)
}

/// Toegangssleutel uit de keyring (alleen leesrechten).
pub fn access_token(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<String, String> {
    let secret = crate::secrets::get("youtube_client_secret")?.ok_or("Het client-secret ontbreekt in de keyring")?;
    let refresh = crate::secrets::get("google_measure_refresh_token")?.ok_or("Google Analytics/Search Console is niet (meer) gekoppeld")?;
    youtube::access_token(&endpoints.google_token, &settings.youtube_client_id, &secret, &refresh)
}

// --- Overzicht ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Traffic {
    pub source: String,
    pub medium: String,
    pub campaign: String,
    pub sessions: i64,
    pub engaged: i64,
    pub purchases: i64,
    pub revenue_cents: Cents,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SearchRow {
    pub key: String,
    pub clicks: i64,
    pub impressions: i64,
    pub position: f64,
}

/// Aankopen in dezelfde 7 dagen volgens elke bron, naast elkaar (nooit optellen).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Comparison {
    pub from: String,
    pub to: String,
    /// Betaalde, niet-geannuleerde bestellingen in de winkel (de echte verkopen)
    pub store_orders: Option<i64>,
    pub meta_purchases: Option<i64>,
    pub ga4_purchases: Option<i64>,
    pub ga4_sessions: Option<i64>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overview {
    pub connected: bool,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
    pub period_from: Option<String>,
    pub period_to: Option<String>,
    pub gsc_from: Option<String>,
    pub gsc_to: Option<String>,
    pub traffic: Vec<Traffic>,
    pub queries: Vec<SearchRow>,
    pub comparison: Option<Comparison>,
}

pub fn comparison(conn: &Connection) -> Result<Option<Comparison>, String> {
    #[allow(clippy::type_complexity)] // (van, tot, sessies, aankopen): één keer gebruikt
    let ga: Option<(Option<String>, Option<String>, Option<i64>, Option<i64>)> = conn
        .query_row("SELECT p7_from, p7_to, p7_sessions, p7_purchases FROM ga_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .optional()
        .map_err(err)?;
    let meta: (Option<String>, Option<String>, Option<i64>) = conn
        .query_row("SELECT MIN(day), MAX(day), SUM(purchases) FROM ad_insights", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(err)?;
    let (from, to) = match (&ga, &meta) {
        (Some((Some(f), Some(t), _, _)), _) => (f.clone(), t.clone()),
        (_, (Some(f), Some(t), _)) => (f.clone(), t.clone()),
        _ => return Ok(None),
    };
    let synced: bool = conn.query_row("SELECT COUNT(*) FROM shopify_sync WHERE last_sync IS NOT NULL", [], |r| r.get::<_, i64>(0)).map_err(err)? > 0;
    let store_orders = if synced {
        Some(
            conn.query_row(
                "SELECT COUNT(*) FROM shopify_orders o WHERE o.day BETWEEN ?1 AND ?2 AND o.cancelled = 0 AND o.financial_status IN ('PAID', 'PARTIALLY_PAID', 'PARTIALLY_REFUNDED')",
                params![from, to],
                |r| r.get(0),
            )
            .map_err(err)?,
        )
    } else {
        None
    };
    // Meta alleen meetellen als het dezelfde dagen zijn
    let meta_purchases = match meta {
        (Some(f), Some(t), p) if f == from && t == to => p,
        _ => None,
    };
    let (ga4_sessions, ga4_purchases) = match &ga {
        Some((Some(_), Some(_), s, p)) => (*s, *p),
        _ => (None, None),
    };
    let mut warnings = Vec::new();
    if let Some(store) = store_orders {
        if meta_purchases.is_some_and(|m| m > store) {
            warnings.push("Meta telt meer aankopen dan de winkel heeft: waarschijnlijk dubbel geteld (pixel en Conversions API zonder deduplicatie) of andere tijdzone.".into());
        }
        if ga4_purchases.is_some_and(|g| g > store) {
            warnings.push("GA4 telt meer aankopen dan de winkel heeft: controleer of de aankoopgebeurtenis dubbel wordt verstuurd.".into());
        }
        if ga4_purchases == Some(0) && store > 0 {
            warnings.push("GA4 meet geen aankopen terwijl de winkel verkoopt: de e-commercemeting in GA4 staat waarschijnlijk uit.".into());
        }
    }
    Ok(Some(Comparison { from, to, store_orders, meta_purchases, ga4_purchases, ga4_sessions, warnings }))
}

pub fn overview(conn: &Connection) -> Result<Overview, String> {
    type Row = (Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>);
    let s: Option<Row> = conn
        .query_row("SELECT connected_at, last_sync, last_error, period_from, period_to, gsc_from, gsc_to FROM ga_sync WHERE id = 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))
        })
        .optional()
        .map_err(err)?;
    let s = s.unwrap_or_default();
    let mut stmt = conn
        .prepare("SELECT source, medium, campaign, sessions, engaged, purchases, revenue_cents FROM ga_traffic ORDER BY sessions DESC LIMIT 30")
        .map_err(err)?;
    let traffic = stmt
        .query_map([], |r| Ok(Traffic { source: r.get(0)?, medium: r.get(1)?, campaign: r.get(2)?, sessions: r.get(3)?, engaged: r.get(4)?, purchases: r.get(5)?, revenue_cents: r.get(6)? }))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut stmt = conn.prepare("SELECT query, clicks, impressions, position FROM gsc_queries ORDER BY clicks DESC, impressions DESC LIMIT 20").map_err(err)?;
    let queries = stmt
        .query_map([], |r| Ok(SearchRow { key: r.get(0)?, clicks: r.get(1)?, impressions: r.get(2)?, position: r.get(3)? }))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    Ok(Overview {
        connected: s.0.is_some(),
        last_sync: s.1,
        last_error: s.2,
        period_from: s.3,
        period_to: s.4,
        gsc_from: s.5,
        gsc_to: s.6,
        traffic,
        queries,
        comparison: comparison(conn)?,
    })
}

/// Cijfers van één productpagina: (weergaven, sessies) uit GA4 en (klikken, vertoningen, positie) uit Search Console.
pub struct PageStats {
    pub ga: Option<(i64, i64)>,
    pub gsc: Option<(i64, i64, f64)>,
    pub ga_period: Option<String>,
    pub gsc_period: Option<String>,
    pub as_of: Option<String>,
}

pub fn page_stats(conn: &Connection, url: &str) -> Result<Option<PageStats>, String> {
    #[allow(clippy::type_complexity)] // periodes en ophaalmoment: één keer gebruikt
    let s: Option<(Option<String>, Option<String>, Option<String>, Option<String>, Option<String>)> = conn
        .query_row("SELECT period_from, period_to, gsc_from, gsc_to, last_sync FROM ga_sync WHERE id = 1 AND last_sync IS NOT NULL", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .optional()
        .map_err(err)?;
    let Some((pf, pt, gf, gt, as_of)) = s else { return Ok(None) };
    let ga = match (path_of(url), &pf) {
        (Some(path), Some(_)) => Some(
            conn.query_row("SELECT views, sessions FROM ga_pages WHERE path = ?1", [&path], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()
                .map_err(err)?
                .unwrap_or((0, 0)),
        ),
        _ => None,
    };
    let gsc = match &gf {
        Some(_) => Some(
            conn.query_row("SELECT clicks, impressions, position FROM gsc_pages WHERE page = ?1", [normalize_url(url)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()
                .map_err(err)?
                .unwrap_or((0, 0, 0.0)),
        ),
        None => None,
    };
    Ok(Some(PageStats {
        ga,
        gsc,
        ga_period: pf.zip(pt).map(|(a, b)| format!("{a} t/m {b}")),
        gsc_period: gf.zip(gt).map(|(a, b)| format!("{a} t/m {b}")),
        as_of,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::youtube::tests::server;

    #[test]
    fn paden_en_adressen() {
        assert_eq!(path_of("https://winkel.nl/products/Hoes/?ref=x#a").as_deref(), Some("/products/hoes"));
        assert_eq!(path_of("https://winkel.nl").as_deref(), Some("/"));
        assert_eq!(path_of("winkel.nl/x"), None);
        assert_eq!(normalize_url("https://Winkel.nl/products/hoes/?a=1"), "https://winkel.nl/products/hoes");
    }

    fn ga_rows(rows: &[(&[&str], &[&str])]) -> String {
        let rows: Vec<Value> = rows
            .iter()
            .map(|(d, m)| json!({ "dimensionValues": d.iter().map(|v| json!({"value": v})).collect::<Vec<_>>(), "metricValues": m.iter().map(|v| json!({"value": v})).collect::<Vec<_>>() }))
            .collect();
        json!({ "rows": rows }).to_string()
    }

    #[test]
    fn ga4_en_search_console_ophalen() {
        let conn = open_in_memory().unwrap();
        let (url, seen) = server(vec![
            ("200 OK", vec![], ga_rows(&[(&["google", "organic", "(organic)"], &["120", "80", "2", "49.90"]), (&["instagram", "social", "najaar"], &["40", "10", "0", "0"])])),
            ("200 OK", vec![], ga_rows(&[(&["/products/hoes/"], &["300", "150"]), (&["/"], &["900", "600"])])),
            ("200 OK", vec![], ga_rows(&[(&[], &["50", "3", "74.85"])])),
            ("200 OK", vec![], json!({"rows": [{"keys": ["https://winkel.nl/products/hoes"], "clicks": 12, "impressions": 800, "ctr": 0.015, "position": 9.4}]}).to_string()),
            ("200 OK", vec![], json!({"rows": [{"keys": ["bamboe hoes"], "clicks": 7, "impressions": 300, "ctr": 0.02, "position": 6.1}]}).to_string()),
            ("200 OK", vec![], json!({"rows": [{"keys": ["bamboe hoes"], "clicks": 2, "impressions": 100, "ctr": 0.02, "position": 8.0}]}).to_string()),
        ]);
        let r = sync_ga4(&conn, &url, "tok", "123456").unwrap();
        assert_eq!((r.traffic, r.pages), (2, 2));
        assert_eq!(sync_search_console(&conn, &url, "tok", "sc-domain:winkel.nl").unwrap(), 1);
        let s = seen.lock().unwrap();
        assert!(s[0].1.ends_with("/v1beta/properties/123456:runReport"));
        assert!(s[0].2.contains("sessionCampaignName") && s[0].2.to_lowercase().contains("authorization: bearer tok"));
        assert!(s[3].1.contains("/webmasters/v3/sites/sc-domain%3Awinkel.nl/searchAnalytics/query"));
        assert!(!s.iter().any(|r| r.2.contains("arnet-exp-")), "zonder lopend experiment geen extra GA4-vraag");
        drop(s);
        let o = overview(&conn).unwrap();
        assert_eq!(o.traffic[0], Traffic { source: "google".into(), medium: "organic".into(), campaign: "(organic)".into(), sessions: 120, engaged: 80, purchases: 2, revenue_cents: 4_990 });
        assert_eq!(o.queries[0].key, "bamboe hoes");
        let p = page_stats(&conn, "https://winkel.nl/products/hoes").unwrap().unwrap();
        assert_eq!((p.ga, p.gsc), (Some((300, 150)), Some((12, 800, 9.4))));
        // Onbekende pagina: 0, niet "onbekend" (er is wel gemeten)
        let q = page_stats(&conn, "https://winkel.nl/products/anders").unwrap().unwrap();
        assert_eq!((q.ga, q.gsc), (Some((0, 0)), Some((0, 0, 0.0))));
    }

    #[test]
    fn experimentlinks_los_ophalen_vanaf_de_start() {
        let conn = open_in_memory().unwrap();
        conn.execute("INSERT INTO growth_products (id, name, created_at, updated_at) VALUES (1, 'Hoes', 'x', 'x')", []).unwrap();
        conn.execute("INSERT INTO growth_experiments (id, product_id, name, hypothesis, min_per_variant, status, start_day, created_at) VALUES (7, 1, 'n', 'h', 100, 'loopt', '2026-10-01', 'x')", []).unwrap();
        let empty = ga_rows(&[]);
        let (url, seen) = server(vec![
            ("200 OK", vec![], empty.clone()),
            ("200 OK", vec![], empty.clone()),
            ("200 OK", vec![], ga_rows(&[(&[], &["0", "0", "0"])])),
            ("200 OK", vec![], ga_rows(&[(&["ARNET-EXP-7-a"], &["120", "6"])])),
        ]);
        sync_ga4(&conn, &url, "tok", "1").unwrap();
        let s = seen.lock().unwrap();
        assert!(s[3].2.contains("BEGINS_WITH") && s[3].2.contains("arnet-exp-") && s[3].2.contains("2026-10-01"), "{}", s[3].2);
        drop(s);
        let row: (String, i64, i64) = conn.query_row("SELECT campaign, sessions, purchases FROM ga_experiments", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
        assert_eq!(row, ("arnet-exp-7-a".into(), 120, 6));
        let exp_sync: Option<String> = conn.query_row("SELECT exp_sync FROM ga_sync", [], |r| r.get(0)).unwrap();
        assert!(exp_sync.is_some());
    }

    #[test]
    fn niets_gemeten_is_geen_nul() {
        let conn = open_in_memory().unwrap();
        assert!(page_stats(&conn, "https://winkel.nl/x").unwrap().is_none());
        assert!(comparison(&conn).unwrap().is_none());
        let o = overview(&conn).unwrap();
        assert!(!o.connected && o.traffic.is_empty());
    }

    #[test]
    fn vergelijking_telt_niet_op_en_waarschuwt() {
        let conn = open_in_memory().unwrap();
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'W', 'EUR', '2026-10-25T10:00:00')", []).unwrap();
        conn.execute(
            "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents, tax_cents, tax_lines) VALUES ('o1', '#1', '2026-10-20', '2026-10-20', 'PAID', 0, 1000, 0, '')",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO ad_insights (day, campaign_id, campaign_name, spend_cents, impressions, clicks, purchases, purchase_value_cents) VALUES ('2026-10-18', 'c', 'c', 100, 10, 1, 2, 2000)", []).unwrap();
        conn.execute("INSERT INTO ad_insights (day, campaign_id, campaign_name, spend_cents, impressions, clicks, purchases, purchase_value_cents) VALUES ('2026-10-24', 'c', 'c', 100, 10, 1, 1, 1000)", []).unwrap();
        conn.execute("INSERT INTO ga_sync (id, last_sync, p7_from, p7_to, p7_sessions, p7_purchases) VALUES (1, '2026-10-25', '2026-10-18', '2026-10-24', 40, 0)", []).unwrap();
        let c = comparison(&conn).unwrap().unwrap();
        assert_eq!((c.store_orders, c.meta_purchases, c.ga4_purchases), (Some(1), Some(3), Some(0)));
        assert_eq!(c.warnings.len(), 2, "{:?}", c.warnings);
        // Andere dagen bij Meta: niet vergelijken
        conn.execute("UPDATE ga_sync SET p7_from = '2026-10-17'", []).unwrap();
        assert_eq!(comparison(&conn).unwrap().unwrap().meta_purchases, None);
    }

    #[test]
    fn na_een_poging_pas_later_opnieuw() {
        let conn = open_in_memory().unwrap();
        assert!(sync_due(&conn).unwrap());
        mark_attempt(&conn).unwrap();
        assert!(!sync_due(&conn).unwrap());
        conn.execute("UPDATE ga_sync SET last_attempt = '2020-01-01T00:00:00'", []).unwrap();
        assert!(sync_due(&conn).unwrap());
    }

    #[test]
    fn fouten_van_google() {
        let conn = open_in_memory().unwrap();
        let (url, _) = server(vec![("403 Forbidden", vec![], r#"{"error":{"code":403,"message":"User does not have sufficient permissions"}}"#.into())]);
        assert!(sync_ga4(&conn, &url, "tok", "1").unwrap_err().contains("geen toegang"));
        let (url, _) = server(vec![("401 Unauthorized", vec![], "{}".into())]);
        assert!(sync_search_console(&conn, &url, "tok", "https://w.nl/").unwrap_err().contains("koppel opnieuw"));
    }
}
