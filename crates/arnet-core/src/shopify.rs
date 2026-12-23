//! Shopify-koppeling — ALLEEN LEZEN (Fase 4).
//!
//! Inloggen kan op twee manieren:
//! 1. Dev Dashboard-app (sinds 2026 de standaard): Client-ID + Client-secret worden via de
//!    "client credentials grant" ingeruild voor een toegangssleutel die 24 uur geldig is.
//!    Werkt alleen als app en winkel bij dezelfde Shopify-organisatie horen.
//! 2. Bestaande (legacy) custom app: een vaste Admin API-sleutel (shpat_…).
//!
//! Alleen-lezen wordt hier afgedwongen: `graphql` weigert alles wat geen query is,
//! nog voordat er iets over het netwerk gaat.

use crate::db::{err, today, Cents};
use crate::secrets;
use crate::store::{now, Settings};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Admin GraphQL API-versie (Shopify ondersteunt elke versie ongeveer een jaar).
pub const API_VERSION: &str = "2026-07";

/// Producten met een voorraad hieronder (en voorraadbeheer aan) gelden als "bijna op".
pub const LOW_STOCK: i64 = 5;

/// SQL-filter voor bestellingen die als echte omzet meetellen: niet geannuleerd en niet
/// onbetaald/ongeldig/volledig terugbetaald (`PENDING`, `VOIDED`, `EXPIRED`, `REFUNDED`).
pub const COUNTED_ORDER_SQL: &str = "cancelled = 0 AND UPPER(COALESCE(financial_status, '')) NOT IN ('PENDING', 'VOIDED', 'EXPIRED', 'REFUNDED')";

struct CachedToken {
    base: String,
    client_id: String,
    client_secret: String,
    token: String,
    until: Instant,
}

static TOKEN_CACHE: Mutex<Option<CachedToken>> = Mutex::new(None);

pub(crate) fn retry_delay(attempt: usize, retry_after: Option<&str>) -> Duration {
    #[cfg(test)]
    {
        let _ = (attempt, retry_after);
        Duration::from_millis(5)
    }
    #[cfg(not(test))]
    {
        let secs = retry_after
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(1u64 << attempt)
            .clamp(1, 5);
        Duration::from_secs(secs)
    }
}

pub(crate) fn is_throttled_error(resp: &Value) -> bool {
    resp["errors"].as_array().is_some_and(|errs| {
        errs.iter().any(|e| {
            e["extensions"]["code"].as_str().is_some_and(|c| c.eq_ignore_ascii_case("THROTTLED"))
                || e["message"].as_str().is_some_and(|m| m.eq_ignore_ascii_case("Throttled"))
        })
    })
}

/// "mijnwinkel", "mijnwinkel.myshopify.com" of "https://mijnwinkel.myshopify.com/" →
/// "mijnwinkel.myshopify.com".
pub fn normalize_shop(input: &str) -> Result<String, String> {
    let s = input.trim().to_lowercase();
    let s = s.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');
    let name = s.strip_suffix(".myshopify.com").unwrap_or(s);
    let valid = !name.is_empty()
        && name.len() <= 60
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-');
    if !valid {
        return Err("Vul de winkelnaam in zoals 'mijnwinkel' of 'mijnwinkel.myshopify.com'".into());
    }
    Ok(format!("{name}.myshopify.com"))
}

/// Basisadres van de winkel (altijd https://<naam>.myshopify.com).
pub fn shop_url(settings: &Settings) -> Result<String, String> {
    // Alleen in tests: een lokale testserver in plaats van Shopify.
    #[cfg(test)]
    if settings.shopify_shop.starts_with("http://127.0.0.1:") {
        return Ok(settings.shopify_shop.clone());
    }
    Ok(format!("https://{}", normalize_shop(&settings.shopify_shop)?))
}

pub fn is_configured(settings: &Settings) -> bool {
    !settings.shopify_shop.is_empty()
}

fn agent() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(30))
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(400, r) | ureq::Error::Status(403, r) => {
            let body = r.into_string().unwrap_or_default();
            if body.contains("shop_not_permitted") {
                "Shopify staat dit niet toe: de app en de winkel moeten bij dezelfde Shopify-organisatie horen".into()
            } else {
                "Shopify weigert de inloggegevens — controleer Client-ID en Client-secret".into()
            }
        }
        ureq::Error::Status(401, _) => "Shopify weigert de toegangssleutel".into(),
        ureq::Error::Status(404, _) => "Winkel niet gevonden — controleer de winkelnaam".into(),
        ureq::Error::Status(429, _) => "Shopify: te veel verzoeken, later opnieuw".into(),
        ureq::Error::Status(code, _) => format!("Shopify gaf foutcode {code}"),
        ureq::Error::Transport(t) => format!("Shopify is niet bereikbaar — controleer je internet (technisch: {t})"),
    }
}

/// Haalt een toegangssleutel op: via Client-ID + secret, of de vaste (legacy) sleutel.
pub fn access_token(settings: &Settings) -> Result<String, String> {
    let base = shop_url(settings)?;
    if !settings.shopify_client_id.is_empty() {
        let secret = secrets::get("shopify_client_secret")?.ok_or("Sla eerst het Shopify Client-secret op")?;
        return exchange_token(&base, &settings.shopify_client_id, &secret);
    }
    secrets::get("shopify_access_token")?
        .ok_or_else(|| "Vul een Client-ID en Client-secret in (of een bestaande Admin API-sleutel)".into())
}

/// Client credentials grant: Client-ID + secret → toegangssleutel (24 uur geldig, gecached).
pub fn exchange_token(base: &str, client_id: &str, client_secret: &str) -> Result<String, String> {
    if let Ok(guard) = TOKEN_CACHE.lock() {
        if let Some(c) = guard.as_ref() {
            if c.base == base && c.client_id == client_id && c.client_secret == client_secret && Instant::now() < c.until {
                return Ok(c.token.clone());
            }
        }
    }
    let resp: Value = agent()
        .post(&format!("{base}/admin/oauth/access_token"))
        .send_form(&[("grant_type", "client_credentials"), ("client_id", client_id), ("client_secret", client_secret)])
        .map_err(http_error)?
        .into_json()
        .map_err(|_| "Shopify gaf een onverwacht antwoord")?;
    let tok = resp["access_token"]
        .as_str()
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "Shopify gaf geen toegangssleutel terug".to_string())?;
    let ttl = resp["expires_in"].as_u64().unwrap_or(23 * 3600).saturating_sub(60).max(60);
    if let Ok(mut guard) = TOKEN_CACHE.lock() {
        *guard = Some(CachedToken {
            base: base.to_string(),
            client_id: client_id.to_string(),
            client_secret: client_secret.to_string(),
            token: tok.clone(),
            until: Instant::now() + Duration::from_secs(ttl),
        });
    }
    Ok(tok)
}

/// Verwijdert GraphQL-commentaar (`#...`) maar laat `#` binnen tekenreeksen (`"..."` en `"""..."""`) intact,
/// zodat een tekenreeks met `#` nooit een daaropvolgende `mutation` kan verbergen.
fn strip_graphql_comments(query: &str) -> String {
    let bytes = query.as_bytes();
    let mut out = String::with_capacity(query.len());
    let mut i = 0;
    let mut in_str = false;
    let mut in_block = false;
    while i < bytes.len() {
        if in_block {
            if bytes[i..].starts_with(b"\\\"\"\"") {
                out.push_str("\\\"\"\"");
                i += 4;
                continue;
            }
            if bytes[i..].starts_with(b"\"\"\"") {
                out.push_str("\"\"\"");
                i += 3;
                in_block = false;
                continue;
            }
            let ch = query[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        } else if in_str {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                out.push('\\');
                let next = query[i + 1..].chars().next().unwrap();
                out.push(next);
                i += 1 + next.len_utf8();
                continue;
            }
            let ch = query[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            if ch == '"' || ch == '\n' {
                in_str = false;
            }
        } else if bytes[i] == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(' ');
        } else if bytes[i..].starts_with(b"\"\"\"") {
            out.push_str("\"\"\"");
            i += 3;
            in_block = true;
        } else if bytes[i] == b'"' {
            out.push('"');
            i += 1;
            in_str = true;
        } else {
            let ch = query[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// Is dit een alleen-lezen GraphQL-verzoek? Mutaties en abonnementen worden geweigerd.
pub fn is_read_only(query: &str) -> bool {
    // Commentaar buiten tekenreeksen negeren; elk 'mutation'/'subscription'-woord weigeren.
    let code = strip_graphql_comments(query);
    let words: Vec<&str> = code.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).collect();
    let first = code.trim_start().chars().next();
    let starts_ok = first == Some('{') || words.first() == Some(&"query");
    starts_ok && !words.iter().any(|w| *w == "mutation" || *w == "subscription")
}

/// Voert een GraphQL-query uit. Weigert alles wat geen leesverzoek is; herprobeert bij 429/THROTTLED.
pub fn graphql(base: &str, token: &str, query: &str, variables: Value) -> Result<Value, String> {
    if !is_read_only(query) {
        return Err("Geweigerd: de Shopify-agent mag alleen lezen".into());
    }
    for attempt in 0..3 {
        let resp: Value = match agent()
            .post(&format!("{base}/admin/api/{API_VERSION}/graphql.json"))
            .set("X-Shopify-Access-Token", token)
            .send_json(json!({ "query": query, "variables": variables }))
        {
            Ok(r) => r.into_json().map_err(|_| "Shopify gaf een onverwacht antwoord")?,
            Err(ureq::Error::Status(429, r)) if attempt < 2 => {
                std::thread::sleep(retry_delay(attempt, r.header("Retry-After")));
                continue;
            }
            Err(e) => return Err(http_error(e)),
        };
        if is_throttled_error(&resp) && attempt < 2 {
            std::thread::sleep(retry_delay(attempt, None));
            continue;
        }
        if let Some(errors) = resp["errors"].as_array().filter(|e| !e.is_empty()) {
            let msg = errors[0]["message"].as_str().unwrap_or("onbekende fout");
            if msg.contains("Access denied") {
                return Err(format!("Shopify: geen toegang ({msg}). Geef de app de rechten read_products en read_orders"));
            }
            return Err(format!("Shopify: {msg}"));
        }
        return Ok(resp["data"].clone());
    }
    Err("Shopify: te veel verzoeken, later opnieuw".into())
}

const SHOP_QUERY: &str = "query { shop { name currencyCode myshopifyDomain } }";

// 50 producten met tot 10 media per pagina houdt de querykosten laag (gemeten: 65 van max. 1000).
const PRODUCTS_QUERY: &str = "query Producten($after: String) {
  products(first: 25, after: $after, sortKey: TITLE) {
    pageInfo { hasNextPage endCursor }
    nodes { id title status totalInventory tracksInventory
      priceRangeV2 { minVariantPrice { amount } }
      description(truncateAt: 2000)
      seo { title description }
      media(first: 10) { nodes { alt ... on MediaImage { image { url } } } }
      variants(first: 20) { nodes { id title sku price inventoryQuantity inventoryItem { id } } } }
  }
}";

// 25 bestellingen × 20 orderregels per pagina houdt de querykosten ruim onder Shopify's maximum (1000).
const ORDERS_QUERY: &str = "query Bestellingen($after: String, $q: String) {
  orders(first: 25, after: $after, query: $q, sortKey: CREATED_AT, reverse: true) {
    pageInfo { hasNextPage endCursor }
    nodes { id name createdAt displayFinancialStatus displayFulfillmentStatus cancelledAt
      currentTotalPriceSet { shopMoney { amount } }
      totalPriceSet { shopMoney { amount } }
      totalTaxSet { shopMoney { amount } }
      taxLines { ratePercentage priceSet { shopMoney { amount } } }
      lineItems(first: 20) { nodes { title quantity unfulfilledQuantity sku product { id }
        discountedTotalSet { shopMoney { amount } } } } }
  }
}";

/// "12.5" / "12.50" → 1250 centen (zonder afrondingsfouten via drijvende komma).
pub fn parse_money(amount: &str) -> Option<Cents> {
    let a = amount.trim();
    let (neg, a) = a.strip_prefix('-').map(|r| (true, r)).unwrap_or((false, a));
    let (whole, frac) = a.split_once('.').unwrap_or((a, ""));
    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let cents_part: i64 = format!("{:0<2}", &frac[..frac.len().min(2)]).parse().ok()?;
    let v = whole.parse::<i64>().ok()? * 100 + cents_part;
    Some(if neg { -v } else { v })
}

/// Haalt alle pagina's van een lijst op (max. `max_pages`, om nooit eindeloos door te gaan).
fn paged(base: &str, token: &str, query: &str, field: &str, extra: Value, max_pages: usize) -> Result<Vec<Value>, String> {
    let mut nodes = Vec::new();
    let mut after: Option<String> = None;
    for _ in 0..max_pages {
        let mut vars = extra.clone();
        vars["after"] = json!(after);
        let data = graphql(base, token, query, vars)?;
        let conn = &data[field];
        nodes.extend(conn["nodes"].as_array().cloned().unwrap_or_default());
        if conn["pageInfo"]["hasNextPage"].as_bool() != Some(true) {
            break;
        }
        after = conn["pageInfo"]["endCursor"].as_str().filter(|c| !c.is_empty()).map(str::to_string);
        if after.is_none() {
            break;
        }
    }
    Ok(nodes)
}

/// Ontdubbelt nodes op `id` (laatst geziene wint, met behoud van volgorde) zodat verschuivingen
/// over cursorpagina's tijdens een live synchronisatie nooit op een UNIQUE-fout crashen.
fn dedup_by_id(nodes: Vec<Value>) -> Vec<Value> {
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<Value> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let id = node["id"].as_str().unwrap_or_default().to_string();
        if !id.is_empty() {
            if let Some(&pos) = index.get(&id) {
                out[pos] = node;
                continue;
            }
            index.insert(id, out.len());
        }
        out.push(node);
    }
    out
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ShopInfo {
    pub name: String,
    pub currency: String,
    pub domain: String,
}

pub fn shop_info(base: &str, token: &str) -> Result<ShopInfo, String> {
    let d = graphql(base, token, SHOP_QUERY, json!({}))?;
    Ok(ShopInfo {
        name: d["shop"]["name"].as_str().unwrap_or_default().to_string(),
        currency: d["shop"]["currencyCode"].as_str().unwrap_or("EUR").to_string(),
        domain: d["shop"]["myshopifyDomain"].as_str().unwrap_or_default().to_string(),
    })
}

/// Verbindingstest voor het Command Center: logt in en leest de winkelnaam.
pub fn test_connection(settings: &Settings) -> Result<ShopInfo, String> {
    let token = access_token(settings)?;
    shop_info(&shop_url(settings)?, &token)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SyncReport {
    pub shop: ShopInfo,
    pub products: usize,
    pub orders: usize,
    pub low_stock: Vec<String>,
}

/// Zoveel dagen aan bestellingen bewaart ARNET lokaal.
pub const SYNC_DAYS: i64 = 60;

/// Leest producten en de bestellingen van de laatste 60 dagen (30 dagen + de 30 ervoor, voor de
/// vergelijking op het dashboard, B92) en bewaart een momentopname
/// in de lokale database. Schrijft NIETS naar Shopify.
pub fn sync(conn: &Connection, base: &str, token: &str) -> Result<SyncReport, String> {
    let shop = shop_info(base, token)?;
    // 25 producten x (10 foto's + 20 varianten) per pagina blijft onder Shopify's querykosten (1000).
    let products = dedup_by_id(paged(base, token, PRODUCTS_QUERY, "products", json!({}), 80)?);
    let since = (chrono::Local::now() - chrono::Duration::days(SYNC_DAYS)).format("%Y-%m-%d").to_string();
    let orders = dedup_by_id(paged(base, token, ORDERS_QUERY, "orders", json!({ "q": format!("created_at:>={since}") }), 160)?);

    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM shopify_products", []).map_err(err)?;
    tx.execute("DELETE FROM shopify_product_images", []).map_err(err)?;
    tx.execute("DELETE FROM shopify_variants", []).map_err(err)?;
    tx.execute("DELETE FROM shopify_orders", []).map_err(err)?;
    tx.execute("DELETE FROM shopify_order_lines", []).map_err(err)?;
    for p in &products {
        let media = p["media"]["nodes"].as_array().cloned().unwrap_or_default();
        tx.execute(
            "INSERT OR REPLACE INTO shopify_products
             (id, title, status, inventory, tracks_inventory, price_cents, description_len, seo_title, seo_description, media_count, media_missing_alt)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                p["id"].as_str().unwrap_or_default(),
                p["title"].as_str().unwrap_or_default(),
                p["status"].as_str().unwrap_or_default(),
                p["totalInventory"].as_i64(),
                p["tracksInventory"].as_bool().unwrap_or(false),
                p["priceRangeV2"]["minVariantPrice"]["amount"].as_str().and_then(parse_money),
                p["description"].as_str().map(|d| d.trim().chars().count()).unwrap_or(0) as i64,
                p["seo"]["title"].as_str().filter(|t| !t.trim().is_empty()),
                p["seo"]["description"].as_str().filter(|t| !t.trim().is_empty()),
                media.len() as i64,
                media.iter().filter(|m| !m["alt"].as_str().is_some_and(|a| !a.trim().is_empty())).count() as i64,
            ],
        )
        .map_err(err)?;
        for v in p["variants"]["nodes"].as_array().into_iter().flatten() {
            tx.execute(
                "INSERT OR REPLACE INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    v["id"].as_str().unwrap_or_default(),
                    p["id"].as_str().unwrap_or_default(),
                    v["title"].as_str().unwrap_or_default(),
                    v["sku"].as_str().filter(|s| !s.is_empty()),
                    v["price"].as_str().and_then(parse_money),
                    v["inventoryQuantity"].as_i64(),
                    v["inventoryItem"]["id"].as_str(),
                ],
            )
            .map_err(err)?;
        }
        let urls = media.iter().filter_map(|m| m["image"]["url"].as_str()).filter(|u| u.starts_with("https://"));
        for (pos, url) in urls.enumerate() {
            tx.execute(
                "INSERT INTO shopify_product_images (product_id, position, url) VALUES (?1, ?2, ?3)",
                params![p["id"].as_str().unwrap_or_default(), pos as i64, url],
            )
            .map_err(err)?;
        }
    }
    for o in &orders {
        let created = o["createdAt"].as_str().unwrap_or_default();
        let local_day = chrono::DateTime::parse_from_rfc3339(created)
            .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        tx.execute(
            "INSERT OR REPLACE INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents, tax_cents, tax_lines, fulfillment_status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                o["id"].as_str().unwrap_or_default(),
                o["name"].as_str().unwrap_or_default(),
                created,
                local_day,
                o["displayFinancialStatus"].as_str().unwrap_or_default(),
                !o["cancelledAt"].is_null(),
                o["currentTotalPriceSet"]["shopMoney"]["amount"]
                    .as_str()
                    .or_else(|| o["totalPriceSet"]["shopMoney"]["amount"].as_str())
                    .and_then(parse_money)
                    .unwrap_or(0),
                o["totalTaxSet"]["shopMoney"]["amount"].as_str().and_then(parse_money).unwrap_or(0),
                tax_lines(&o["taxLines"]),
                o["displayFulfillmentStatus"].as_str().unwrap_or_default(),
            ],
        )
        .map_err(err)?;
        for line in o["lineItems"]["nodes"].as_array().into_iter().flatten() {
            tx.execute(
                "INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents, unfulfilled, sku) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    o["id"].as_str().unwrap_or_default(),
                    line["product"]["id"].as_str(),
                    line["title"].as_str().unwrap_or_default(),
                    line["quantity"].as_i64().unwrap_or(0),
                    line["discountedTotalSet"]["shopMoney"]["amount"].as_str().and_then(parse_money).unwrap_or(0),
                    line["unfulfilledQuantity"].as_i64().unwrap_or(0),
                    line["sku"].as_str().filter(|s| !s.is_empty()),
                ],
            )
            .map_err(err)?;
        }
    }
    tx.execute(
        "INSERT INTO shopify_sync (id, shop_name, currency, last_sync, last_error) VALUES (1, ?1, ?2, ?3, NULL)
         ON CONFLICT(id) DO UPDATE SET shop_name = ?1, currency = ?2, last_sync = ?3, last_error = NULL",
        params![shop.name, shop.currency, now()],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;

    Ok(SyncReport { low_stock: low_stock(conn)?.into_iter().map(|p| p.title).collect(), shop, products: products.len(), orders: orders.len() })
}

/// Btw-regels van een bestelling als "tarief:centen;…", bijv. "21:1234;9:56".
/// Tarieven worden afgerond op hele procenten (Shopify geeft bijv. 21.0).
fn tax_lines(lines: &Value) -> String {
    lines
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let rate = l["ratePercentage"].as_f64()?.round() as i64;
            let cents = l["priceSet"]["shopMoney"]["amount"].as_str().and_then(parse_money)?;
            Some(format!("{rate}:{cents}"))
        })
        .collect::<Vec<_>>()
        .join(";")
}

pub fn record_error(conn: &Connection, error: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO shopify_sync (id, last_error, last_attempt) VALUES (1, ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET last_error = ?1, last_attempt = ?2",
        params![error, now()],
    )
    .map_err(err)?;
    Ok(())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Product {
    pub id: String,
    pub title: String,
    pub status: String,
    pub inventory: Option<i64>,
    pub tracks_inventory: bool,
    pub price_cents: Option<Cents>,
    pub image_url: Option<String>,
    pub has_local_image: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Order {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub financial_status: String,
    pub cancelled: bool,
    pub total_cents: Cents,
}

pub fn products(conn: &Connection) -> Result<Vec<Product>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.title, p.status, p.inventory, p.tracks_inventory, p.price_cents,
                    (SELECT url FROM shopify_product_images i WHERE i.product_id = p.id ORDER BY position LIMIT 1),
                    EXISTS(SELECT 1 FROM product_local_images l WHERE l.product_key = 'shopify:' || p.id)
             FROM shopify_products p
             ORDER BY p.title",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Product {
                id: r.get(0)?,
                title: r.get(1)?,
                status: r.get(2)?,
                inventory: r.get(3)?,
                tracks_inventory: r.get(4)?,
                price_cents: r.get(5)?,
                image_url: r.get(6)?,
                has_local_image: r.get(7)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Actieve producten met voorraadbeheer en een voorraad van hooguit `LOW_STOCK`.
pub fn low_stock(conn: &Connection) -> Result<Vec<Product>, String> {
    Ok(products(conn)?
        .into_iter()
        .filter(|p| p.status == "ACTIVE" && p.tracks_inventory && p.inventory.is_some_and(|i| i <= LOW_STOCK))
        .collect())
}

pub fn orders(conn: &Connection, limit: usize) -> Result<Vec<Order>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, created_at, financial_status, cancelled, total_cents FROM shopify_orders ORDER BY created_at DESC LIMIT ?1")
        .map_err(err)?;
    let rows = stmt
        .query_map([limit as i64], |r| {
            Ok(Order {
                id: r.get(0)?,
                name: r.get(1)?,
                created_at: r.get(2)?,
                financial_status: r.get(3)?,
                cancelled: r.get(4)?,
                total_cents: r.get(5)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Summary {
    pub shop_name: Option<String>,
    pub currency: Option<String>,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
    pub revenue_today_cents: Cents,
    pub orders_today: i64,
    /// Omzet per dag, oudste eerst (7 dagen, vandaag als laatste).
    pub revenue_last_7_days: Vec<Cents>,
    pub low_stock: Vec<String>,
    pub product_count: i64,
}

pub fn summary(conn: &Connection) -> Result<Summary, String> {
    let (shop_name, currency, last_sync, last_error): (Option<String>, Option<String>, Option<String>, Option<String>) = conn
        .query_row("SELECT shop_name, currency, last_sync, last_error FROM shopify_sync WHERE id = 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .optional()
        .map_err(err)?
        .unwrap_or((None, None, None, None));
    let revenue_on = |day: &str| -> Result<(Cents, i64), String> {
        conn.query_row(
            &format!("SELECT COALESCE(SUM(total_cents), 0), COUNT(*) FROM shopify_orders WHERE day = ?1 AND {COUNTED_ORDER_SQL}"),
            [day],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(err)
    };
    let (revenue_today_cents, orders_today) = revenue_on(&today())?;
    let mut revenue_last_7_days = Vec::new();
    for back in (0..7).rev() {
        let day = (chrono::Local::now() - chrono::Duration::days(back)).format("%Y-%m-%d").to_string();
        revenue_last_7_days.push(revenue_on(&day)?.0);
    }
    let product_count = conn.query_row("SELECT COUNT(*) FROM shopify_products", [], |r| r.get(0)).map_err(err)?;
    Ok(Summary {
        shop_name,
        currency,
        last_sync,
        last_error,
        revenue_today_cents,
        orders_today,
        revenue_last_7_days,
        low_stock: low_stock(conn)?.into_iter().map(|p| p.title).collect(),
        product_count,
    })
}

/// Moet er opnieuw gesynchroniseerd worden? (nooit gedaan, of langer dan `minutes` geleden)
pub fn sync_due(conn: &Connection, minutes: i64) -> Result<bool, String> {
    let last: Option<String> = conn
        .query_row("SELECT COALESCE(last_attempt, last_sync) FROM shopify_sync WHERE id = 1", [], |r| r.get(0))
        .optional()
        .map_err(err)?
        .flatten();
    Ok(match last.and_then(|l| chrono::DateTime::parse_from_rfc3339(&l).ok()) {
        None => true,
        Some(t) => (chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_minutes() >= minutes,
    })
}

pub fn mark_attempt(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "INSERT INTO shopify_sync (id, last_attempt) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_attempt = ?1",
        [now()],
    )
    .map_err(err)?;
    Ok(())
}

/// Fase D (ronde 3): zoveel bestellingen per week moeten er de 4 weken ervoor gemiddeld zijn, voordat een week zonder
/// bestellingen "stil" heet. Daaronder is een week zonder bestelling gewoon mogelijk.
pub const STILLE_WEEK_MIN_PER_WEEK: i64 = 2;
/// Fase D: zo lang mag de laatste geslaagde synchronisatie geleden zijn voordat de koppeling als verouderd geldt.
pub const KOPPELING_VEROUDERD_UUR: i64 = 24;

/// Fase D (ronde 3): hoe de afgelopen week eruitzag, gelezen uit de momentopname (alleen lezen, niets naar buiten).
#[derive(Clone, Debug, PartialEq)]
pub enum WeekStand {
    /// Nooit gesynchroniseerd of te weinig bestellingen om iets "normaal" te noemen: geen gegevens, geen stille week.
    GeenGegevens,
    /// Er kwamen bestellingen binnen (of er zijn er normaal ook weinig).
    Gewoon,
    /// Geen bestellingen, maar de koppeling is stuk of verouderd: dan zegt de momentopname niets over de verkoop.
    KoppelingControleren { winkel: String, reden: String },
    /// Geen bestellingen terwijl de koppeling werkt en er normaal wel zijn.
    /// `per_week_tiende`: gemiddeld per week in tienden, half naar boven afgerond (review K6: zelfde als de demo).
    Stil { winkel: String, per_week_tiende: i64, laatst: String },
}

/// Fase D (ronde 3): een stille week opmerken. "Afgelopen 7 dagen" = vandaag en de 6 lokale dagen ervoor (review K4);
/// "normaal" = de 4 weken daarvóór (lokale dagen, `shopify_orders.day`), met bestellingen in minstens 3 van die 4 weken
/// (review K5) en gemiddeld `STILLE_WEEK_MIN_PER_WEEK` per week. Review M5: elke niet-geannuleerde bestelling telt (ook
/// nog niet betaald of terugbetaald): de vraag is of er iets binnenkwam, niet hoeveel omzet. Eerst de koppeling: is die stuk (fout bij de laatste poging,
/// niet meer ingesteld) of langer dan `KOPPELING_VEROUDERD_UUR` uur niet gelukt, dan `KoppelingControleren`.
pub fn week_stand(conn: &Connection, ingesteld: bool, vandaag: chrono::NaiveDate, nu: chrono::DateTime<chrono::Utc>) -> Result<WeekStand, String> {
    let (naam, last_sync, last_error): (Option<String>, Option<String>, Option<String>) = conn
        .query_row("SELECT shop_name, last_sync, last_error FROM shopify_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None, None));
    let Some(last_sync) = last_sync else { return Ok(WeekStand::GeenGegevens) };
    let dag = |terug: i64| (vandaag - chrono::Duration::days(terug)).format("%Y-%m-%d").to_string();
    let tel = |van: &str, tot: &str| -> Result<i64, String> {
        conn.query_row("SELECT COUNT(*) FROM shopify_orders WHERE day >= ?1 AND day <= ?2 AND cancelled = 0", params![van, tot], |r| r.get(0))
            .map_err(err)
    };
    let recent = tel(&dag(6), &dag(0))?;
    let ervoor = tel(&dag(34), &dag(7))?;
    let weken_met = (0..4).map(|w| tel(&dag(13 + 7 * w), &dag(7 + 7 * w))).collect::<Result<Vec<_>, _>>()?.into_iter().filter(|n| *n > 0).count();
    if ervoor < STILLE_WEEK_MIN_PER_WEEK * 4 || weken_met < 3 {
        return Ok(WeekStand::GeenGegevens);
    }
    if recent > 0 {
        return Ok(WeekStand::Gewoon);
    }
    let winkel = naam.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "je Shopify-winkel".into());
    let gelukt = chrono::DateTime::parse_from_rfc3339(&last_sync).ok().map(|t| t.with_timezone(&chrono::Utc));
    let lokaal = |t: chrono::DateTime<chrono::Utc>| t.with_timezone(&chrono::Local).format("%d-%m-%Y %H:%M").to_string();
    let reden = if !ingesteld {
        Some("staat niet meer ingesteld (de cijfers zijn van de laatste keer)".to_string())
    } else if let Some(e) = last_error.filter(|e| !e.trim().is_empty()) {
        let kort: String = e.chars().take(80).collect();
        Some(format!("gaf een fout bij de laatste poging (\"{kort}\")"))
    } else {
        match gelukt {
            None => Some("heeft geen leesbaar tijdstip van de laatste synchronisatie".to_string()),
            Some(t) if (nu - t).num_hours() >= KOPPELING_VEROUDERD_UUR => Some(format!("is voor het laatst bijgewerkt op {}", lokaal(t))),
            Some(_) => None,
        }
    };
    Ok(match (reden, gelukt) {
        (Some(reden), _) => WeekStand::KoppelingControleren { winkel, reden },
        (None, Some(t)) => WeekStand::Stil { winkel, per_week_tiende: (ervoor * 10 + 2) / 4, laatst: lokaal(t) },
        (None, None) => WeekStand::GeenGegevens,
    })
}

/// De regel voor de briefing bij een stille week of een koppeling die gecontroleerd moet worden, met een sleutel voor
/// "één keer per week". `None` bij geen gegevens of een gewone week.
pub fn week_regel(stand: &WeekStand) -> Option<(&'static str, String)> {
    match stand {
        WeekStand::GeenGegevens | WeekStand::Gewoon => None,
        WeekStand::KoppelingControleren { winkel, reden } => Some((
            "stille_week_koppeling",
            format!("Koppeling controleren: {winkel} toont de afgelopen 7 dagen geen nieuwe bestellingen, maar de winkelkoppeling {reden}. Dat zegt dus niets over je verkoop; zeg 'controleer mijn koppelingen'"),
        )),
        WeekStand::Stil { winkel, per_week_tiende, laatst } => Some((
            "stille_week",
            format!(
                "Stille week bij {winkel}: de afgelopen 7 dagen geen bestellingen, terwijl er de 4 weken daarvoor gemiddeld {} per week waren (koppeling werkt, laatst bijgewerkt {laatst})",
                if per_week_tiende % 10 == 0 { format!("{}", per_week_tiende / 10) } else { format!("{},{}", per_week_tiende / 10, per_week_tiende % 10) }
            ),
        )),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ai::tests::serve;
    use crate::db::open_in_memory;

    pub fn shop_body() -> String {
        json!({"data": {"shop": {"name": "Testwinkel", "currencyCode": "EUR", "myshopifyDomain": "testwinkel.myshopify.com"}}}).to_string()
    }

    pub fn products_body() -> String {
        json!({"data": {"products": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
            {"id": "gid://shopify/Product/1", "title": "Bamboe telefoonhoes", "status": "ACTIVE", "totalInventory": 3, "tracksInventory": true, "priceRangeV2": {"minVariantPrice": {"amount": "24.95"}},
             "variants": {"nodes": [{"id": "gid://shopify/ProductVariant/11", "title": "Default Title", "sku": "HOES-1", "price": "24.95", "inventoryQuantity": 3, "inventoryItem": {"id": "gid://shopify/InventoryItem/111"}}]},
             "description": "Duurzaam.", "seo": {"title": null, "description": null}, "media": {"nodes": [{"alt": "", "image": {"url": "https://cdn.shopify.com/s/files/1/hoes-1.jpg"}}, {"alt": "Hoes van bamboe", "image": {"url": "https://cdn.shopify.com/s/files/1/hoes-2.jpg"}}]}},
            {"id": "gid://shopify/Product/2", "title": "Yogamat Pro", "status": "ACTIVE", "totalInventory": 40, "tracksInventory": true, "priceRangeV2": {"minVariantPrice": {"amount": "39.0"}},
             "description": "Een stevige, antislip yogamat van natuurrubber, 6 mm dik, met draagband. Ideaal voor thuis en in de studio, makkelijk schoon te maken.",
             "seo": {"title": "Yogamat Pro – antislip natuurrubber", "description": "Stevige antislip yogamat van natuurrubber, 6 mm, met draagband."},
             "media": {"nodes": [{"alt": "Yogamat Pro opgerold"}]}},
            {"id": "gid://shopify/Product/3", "title": "Oude hoes", "status": "ARCHIVED", "totalInventory": 0, "tracksInventory": true, "priceRangeV2": {"minVariantPrice": {"amount": "9.95"}}}
        ]}}})
        .to_string()
    }

    pub fn orders_body() -> String {
        let now = chrono::Utc::now().to_rfc3339();
        let yesterday = (chrono::Utc::now() - chrono::Duration::days(1)).to_rfc3339();
        json!({"data": {"orders": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
            {"id": "gid://shopify/Order/3", "name": "#1003", "createdAt": now, "displayFinancialStatus": "PAID", "displayFulfillmentStatus": "UNFULFILLED", "cancelledAt": null, "totalPriceSet": {"shopMoney": {"amount": "49.90"}},
             "totalTaxSet": {"shopMoney": {"amount": "8.66"}}, "taxLines": [{"ratePercentage": 21.0, "priceSet": {"shopMoney": {"amount": "8.66"}}}],
             "lineItems": {"nodes": [{"title": "Bamboe telefoonhoes", "quantity": 2, "unfulfilledQuantity": 2, "sku": "BTH-01", "product": {"id": "gid://shopify/Product/1"}, "discountedTotalSet": {"shopMoney": {"amount": "49.90"}}}]}},
            {"id": "gid://shopify/Order/2", "name": "#1002", "createdAt": now, "displayFinancialStatus": "REFUNDED", "cancelledAt": now, "totalPriceSet": {"shopMoney": {"amount": "20.00"}},
             "lineItems": {"nodes": [{"title": "Yogamat Pro", "quantity": 1, "product": {"id": "gid://shopify/Product/2"}, "discountedTotalSet": {"shopMoney": {"amount": "20.00"}}}]}},
            {"id": "gid://shopify/Order/1", "name": "#1001", "createdAt": yesterday, "displayFinancialStatus": "PAID", "displayFulfillmentStatus": "FULFILLED", "cancelledAt": null, "totalPriceSet": {"shopMoney": {"amount": "100"}},
             "totalTaxSet": {"shopMoney": {"amount": "15.35"}}, "taxLines": [{"ratePercentage": 21.0, "priceSet": {"shopMoney": {"amount": "13.54"}}}, {"ratePercentage": 9.0, "priceSet": {"shopMoney": {"amount": "1.81"}}}],
             "lineItems": {"nodes": [
                {"title": "Yogamat Pro", "quantity": 2, "product": {"id": "gid://shopify/Product/2"}, "discountedTotalSet": {"shopMoney": {"amount": "78.00"}}},
                {"title": "Verzending cadeaubon", "quantity": 1, "product": null, "discountedTotalSet": {"shopMoney": {"amount": "22.00"}}}]}}
        ]}}})
        .to_string()
    }

    #[test]
    fn shop_names_are_normalized_and_validated() {
        assert_eq!(normalize_shop("MijnWinkel").unwrap(), "mijnwinkel.myshopify.com");
        assert_eq!(normalize_shop("https://mijn-winkel.myshopify.com/").unwrap(), "mijn-winkel.myshopify.com");
        assert!(normalize_shop("").is_err());
        assert!(normalize_shop("evil.com/x").is_err());
        assert!(normalize_shop("winkel.myshopify.com@evil.com").is_err());
    }

    #[test]
    fn mutations_are_refused_before_any_network_call() {
        assert!(is_read_only(SHOP_QUERY));
        assert!(is_read_only(PRODUCTS_QUERY));
        assert!(is_read_only("{ shop { name } }"));
        assert!(!is_read_only("mutation { productDelete(input: {id: \"1\"}) { deletedProductId } }"));
        assert!(!is_read_only("query { shop { name } } mutation X { a }"));
        assert!(!is_read_only("subscription { x }"));
        assert!(!is_read_only("  # commentaar\n mutation { x }"));
        // Een `#` binnen een tekenreeks mag een daaropvolgende mutation niet verbergen.
        assert!(!is_read_only("query { a(x: \"#\") } mutation { productDelete(input: {id: \"1\"}) { deletedProductId } }"));
        assert!(!is_read_only("query { a(x: \"\"\"#\"\"\") } mutation { x }"));
        // Geen netwerk nodig: poort 9 luistert niet, toch komt de weigering eerst.
        let e = graphql("http://127.0.0.1:9", "t", "mutation { x }", json!({})).unwrap_err();
        assert!(e.contains("alleen lezen"));
    }

    #[test]
    fn money_is_parsed_to_cents() {
        assert_eq!(parse_money("24.95"), Some(2495));
        assert_eq!(parse_money("39.0"), Some(3900));
        assert_eq!(parse_money("100"), Some(10000));
        assert_eq!(parse_money("0.999"), Some(99));
        assert_eq!(parse_money("-5.5"), Some(-550));
        assert_eq!(parse_money("abc"), None);
        assert_eq!(parse_money(""), None);
    }

    #[test]
    fn token_exchange_uses_client_credentials() {
        let (url, h) = serve(vec![("200 OK", json!({"access_token": "tok123", "scope": "read_products", "expires_in": 86399}).to_string())]);
        assert_eq!(exchange_token(&url, "cid", "geheim").unwrap(), "tok123");
        let req = &h.join().unwrap()[0];
        assert!(req.starts_with("POST /admin/oauth/access_token"));
        assert!(req.contains("grant_type=client_credentials"));
        assert!(req.contains("client_id=cid"));
        assert!(req.contains("client_secret=geheim"));
    }

    #[test]
    fn token_exchange_explains_wrong_organization() {
        let (url, h) = serve(vec![("400 Bad Request", json!({"error": "shop_not_permitted"}).to_string())]);
        assert!(exchange_token(&url, "a", "b").unwrap_err().contains("dezelfde Shopify-organisatie"));
        h.join().unwrap();
    }

    #[test]
    fn sync_stores_snapshot_and_summarizes() {
        let conn = open_in_memory().unwrap();
        let (url, h) = serve(vec![("200 OK", shop_body()), ("200 OK", products_body()), ("200 OK", orders_body())]);
        let r = sync(&conn, &url, "tok").unwrap();
        let reqs = h.join().unwrap();
        assert!(reqs.iter().all(|q| q.starts_with(&format!("POST /admin/api/{API_VERSION}/graphql.json"))));
        assert!(reqs.iter().all(|q| q.to_lowercase().contains("x-shopify-access-token: tok")));
        assert!(reqs[2].contains("created_at:>="), "alleen bestellingen van de laatste 30 dagen");
        assert_eq!((r.shop.name.as_str(), r.products, r.orders), ("Testwinkel", 3, 3));
        assert_eq!(r.low_stock, vec!["Bamboe telefoonhoes"], "gearchiveerd product telt niet");
        // B204: varianten met prijs, voorraad en voorraaditem komen mee (nodig voor prijs/voorraad aanpassen).
        let v = crate::shopify_schrijven::variants(&conn).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].sku.as_deref(), v[0].price_cents, v[0].inventory, v[0].inventory_item_id.as_deref()), (Some("HOES-1"), Some(2495), Some(3), Some("gid://shopify/InventoryItem/111")));
        assert!(reqs[1].contains("variants(first: 20)"));

        let s = summary(&conn).unwrap();
        assert_eq!(s.revenue_today_cents, 4_990, "geannuleerde bestelling telt niet");
        assert_eq!(s.orders_today, 1);
        assert_eq!(s.revenue_last_7_days.len(), 7);
        assert_eq!(*s.revenue_last_7_days.last().unwrap(), 4_990);
        assert_eq!(s.revenue_last_7_days.iter().sum::<Cents>(), 14_990);
        assert_eq!(s.shop_name.as_deref(), Some("Testwinkel"));
        let prods = products(&conn).unwrap();
        let hoes = prods.iter().find(|p| p.title == "Bamboe telefoonhoes").unwrap();
        assert_eq!(hoes.image_url.as_deref(), Some("https://cdn.shopify.com/s/files/1/hoes-1.jpg"));
        assert!(!hoes.has_local_image);
        assert_eq!(orders(&conn, 10).unwrap()[0].name, "#1003");
        assert!(!sync_due(&conn, 15).unwrap());
    }

    #[test]
    fn pagination_follows_cursor() {
        let page1 = json!({"data": {"products": {"pageInfo": {"hasNextPage": true, "endCursor": "abc"}, "nodes": [{"id": "1", "title": "A"}]}}}).to_string();
        let page2 = json!({"data": {"products": {"pageInfo": {"hasNextPage": false}, "nodes": [{"id": "2", "title": "B"}]}}}).to_string();
        let (url, h) = serve(vec![("200 OK", page1), ("200 OK", page2)]);
        let nodes = paged(&url, "t", PRODUCTS_QUERY, "products", json!({}), 5).unwrap();
        assert_eq!(nodes.len(), 2);
        assert!(h.join().unwrap()[1].contains("\"after\":\"abc\""));
    }

    #[test]
    fn access_denied_explains_scopes() {
        let body = json!({"errors": [{"message": "Access denied for orders field."}]}).to_string();
        let (url, h) = serve(vec![("200 OK", body)]);
        assert!(graphql(&url, "t", SHOP_QUERY, json!({})).unwrap_err().contains("read_orders"));
        h.join().unwrap();
    }

    #[test]
    fn errors_are_recorded_and_retried_later() {
        let conn = open_in_memory().unwrap();
        assert!(sync_due(&conn, 15).unwrap());
        record_error(&conn, "Winkel niet gevonden").unwrap();
        assert!(!sync_due(&conn, 15).unwrap(), "niet elke ronde opnieuw proberen");
        assert_eq!(summary(&conn).unwrap().last_error.as_deref(), Some("Winkel niet gevonden"));
    }

    #[test]
    fn token_exchange_caches_valid_token() {
        // Testserver antwoordt maar 1 keer; de 2e aanroep moet uit de cache komen.
        let (url, h) = serve(vec![("200 OK", json!({"access_token": "tok_cached", "expires_in": 86399}).to_string())]);
        assert_eq!(exchange_token(&url, "cid-cache", "sec-cache").unwrap(), "tok_cached");
        assert_eq!(exchange_token(&url, "cid-cache", "sec-cache").unwrap(), "tok_cached");
        assert_eq!(h.join().unwrap().len(), 1);
    }

    #[test]
    fn graphql_retries_on_429_and_throttled() {
        let throttled = json!({"errors": [{"message": "Throttled", "extensions": {"code": "THROTTLED"}}]}).to_string();
        let (url, h) = serve(vec![("429 Too Many Requests", "{}".into()), ("200 OK", throttled), ("200 OK", shop_body())]);
        let d = graphql(&url, "tok", SHOP_QUERY, json!({})).unwrap();
        assert_eq!(d["shop"]["name"], "Testwinkel");
        assert_eq!(h.join().unwrap().len(), 3);
    }

    #[test]
    fn sync_handles_duplicate_cursor_items_and_current_total() {
        let now = chrono::Utc::now().to_rfc3339();
        let p1 = json!({"data": {"products": {"pageInfo": {"hasNextPage": true, "endCursor": "c1"}, "nodes": [
            {"id": "gid://shopify/Product/1", "title": "Hoes oud", "status": "ACTIVE", "totalInventory": 3, "tracksInventory": true, "priceRangeV2": {"minVariantPrice": {"amount": "24.95"}}}
        ]}}}).to_string();
        let p2 = json!({"data": {"products": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
            {"id": "gid://shopify/Product/1", "title": "Hoes nieuw", "status": "ACTIVE", "totalInventory": 2, "tracksInventory": true, "priceRangeV2": {"minVariantPrice": {"amount": "24.95"}}}
        ]}}}).to_string();
        let orders_dup = json!({"data": {"orders": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
            {"id": "gid://shopify/Order/9", "name": "#1009", "createdAt": now, "displayFinancialStatus": "PARTIALLY_REFUNDED", "cancelledAt": null,
             "totalPriceSet": {"shopMoney": {"amount": "50.00"}}, "currentTotalPriceSet": {"shopMoney": {"amount": "30.00"}}, "lineItems": {"nodes": []}},
            {"id": "gid://shopify/Order/9", "name": "#1009", "createdAt": now, "displayFinancialStatus": "PARTIALLY_REFUNDED", "cancelledAt": null,
             "totalPriceSet": {"shopMoney": {"amount": "50.00"}}, "currentTotalPriceSet": {"shopMoney": {"amount": "30.00"}}, "lineItems": {"nodes": []}}
        ]}}}).to_string();
        let conn = open_in_memory().unwrap();
        let (url, h) = serve(vec![("200 OK", shop_body()), ("200 OK", p1), ("200 OK", p2), ("200 OK", orders_dup)]);
        let rep = sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        assert_eq!((rep.products, rep.orders), (1, 1));
        assert_eq!(products(&conn).unwrap()[0].title, "Hoes nieuw");
        assert_eq!(summary(&conn).unwrap().revenue_today_cents, 3_000, "currentTotalPriceSet gaat voor na gedeeltelijke terugbetaling");
    }
}
