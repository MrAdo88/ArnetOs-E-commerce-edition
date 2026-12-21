//! Amazon Seller (B312): listings lezen en prijs/voorraad aanpassen via de Business Action Orchestrator
//! (`bedrijfsacties`). Selling Partner API (SP-API), Listings Items API 2021-08-01 (vorm uit Amazon's eigen
//! OpenAPI-model `selling-partner-api-models`, gelezen op 26-11-2026).
//!
//! - Inloggen: Login with Amazon (LWA) met Client ID, Client secret en een vernieuwingssleutel (refresh token) uit
//!   je eigen ontwikkelaarsapp, plus je Verkopers-ID (Merchant Token) en de marktplaats. Alles in de keyring.
//!   Toegangssleutel ±1 uur, in het geheugen; header `x-amz-access-token`.
//! - Lezen: `GET /listings/2021-08-01/items/{sellerId}?marketplaceIds=…&includedData=summaries,offers,fulfillmentAvailability`
//!   (20 per pagina, `pageToken`) → momentopname `amazon_items`.
//! - Schrijven: `PATCH /listings/2021-08-01/items/{sellerId}/{sku}` met één `replace` op `/attributes/purchasable_offer`
//!   (prijs incl. btw) of `/attributes/fulfillment_availability` (voorraad, eigen verzending: kanaal DEFAULT).
//!   **Eerst** met `mode=VALIDATION_PREVIEW` (Amazon controleert zonder iets te veranderen); alleen bij "VALID"
//!   volgt de echte wijziging. De precieze vorm van die velden staat per producttype bij Amazon en is hier nog niet
//!   tegen een echt account getest: daarom die voorcontrole.
//! - Amazon verwerkt een wijziging na "ACCEPTED" binnen enkele minuten. ARNET leest kort terug; staat de nieuwe
//!   waarde er nog niet, dan is de uitkomst "onzeker: kijk over een paar minuten in Seller Central", nooit "gedaan".
//! - Voorraad alleen bij eigen verzending (niet FBA: die voorraad beheert Amazon). Niet: verwijderen, nieuwe listings.

use crate::apps::{self, Performer};
use crate::bedrijfsacties::{self, Change, Proposed};
use crate::db::Cents;
use crate::store::{now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const APP: &str = "amazon";
pub const KIND_PRIJS: &str = "prijs";
pub const KIND_VOORRAAD: &str = "voorraad";
pub const LWA: &str = "https://api.amazon.com/auth/o2/token";
pub const API_EU: &str = "https://sellingpartnerapi-eu.amazon.com";
pub const ID_SECRET: &str = "amazon_client_id";
pub const SECRET: &str = "amazon_client_secret";
pub const REFRESH_SECRET: &str = "amazon_refresh_token";
pub const SELLER_SECRET: &str = "amazon_seller_id";
pub const MARKET_SECRET: &str = "amazon_marketplace";
/// Marktplaatsen in Europa (id, land, munt).
pub const MARKETPLACES: [(&str, &str, &str); 5] = [
    ("A1805IZSGTT6HS", "Nederland", "EUR"),
    ("AMEN7PMS3EDWL", "België", "EUR"),
    ("A1PA6795UKMFR9", "Duitsland", "EUR"),
    ("A13V1IB3VIYZZH", "Frankrijk", "EUR"),
    ("A1RKKUPIHCS9HS", "Spanje", "EUR"),
];
/// B566: zo heet het lezen van bestellingen in foutmeldingen (eigen uitleg bij 403: andere rol nodig).
const BESTELLINGEN: &str = "Bestellingen lezen";
/// B566: zoveel dagen bestellingen terug (stille week kijkt 35 dagen terug: deze week + 4 weken ervoor).
pub const BESTELLINGEN_DAGEN: i64 = 35;
/// B566: Orders API, 100 per pagina; getOrders mag in een korte burst ±20 keer, dus hooguit zoveel pagina's per ronde.
const ORDER_PAGES: usize = 15;
const PAGE_SIZE: usize = 20;
const MAX_PAGES: usize = 100;
/// Teruglezen na een geaccepteerde wijziging: zo vaak, met deze pauze.
const VERIFY_TRIES: u32 = 3;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

fn euro(c: Cents) -> String {
    format!("€ {},{:02}", c / 100, c % 100)
}

pub fn marketplace(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    MARKETPLACES.iter().copied().find(|(m, _, _)| *m == id)
}

static TOKEN: Mutex<Option<(String, String, Instant)>> = Mutex::new(None);

fn http_err(what: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(400 | 401, r) if what == "Inloggen" => {
            let b: Value = r.into_json().unwrap_or(Value::Null);
            format!("Inloggen: Amazon weigert de sleutels ({}); controleer Client ID, secret en vernieuwingssleutel", b["error_description"].as_str().or(b["error"].as_str()).unwrap_or("onbekend"))
        }
        ureq::Error::Status(403, _) if what == BESTELLINGEN => format!("{what}: Amazon geeft geen toegang tot bestellingen (rol \"Inventory and Order Tracking\" van je ontwikkelaarsapp ontbreekt, of de vernieuwingssleutel is van vóór die rol: vraag dan een nieuwe aan)"),
        ureq::Error::Status(403, _) => format!("{what}: Amazon geeft geen toegang (rol \"Product Listing\" van je ontwikkelaarsapp, of de vernieuwingssleutel is ingetrokken)"),
        ureq::Error::Status(404, _) => format!("{what}: niet gevonden bij Amazon (klopt je Verkopers-ID en de SKU?)"),
        ureq::Error::Status(429, r) => format!("{what}: te veel verzoeken bij Amazon; probeer over {} seconden opnieuw", r.header("Retry-After").unwrap_or("60")),
        ureq::Error::Status(code, r) => {
            let b: Value = r.into_json().unwrap_or(Value::Null);
            format!("{what}: Amazon gaf foutcode {code} ({})", b["errors"][0]["message"].as_str().unwrap_or("onbekende fout"))
        }
        ureq::Error::Transport(t) => format!("{what}: Amazon is niet bereikbaar (time-out of geen internet: {t})"),
    }
}

/// Toegangssleutel via LWA (gecached tot 60 s voor het verlopen).
pub fn token(lwa: &str, id: &str, secret: &str, refresh: &str) -> Result<String, String> {
    if let Some((cid, tok, until)) = TOKEN.lock().map_err(|_| "Interne fout")?.as_ref() {
        if *cid == format!("{id}\n{refresh}") && Instant::now() < *until {
            return Ok(tok.clone());
        }
    }
    let resp: Value = crate::http::agent(Duration::from_secs(20))
        .post(lwa)
        .set("Accept", "application/json")
        .send_form(&[("grant_type", "refresh_token"), ("refresh_token", refresh), ("client_id", id), ("client_secret", secret)])
        .map_err(|e| http_err("Inloggen", e))?
        .into_json()
        .map_err(|_| "Amazon gaf een onverwacht antwoord bij het inloggen")?;
    let tok = resp["access_token"].as_str().ok_or("Amazon gaf geen toegangssleutel terug")?.to_string();
    let secs = resp["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60).max(10);
    // Sleutel van de cache: app + vernieuwingssleutel (een nieuwe of ingetrokken sleutel geeft een nieuwe inlog).
    *TOKEN.lock().map_err(|_| "Interne fout")? = Some((format!("{id}\n{refresh}"), tok.clone(), Instant::now() + Duration::from_secs(secs)));
    Ok(tok)
}

pub fn is_configured() -> bool {
    [ID_SECRET, SECRET, REFRESH_SECRET, SELLER_SECRET].iter().all(|n| matches!(crate::secrets::get(n), Ok(Some(_))))
}

pub struct Amazon {
    pub api: String,
    pub token: String,
    pub seller: String,
    pub marketplace: String,
    /// Pauze tussen pogingen om terug te lezen (tests: 0).
    pub verify_pause: Duration,
}

pub fn client() -> Result<Amazon, String> {
    let need = |n: &str, what: &str| crate::secrets::get(n)?.ok_or_else(|| format!("Vul eerst je Amazon {what} in (Instellingen → Webshop → Amazon)"));
    let (id, secret, refresh, seller) = (need(ID_SECRET, "Client ID")?, need(SECRET, "Client secret")?, need(REFRESH_SECRET, "vernieuwingssleutel")?, need(SELLER_SECRET, "Verkopers-ID")?);
    let market = crate::secrets::get(MARKET_SECRET)?.filter(|m| marketplace(m).is_some()).unwrap_or_else(|| MARKETPLACES[0].0.to_string());
    if !valid_id(&seller) {
        return Err("Verkopers-ID: alleen letters en cijfers (Seller Central → Instellingen → Accountgegevens → Verkopers-ID)".into());
    }
    Ok(Amazon { api: API_EU.into(), token: token(LWA, &id, &secret, &refresh)?, seller, marketplace: market, verify_pause: Duration::from_secs(4) })
}

fn valid_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 40 && s.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Procent-codering voor een SKU of pageToken in de URL.
fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub sku: String,
    pub asin: String,
    pub name: String,
    pub product_type: String,
    /// BUYABLE, DISCOVERABLE (komma-gescheiden zoals Amazon ze geeft).
    pub status: String,
    pub price_cents: Option<Cents>,
    pub currency: String,
    /// Voorraad bij eigen verzending (kanaal DEFAULT); None = FBA of onbekend.
    pub quantity: Option<i64>,
    /// Verzending door Amazon (FBA): voorraad niet aan te passen.
    pub fba: bool,
}

fn item_from(v: &Value, market: &str) -> Item {
    let summary = v["summaries"].as_array().into_iter().flatten().find(|s| s["marketplaceId"] == market).cloned().unwrap_or(Value::Null);
    let offer = v["offers"].as_array().into_iter().flatten().find(|o| o["marketplaceId"] == market && o["offerType"] == "B2C").cloned().unwrap_or(Value::Null);
    let price = offer["price"]["amount"].as_str().and_then(crate::shopify::parse_money).or_else(|| offer["price"]["amount"].as_f64().map(|f| (f * 100.0).round() as Cents));
    let channels: Vec<&Value> = v["fulfillmentAvailability"].as_array().into_iter().flatten().collect();
    let default = channels.iter().find(|c| c["fulfillmentChannelCode"] == "DEFAULT");
    Item {
        sku: v["sku"].as_str().unwrap_or_default().to_string(),
        asin: summary["asin"].as_str().unwrap_or_default().to_string(),
        name: summary["itemName"].as_str().unwrap_or_default().to_string(),
        product_type: summary["productType"].as_str().unwrap_or_default().to_string(),
        status: summary["status"].as_array().map(|a| a.iter().filter_map(|s| s.as_str()).collect::<Vec<_>>().join(",")).unwrap_or_default(),
        price_cents: price,
        currency: offer["price"]["currencyCode"].as_str().unwrap_or("EUR").to_string(),
        quantity: default.and_then(|c| c["quantity"].as_i64()),
        fba: default.is_none() && !channels.is_empty(),
    }
}

/// Fout vóór er iets naar Amazon is verstuurd: altijd "mislukt, niets aangepast" (nooit "onzeker").
fn before(e: String) -> String {
    format!("Controle vooraf mislukt ({}); er is niets aangepast", e.replace("niet bereikbaar", "onbereikbaar"))
}

impl Amazon {
    fn get(&self, path: &str) -> Result<Value, String> {
        crate::http::agent(Duration::from_secs(30))
            .get(&format!("{}{path}", self.api))
            .set("x-amz-access-token", &self.token)
            .set("Accept", "application/json")
            .call()
            .map_err(|e| http_err("Lezen", e))?
            .into_json()
            .map_err(|_| "Amazon gaf een onverwacht antwoord".to_string())
    }

    fn item_path(&self, sku: &str) -> String {
        format!("/listings/2021-08-01/items/{}/{}?marketplaceIds={}", self.seller, encode(sku), self.marketplace)
    }

    /// Alle listings (20 per pagina).
    pub fn items(&self) -> Result<Vec<Item>, String> {
        let mut out = Vec::new();
        let mut token: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut path = format!("/listings/2021-08-01/items/{}?marketplaceIds={}&includedData=summaries,offers,fulfillmentAvailability&pageSize={PAGE_SIZE}", self.seller, self.marketplace);
            if let Some(t) = &token {
                path.push_str(&format!("&pageToken={}", encode(t)));
            }
            let v = self.get(&path)?;
            out.extend(v["items"].as_array().into_iter().flatten().map(|i| item_from(i, &self.marketplace)));
            match v["pagination"]["nextToken"].as_str() {
                Some(t) if !t.is_empty() => token = Some(t.to_string()),
                _ => return Ok(out),
            }
        }
        Err(format!("Meer dan {} listings; ARNET leest nog niet alle listings. De vorige momentopname blijft staan", MAX_PAGES * PAGE_SIZE))
    }

    /// B566: bestellingen sinds `after` (ISO 8601, UTC) op de eigen marktplaats, via de Orders API v0
    /// (`GET /orders/v0/orders?MarketplaceIds=…&CreatedAfter=…`, 100 per pagina, `NextToken`). Alleen de bestelling
    /// zelf (nummer, tijdstip, status, aantallen, totaal), geen klantgegevens. Alleen lezen.
    pub fn orders(&self, after: &str) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        let mut next: Option<String> = None;
        for _ in 0..ORDER_PAGES {
            let mut path = format!("/orders/v0/orders?MarketplaceIds={}&CreatedAfter={}&MaxResultsPerPage=100", self.marketplace, encode(after));
            if let Some(t) = &next {
                path.push_str(&format!("&NextToken={}", encode(t)));
            }
            let v = crate::http::agent(Duration::from_secs(30))
                .get(&format!("{}{path}", self.api))
                .set("x-amz-access-token", &self.token)
                .set("Accept", "application/json")
                .call()
                .map_err(|e| http_err(BESTELLINGEN, e))?
                .into_json::<Value>()
                .map_err(|_| "Amazon gaf een onverwacht antwoord bij de bestellingen".to_string())?;
            out.extend(v["payload"]["Orders"].as_array().into_iter().flatten().cloned());
            match v["payload"]["NextToken"].as_str() {
                Some(t) if !t.is_empty() => next = Some(t.to_string()),
                _ => return Ok(out),
            }
        }
        Err(format!("Meer dan {} Amazon-bestellingen in {BESTELLINGEN_DAGEN} dagen; ARNET leest er nog niet zoveel. Niets bijgewerkt", ORDER_PAGES * 100))
    }

    /// Huidige waarde van één attribuut (bijv. purchasable_offer), om alleen het nodige te veranderen.
    fn attribute(&self, sku: &str, name: &str) -> Result<Vec<Value>, String> {
        let v = self.get(&format!("{}&includedData=attributes", self.item_path(sku)))?;
        Ok(v["attributes"][name].as_array().cloned().unwrap_or_default())
    }

    pub fn item(&self, sku: &str) -> Result<Item, String> {
        let v = self.get(&format!("{}&includedData=summaries,offers,fulfillmentAvailability", self.item_path(sku))).map_err(|e| if e.contains("niet gevonden") { "Deze listing bestaat niet (meer) bij Amazon; niets aangepast".into() } else { e })?;
        Ok(item_from(&v, &self.marketplace))
    }

    /// PATCH; `preview` = alleen laten controleren door Amazon (VALIDATION_PREVIEW).
    fn patch(&self, sku: &str, product_type: &str, path: &str, value: Value, preview: bool) -> Result<Value, String> {
        let mode = if preview { "&mode=VALIDATION_PREVIEW" } else { "" };
        crate::http::agent(Duration::from_secs(30))
            .request("PATCH", &format!("{}{}{mode}", self.api, self.item_path(sku)))
            .set("x-amz-access-token", &self.token)
            .set("Accept", "application/json")
            .set("Content-Type", "application/json")
            .send_string(&json!({ "productType": product_type, "patches": [{ "op": "replace", "path": path, "value": value }] }).to_string())
            .map_err(|e| http_err("Aanpassen", e))?
            .into_json()
            .map_err(|_| "Amazon gaf een onverwacht antwoord".to_string())
    }

    fn issues(v: &Value) -> String {
        let list: Vec<String> = v["issues"].as_array().into_iter().flatten().filter(|i| i["severity"] == "ERROR").filter_map(|i| i["message"].as_str().map(str::to_string)).take(3).collect();
        if list.is_empty() { "geen reden opgegeven".into() } else { list.join("; ") }
    }

    /// Voorcontrole + echte wijziging + teruglezen. `check` geeft true als de nieuwe waarde er staat.
    fn submit(&self, sku: &str, product_type: &str, path: &str, value: Value, check: impl Fn(&Item) -> bool, done: String) -> Result<String, String> {
        let pre = self.patch(sku, product_type, path, value.clone(), true).map_err(before)?;
        if pre["status"] != "VALID" {
            return Err(format!("Amazon keurde de wijziging af bij de voorcontrole: {}; er is niets aangepast", Self::issues(&pre)));
        }
        // Na het versturen: een serverfout of onleesbaar antwoord kan betekenen dat het tóch gelukt is.
        let r = self.patch(sku, product_type, path, value, false).map_err(|e| {
            if e.contains("foutcode 4") && !e.contains("foutcode 429") { format!("{e}; er is niets aangepast") } else { format!("{}{e}; de wijziging is mogelijk toch doorgevoerd. Kijk in Seller Central", apps::ONZEKER) }
        })?;
        match r["status"].as_str() {
            Some("ACCEPTED") => {}
            _ => return Err(format!("Amazon nam de wijziging niet aan: {}; er is niets aangepast", Self::issues(&r))),
        }
        for i in 0..VERIFY_TRIES {
            if i > 0 {
                std::thread::sleep(self.verify_pause);
            }
            if let Ok(it) = self.item(sku) {
                if check(&it) {
                    return Ok(done);
                }
            }
        }
        Err(format!("{}Amazon heeft de wijziging aangenomen (ACCEPTED), maar ze is nog niet zichtbaar; Amazon verwerkt dit meestal binnen enkele minuten. Kijk in Seller Central", apps::ONZEKER))
    }

    fn price(&self, p: &Value) -> Result<String, String> {
        let sku = p["sku"].as_str().ok_or("SKU ontbreekt")?;
        let new = p["new_cents"].as_i64().ok_or("Nieuwe prijs ontbreekt")?;
        let expected = p["old_cents"].as_i64();
        let cur = self.item(sku).map_err(before)?;
        if cur.price_cents == Some(new) {
            return Ok(format!("{sku} kostte al {} op Amazon; niets veranderd", euro(new)));
        }
        if expected.is_some() && cur.price_cents != expected {
            return Err(format!("De prijs is intussen op Amazon veranderd (nu {}, verwacht {}); ARNET heeft niets aangepast", cur.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()), expected.map(euro).unwrap_or_default()));
        }
        // Bestaande waarden (aanbiedingsprijs, minimum/maximum, …) blijven staan: alleen our_price verandert.
        let mut list = self.attribute(sku, "purchasable_offer").map_err(before)?;
        let price = json!([{ "schedule": [{ "value_with_tax": new as f64 / 100.0 }] }]);
        match list.iter_mut().find(|o| o["marketplace_id"] == self.marketplace.as_str() && o["audience"].as_str().is_none_or(|a| a == "ALL")) {
            Some(o) => o["our_price"] = price,
            None => list.push(json!({ "marketplace_id": self.marketplace, "currency": cur.currency, "our_price": price })),
        }
        let value = Value::Array(list);
        let done = format!("Prijs {sku} aangepast en gecontroleerd op Amazon: {} → {}", expected.map(euro).unwrap_or_default(), euro(new));
        self.submit(sku, &cur.product_type, "/attributes/purchasable_offer", value, |it| it.price_cents == Some(new), done)
    }

    fn stock(&self, p: &Value) -> Result<String, String> {
        let sku = p["sku"].as_str().ok_or("SKU ontbreekt")?;
        let (old, new) = (p["old"].as_i64().ok_or("Oud aantal ontbreekt")?, p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?);
        let cur = self.item(sku).map_err(before)?;
        if cur.fba {
            return Err("Deze listing wordt door Amazon verzonden (FBA); die voorraad beheert Amazon. Niets aangepast".into());
        }
        if cur.quantity == Some(new) {
            return Ok(format!("{sku} had al {new} op voorraad bij Amazon; niets veranderd"));
        }
        if cur.quantity != Some(old) {
            return Err(format!("De voorraad is intussen veranderd (nu {}, verwacht {old}); ARNET heeft niets aangepast", cur.quantity.map(|q| q.to_string()).unwrap_or_else(|| "onbekend".into())));
        }
        // Bestaande waarden (bijv. verzendtijd lead_time_to_ship_max_days) blijven staan: alleen quantity verandert.
        let mut list = self.attribute(sku, "fulfillment_availability").map_err(before)?;
        match list.iter_mut().find(|c| c["fulfillment_channel_code"] == "DEFAULT") {
            Some(c) => c["quantity"] = json!(new),
            None => list.push(json!({ "fulfillment_channel_code": "DEFAULT", "quantity": new })),
        }
        let value = Value::Array(list);
        let done = format!("Voorraad {sku} aangepast en gecontroleerd op Amazon: {old} → {new}");
        self.submit(sku, &cur.product_type, "/attributes/fulfillment_availability", value, |it| it.quantity == Some(new), done)
    }
}

impl Performer for Amazon {
    fn perform(&self, kind: &str, payload: &Value) -> Result<String, String> {
        match kind {
            KIND_PRIJS => self.price(payload),
            KIND_VOORRAAD => self.stock(payload),
            other => Err(format!("Onbekende Amazon-actie: {other}")),
        }
    }

    fn verify(&self, kind: &str, p: &Value) -> Option<Result<String, String>> {
        match kind {
            KIND_PRIJS => Some((|| {
                let sku = p["sku"].as_str().ok_or("SKU ontbreekt")?;
                let new = p["new_cents"].as_i64().ok_or("Nieuwe prijs ontbreekt")?;
                let it = self.item(sku)?;
                if it.price_cents == Some(new) {
                    Ok(format!("Nacontrole Amazon ok: prijs {sku} is {}", euro(new)))
                } else {
                    Err(format!("Nacontrole Amazon: prijs {sku} is nu {}, verwacht {}", it.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new)))
                }
            })()),
            KIND_VOORRAAD => Some((|| {
                let sku = p["sku"].as_str().ok_or("SKU ontbreekt")?;
                let new = p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?;
                let it = self.item(sku)?;
                if it.quantity == Some(new) {
                    Ok(format!("Nacontrole Amazon ok: voorraad {sku} is {new}"))
                } else {
                    Err(format!("Nacontrole Amazon: voorraad {sku} is nu {}, verwacht {new}", it.quantity.map(|q| q.to_string()).unwrap_or_else(|| "onbekend".into())))
                }
            })()),
            _ => None,
        }
    }
}

/// Leest alle listings en bewaart een momentopname. Schrijft niets naar Amazon.
pub fn sync(conn: &Connection, amz: &Amazon) -> Result<usize, String> {
    let items = amz.items()?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM amazon_items", []).map_err(err)?;
    for i in &items {
        tx.execute(
            "INSERT OR REPLACE INTO amazon_items (sku, asin, name, product_type, status, price_cents, currency, quantity, fba) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![i.sku, i.asin, i.name, i.product_type, i.status, i.price_cents, i.currency, i.quantity, i.fba],
        )
        .map_err(err)?;
    }
    tx.execute("INSERT INTO amazon_sync (id, last_sync, last_error) VALUES (1, ?1, NULL) ON CONFLICT(id) DO UPDATE SET last_sync = ?1, last_error = NULL", [now()]).map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(items.len())
}

pub fn items(conn: &Connection) -> Result<Vec<Item>, String> {
    let mut stmt = conn.prepare("SELECT sku, asin, name, product_type, status, price_cents, currency, quantity, fba FROM amazon_items ORDER BY name, sku").map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok(Item { sku: r.get(0)?, asin: r.get(1)?, name: r.get(2)?, product_type: r.get(3)?, status: r.get(4)?, price_cents: r.get(5)?, currency: r.get(6)?, quantity: r.get(7)?, fba: r.get(8)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn find(conn: &Connection, what: &str) -> Result<Item, String> {
    let w = what.trim();
    if w.is_empty() {
        return Err("Welke listing? Geef de SKU of de ASIN".into());
    }
    let all = items(conn)?;
    if all.is_empty() {
        return Err("Nog geen Amazon-listings gelezen; klik eerst op Amazon → Nu ophalen".into());
    }
    let hits: Vec<&Item> = all.iter().filter(|i| i.sku.eq_ignore_ascii_case(w) || (!i.asin.is_empty() && i.asin.eq_ignore_ascii_case(w))).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(format!("Geen Amazon-listing gevonden voor \"{w}\" (gebruik de SKU of de ASIN)")),
        _ => Err(format!("Meerdere Amazon-listings passen bij \"{w}\"; gebruik de SKU")),
    }
}

pub fn propose_price(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, price: &str) -> Result<Proposed, String> {
    let i = find(conn, what)?;
    let new = crate::shopify_schrijven::parse_price(price)?.filter(|c| *c > 0).ok_or("Nieuwe prijs: bijvoorbeeld 12,95 (meer dan 0)")?;
    if i.price_cents == Some(new) {
        return Err(format!("{} kost al {}", i.sku, euro(new)));
    }
    if i.price_cents.is_none() {
        return Err(format!("De huidige prijs van {} is onbekend; haal de listings opnieuw op", i.sku));
    }
    if i.product_type.is_empty() {
        return Err(format!("Het producttype van {} is onbekend; haal de listings opnieuw op", i.sku));
    }
    let title = format!("Amazon prijs {}: {} → {}", i.sku, i.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new));
    let payload = json!({ "sku": i.sku, "old_cents": i.price_cents, "new_cents": new });
    let key = format!("{}:{}:{}", bedrijfsacties::AMAZON_PRIJS, i.sku, new);
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::AMAZON_PRIJS, APP, KIND_PRIJS, &title, &format!("Op Amazon, zichtbaar voor klanten (prijs incl. btw). {title}"), &payload, Change::Price { old: i.price_cents, new }, &key)
}

pub fn propose_stock(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, quantity: i64) -> Result<Proposed, String> {
    let i = find(conn, what)?;
    if i.fba {
        return Err(format!("{} wordt door Amazon verzonden (FBA); die voorraad beheert Amazon zelf", i.sku));
    }
    if !(0..=100_000).contains(&quantity) {
        return Err("Voorraad: een aantal van 0 tot 100.000".into());
    }
    let old = i.quantity.ok_or_else(|| format!("Huidige voorraad van {} onbekend; haal eerst de listings op", i.sku))?;
    if old == quantity {
        return Err(format!("{} heeft al {quantity} op voorraad bij Amazon", i.sku));
    }
    let title = format!("Amazon voorraad {}: {old} → {quantity}", i.sku);
    let payload = json!({ "sku": i.sku, "old": old, "new": quantity });
    let key = format!("{}:{}:{}:{}", bedrijfsacties::AMAZON_VOORRAAD, i.sku, old, quantity);
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::AMAZON_VOORRAAD, APP, KIND_VOORRAAD, &title, &format!("Op Amazon (eigen verzending). {title}"), &payload, Change::Stock { old, new: quantity }, &key)
}

#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub configured: bool,
    pub marketplace: String,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
    pub items: usize,
}

pub fn status(conn: &Connection) -> Result<Status, String> {
    let (last_sync, last_error): (Option<String>, Option<String>) =
        conn.query_row("SELECT last_sync, last_error FROM amazon_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(err)?.unwrap_or((None, None));
    let market = crate::secrets::get(MARKET_SECRET).ok().flatten().and_then(|m| marketplace(&m).map(|x| x.1.to_string())).unwrap_or_else(|| MARKETPLACES[0].1.to_string());
    Ok(Status { configured: is_configured(), marketplace: market, last_sync, last_error, items: items(conn)?.len() })
}

pub fn record_error(conn: &Connection, e: &str) -> Result<(), String> {
    conn.execute("INSERT INTO amazon_sync (id, last_error) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_error = ?1", [e]).map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;

    /// Nagebootste Amazon (LWA + SP-API): vaste antwoorden (status, body), onthoudt de verzoeken.
    fn server(replies: Vec<(&'static str, String)>) -> (String, Arc<Mutex<Vec<String>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        std::thread::spawn(move || {
            for (status, body) in replies {
                let Ok((mut c, _)) = l.accept() else { return };
                let mut buf = vec![0u8; 65536];
                let mut req = Vec::new();
                loop {
                    let n = c.read(&mut buf).unwrap_or(0);
                    req.extend_from_slice(&buf[..n]);
                    let text = String::from_utf8_lossy(&req).to_string();
                    if let Some(i) = text.find("\r\n\r\n") {
                        let len = text.lines().find_map(|h| h.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
                        if req.len() >= i + 4 + len {
                            break;
                        }
                    }
                    if n == 0 {
                        break;
                    }
                }
                s2.lock().unwrap().push(String::from_utf8_lossy(&req).to_string());
                let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (base, seen)
    }

    const NL: &str = "A1805IZSGTT6HS";

    fn listing(price: &str, qty: Option<i64>) -> Value {
        let fa = match qty {
            Some(q) => json!([{ "fulfillmentChannelCode": "DEFAULT", "quantity": q }]),
            None => json!([{ "fulfillmentChannelCode": "AMAZON_EU", "quantity": 7 }]),
        };
        json!({ "sku": "HOES-1", "summaries": [{ "marketplaceId": NL, "asin": "B0TEST1234", "productType": "CELLULAR_PHONE_CASE", "status": ["BUYABLE"], "itemName": "Bamboe hoes", "createdDate": "x", "lastUpdatedDate": "x" }],
            "offers": [{ "marketplaceId": NL, "offerType": "B2C", "price": { "currencyCode": "EUR", "amount": price } }], "fulfillmentAvailability": fa })
    }

    fn amz(base: &str) -> Amazon {
        Amazon { api: base.into(), token: "tok".into(), seller: "A2SELLER".into(), marketplace: NL.into(), verify_pause: Duration::from_millis(0) }
    }

    fn sub(status: &str) -> String {
        json!({ "sku": "HOES-1", "status": status, "submissionId": "s1", "issues": if status == "INVALID" { json!([{ "code": "90220", "message": "'purchasable_offer' is required but not supplied.", "severity": "ERROR" }]) } else { json!([]) } }).to_string()
    }

    #[test]
    fn inloggen_met_vernieuwingssleutel() {
        let (base, seen) = server(vec![("200 OK", json!({ "access_token": "Atza|x", "token_type": "bearer", "expires_in": 3600 }).to_string())]);
        assert_eq!(token(&format!("{base}/auth/o2/token"), "amzn1.app.test-inlog", "geheim", "Atzr|r").unwrap(), "Atza|x");
        assert_eq!(token(&format!("{base}/auth/o2/token"), "amzn1.app.test-inlog", "geheim", "Atzr|r").unwrap(), "Atza|x", "tweede keer uit het geheugen");
        let r = &seen.lock().unwrap()[0];
        assert!(r.starts_with("POST /auth/o2/token") && r.contains("grant_type=refresh_token") && r.contains("client_id=amzn1.app.test-inlog"), "{r}");
        let (base, _) = server(vec![("400 Bad Request", json!({ "error": "invalid_grant", "error_description": "The request has an invalid grant parameter" }).to_string())]);
        assert!(token(&base, "amzn1.app.test-fout", "x", "y").unwrap_err().contains("invalid grant"));
    }

    #[test]
    fn nieuwe_vernieuwingssleutel_geeft_nieuwe_inlog() {
        let ok = |t: &str| ("200 OK", json!({ "access_token": t, "expires_in": 3600 }).to_string());
        let (base, seen) = server(vec![ok("Atza|een"), ok("Atza|twee")]);
        assert_eq!(token(&base, "amzn1.app.test-wissel", "s", "Atzr|oud").unwrap(), "Atza|een");
        assert_eq!(token(&base, "amzn1.app.test-wissel", "s", "Atzr|nieuw").unwrap(), "Atza|twee");
        assert_eq!(seen.lock().unwrap().len(), 2);
    }

    #[test]
    fn prijs_als_getal_wordt_ook_gelezen() {
        let mut l = listing("24.95", Some(3));
        l["offers"][0]["price"]["amount"] = json!(24.95);
        assert_eq!(item_from(&l, NL).price_cents, Some(2495));
    }

    #[test]
    fn listings_per_pagina_en_fba_herkend() {
        let mut fba = listing("9.95", None);
        fba["sku"] = json!("MAT-1");
        let p1 = json!({ "numberOfResults": 2, "pagination": { "nextToken": "abc+=" }, "items": [listing("24.95", Some(3))] }).to_string();
        let p2 = json!({ "numberOfResults": 2, "items": [fba] }).to_string();
        let (base, seen) = server(vec![("200 OK", p1), ("200 OK", p2)]);
        let (_d, _p, conn) = setup();
        assert_eq!(sync(&conn, &amz(&base)).unwrap(), 2);
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].starts_with(&format!("GET /listings/2021-08-01/items/A2SELLER?marketplaceIds={NL}&includedData=summaries,offers,fulfillmentAvailability&pageSize=20 ")), "{}", reqs[0]);
        assert!(reqs[0].to_lowercase().contains("x-amz-access-token: tok") && reqs[1].contains("pageToken=abc%2B%3D"));
        let h = find(&conn, "hoes-1").unwrap();
        assert_eq!((h.price_cents, h.quantity, h.fba, h.product_type.as_str(), h.asin.as_str()), (Some(2495), Some(3), false, "CELLULAR_PHONE_CASE", "B0TEST1234"));
        assert!(find(&conn, "MAT-1").unwrap().fba);
    }

    #[test]
    fn prijs_eerst_voorcontrole_dan_echt_en_teruglezen() {
        let attrs = json!({ "sku": "HOES-1", "attributes": { "purchasable_offer": [{ "marketplace_id": NL, "currency": "EUR", "audience": "ALL",
            "our_price": [{ "schedule": [{ "value_with_tax": 24.95 }] }], "discounted_price": [{ "schedule": [{ "value_with_tax": 19.95, "start_at": "2026-12-01" }] }] }] } }).to_string();
        let (base, seen) = server(vec![
            ("200 OK", listing("24.95", Some(3)).to_string()),
            ("200 OK", attrs),
            ("200 OK", sub("VALID")),
            ("200 OK", sub("ACCEPTED")),
            ("200 OK", listing("26.95", Some(3)).to_string()),
        ]);
        let out = amz(&base).perform(KIND_PRIJS, &json!({ "sku": "HOES-1", "old_cents": 2495, "new_cents": 2695 })).unwrap();
        assert!(out.contains("gecontroleerd") && out.contains("€ 24,95 → € 26,95"), "{out}");
        let mut reqs = seen.lock().unwrap().clone();
        assert!(reqs[1].contains("includedData=attributes"), "{}", reqs[1]);
        reqs.remove(1);
        // Aanbiedingsprijs blijft staan: alleen our_price verandert.
        assert!(reqs[1].contains(r#""discounted_price""#) && reqs[2].contains("19.95"), "{}", reqs[1]);
        assert!(reqs[1].starts_with(&format!("PATCH /listings/2021-08-01/items/A2SELLER/HOES-1?marketplaceIds={NL}&mode=VALIDATION_PREVIEW ")), "{}", reqs[1]);
        assert!(reqs[2].starts_with(&format!("PATCH /listings/2021-08-01/items/A2SELLER/HOES-1?marketplaceIds={NL} ")), "{}", reqs[2]);
        for r in &reqs[1..3] {
            assert!(r.contains(r#""productType":"CELLULAR_PHONE_CASE""#) && r.contains(r#""op":"replace""#) && r.contains(r#""path":"/attributes/purchasable_offer""#) && r.contains(r#""value_with_tax":26.95"#), "{r}");
        }
    }

    #[test]
    fn weigert_bij_twijfel_en_eerlijk_onzeker() {
        let none = || json!({ "sku": "HOES-1", "attributes": {} }).to_string();
        // Voorcontrole afgekeurd: niets echt verstuurd.
        let (base, seen) = server(vec![("200 OK", listing("24.95", Some(3)).to_string()), ("200 OK", none()), ("200 OK", sub("INVALID"))]);
        let e = amz(&base).perform(KIND_PRIJS, &json!({ "sku": "HOES-1", "old_cents": 2495, "new_cents": 2695 })).unwrap_err();
        assert!(e.contains("voorcontrole") && e.contains("purchasable_offer") && e.contains("niets aangepast"), "{e}");
        assert_eq!(seen.lock().unwrap().len(), 3);
        // Serverfout ná het echte versturen: onzeker (kan toch gelukt zijn), nooit "mislukt, niets aangepast".
        let (base, _) = server(vec![("200 OK", listing("24.95", Some(3)).to_string()), ("200 OK", none()), ("200 OK", sub("VALID")), ("503 Service Unavailable", "{}".into())]);
        let e = amz(&base).perform(KIND_PRIJS, &json!({ "sku": "HOES-1", "old_cents": 2495, "new_cents": 2695 })).unwrap_err();
        assert!(e.starts_with(apps::ONZEKER) && e.contains("mogelijk toch"), "{e}");
        // Afgewezen (400) bij het echte versturen: mislukt, niets aangepast.
        let (base, _) = server(vec![("200 OK", listing("24.95", Some(3)).to_string()), ("200 OK", none()), ("200 OK", sub("VALID")), ("400 Bad Request", "{}".into())]);
        let e = amz(&base).perform(KIND_PRIJS, &json!({ "sku": "HOES-1", "old_cents": 2495, "new_cents": 2695 })).unwrap_err();
        assert!(!e.starts_with(apps::ONZEKER) && e.contains("niets aangepast"), "{e}");
        // Amazon onbereikbaar vóór het versturen: mislukt (niets aangepast), niet onzeker.
        let e = amz("http://127.0.0.1:9").perform(KIND_PRIJS, &json!({ "sku": "HOES-1", "old_cents": 2495, "new_cents": 2695 })).unwrap_err();
        assert!(e.starts_with("Controle vooraf mislukt") && !e.contains("niet bereikbaar"), "{e}");
        // Geaccepteerd maar nog niet zichtbaar: onzeker, nooit "gedaan".
        let (base, _) = server(vec![
            ("200 OK", listing("24.95", Some(3)).to_string()),
            ("200 OK", none()),
            ("200 OK", sub("VALID")),
            ("200 OK", sub("ACCEPTED")),
            ("200 OK", listing("24.95", Some(3)).to_string()),
            ("200 OK", listing("24.95", Some(3)).to_string()),
            ("200 OK", listing("24.95", Some(3)).to_string()),
        ]);
        let e = amz(&base).perform(KIND_VOORRAAD, &json!({ "sku": "HOES-1", "old": 3, "new": 8 })).unwrap_err();
        assert!(e.starts_with(apps::ONZEKER) && e.contains("ACCEPTED"), "{e}");
        // Intussen veranderd.
        let (base, _) = server(vec![("200 OK", listing("24.95", Some(2)).to_string())]);
        assert!(amz(&base).perform(KIND_VOORRAAD, &json!({ "sku": "HOES-1", "old": 3, "new": 8 })).unwrap_err().contains("nu 2, verwacht 3"));
        // FBA: Amazon beheert de voorraad.
        let (base, _) = server(vec![("200 OK", listing("24.95", None).to_string())]);
        assert!(amz(&base).perform(KIND_VOORRAAD, &json!({ "sku": "HOES-1", "old": 3, "new": 8 })).unwrap_err().contains("FBA"));
    }

    #[test]
    fn voorraad_patch_en_routine_nooit_dubbel() {
        let (_d, p, conn) = setup();
        conn.execute(
            "INSERT INTO amazon_items (sku, asin, name, product_type, status, price_cents, currency, quantity, fba) VALUES ('HOES-1', 'B0TEST1234', 'Bamboe hoes', 'CELLULAR_PHONE_CASE', 'BUYABLE', 2495, 'EUR', 3, 0)",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO amazon_items (sku, asin, name, product_type, status, price_cents, currency, quantity, fba) VALUES ('MAT-1', 'B0TEST5678', 'Mat', 'MAT', 'BUYABLE', 3900, 'EUR', NULL, 1)", []).unwrap();
        assert!(propose_stock(&conn, &p, "shopify", "MAT-1", 4).unwrap_err().contains("FBA"));
        assert!(propose_price(&conn, &p, "shopify", "B0TEST1234", "26,95").unwrap().waits_because.is_some(), "zonder routine wacht het op jou");
        assert!(propose_price(&conn, &p, "shopify", "MAT-1", "26,95").is_ok());
        conn.execute("INSERT INTO amazon_items (sku, asin, name, product_type, status, price_cents, currency, quantity, fba) VALUES ('ZONDER', 'B0TEST9999', 'X', 'X', 'BUYABLE', NULL, 'EUR', 1, 0)", []).unwrap();
        assert!(propose_price(&conn, &p, "shopify", "ZONDER", "5").unwrap_err().contains("onbekend"), "geen prijsvergelijking mogelijk: geen voorstel");
        conn.execute("INSERT INTO amazon_items (sku, asin, name, product_type, status, price_cents, currency, quantity, fba) VALUES ('ANDER', 'B0TEST1234', 'Y', 'Y', 'BUYABLE', 100, 'EUR', 1, 0)", []).unwrap();
        assert!(find(&conn, "B0TEST1234").unwrap_err().contains("Meerdere"), "dubbele ASIN: kies de SKU");
        crate::bedrijfsacties::tests::grant(&conn, &p, "shopify", 3);
        crate::bedrijfsacties::tests::enable(&conn, &p, "shopify", bedrijfsacties::AMAZON_VOORRAAD);
        let r = propose_stock(&conn, &p, "shopify", "HOES-1", 8).unwrap();
        assert!(r.waits_because.is_none());
        let fa = json!({ "sku": "HOES-1", "attributes": { "fulfillment_availability": [{ "fulfillment_channel_code": "DEFAULT", "quantity": 3, "lead_time_to_ship_max_days": 2 }] } }).to_string();
        let (base, seen) = server(vec![
            ("200 OK", listing("24.95", Some(3)).to_string()),
            ("200 OK", fa),
            ("200 OK", sub("VALID")),
            ("200 OK", sub("ACCEPTED")),
            ("200 OK", listing("24.95", Some(8)).to_string()),
        ]);
        let make = |app: &str| -> Result<Box<dyn Performer>, String> {
            assert_eq!(app, APP);
            Ok(Box::new(amz(&base)))
        };
        let todo = crate::approvals::to_execute(&conn).unwrap();
        assert_eq!(todo.len(), 1);
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        assert_eq!(apps::get_action(&conn, r.action.id).unwrap().status, "gedaan");
        let patch = seen.lock().unwrap()[3].clone();
        assert!(patch.contains(r#""path":"/attributes/fulfillment_availability""#) && patch.contains(r#""quantity":8"#) && patch.contains(r#""lead_time_to_ship_max_days":2"#), "verzendtijd blijft staan: {patch}");
        assert!(propose_stock(&conn, &p, "shopify", "HOES-1", 8).unwrap_err().contains("niets dubbel"));
    }

    /// B566: bestellingen lezen over meerdere pagina's (NextToken), alleen de eigen marktplaats; omzetten naar regels
    /// (geannuleerd = 0, geen SKU); een ontbrekende rol geeft een eerlijke uitleg.
    #[test]
    fn b566_bestellingen_lezen_en_omzetten() {
        let p1 = json!({"payload": {"Orders": [
            {"AmazonOrderId": "402-1", "PurchaseDate": "2026-12-10T09:30:00Z", "OrderStatus": "Shipped", "NumberOfItemsShipped": 2, "NumberOfItemsUnshipped": 0, "OrderTotal": {"CurrencyCode": "EUR", "Amount": "39.90"}},
            {"AmazonOrderId": "402-2", "PurchaseDate": "2026-12-11T10:00:00Z", "OrderStatus": "Canceled", "OrderTotal": {"CurrencyCode": "EUR", "Amount": "12.50"}}
        ], "NextToken": "volgende/+="}});
        let p2 = json!({"payload": {"Orders": [
            {"AmazonOrderId": "402-3", "PurchaseDate": "2026-12-12T11:00:00+01:00", "OrderStatus": "Pending"}
        ]}});
        let (base, seen) = server(vec![("200 OK", p1.to_string()), ("200 OK", p2.to_string())]);
        let orders = amz(&base).orders("2026-11-13T00:00:00Z").unwrap();
        assert_eq!(orders.len(), 3);
        let reqs = seen.lock().unwrap().clone();
        assert!(reqs[0].starts_with(&format!("GET /orders/v0/orders?MarketplaceIds={NL}&CreatedAfter=2026-11-13T00%3A00%3A00Z&MaxResultsPerPage=100 ")), "{}", reqs[0]);
        assert!(reqs[1].contains("&NextToken=volgende%2F%2B%3D "), "{}", reqs[1]);
        assert!(reqs[0].to_ascii_lowercase().contains("x-amz-access-token: tok"));
        let regels = crate::verkopen::amazon_lines(&orders);
        assert_eq!(regels.len(), 3);
        assert_eq!((regels[0].quantity, regels[0].line_total_cents, regels[0].currency.as_str(), regels[0].sku.as_str()), (2, Some(3990), "EUR", ""));
        assert_eq!((regels[1].quantity, regels[1].line_total_cents), (0, Some(0)), "geannuleerd telt niet");
        assert_eq!((regels[2].quantity, regels[2].line_total_cents, regels[2].at.as_str()), (1, None, "2026-12-12T10:00:00Z"), "wachtend: wel binnengekomen, geen bedrag verzonnen");
        // Ontbrekende rol: eerlijke uitleg welke rol nodig is.
        let (base, _) = server(vec![("403 Forbidden", "{}".into())]);
        let e = amz(&base).orders("2026-11-13T00:00:00Z").unwrap_err();
        assert!(e.contains("Inventory and Order Tracking"), "{e}");
    }

    /// B566: Amazon-regels hebben geen SKU en tellen dus nooit mee bij voorraad doortellen of verkopen per product.
    #[test]
    fn b566_amazon_regels_tellen_niet_voor_voorraad_of_per_product() {
        let (_d, _p, conn) = setup();
        let o = json!([{"AmazonOrderId": "402-9", "PurchaseDate": "2026-12-10T09:30:00Z", "OrderStatus": "Unshipped", "NumberOfItemsUnshipped": 1}]);
        crate::verkopen::store(&conn, "amazon", &crate::verkopen::amazon_lines(o.as_array().unwrap())).unwrap();
        assert!(crate::verkopen::sold_by_sku(&conn, "2000-01-01").unwrap().is_empty());
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM channel_sales WHERE channel = 'amazon' AND quantity = 1", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
    }
}