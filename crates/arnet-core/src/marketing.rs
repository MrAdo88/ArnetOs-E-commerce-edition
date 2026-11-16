//! Marketing-agent, stap 1: lezen, adviseren en concepten maken. Geen geld, geen wijzigingen.
//!
//! - Meta-advertenties: alleen lezen (GET). Deze module kent geen enkele schrijfopdracht naar
//!   Meta; de gebruiker maakt bovendien een toegangssleutel met alleen het recht `ads_read`.
//! - Advies (pauzeren of budget verhogen) is alleen een voorstel; aanpassen doet de gebruiker
//!   zelf in Meta Advertentiebeheer. Budgetten echt aanpassen is stap 2 en volgt later.
//! - SEO-controle en concepten gebruiken de Shopify-momentopname (alleen lezen).

use crate::ai::Endpoints;
use crate::db::{err, money, today, Cents};
use crate::shopify::parse_money;
use crate::store::{append_log, now, Paths, Settings};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

pub const AGENT_ID: &str = "marketing";
pub const META_URL: &str = "https://graph.facebook.com/v25.0";
/// Elke zoveel minuten de advertentiecijfers lezen.
pub const SYNC_INTERVAL_MINS: i64 = 60;
/// Advies pas vanaf zoveel uitgaven in 7 dagen (anders zegt het nog te weinig).
pub const ADVICE_MIN_SPEND: Cents = 2_000;
pub const ROAS_PAUSE_BELOW: f64 = 1.0;
pub const ROAS_RAISE_FROM: f64 = 3.0;
/// Een budgetverhoging wordt nooit groter voorgesteld dan dit percentage.
pub const MAX_RAISE_PCT: i64 = 20;

/// "act_123", "123" of " act_123 " → "act_123".
pub fn normalize_account(input: &str) -> Option<String> {
    let s = input.trim();
    let digits = s.strip_prefix("act_").unwrap_or(s);
    ((5..=20).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_digit())).then(|| format!("act_{digits}"))
}

pub fn is_configured(settings: &Settings) -> bool {
    normalize_account(&settings.meta_ad_account_id).is_some()
}

/// Begin van de melding bij "te veel verzoeken" (B128); zie `is_rate_limit`.
pub const RATE_LIMIT: &str = "Meta vraagt om even te wachten (te veel verzoeken)";

pub fn is_rate_limit(e: &str) -> bool {
    e.starts_with(RATE_LIMIT)
}

/// Na "te veel verzoeken": de volgende automatische poging pas over `minutes` minuten (B128).
pub fn back_off(conn: &Connection, minutes: i64) -> Result<(), String> {
    let until = (chrono::Utc::now() + chrono::Duration::minutes(minutes - SYNC_INTERVAL_MINS)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    conn.execute("INSERT INTO ad_account (id, last_attempt) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_attempt = ?1", [until]).map_err(err)?;
    Ok(())
}

/// Een advertentieaccount waar de sleutel bij kan (B128), om uit te kiezen in plaats van over te tikken.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AdAccountChoice {
    pub account_id: String,
    pub name: String,
    pub currency: String,
    /// Meta: 1 = actief; anders uitgeschakeld, onbetaald, in controle, enz.
    pub active: bool,
}

/// Alleen lezen: alle advertentieaccounts die bij deze sleutel horen.
pub fn ad_accounts(base: &str, token: &str) -> Result<Vec<AdAccountChoice>, String> {
    let list = meta_list(base, "me/adaccounts?fields=account_id,name,currency,account_status&limit=100", token, 5)?;
    let mut out: Vec<AdAccountChoice> = list
        .iter()
        .filter_map(|a| {
            let id = normalize_account(a["account_id"].as_str().or_else(|| a["id"].as_str())?)?;
            Some(AdAccountChoice { account_id: id, name: a["name"].as_str().unwrap_or("").chars().take(100).collect(), currency: a["currency"].as_str().unwrap_or("").chars().take(5).collect(), active: a["account_status"].as_i64() == Some(1) })
        })
        .collect();
    out.sort_by(|a, b| b.active.cmp(&a.active).then(a.name.cmp(&b.name)));
    Ok(out)
}

/// Wat kan deze sleutel? (B128): van wie hij is, en of `ads_read` echt is toegestaan.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TokenCheck {
    pub user: String,
    pub ads_read: bool,
    /// Rechten die meer kunnen dan lezen (bijv. ads_management): eerlijk melden, ARNET gebruikt ze niet.
    pub extra: Vec<String>,
}

pub fn check_token(base: &str, token: &str) -> Result<TokenCheck, String> {
    let me = meta_get(&format!("{base}/me?fields=id,name"), token)?;
    let perms = meta_get(&format!("{base}/me/permissions"), token)?;
    let granted: Vec<String> = perms["data"].as_array().cloned().unwrap_or_default().iter().filter(|p| p["status"].as_str() == Some("granted")).filter_map(|p| p["permission"].as_str().map(str::to_string)).collect();
    let extra = granted.iter().filter(|p| matches!(p.as_str(), "ads_management" | "business_management" | "pages_manage_posts" | "publish_video")).cloned().collect();
    Ok(TokenCheck { user: me["name"].as_str().or_else(|| me["id"].as_str()).unwrap_or("onbekend").chars().take(100).collect(), ads_read: granted.iter().any(|p| p == "ads_read"), extra })
}

fn meta_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = body["error"]["message"].as_str().unwrap_or("onbekende fout");
            let meta_code = body["error"]["code"].as_i64().unwrap_or(0);
            // Te veel verzoeken (B128): Meta's eigen codes of HTTP 429. Dan wachten, niet blijven proberen.
            if code == 429 || matches!(meta_code, 4 | 17 | 32 | 613) || (80000..=80014).contains(&meta_code) {
                return format!("{RATE_LIMIT} — ARNET probeert het over een uur opnieuw");
            }
            if meta_code == 190 || code == 401 {
                "De Meta-toegangssleutel is ongeldig of verlopen — maak een nieuwe aan".into()
            } else if body["error"]["code"].as_i64() == Some(200) || code == 403 {
                "Meta weigert: de sleutel mist het recht ads_read of hoort niet bij dit advertentieaccount".into()
            } else {
                format!("Meta gaf foutcode {code}: {msg}")
            }
        }
        ureq::Error::Transport(t) => format!("Meta is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
    }
}

/// Alleen lezen: een GET-verzoek naar de Meta Graph API. Er bestaat bewust geen POST-variant.
fn meta_get(url: &str, token: &str) -> Result<Value, String> {
    crate::http::agent(Duration::from_secs(30))
        .get(url)
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(meta_error)?
        .into_json()
        .map_err(|_| "Meta gaf een onverwacht antwoord".into())
}

/// Leest alle pagina's van een lijst. Volgt alleen "volgende pagina"-links naar dezelfde server.
fn meta_list(base: &str, path: &str, token: &str, max_pages: usize) -> Result<Vec<Value>, String> {
    let mut url = format!("{base}/{path}");
    let mut out = Vec::new();
    for _ in 0..max_pages {
        let page = meta_get(&url, token)?;
        out.extend(page["data"].as_array().cloned().unwrap_or_default());
        match page["paging"]["next"].as_str() {
            Some(next) if next.starts_with(base) => url = next.to_string(),
            _ => break,
        }
    }
    Ok(out)
}

/// Bedrag uit Meta in centen: insights geven "12.34", account/campagnebudgetten al in centen.
fn minor_units(v: &Value) -> Option<Cents> {
    v.as_str().and_then(|s| s.parse::<i64>().ok()).or_else(|| v.as_i64())
}

fn action_value(list: &Value, money_values: bool) -> Cents {
    let items = list.as_array().cloned().unwrap_or_default();
    for kind in ["omni_purchase", "purchase", "offsite_conversion.fb_pixel_purchase"] {
        if let Some(item) = items.iter().find(|a| a["action_type"].as_str() == Some(kind)) {
            let raw = item["value"].as_str().unwrap_or("0");
            return if money_values { parse_money(raw).unwrap_or(0) } else { raw.parse::<f64>().map(|v| v as Cents).unwrap_or(0) };
        }
    }
    0
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SyncReport {
    pub account_name: String,
    pub campaigns: usize,
    pub spend_7d_cents: Cents,
}

/// Leest account, campagnes en de cijfers van de laatste 7 dagen. Schrijft NIETS naar Meta.
pub fn sync(conn: &Connection, base: &str, account: &str, token: &str) -> Result<SyncReport, String> {
    let acc = meta_get(&format!("{base}/{account}?fields=name,currency,spend_cap"), token)?;
    let campaigns = meta_list(base, &format!("{account}/campaigns?fields=id,name,effective_status,daily_budget&limit=100"), token, 10)?;
    let insights = meta_list(
        base,
        &format!("{account}/insights?level=campaign&fields=campaign_id,campaign_name,spend,impressions,clicks,actions,action_values&date_preset=last_7d&time_increment=1&limit=500"),
        token,
        20,
    )?;

    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM ad_campaigns", []).map_err(err)?;
    for c in &campaigns {
        tx.execute(
            "INSERT INTO ad_campaigns (id, name, status, daily_budget_cents) VALUES (?1, ?2, ?3, ?4)",
            params![c["id"].as_str().unwrap_or_default(), c["name"].as_str().unwrap_or_default(), c["effective_status"].as_str().unwrap_or_default(), minor_units(&c["daily_budget"])],
        )
        .map_err(err)?;
    }
    tx.execute("DELETE FROM ad_insights", []).map_err(err)?;
    let mut spend_total = 0;
    for r in &insights {
        let spend = r["spend"].as_str().and_then(parse_money).unwrap_or(0);
        spend_total += spend;
        tx.execute(
            "INSERT OR REPLACE INTO ad_insights (day, campaign_id, campaign_name, spend_cents, impressions, clicks, purchases, purchase_value_cents)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                r["date_start"].as_str().unwrap_or_default(),
                r["campaign_id"].as_str().unwrap_or_default(),
                r["campaign_name"].as_str().unwrap_or_default(),
                spend,
                r["impressions"].as_str().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0),
                r["clicks"].as_str().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0),
                action_value(&r["actions"], false),
                action_value(&r["action_values"], true),
            ],
        )
        .map_err(err)?;
    }
    let cap = minor_units(&acc["spend_cap"]).filter(|c| *c > 0);
    tx.execute(
        "INSERT INTO ad_account (id, account_id, name, currency, spend_cap_cents, last_sync, last_error) VALUES (1, ?1, ?2, ?3, ?4, ?5, NULL)
         ON CONFLICT(id) DO UPDATE SET account_id = ?1, name = ?2, currency = ?3, spend_cap_cents = ?4, last_sync = ?5, last_error = NULL",
        params![account, acc["name"].as_str().unwrap_or_default(), acc["currency"].as_str().unwrap_or("EUR"), cap, now()],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(SyncReport { account_name: acc["name"].as_str().unwrap_or_default().into(), campaigns: campaigns.len(), spend_7d_cents: spend_total })
}

pub fn mark_attempt(conn: &Connection) -> Result<(), String> {
    conn.execute("INSERT INTO ad_account (id, last_attempt) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_attempt = ?1", [now()])
        .map_err(err)?;
    Ok(())
}

pub fn record_error(conn: &Connection, e: &str) -> Result<(), String> {
    conn.execute("INSERT INTO ad_account (id, last_error) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_error = ?1", [e])
        .map_err(err)?;
    // Te veel verzoeken (B128): een uur niets meer vragen, ook niet automatisch.
    if is_rate_limit(e) {
        back_off(conn, 60)?;
    }
    Ok(())
}

pub fn sync_due(conn: &Connection) -> Result<bool, String> {
    let last: Option<String> = conn
        .query_row("SELECT COALESCE(last_attempt, last_sync) FROM ad_account WHERE id = 1", [], |r| r.get(0))
        .optional()
        .map_err(err)?
        .flatten();
    Ok(match last.and_then(|l| chrono::DateTime::parse_from_rfc3339(&l).ok()) {
        Some(t) => (chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_minutes() >= SYNC_INTERVAL_MINS,
        None => true,
    })
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Account {
    pub account_id: Option<String>,
    pub name: Option<String>,
    pub currency: String,
    /// Uitgavenlimiet die op het advertentieaccount zelf staat (None = geen).
    pub spend_cap_cents: Option<Cents>,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CampaignStats {
    pub id: String,
    pub name: String,
    pub status: String,
    pub daily_budget_cents: Option<Cents>,
    pub spend_cents: Cents,
    pub clicks: i64,
    pub purchases: i64,
    pub value_cents: Cents,
    /// Opbrengst per uitgegeven euro (volgens Meta), None zonder uitgaven.
    pub roas: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Advice {
    pub campaign_id: String,
    /// pauzeren | verhogen
    pub kind: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overview {
    pub account: Option<Account>,
    pub campaigns: Vec<CampaignStats>,
    pub spend_cents: Cents,
    pub value_cents: Cents,
    /// Omzet van de winkel in dezelfde 7 dagen (alle verkopen, niet alleen via advertenties).
    pub store_revenue_cents: Option<Cents>,
    /// Winkelomzet per euro advertentie (alleen als winkel en account dezelfde valuta hebben).
    pub blended_roas: Option<f64>,
    pub advice: Vec<Advice>,
}

fn account(conn: &Connection) -> Result<Option<Account>, String> {
    conn.query_row("SELECT account_id, name, currency, spend_cap_cents, last_sync, last_error FROM ad_account WHERE id = 1", [], |r| {
        Ok(Account {
            account_id: r.get(0)?,
            name: r.get(1)?,
            currency: r.get::<_, Option<String>>(2)?.unwrap_or_else(|| "EUR".into()),
            spend_cap_cents: r.get(3)?,
            last_sync: r.get(4)?,
            last_error: r.get(5)?,
        })
    })
    .optional()
    .map_err(err)
}

fn roas(value: Cents, spend: Cents) -> Option<f64> {
    (spend > 0).then(|| value as f64 / spend as f64)
}

/// ROAS als tekst: 2,5
pub fn roas_text(r: f64) -> String {
    format!("{r:.1}").replace('.', ",")
}

pub fn campaigns(conn: &Connection) -> Result<Vec<CampaignStats>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT i.campaign_id, COALESCE(c.name, MAX(i.campaign_name)), COALESCE(c.status, ''), c.daily_budget_cents,
                    SUM(i.spend_cents), SUM(i.clicks), SUM(i.purchases), SUM(i.purchase_value_cents)
             FROM ad_insights i LEFT JOIN ad_campaigns c ON c.id = i.campaign_id
             GROUP BY i.campaign_id ORDER BY SUM(i.spend_cents) DESC",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            let (spend, value): (Cents, Cents) = (r.get(4)?, r.get(7)?);
            Ok(CampaignStats {
                id: r.get(0)?,
                name: r.get(1)?,
                status: r.get(2)?,
                daily_budget_cents: r.get(3)?,
                spend_cents: spend,
                clicks: r.get(5)?,
                purchases: r.get(6)?,
                value_cents: value,
                roas: roas(value, spend),
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Advies volgens vaste regels. Alleen een voorstel; er wordt niets aangepast.
pub fn advice_for(c: &CampaignStats, currency: &str) -> Option<Advice> {
    let m = |v: Cents| money(v, currency);
    let r = c.roas?;
    if c.spend_cents < ADVICE_MIN_SPEND {
        return None;
    }
    if r < ROAS_PAUSE_BELOW {
        return Some(Advice {
            campaign_id: c.id.clone(),
            kind: "pauzeren".into(),
            text: format!(
                "Campagne \"{}\" kostte {} en leverde {} op in 7 dagen (ROAS {}). Overweeg te pauzeren of de advertentie aan te passen.",
                c.name,
                m(c.spend_cents),
                m(c.value_cents),
                roas_text(r)
            ),
        });
    }
    if r >= ROAS_RAISE_FROM && c.status == "ACTIVE" {
        let budget = c.daily_budget_cents.map(|b| format!(" (dagbudget van {} naar hooguit {})", m(b), m(b + b * MAX_RAISE_PCT / 100))).unwrap_or_default();
        return Some(Advice {
            campaign_id: c.id.clone(),
            kind: "verhogen".into(),
            text: format!(
                "Campagne \"{}\" leverde {} op voor {} (ROAS {}). Overweeg het budget met hooguit {MAX_RAISE_PCT}% te verhogen{budget}.",
                c.name,
                m(c.value_cents),
                m(c.spend_cents),
                roas_text(r)
            ),
        });
    }
    None
}

pub fn overview(conn: &Connection) -> Result<Overview, String> {
    let account = account(conn)?;
    let campaigns = campaigns(conn)?;
    let spend: Cents = campaigns.iter().map(|c| c.spend_cents).sum();
    let value: Cents = campaigns.iter().map(|c| c.value_cents).sum();
    let shop = crate::shopify::summary(conn)?;
    let store_revenue_cents = shop.last_sync.as_ref().map(|_| shop.revenue_last_7_days.iter().sum::<Cents>());
    let same_currency = account.as_ref().map(|a| a.currency.as_str()) == Some(shop.currency.as_deref().unwrap_or("EUR"));
    let blended_roas = store_revenue_cents.filter(|_| same_currency).and_then(|rev| roas(rev, spend));
    let mut stmt = conn.prepare("SELECT campaign_id, kind, text FROM marketing_advice WHERE day = ?1 ORDER BY kind").map_err(err)?;
    let advice = stmt
        .query_map([today()], |r| Ok(Advice { campaign_id: r.get(0)?, kind: r.get(1)?, text: r.get(2)? }))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    Ok(Overview { account, campaigns, spend_cents: spend, value_cents: value, store_revenue_cents, blended_roas, advice })
}

/// Eén keer per dag (na het lezen): advies opslaan, als taak vastleggen en in het logboek zetten.
pub fn advise(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let day = today();
    let done: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM tasks WHERE agent_id = ?1 AND title = 'Advertentie-advies' AND created_at >= ?2)",
            params![AGENT_ID, crate::db::local_day_start()],
            |r| r.get(0),
        )
        .map_err(err)?;
    let Some(acc) = account(conn)? else { return Ok(0) };
    if done || acc.last_sync.is_none() {
        return Ok(0);
    }
    let advice: Vec<Advice> = campaigns(conn)?.iter().filter_map(|c| advice_for(c, &acc.currency)).collect();
    if advice.is_empty() {
        return Ok(0);
    }
    for a in &advice {
        conn.execute(
            "INSERT OR IGNORE INTO marketing_advice (day, campaign_id, kind, text, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![day, a.campaign_id, a.kind, a.text, now()],
        )
        .map_err(err)?;
    }
    let text = advice.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(" ");
    let task = tasks::create(conn, AGENT_ID, "Advertentie-advies", "Alleen advies — aanpassen doe je zelf in Meta Advertentiebeheer", false)?;
    tasks::set_status(conn, task.id, tasks::KLAAR, Some(&text))?;
    append_log(paths, &task.agent_name, "Advertentie-advies", &text)?;
    Ok(advice.len())
}

// --- SEO-controle (Shopify, alleen lezen) ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SeoIssue {
    pub product_id: String,
    pub title: String,
    pub issues: Vec<String>,
}

pub fn seo_issues(conn: &Connection) -> Result<Vec<SeoIssue>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, description_len, seo_title, seo_description, media_count, media_missing_alt
             FROM shopify_products WHERE status = 'ACTIVE' ORDER BY title",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
            ))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut out = Vec::new();
    for (id, title, desc, seo_title, seo_desc, media, missing_alt) in rows {
        let mut issues = Vec::new();
        let len = title.chars().count();
        if len < 20 {
            issues.push(format!("Productnaam is kort ({len} tekens); 20–70 tekens met een duidelijke omschrijving werkt beter in Google"));
        } else if len > 70 {
            issues.push(format!("Productnaam is lang ({len} tekens); Google toont ongeveer 60–70 tekens"));
        }
        if desc < 150 {
            issues.push(format!("Beschrijving is kort ({desc} tekens); schrijf minstens 150 tekens over gebruik, materiaal en maten"));
        }
        if seo_title.is_none() {
            issues.push("Geen SEO-titel ingesteld (Google gebruikt dan de productnaam)".into());
        }
        if seo_desc.is_none() {
            issues.push("Geen SEO-omschrijving: Google kiest dan zelf een stukje tekst".into());
        }
        if media == 0 {
            issues.push("Geen afbeelding".into());
        } else if missing_alt > 0 {
            issues.push(format!("{missing_alt} afbeelding(en) zonder omschrijving (alt-tekst) — belangrijk voor Google en voor blinde bezoekers"));
        }
        if !issues.is_empty() {
            out.push(SeoIssue { product_id: id, title, issues });
        }
    }
    Ok(out)
}

// --- Concepten voor social media en e-mail ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Concept {
    pub kind: String,
    pub subject: Option<String>,
    pub text: String,
    /// "sjabloon" of "ai:<aanbieder>"
    pub source: String,
}

fn hashtag(title: &str) -> String {
    title.split_whitespace().map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>()).collect::<String>()
}

const SYSTEM: &str = "Je schrijft marketingteksten voor een kleine webshop. Schrijf in het Nederlands, kort en \
enthousiast maar eerlijk. Gebruik alleen de gegevens die je krijgt: verzin geen kortingen, acties, prijzen, \
levertijden, keurmerken of eigenschappen. Geef alleen de tekst.";

/// Concept voor een product: "social" (post) of "email" (onderwerp + tekst). De gebruiker plaatst het zelf.
pub fn concept(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, product_id: &str, kind: &str) -> Result<Concept, String> {
    if kind != "social" && kind != "email" {
        return Err("Kies een social-mediapost of een e-mail".into());
    }
    let (title, price, stock): (String, Option<Cents>, Option<i64>) = conn
        .query_row("SELECT title, price_cents, inventory FROM shopify_products WHERE id = ?1", [product_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?
        .ok_or("Onbekend product — haal eerst de winkelgegevens op")?;
    let currency: String = conn
        .query_row("SELECT currency FROM shopify_sync WHERE id = 1", [], |r| r.get::<_, Option<String>>(0))
        .optional()
        .map_err(err)?
        .flatten()
        .unwrap_or_else(|| "EUR".into());
    let company = if settings.company_name.is_empty() { "onze webshop".to_string() } else { settings.company_name.clone() };
    let price_text = price.map(|p| money(p, &currency));
    let low = stock.filter(|s| (1..=5).contains(s));

    let mut result = None;
    if settings.marketing_ai {
        let prompt = format!(
            "Soort: {}\nProduct: {title}\nPrijs: {}\nVoorraad: {}\nWebshop: {company}\n{}",
            if kind == "social" { "Instagram/Facebook-post met 3 tot 5 hashtags" } else { "Korte nieuwsbrief-e-mail; begin met een regel 'Onderwerp: …'" },
            price_text.as_deref().unwrap_or("onbekend"),
            low.map(|s| format!("nog {s} op voorraad")).unwrap_or_else(|| "niet vermelden".into()),
            "Noem geen korting of actie."
        );
        if let Ok(text) = crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, SYSTEM, &prompt) {
            let text = text.trim().to_string();
            let (subject, body) = match (kind, text.strip_prefix("Onderwerp:")) {
                ("email", Some(rest)) => {
                    let (s, b) = rest.split_once('\n').unwrap_or((rest, ""));
                    (Some(s.trim().to_string()), b.trim().to_string())
                }
                _ => (None, text),
            };
            result = Some(Concept { kind: kind.into(), subject, text: body, source: format!("ai:{}", settings.ai_provider) });
        }
    }
    let concept = result.unwrap_or_else(|| {
        let price_line = price_text.as_ref().map(|p| format!(" Nu voor {p}.")).unwrap_or_default();
        let stock_line = low.map(|s| format!(" Op = op: nog maar {s} op voorraad!")).unwrap_or_default();
        if kind == "social" {
            Concept {
                kind: kind.into(),
                subject: None,
                text: format!("✨ {title} ✨\n\nNieuw bij {company}.{price_line}{stock_line}\n\nBestel via de link in onze bio.\n\n#{} #webshop #shoplocal", hashtag(&title)),
                source: "sjabloon".into(),
            }
        } else {
            Concept {
                kind: kind.into(),
                subject: Some(format!("Ontdek {title}")),
                text: format!("Hoi!\n\nWe laten je graag kennismaken met {title}.{price_line}{stock_line}\n\nBekijk het in onze webshop.\n\nGroet,\n{company}"),
                source: "sjabloon".into(),
            }
        }
    });
    append_log(paths, "gebruiker", "Marketingconcept gemaakt", &format!("{} voor {title} ({})", if kind == "social" { "Post" } else { "E-mail" }, concept.source))?;
    Ok(concept)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ai::tests::serve;
    use crate::db::open_in_memory;
    use crate::store::read_log;
    use serde_json::json;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    pub fn account_body() -> String {
        json!({"id": "act_1234567", "name": "Arnet Test Ads", "currency": "EUR", "spend_cap": "0"}).to_string()
    }

    pub fn campaigns_body() -> String {
        json!({"data": [
            {"id": "c1", "name": "Zomeractie", "effective_status": "ACTIVE", "daily_budget": "1000"},
            {"id": "c2", "name": "Bamboe retargeting", "effective_status": "ACTIVE", "daily_budget": "500"}
        ]})
        .to_string()
    }

    pub fn insights_body(next: Option<&str>) -> String {
        let day = |back: i64| (chrono::Local::now() - chrono::Duration::days(back)).format("%Y-%m-%d").to_string();
        let mut v = json!({"data": [
            {"date_start": day(1), "campaign_id": "c1", "campaign_name": "Zomeractie", "spend": "15.00", "impressions": "2000", "clicks": "40",
             "actions": [{"action_type": "omni_purchase", "value": "1"}], "action_values": [{"action_type": "omni_purchase", "value": "9.95"}]},
            {"date_start": day(2), "campaign_id": "c1", "campaign_name": "Zomeractie", "spend": "10.00", "impressions": "1500", "clicks": "20"},
            {"date_start": day(1), "campaign_id": "c2", "campaign_name": "Bamboe retargeting", "spend": "25.50", "impressions": "900", "clicks": "35",
             "actions": [{"action_type": "omni_purchase", "value": "4"}], "action_values": [{"action_type": "omni_purchase", "value": "99.80"}]}
        ]});
        if let Some(n) = next {
            v["paging"] = json!({"next": n});
        }
        v.to_string()
    }

    #[test]
    fn accounts_kiezen_sleutel_controleren_en_wachten_bij_te_veel_verzoeken() {
        let (_d, _p, conn) = setup();
        let accounts = json!({"data": [
            {"account_id": "111222333", "name": "Oude shop", "currency": "EUR", "account_status": 2},
            {"account_id": "444555666", "name": "Arnet Ads", "currency": "EUR", "account_status": 1},
            {"account_id": "x", "name": "kapot"}
        ]}).to_string();
        let (url, seen) = serve(vec![("200 OK", accounts)]);
        let list = ad_accounts(&url, "geheim").unwrap();
        assert_eq!(list.iter().map(|a| a.account_id.as_str()).collect::<Vec<_>>(), vec!["act_444555666", "act_111222333"], "actief eerst, ongeldige weg");
        assert!(list[0].active && !list[1].active);
        assert!(seen.join().unwrap()[0].contains("me/adaccounts"));
        let (url, _) = serve(vec![
            ("200 OK", json!({"id": "1", "name": "Adil"}).to_string()),
            ("200 OK", json!({"data": [{"permission": "ads_read", "status": "granted"}, {"permission": "ads_management", "status": "granted"}, {"permission": "email", "status": "declined"}]}).to_string()),
        ]);
        let c = check_token(&url, "geheim").unwrap();
        assert_eq!((c.user.as_str(), c.ads_read, c.extra.clone()), ("Adil", true, vec!["ads_management".to_string()]));
        // Te veel verzoeken: duidelijke melding en een uur niet opnieuw.
        let (url, _) = serve(vec![("400 Bad Request", json!({"error": {"code": 17, "message": "User request limit reached"}}).to_string())]);
        let e = sync(&conn, &url, "act_444555666", "geheim").unwrap_err();
        assert!(is_rate_limit(&e), "{e}");
        record_error(&conn, &e).unwrap();
        assert!(!sync_due(&conn).unwrap(), "binnen het uur geen nieuwe poging");
        let (url, _) = serve(vec![("429 Too Many Requests", "{}".into())]);
        assert!(is_rate_limit(&ad_accounts(&url, "x").unwrap_err()));
        let (url, _) = serve(vec![("400 Bad Request", json!({"error": {"code": 190, "message": "expired"}}).to_string())]);
        assert!(check_token(&url, "oud").unwrap_err().contains("verlopen"));
    }

    #[test]
    fn account_ids_are_normalized() {
        assert_eq!(normalize_account(" 1234567 ").as_deref(), Some("act_1234567"));
        assert_eq!(normalize_account("act_1234567").as_deref(), Some("act_1234567"));
        assert!(normalize_account("act_12ab").is_none() && normalize_account("123").is_none());
    }

    #[test]
    fn meta_is_only_read_and_advice_follows_rules() {
        let (_d, p, conn) = setup();
        let (url, h) = serve(vec![("200 OK", account_body()), ("200 OK", campaigns_body()), ("200 OK", insights_body(None))]);
        let r = sync(&conn, &url, "act_1234567", "geheim").unwrap();
        let requests = h.join().unwrap();
        assert!(requests.iter().all(|r| r.starts_with("GET ")), "alleen lezen");
        assert!(requests.iter().all(|r| r.contains("authorization: Bearer geheim") || r.contains("Authorization: Bearer geheim")));
        assert!(requests.iter().all(|r| !r.split_whitespace().nth(1).unwrap_or("").contains("geheim")), "sleutel niet in het adres");
        assert_eq!((r.campaigns, r.spend_7d_cents), (2, 5_050));

        let o = overview(&conn).unwrap();
        let zomer = o.campaigns.iter().find(|c| c.id == "c1").unwrap();
        assert_eq!((zomer.spend_cents, zomer.purchases, zomer.value_cents), (2_500, 1, 995));
        assert_eq!(o.account.as_ref().unwrap().spend_cap_cents, None, "geen limiet op het account");

        assert_eq!(advise(&conn, &p).unwrap(), 2);
        assert_eq!(advise(&conn, &p).unwrap(), 0, "één keer per dag");
        let advice = overview(&conn).unwrap().advice;
        let pause = advice.iter().find(|a| a.kind == "pauzeren").unwrap();
        assert_eq!(pause.text, "Campagne \"Zomeractie\" kostte €25,00 en leverde €9,95 op in 7 dagen (ROAS 0,4). Overweeg te pauzeren of de advertentie aan te passen.");
        let raise = advice.iter().find(|a| a.kind == "verhogen").unwrap();
        assert!(raise.text.contains("ROAS 3,9") && raise.text.contains("dagbudget van €5,00 naar hooguit €6,00"), "{}", raise.text);
        let t = tasks::list(&conn, 1).unwrap().remove(0);
        assert_eq!((t.agent_id.as_str(), t.demo), (AGENT_ID, false));
        assert!(read_log(&p, 5).unwrap().iter().any(|e| e.action == "Advertentie-advies"));

        let s = Settings { notify_approvals: false, notify_briefing: false, ..Settings::default() };
        assert_eq!(crate::notify::collect(&conn, &s).unwrap(), 2);
        assert_eq!(crate::notify::collect(&conn, &s).unwrap(), 0, "niet dubbel melden");
        assert!(crate::notify::list(&conn, 5).unwrap().iter().all(|n| n.text.ends_with("(alleen advies — aanpassen doe je zelf in Meta)")));
    }

    #[test]
    fn small_spend_gives_no_advice() {
        let c = CampaignStats { id: "x".into(), name: "x".into(), status: "ACTIVE".into(), daily_budget_cents: None, spend_cents: 1_000, clicks: 1, purchases: 0, value_cents: 0, roas: Some(0.0) };
        assert!(advice_for(&c, "EUR").is_none());
        let paused = CampaignStats { spend_cents: 5_000, value_cents: 20_000, roas: Some(4.0), status: "PAUSED".into(), ..c };
        assert!(advice_for(&paused, "EUR").is_none(), "geen verhoging voor een gepauzeerde campagne");
    }

    #[test]
    fn paging_only_follows_the_same_server() {
        let (_d, _p, conn) = setup();
        let (url, h) = serve(vec![
            ("200 OK", account_body()),
            ("200 OK", campaigns_body()),
            ("200 OK", insights_body(Some("https://evil.example/steal"))),
        ]);
        sync(&conn, &url, "act_1234567", "geheim").unwrap();
        assert_eq!(h.join().unwrap().len(), 3, "geen verzoek naar een vreemde server");
    }

    #[test]
    fn invalid_token_is_explained() {
        let (_d, _p, conn) = setup();
        let body = json!({"error": {"message": "Invalid OAuth access token", "type": "OAuthException", "code": 190}}).to_string();
        let (url, h) = serve(vec![("400 Bad Request", body)]);
        let e = sync(&conn, &url, "act_1234567", "fout").unwrap_err();
        h.join().unwrap();
        assert!(e.contains("ongeldig of verlopen"), "{e}");
    }

    #[test]
    fn seo_check_uses_shop_data() {
        let (_d, _p, conn) = setup();
        let (url, h) = serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        crate::shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        let issues = seo_issues(&conn).unwrap();
        assert_eq!(issues.len(), 2, "de gearchiveerde hoes telt niet mee");
        let hoes = issues.iter().find(|i| i.title == "Bamboe telefoonhoes").unwrap();
        assert!(hoes.issues.iter().any(|t| t.starts_with("Productnaam is kort (19 tekens)")));
        assert!(hoes.issues.iter().any(|t| t.starts_with("Beschrijving is kort (9 tekens)")));
        assert!(hoes.issues.iter().any(|t| t.starts_with("Geen SEO-titel")));
        assert!(hoes.issues.iter().any(|t| t.starts_with("1 afbeelding(en) zonder omschrijving")));
        let mat = issues.iter().find(|i| i.title == "Yogamat Pro").unwrap();
        assert_eq!(mat.issues.len(), 2, "SEO-titel, -omschrijving en alt-teksten zijn in orde: {:?}", mat.issues);
        assert!(mat.issues[0].starts_with("Productnaam is kort (11 tekens)"));
        assert!(mat.issues[1].starts_with("Beschrijving is kort (134 tekens)"));
    }

    #[test]
    fn concepts_never_invent_discounts() {
        let (_d, p, conn) = setup();
        let (url, h) = serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        crate::shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        let s = Settings { company_name: "Arnet Test BV".into(), ..Settings::default() };
        let post = concept(&conn, &p, &s, &Endpoints::default(), "gid://shopify/Product/1", "social").unwrap();
        assert!(post.text.contains("Bamboe telefoonhoes") && post.text.contains("€24,95") && post.text.contains("nog maar 3 op voorraad") && post.text.contains("#Bamboetelefoonhoes"));
        let mail = concept(&conn, &p, &s, &Endpoints::default(), "gid://shopify/Product/2", "email").unwrap();
        assert_eq!(mail.subject.as_deref(), Some("Ontdek Yogamat Pro"));
        for c in [&post, &mail] {
            let t = c.text.to_lowercase();
            assert!(!t.contains("korting") && !t.contains("gratis") && !t.contains("%"), "{t}");
        }
        assert!(concept(&conn, &p, &s, &Endpoints::default(), "onbekend", "social").is_err());
        assert!(read_log(&p, 5).unwrap().iter().any(|e| e.action == "Marketingconcept gemaakt"));
    }
}
