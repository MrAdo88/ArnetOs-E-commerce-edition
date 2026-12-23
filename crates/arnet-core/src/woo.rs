//! WooCommerce (B207): producten en varianten lezen, prijs/voorraad aanpassen en publiceren via de
//! Business Action Orchestrator (`bedrijfsacties`). WooCommerce REST API v3 (`/wp-json/wc/v3`).
//!
//! - Inloggen: winkeladres + Consumer key + Consumer secret (WooCommerce → Instellingen → Geavanceerd →
//!   REST API, rechten "Lezen/Schrijven"), alle drie in de keyring. Alleen via https (de sleutels gaan
//!   mee in elke aanvraag); http alleen voor 127.0.0.1 (tests).
//! - Lezen: `GET /products` (100 per pagina) en voor variabele producten `GET /products/{id}/variations`.
//! - Schrijven: `PUT` van alleen `regular_price`, alleen `stock_quantity` of alleen `status`. Vooraf
//!   vergelijken (oude waarde klopt nog?), achteraf teruglezen.
//! - Niet: een product met een actieve aanbiedingsprijs (sale_price) een nieuwe gewone prijs geven (klanten
//!   zien die dan niet; pas zelf aan), voorraad zonder "Voorraad beheren", verwijderen.

use crate::apps::{self, Performer};
use crate::bedrijfsacties::{self, Change, Proposed};
use crate::db::Cents;
use crate::store::{now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

pub const APP: &str = "woo";
pub const KIND_PRIJS: &str = "prijs";
pub const KIND_VOORRAAD: &str = "voorraad";
pub const KIND_STATUS: &str = "status";
pub const URL_SECRET: &str = "woo_url";
pub const KEY_SECRET: &str = "woo_consumer_key";
pub const SECRET: &str = "woo_consumer_secret";
const MAX_PAGES: usize = 50;
const MAX_VARIABLE: usize = 200;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

fn euro(c: Cents) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.unsigned_abs();
    format!("€ {sign}{},{:02}", a / 100, a % 100)
}

fn money(c: Cents) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.unsigned_abs();
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

/// "12.95" → centen; leeg = None.
fn cents(v: &Value) -> Option<Cents> {
    v.as_str().filter(|s| !s.trim().is_empty()).and_then(crate::shopify::parse_money)
}

/// Winkeladres → basis van de API. Alleen https (behalve 127.0.0.1/localhost in tests).
pub fn normalize_url(input: &str) -> Result<String, String> {
    let u = input.trim().trim_end_matches('/');
    let u = u.strip_suffix("/wp-json/wc/v3").unwrap_or(u);
    #[cfg(test)]
    let local = u.starts_with("http://127.0.0.1:") || u.starts_with("http://localhost:");
    #[cfg(not(test))]
    let local = false;
    if !(u.starts_with("https://") || local) {
        return Err("Winkeladres: begin met https:// (bijv. https://jouwwinkel.nl); zonder https gaan je sleutels onbeveiligd over internet".into());
    }
    if u.contains(char::is_whitespace) || u.len() > 300 || u.contains(['?', '#', '@']) {
        return Err("Winkeladres: alleen het adres van je winkel, bijv. https://jouwwinkel.nl".into());
    }
    Ok(u.to_string())
}

pub fn is_configured() -> bool {
    [URL_SECRET, KEY_SECRET, SECRET].iter().all(|n| matches!(crate::secrets::get(n), Ok(Some(_))))
}

pub struct Woo {
    pub base: String,
    pub key: String,
    pub secret: String,
}

pub fn client() -> Result<Woo, String> {
    let need = |n: &str, what: &str| crate::secrets::get(n)?.ok_or_else(|| format!("Vul eerst je WooCommerce {what} in (Instellingen → Webshop → WooCommerce)"));
    Ok(Woo { base: normalize_url(&need(URL_SECRET, "winkeladres")?)?, key: need(KEY_SECRET, "Consumer key")?, secret: need(SECRET, "Consumer secret")? })
}

fn http_err(what: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) => format!("{what}: WooCommerce weigert de sleutels (Consumer key of secret klopt niet, of de sleutel is ingetrokken)"),
        ureq::Error::Status(403, _) => format!("{what}: WooCommerce geeft geen toegang (geef de sleutel de rechten Lezen/Schrijven)"),
        ureq::Error::Status(404, _) => format!("{what}: niet gevonden (klopt het winkeladres, en staat de WooCommerce REST API aan?)"),
        ureq::Error::Status(429, r) => format!("{what}: te veel verzoeken bij je winkel; probeer over {} seconden opnieuw", r.header("Retry-After").unwrap_or("60")),
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            format!("{what}: WooCommerce gaf foutcode {code} ({})", body["message"].as_str().unwrap_or("onbekende fout"))
        }
        ureq::Error::Transport(t) => format!("{what}: je winkel is niet bereikbaar (time-out of geen internet: {t})"),
    }
}

/// Eén regel: een eenvoudig product of één variant van een variabel product.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    /// "p:12" of "v:12:34".
    pub id: String,
    pub product_id: i64,
    pub variation_id: Option<i64>,
    pub name: String,
    pub sku: String,
    /// publish, draft, pending, private (bij een variant: die van het product).
    pub status: String,
    pub regular_price_cents: Option<Cents>,
    /// Er is een aanbiedingsprijs: de gewone prijs past ARNET dan niet aan.
    pub on_sale: bool,
    pub manage_stock: bool,
    pub stock: Option<i64>,
    pub image_url: Option<String>,
    pub has_local_image: bool,
}

fn clean_image_url(v: &Value) -> Option<String> {
    let u = v.as_str()?.trim();
    #[cfg(test)]
    if u.starts_with("http://127.0.0.1:") {
        return Some(u.to_string());
    }
    (u.starts_with("https://") && u.len() <= 2048).then(|| u.to_string())
}

impl Woo {
    fn auth(&self) -> String {
        use base64::Engine;
        format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", self.key, self.secret)))
    }

    fn url(&self, path: &str) -> String {
        format!("{}/wp-json/wc/v3{path}", self.base)
    }

    fn get(&self, path: &str) -> Result<(Value, usize), String> {
        for attempt in 0..3 {
            let r = match crate::http::agent(Duration::from_secs(30)).get(&self.url(path)).set("Authorization", &self.auth()).set("Accept", "application/json").call() {
                Ok(r) => r,
                Err(ureq::Error::Status(429, r)) if attempt < 2 => {
                    std::thread::sleep(crate::shopify::retry_delay(attempt, r.header("Retry-After")));
                    continue;
                }
                Err(e) => return Err(http_err("Ophalen uit je winkel lukt niet", e)),
            };
            let pages = r.header("X-WP-TotalPages").and_then(|v| v.trim().parse().ok()).unwrap_or(1);
            let v = r.into_json().map_err(|_| "Je winkel gaf een onverwacht antwoord (is dit een WooCommerce-winkel?)".to_string())?;
            return Ok((v, pages));
        }
        Err("Ophalen uit je winkel lukt niet: te veel verzoeken bij je winkel; probeer later opnieuw".into())
    }

    fn put(&self, path: &str, body: Value) -> Result<Value, String> {
        for attempt in 0..3 {
            let r = match crate::http::agent(Duration::from_secs(30))
                .put(&self.url(path))
                .set("Authorization", &self.auth())
                .set("Accept", "application/json")
                .send_json(body.clone())
            {
                Ok(r) => r,
                Err(ureq::Error::Status(429, r)) if attempt < 2 => {
                    std::thread::sleep(crate::shopify::retry_delay(attempt, r.header("Retry-After")));
                    continue;
                }
                Err(e) => return Err(http_err("Aanpassen in je winkel lukt niet", e)),
            };
            return r.into_json().map_err(|_| "Je winkel gaf een onverwacht antwoord".to_string());
        }
        Err("Aanpassen in je winkel lukt niet: te veel verzoeken bij je winkel; probeer later opnieuw".into())
    }

    fn path_of(product: i64, variation: Option<i64>) -> String {
        match variation {
            Some(v) => format!("/products/{product}/variations/{v}"),
            None => format!("/products/{product}"),
        }
    }

    /// Alle producten en varianten.
    pub fn items(&self) -> Result<Vec<Item>, String> {
        let mut out = Vec::new();
        let mut variable = Vec::new();
        let mut page = 1;
        loop {
            let (v, pages) = self.get(&format!("/products?per_page=100&page={page}&status=any"))?;
            let list = v.as_array().ok_or("Je winkel gaf geen productlijst terug")?;
            for p in list {
                let id = p["id"].as_i64().unwrap_or(0);
                let name = p["name"].as_str().unwrap_or_default().to_string();
                let status = p["status"].as_str().unwrap_or_default().to_string();
                let image_url = p["images"].as_array().and_then(|arr| arr.first()).and_then(|img| clean_image_url(&img["src"]));
                if p["type"].as_str() == Some("variable") {
                    variable.push((id, name, status, image_url));
                    continue;
                }
                out.push(Item {
                    id: format!("p:{id}"),
                    product_id: id,
                    variation_id: None,
                    name,
                    sku: p["sku"].as_str().unwrap_or_default().to_string(),
                    status,
                    regular_price_cents: cents(&p["regular_price"]),
                    on_sale: cents(&p["sale_price"]).is_some(),
                    manage_stock: p["manage_stock"].as_bool().unwrap_or(false),
                    stock: p["stock_quantity"].as_i64(),
                    image_url,
                    has_local_image: false,
                });
            }
            if page >= pages || page >= MAX_PAGES || list.is_empty() {
                break;
            }
            page += 1;
        }
        for (pid, pname, status, parent_image) in variable.into_iter().take(MAX_VARIABLE) {
            let mut page = 1;
            loop {
                let (v, pages) = self.get(&format!("/products/{pid}/variations?per_page=100&page={page}"))?;
                let list = v.as_array().cloned().unwrap_or_default();
                for x in &list {
                    let vid = x["id"].as_i64().unwrap_or(0);
                    let attrs: Vec<String> = x["attributes"].as_array().into_iter().flatten().filter_map(|a| a["option"].as_str().map(str::to_string)).collect();
                    let var_image = clean_image_url(&x["image"]["src"]).or_else(|| parent_image.clone());
                    out.push(Item {
                        id: format!("v:{pid}:{vid}"),
                        product_id: pid,
                        variation_id: Some(vid),
                        name: if attrs.is_empty() { pname.clone() } else { format!("{pname} – {}", attrs.join(", ")) },
                        sku: x["sku"].as_str().unwrap_or_default().to_string(),
                        status: status.clone(),
                        regular_price_cents: cents(&x["regular_price"]),
                        on_sale: cents(&x["sale_price"]).is_some(),
                        manage_stock: x["manage_stock"].as_bool().unwrap_or(false),
                        stock: x["stock_quantity"].as_i64(),
                        image_url: var_image,
                        has_local_image: false,
                    });
                }
                if page >= pages || page >= MAX_PAGES || list.is_empty() {
                    break;
                }
                page += 1;
            }
        }
        Ok(out)
    }

    fn read(&self, product: i64, variation: Option<i64>) -> Result<Value, String> {
        self.get(&Self::path_of(product, variation)).map(|(v, _)| v).map_err(|e| if e.contains("niet gevonden") { "Dit product bestaat niet (meer) in je winkel; niets aangepast".into() } else { e })
    }
}

impl Woo {
    /// Bestellingen sinds `after` (ISO 8601, UTC), 100 per pagina.
    pub fn orders(&self, after: &str) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        let mut page = 1;
        loop {
            let enc_after = after.replace('+', "%2B");
            let (v, pages) = self.get(&format!("/orders?per_page=100&page={page}&after={enc_after}"))?;
            let list = v.as_array().cloned().unwrap_or_default();
            let n = list.len();
            out.extend(list);
            if page >= pages || page >= MAX_PAGES || n == 0 {
                return Ok(out);
            }
            page += 1;
        }
    }
}

/// Leest alle producten en bewaart een momentopname. Schrijft niets naar de winkel.
pub fn sync(conn: &Connection, woo: &Woo) -> Result<usize, String> {
    let items = woo.items()?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM woo_items", []).map_err(err)?;
    for i in &items {
        tx.execute(
            "INSERT OR REPLACE INTO woo_items (id, product_id, variation_id, name, sku, status, regular_price_cents, on_sale, manage_stock, stock, image_url) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![i.id, i.product_id, i.variation_id, i.name, i.sku, i.status, i.regular_price_cents, i.on_sale, i.manage_stock, i.stock, i.image_url.as_deref().unwrap_or("")],
        )
        .map_err(err)?;
    }
    tx.execute("INSERT INTO woo_sync (id, last_sync, last_error) VALUES (1, ?1, NULL) ON CONFLICT(id) DO UPDATE SET last_sync = ?1, last_error = NULL", [now()]).map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(items.len())
}

pub fn items(conn: &Connection) -> Result<Vec<Item>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT w.id, w.product_id, w.variation_id, w.name, w.sku, w.status, w.regular_price_cents, w.on_sale, w.manage_stock, w.stock,
                    NULLIF(w.image_url, ''),
                    EXISTS(SELECT 1 FROM product_local_images l WHERE l.product_key = 'woo:' || w.id)
             FROM woo_items w
             ORDER BY w.name",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Item {
                id: r.get(0)?,
                product_id: r.get(1)?,
                variation_id: r.get(2)?,
                name: r.get(3)?,
                sku: r.get(4)?,
                status: r.get(5)?,
                regular_price_cents: r.get(6)?,
                on_sale: r.get(7)?,
                manage_stock: r.get(8)?,
                stock: r.get(9)?,
                image_url: r.get(10)?,
                has_local_image: r.get(11)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Product op ID ("p:12"/"v:12:34"), SKU of (deel van de) naam; precies één.
pub fn find(conn: &Connection, what: &str) -> Result<Item, String> {
    let w = what.trim();
    if w.is_empty() {
        return Err("Welk product? Geef de naam, SKU of het ID".into());
    }
    let all = items(conn)?;
    if all.is_empty() {
        return Err("Nog geen WooCommerce-producten gelezen; klik eerst op WooCommerce → Nu ophalen".into());
    }
    if let Some(i) = all.iter().find(|i| i.id == w || (!i.sku.is_empty() && i.sku.eq_ignore_ascii_case(w))) {
        return Ok(i.clone());
    }
    let low = w.to_lowercase();
    let hits: Vec<&Item> = all.iter().filter(|i| i.name.to_lowercase().contains(&low)).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(format!("Geen WooCommerce-product gevonden voor \"{w}\"")),
        many if many.iter().all(|i| i.product_id == many[0].product_id) && many.iter().all(|i| i.variation_id.is_some()) => {
            Err(format!("\"{w}\" heeft {} varianten; kies er één (SKU of volledige naam)", many.len()))
        }
        many => Err(format!("Meerdere producten passen bij \"{w}\": {}. Geef de SKU of de volledige naam", many.iter().take(5).map(|i| i.name.as_str()).collect::<Vec<_>>().join(", "))),
    }
}

pub fn propose_price(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, price: &str) -> Result<Proposed, String> {
    let i = find(conn, what)?;
    if i.on_sale {
        return Err(format!("{} heeft een actieve aanbiedingsprijs; klanten zien de gewone prijs dan niet. Pas dit zelf aan in WooCommerce", i.name));
    }
    let new = crate::shopify_schrijven::parse_price(price)?.filter(|c| *c > 0).ok_or("Nieuwe prijs: bijvoorbeeld 12,95 (meer dan 0)")?;
    if i.regular_price_cents == Some(new) {
        return Err(format!("{} kost al {}", i.name, euro(new)));
    }
    let title = format!("WooCommerce prijs {}: {} → {}", i.name, i.regular_price_cents.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new));
    let payload = json!({ "product_id": i.product_id, "variation_id": i.variation_id, "name": i.name, "old_cents": i.regular_price_cents, "new_cents": new });
    let key = format!("{}:{}:{}", bedrijfsacties::WOO_PRIJS, i.id, new);
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::WOO_PRIJS, APP, KIND_PRIJS, &title, &format!("In je WooCommerce-winkel, zichtbaar voor klanten. {title}"), &payload, Change::Price { old: i.regular_price_cents, new }, &key)
}

pub fn propose_stock(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, quantity: i64) -> Result<Proposed, String> {
    let i = find(conn, what)?;
    if !i.manage_stock {
        return Err(format!("WooCommerce houdt voor {} geen voorraad bij (zet \"Voorraad beheren\" aan in het product)", i.name));
    }
    if !(0..=1_000_000).contains(&quantity) {
        return Err("Voorraad: een aantal van 0 tot 1.000.000".into());
    }
    let old = i.stock.ok_or_else(|| format!("Huidige voorraad van {} onbekend; haal eerst de producten op", i.name))?;
    if old == quantity {
        return Err(format!("{} heeft al {quantity} op voorraad", i.name));
    }
    let title = format!("WooCommerce voorraad {}: {old} → {quantity}", i.name);
    let payload = json!({ "product_id": i.product_id, "variation_id": i.variation_id, "name": i.name, "old": old, "new": quantity });
    let key = format!("{}:{}:{}:{}", bedrijfsacties::WOO_VOORRAAD, i.id, old, quantity);
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::WOO_VOORRAAD, APP, KIND_VOORRAAD, &title, &format!("In je WooCommerce-winkel. {title}"), &payload, Change::Stock { old, new: quantity }, &key)
}

pub fn propose_status(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, publish: bool) -> Result<Proposed, String> {
    let all = items(conn)?;
    // Publiceren geldt voor het hele product: varianten van hetzelfde product tellen als één.
    let i = match find(conn, what) {
        Ok(i) => i,
        Err(e) if e.contains("varianten") => {
            let low = what.trim().to_lowercase();
            all.into_iter().find(|i| i.name.to_lowercase().contains(&low)).ok_or(e)?
        }
        Err(e) => return Err(e),
    };
    let target = if publish { "publish" } else { "draft" };
    if i.status == target {
        return Err(format!("{} is al {}", i.name, if publish { "gepubliceerd" } else { "een concept" }));
    }
    let name = i.name.split(" – ").next().unwrap_or(&i.name).to_string();
    let title = format!("WooCommerce {} {name}", if publish { "publiceren:" } else { "terug naar concept:" });
    let payload = json!({ "product_id": i.product_id, "name": name, "old": i.status, "new": target });
    let key = format!("{}:{}:{}", bedrijfsacties::WOO_STATUS, i.product_id, target);
    let detail = if publish { "Het product wordt zichtbaar voor klanten in je winkel." } else { "Het product is daarna niet meer zichtbaar voor klanten." };
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::WOO_STATUS, APP, KIND_STATUS, &title, detail, &payload, Change::Status, &key)
}

impl Woo {
    fn price(&self, p: &Value) -> Result<String, String> {
        let (pid, vid) = (p["product_id"].as_i64().ok_or("Product ontbreekt")?, p["variation_id"].as_i64());
        let new = p["new_cents"].as_i64().ok_or("Nieuwe prijs ontbreekt")?;
        let expected = p["old_cents"].as_i64();
        let name = p["name"].as_str().unwrap_or("");
        let cur = self.read(pid, vid)?;
        if cents(&cur["sale_price"]).is_some() {
            return Err("Er staat intussen een aanbiedingsprijs op dit product; ARNET heeft niets aangepast".into());
        }
        let now_price = cents(&cur["regular_price"]);
        if now_price == Some(new) {
            return Ok(format!("{name} kostte al {} in je winkel; niets veranderd", euro(new)));
        }
        if expected.is_some() && now_price != expected {
            return Err(format!(
                "De prijs is intussen in je winkel veranderd (nu {}, verwacht {}); ARNET heeft niets aangepast",
                now_price.map(euro).unwrap_or_else(|| "onbekend".into()),
                expected.map(euro).unwrap_or_default()
            ));
        }
        self.put(&Woo::path_of(pid, vid), json!({ "regular_price": money(new) }))?;
        match self.read(pid, vid) {
            Ok(v) if cents(&v["regular_price"]) == Some(new) => Ok(format!("Prijs {name} aangepast en gecontroleerd in WooCommerce: {} → {}", expected.map(euro).unwrap_or_default(), euro(new))),
            Ok(v) => Err(format!("{}WooCommerce meldde geen fout, maar de prijs is nu {}; kijk in je winkel", apps::ONZEKER, cents(&v["regular_price"]).map(euro).unwrap_or_else(|| "onbekend".into()))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in je winkel", apps::ONZEKER)),
        }
    }

    fn stock(&self, p: &Value) -> Result<String, String> {
        let (pid, vid) = (p["product_id"].as_i64().ok_or("Product ontbreekt")?, p["variation_id"].as_i64());
        let (old, new) = (p["old"].as_i64().ok_or("Oud aantal ontbreekt")?, p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?);
        let name = p["name"].as_str().unwrap_or("");
        let cur = self.read(pid, vid)?;
        if cur["manage_stock"].as_bool() != Some(true) {
            return Err("WooCommerce houdt voor dit product intussen geen voorraad meer bij; niets aangepast".into());
        }
        let now_qty = cur["stock_quantity"].as_i64();
        if now_qty == Some(new) {
            return Ok(format!("{name} had al {new} op voorraad in je winkel; niets veranderd"));
        }
        if now_qty != Some(old) {
            return Err(format!("De voorraad is intussen veranderd (nu {}, verwacht {old}); ARNET heeft niets aangepast", now_qty.map(|q| q.to_string()).unwrap_or_else(|| "onbekend".into())));
        }
        self.put(&Woo::path_of(pid, vid), json!({ "stock_quantity": new }))?;
        match self.read(pid, vid) {
            Ok(v) if v["stock_quantity"].as_i64() == Some(new) => Ok(format!("Voorraad {name} aangepast en gecontroleerd in WooCommerce: {old} → {new}")),
            Ok(v) => Err(format!("{}WooCommerce meldde geen fout, maar de voorraad is nu {}; kijk in je winkel", apps::ONZEKER, v["stock_quantity"].as_i64().map(|q| q.to_string()).unwrap_or_else(|| "onbekend".into()))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in je winkel", apps::ONZEKER)),
        }
    }

    fn status(&self, p: &Value) -> Result<String, String> {
        let pid = p["product_id"].as_i64().ok_or("Product ontbreekt")?;
        let target = p["new"].as_str().filter(|t| *t == "publish" || *t == "draft").ok_or("Alleen publiceren of concept")?;
        let name = p["name"].as_str().unwrap_or("");
        let cur = self.read(pid, None)?;
        if cur["status"].as_str() == Some(target) {
            return Ok(format!("{name} had in je winkel al de status {target}; niets veranderd"));
        }
        self.put(&Woo::path_of(pid, None), json!({ "status": target }))?;
        match self.read(pid, None) {
            Ok(v) if v["status"].as_str() == Some(target) => Ok(format!("{name} {} en gecontroleerd in WooCommerce", if target == "publish" { "gepubliceerd" } else { "teruggezet naar concept" })),
            Ok(v) => Err(format!("{}WooCommerce meldde geen fout, maar de status is nu {}; kijk in je winkel", apps::ONZEKER, v["status"].as_str().unwrap_or("onbekend"))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in je winkel", apps::ONZEKER)),
        }
    }
}

impl Performer for Woo {
    fn perform(&self, kind: &str, payload: &Value) -> Result<String, String> {
        match kind {
            KIND_PRIJS => self.price(payload),
            KIND_VOORRAAD => self.stock(payload),
            KIND_STATUS => self.status(payload),
            other => Err(format!("Onbekende WooCommerce-actie: {other}")),
        }
    }

    fn verify(&self, kind: &str, p: &Value) -> Option<Result<String, String>> {
        match kind {
            KIND_PRIJS => Some((|| {
                let (pid, vid) = (p["product_id"].as_i64().ok_or("Product ontbreekt")?, p["variation_id"].as_i64());
                let new = p["new_cents"].as_i64().ok_or("Nieuwe prijs ontbreekt")?;
                let name = p["name"].as_str().unwrap_or("");
                let v = self.read(pid, vid)?;
                match cents(&v["regular_price"]) {
                    Some(c) if c == new => Ok(format!("Nacontrole WooCommerce ok: prijs {name} is {}", euro(new))),
                    other => Err(format!("Nacontrole WooCommerce: prijs {name} is nu {}, verwacht {}", other.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new))),
                }
            })()),
            KIND_VOORRAAD => Some((|| {
                let (pid, vid) = (p["product_id"].as_i64().ok_or("Product ontbreekt")?, p["variation_id"].as_i64());
                let new = p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?;
                let name = p["name"].as_str().unwrap_or("");
                let v = self.read(pid, vid)?;
                match v["stock_quantity"].as_i64() {
                    Some(q) if q == new => Ok(format!("Nacontrole WooCommerce ok: voorraad {name} is {new}")),
                    other => Err(format!("Nacontrole WooCommerce: voorraad {name} is nu {}, verwacht {new}", other.map(|x| x.to_string()).unwrap_or_else(|| "onbekend".into()))),
                }
            })()),
            KIND_STATUS => Some((|| {
                let pid = p["product_id"].as_i64().ok_or("Product ontbreekt")?;
                let target = p["new"].as_str().filter(|t| *t == "publish" || *t == "draft").ok_or("Status ontbreekt")?;
                let name = p["name"].as_str().unwrap_or("");
                let v = self.read(pid, None)?;
                match v["status"].as_str() {
                    Some(s) if s == target => Ok(format!("Nacontrole WooCommerce ok: status {name} is {target}")),
                    other => Err(format!("Nacontrole WooCommerce: status {name} is nu {}, verwacht {target}", other.unwrap_or("onbekend"))),
                }
            })()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub configured: bool,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
    pub items: usize,
}

pub fn status(conn: &Connection) -> Result<Status, String> {
    let (last_sync, last_error): (Option<String>, Option<String>) =
        conn.query_row("SELECT last_sync, last_error FROM woo_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(err)?.unwrap_or((None, None));
    Ok(Status { configured: is_configured(), last_sync, last_error, items: items(conn)?.len() })
}

pub fn record_error(conn: &Connection, e: &str) -> Result<(), String> {
    conn.execute("INSERT INTO woo_sync (id, last_error) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_error = ?1", [e]).map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// Nagebootste WooCommerce: vaste antwoorden (status, extra kopregels, body).
    fn server(replies: Vec<(&'static str, &'static str, String)>) -> (String, Arc<Mutex<Vec<String>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        std::thread::spawn(move || {
            for (status, extra, body) in replies {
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
                let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (base, seen)
    }

    fn woo(base: &str) -> Woo {
        Woo { base: base.into(), key: "ck_test".into(), secret: "cs_test".into() }
    }

    fn product(price: &str, sale: &str, stock: i64, status: &str) -> String {
        json!({ "id": 12, "name": "Bamboe hoes", "type": "simple", "sku": "HOES-1", "status": status, "regular_price": price, "sale_price": sale, "manage_stock": true, "stock_quantity": stock }).to_string()
    }

    #[test]
    fn bestellingen_sinds_datum_per_pagina() {
        let p1 = json!([{ "id": 1, "status": "completed", "date_created_gmt": "2026-11-18T10:00:00", "line_items": [{ "id": 11, "sku": "HOES-1", "quantity": 2 }] }]).to_string();
        let p2 = json!([{ "id": 2, "status": "processing", "date_created_gmt": "2026-11-19T10:00:00", "line_items": [{ "id": 21, "sku": "HOES-1", "quantity": 1 }] }]).to_string();
        let (base, seen) = server(vec![("200 OK", "X-WP-TotalPages: 2\r\n", p1), ("200 OK", "X-WP-TotalPages: 2\r\n", p2)]);
        let list = woo(&base).orders("2026-10-20T00:00:00Z").unwrap();
        assert_eq!(list.len(), 2);
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].starts_with("GET /wp-json/wc/v3/orders?per_page=100&page=1&after=2026-10-20T00:00:00Z ") && reqs[1].contains("page=2"), "{}", reqs[0]);
        assert_eq!(crate::verkopen::woo_lines(&list).iter().map(|l| l.quantity).sum::<i64>(), 3);
    }

    #[test]
    fn adres_alleen_https() {
        assert_eq!(normalize_url("https://winkel.nl/").unwrap(), "https://winkel.nl");
        assert_eq!(normalize_url("https://winkel.nl/wp-json/wc/v3").unwrap(), "https://winkel.nl");
        assert!(normalize_url("http://winkel.nl").unwrap_err().contains("https"));
        assert!(normalize_url("https://winkel.nl/?x=1").is_err());
        assert!(normalize_url("https://user@winkel.nl").is_err());
        assert_eq!(euro(-550), "€ -5,50");
        assert_eq!(money(-550), "-5.50");
    }

    #[test]
    fn woo_herprobeert_bij_429() {
        let body = json!([{ "id": 12, "name": "Hoes", "type": "simple", "sku": "H1", "status": "publish", "regular_price": "19.95", "sale_price": "", "manage_stock": true, "stock_quantity": 4 }]).to_string();
        let (base, seen) = server(vec![("429 Too Many Requests", "Retry-After: 1\r\n", "{}".into()), ("200 OK", "X-WP-TotalPages: 1\r\n", body)]);
        let list = woo(&base).items().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(seen.lock().unwrap().len(), 2);
    }

    #[test]
    fn producten_en_varianten_per_pagina() {
        let p1 = json!([
            { "id": 12, "name": "Bamboe hoes", "type": "simple", "sku": "HOES-1", "status": "publish", "regular_price": "24.95", "sale_price": "", "manage_stock": true, "stock_quantity": 3 },
            { "id": 20, "name": "Shirt", "type": "variable", "sku": "", "status": "draft", "regular_price": "", "sale_price": "", "manage_stock": false, "stock_quantity": null }
        ])
        .to_string();
        let p2 = json!([{ "id": 13, "name": "Mat", "type": "simple", "sku": "MAT-1", "status": "publish", "regular_price": "39.00", "sale_price": "29.00", "manage_stock": false, "stock_quantity": null }]).to_string();
        let vars = json!([
            { "id": 21, "sku": "SHIRT-S", "regular_price": "19.95", "sale_price": "", "manage_stock": true, "stock_quantity": 5, "attributes": [{ "name": "Maat", "option": "S" }] },
            { "id": 22, "sku": "SHIRT-M", "regular_price": "19.95", "sale_price": "", "manage_stock": true, "stock_quantity": 2, "attributes": [{ "name": "Maat", "option": "M" }] }
        ])
        .to_string();
        let (base, seen) = server(vec![("200 OK", "X-WP-TotalPages: 2\r\n", p1), ("200 OK", "X-WP-TotalPages: 2\r\n", p2), ("200 OK", "X-WP-TotalPages: 1\r\n", vars)]);
        let (_d, _p, conn) = setup();
        assert_eq!(sync(&conn, &woo(&base)).unwrap(), 4);
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].starts_with("GET /wp-json/wc/v3/products?per_page=100&page=1&status=any"));
        assert!(reqs[1].contains("page=2") && reqs[2].starts_with("GET /wp-json/wc/v3/products/20/variations"));
        use base64::Engine;
        assert!(reqs[0].contains(&format!("Basic {}", base64::engine::general_purpose::STANDARD.encode("ck_test:cs_test"))));
        let s = find(&conn, "shirt-m").unwrap();
        assert_eq!((s.id.as_str(), s.name.as_str(), s.stock, s.status.as_str()), ("v:20:22", "Shirt – M", Some(2), "draft"));
        assert!(find(&conn, "shirt").unwrap_err().contains("2 varianten"));
        assert!(find(&conn, "Mat").unwrap().on_sale);
    }

    #[test]
    fn prijs_gecontroleerd_voor_en_na() {
        let (base, seen) = server(vec![("200 OK", "", product("24.95", "", 3, "publish")), ("200 OK", "", product("26.95", "", 3, "publish")), ("200 OK", "", product("26.95", "", 3, "publish"))]);
        let out = woo(&base).perform(KIND_PRIJS, &json!({ "product_id": 12, "variation_id": null, "name": "Bamboe hoes", "old_cents": 2495, "new_cents": 2695 })).unwrap();
        assert!(out.contains("gecontroleerd") && out.contains("€ 24,95 → € 26,95"), "{out}");
        let reqs = seen.lock().unwrap();
        assert!(reqs[1].starts_with("PUT /wp-json/wc/v3/products/12 ") && reqs[1].contains(r#"{"regular_price":"26.95"}"#), "{}", reqs[1]);
    }

    #[test]
    fn weigert_bij_twijfel() {
        // Intussen veranderd.
        let (base, seen) = server(vec![("200 OK", "", product("22.00", "", 3, "publish"))]);
        assert!(woo(&base).perform(KIND_PRIJS, &json!({ "product_id": 12, "old_cents": 2495, "new_cents": 2695 })).unwrap_err().contains("intussen"));
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Aanbiedingsprijs.
        let (base, _) = server(vec![("200 OK", "", product("24.95", "19.95", 3, "publish"))]);
        assert!(woo(&base).perform(KIND_PRIJS, &json!({ "product_id": 12, "old_cents": 2495, "new_cents": 2695 })).unwrap_err().contains("aanbiedingsprijs"));
        // Voorraad: teruglezen klopt niet → onzeker.
        let (base, _) = server(vec![("200 OK", "", product("24.95", "", 3, "publish")), ("200 OK", "", "{}".into()), ("200 OK", "", product("24.95", "", 3, "publish"))]);
        assert!(woo(&base).perform(KIND_VOORRAAD, &json!({ "product_id": 12, "old": 3, "new": 8 })).unwrap_err().starts_with(apps::ONZEKER));
        // Foute sleutels.
        let (base, _) = server(vec![("401 Unauthorized", "", r#"{"code":"woocommerce_rest_cannot_view","message":"Sorry"}"#.into())]);
        assert!(woo(&base).perform(KIND_VOORRAAD, &json!({ "product_id": 12, "old": 3, "new": 8 })).unwrap_err().contains("Consumer key of secret"));
    }

    /// Tegen een ECHTE WooCommerce-winkel (geen nagebootste server). Draait alleen op verzoek:
    /// `ARNET_ECHT_WOO_URL=http://localhost:8088 ARNET_ECHT_WOO_KEY=ck_… ARNET_ECHT_WOO_SECRET=cs_… cargo test --lib echte_woocommerce -- --ignored --nocapture`
    /// Gebruik alleen een testwinkel: de test wijzigt de voorraad van één product en zet die daarna terug.
    #[test]
    #[ignore]
    fn echte_woocommerce_lezen_en_schrijven() {
        let env = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("{n} ontbreekt"));
        let shop = Woo { base: normalize_url(&env("ARNET_ECHT_WOO_URL")).unwrap(), key: env("ARNET_ECHT_WOO_KEY"), secret: env("ARNET_ECHT_WOO_SECRET") };
        let (_d, _p, conn) = setup();

        // Lezen: producten met SKU, prijs en voorraad komen in ARNET te staan.
        let n = sync(&conn, &shop).unwrap();
        let all = items(&conn).unwrap();
        println!("ECHT gelezen: {n} product(en)/variant(en)");
        for i in &all {
            println!("  {} | {} | {:?} cent | voorraad {:?} | {}", i.sku, i.name, i.regular_price_cents, i.stock, i.status);
        }
        assert!(n >= 1 && all.len() == n);
        let st = status(&conn).unwrap();
        assert!(st.last_sync.is_some() && st.last_error.is_none());

        // Bestellingen lezen.
        let orders = shop.orders("2020-01-01T00:00:00").unwrap();
        println!("ECHT bestellingen: {}", orders.len());
        for o in orders.iter().take(5) {
            println!("  #{} {} totaal {}", o["id"], o["status"].as_str().unwrap_or("?"), o["total"].as_str().unwrap_or("?"));
        }

        // Schrijven (voorraad), met controle vooraf en achteraf, en daarna terugzetten.
        let item = all.iter().find(|i| i.manage_stock && i.stock.is_some() && i.variation_id.is_none()).expect("een product met voorraadbeheer");
        let old = item.stock.unwrap();
        let up = shop.perform(KIND_VOORRAAD, &json!({ "product_id": item.product_id, "name": item.name, "old": old, "new": old + 5 })).unwrap();
        println!("ECHT geschreven: {up}");
        assert!(up.contains("aangepast en gecontroleerd"));
        // Twee wijzigingen tegelijk: ARNET denkt nog aan het oude aantal en moet dan weigeren.
        let conflict = shop.perform(KIND_VOORRAAD, &json!({ "product_id": item.product_id, "name": item.name, "old": old, "new": old + 1 })).unwrap_err();
        println!("ECHT botsing geweigerd: {conflict}");
        assert!(conflict.contains("intussen veranderd"));
        let back = shop.perform(KIND_VOORRAAD, &json!({ "product_id": item.product_id, "name": item.name, "old": old + 5, "new": old })).unwrap();
        println!("ECHT teruggezet: {back}");

        // Ingetrokken of foute sleutel: begrijpelijke melding, geen gegevens.
        let wrong = Woo { base: shop.base.clone(), key: "ck_fout".into(), secret: "cs_fout".into() };
        let refused = wrong.items().unwrap_err();
        println!("ECHT foute sleutel: {refused}");
        assert!(refused.contains("weigert de sleutels"));
    }

    #[test]
    fn variant_voorraad_en_publiceren() {
        let var = |q: i64| json!({ "id": 22, "sku": "SHIRT-M", "regular_price": "19.95", "sale_price": "", "manage_stock": true, "stock_quantity": q }).to_string();
        let (base, seen) = server(vec![("200 OK", "", var(2)), ("200 OK", "", var(6)), ("200 OK", "", var(6))]);
        assert!(woo(&base).perform(KIND_VOORRAAD, &json!({ "product_id": 20, "variation_id": 22, "name": "Shirt – M", "old": 2, "new": 6 })).unwrap().contains("2 → 6"));
        assert!(seen.lock().unwrap()[1].starts_with("PUT /wp-json/wc/v3/products/20/variations/22 "));
        let (base, seen) = server(vec![("200 OK", "", product("24.95", "", 3, "draft")), ("200 OK", "", product("24.95", "", 3, "publish")), ("200 OK", "", product("24.95", "", 3, "publish"))]);
        assert!(woo(&base).perform(KIND_STATUS, &json!({ "product_id": 12, "name": "Bamboe hoes", "new": "publish" })).unwrap().contains("gepubliceerd en gecontroleerd"));
        assert!(seen.lock().unwrap()[1].contains(r#"{"status":"publish"}"#));
        assert!(woo("http://127.0.0.1:9").perform(KIND_STATUS, &json!({ "product_id": 12, "new": "trash" })).is_err());
    }

    #[test]
    fn voorstellen_routine_en_nooit_dubbel() {
        let (_d, p, conn) = setup();
        let ins = |id: &str, pid: i64, vid: Option<i64>, name: &str, sku: &str, status: &str, price: i64, sale: bool, manage: bool, stock: Option<i64>| {
            conn.execute(
                "INSERT INTO woo_items (id, product_id, variation_id, name, sku, status, regular_price_cents, on_sale, manage_stock, stock) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![id, pid, vid, name, sku, status, price, sale, manage, stock],
            )
            .unwrap();
        };
        ins("p:12", 12, None, "Bamboe hoes", "HOES-1", "publish", 2495, false, true, Some(3));
        ins("p:13", 13, None, "Mat", "MAT-1", "publish", 3900, true, false, None);
        ins("v:20:21", 20, Some(21), "Shirt – S", "SHIRT-S", "draft", 1995, false, true, Some(5));
        ins("v:20:22", 20, Some(22), "Shirt – M", "SHIRT-M", "draft", 1995, false, true, Some(2));
        assert!(propose_price(&conn, &p, "shopify", "MAT-1", "35").unwrap_err().contains("aanbiedingsprijs"));
        assert!(propose_stock(&conn, &p, "shopify", "MAT-1", 4).unwrap_err().contains("Voorraad beheren"));
        // Publiceren op productnaam met varianten: één product.
        let st = propose_status(&conn, &p, "shopify", "shirt", true).unwrap();
        assert_eq!(st.action.payload["product_id"], 20);
        assert_eq!(st.action.payload["name"], "Shirt");
        // Routine voor voorraad.
        crate::bedrijfsacties::tests::grant(&conn, &p, "shopify", 3);
        crate::bedrijfsacties::tests::enable(&conn, &p, "shopify", bedrijfsacties::WOO_VOORRAAD);
        let r = propose_stock(&conn, &p, "shopify", "HOES-1", 8).unwrap();
        assert!(r.waits_because.is_none());
        let (base, _) = server(vec![("200 OK", "", product("24.95", "", 3, "publish")), ("200 OK", "", "{}".into()), ("200 OK", "", product("24.95", "", 8, "publish"))]);
        let make = |app: &str| -> Result<Box<dyn Performer>, String> {
            assert_eq!(app, APP);
            Ok(Box::new(woo(&base)))
        };
        let todo = crate::approvals::to_execute(&conn).unwrap();
        assert_eq!(todo.len(), 1);
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        assert_eq!(apps::get_action(&conn, r.action.id).unwrap().status, "gedaan");
        assert!(propose_stock(&conn, &p, "shopify", "HOES-1", 8).unwrap_err().contains("niets dubbel"));
    }
}
