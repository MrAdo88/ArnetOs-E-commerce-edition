//! Shopify: een product als CONCEPT aanmaken (B202). Alleen na goedkeuring van de gebruiker, via de
//! bestaande app-route (`apps::propose` → goedkeuring → `apps::execute` in de agent-runtime).
//!
//! Veiligheid:
//! - Twee vaste mutaties (product aanmaken met status DRAFT, en de prijs van de eerste variant zetten).
//!   Nooit vrije GraphQL: `shopify::graphql` blijft alleen-lezen voor alles en iedereen.
//! - Het product komt als concept in Shopify en is NIET zichtbaar voor klanten; publiceren doet de
//!   gebruiker zelf in Shopify.
//! - Vereist het extra recht `write_products` op de Shopify-app; zonder dat recht zegt Shopify "Access
//!   denied" en meldt ARNET precies welk recht ontbreekt.

use crate::apps::{self, Performer};
use crate::db::Cents;
use crate::shopify;
use crate::store::{Paths, Settings};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::time::Duration;

pub const APP: &str = "shopify";
pub const KIND: &str = "product_concept";
/// De Shopify-agent (zie `db.rs`).
pub const AGENT_ID: &str = "shopify";
const MAX_IMAGES: usize = 10;
const MAX_TAGS: usize = 20;

const CREATE: &str = "mutation ArnetProductConcept($product: ProductCreateInput!, $media: [CreateMediaInput!]) { \
productCreate(product: $product, media: $media) { product { id legacyResourceId title variants(first: 1) { nodes { id } } } \
userErrors { field message } } }";
// Foto vanaf de computer (ARNET-modellen fase 2): Shopify geeft een tijdelijk uploadadres; daarna gaat het bestand er met PUT
// heen en hoort `resourceUrl` bij het product. Bron: shopify.dev "Manage media for products" (afbeeldingen:
// PUT met de parameters als kopregels) en de mutatie stagedUploadsCreate.
const STAGE: &str = "mutation ArnetStageImage($input: [StagedUploadInput!]!) { \
stagedUploadsCreate(input: $input) { stagedTargets { url resourceUrl parameters { name value } } userErrors { field message } } }";
/// Shopify neemt afbeeldingen tot 20 MB aan.
const MAX_UPLOAD_BYTES: u64 = 20 * 1024 * 1024;
const PRICE: &str = "mutation ArnetProductPrice($productId: ID!, $variants: [ProductVariantsBulkInput!]!) { \
productVariantsBulkUpdate(productId: $productId, variants: $variants) { userErrors { field message } } }";

// B204: bestaande producten aanpassen (prijs, voorraad, publiceren), altijd met controle vooraf
// (klopt de oude waarde nog?) en achteraf (heeft Shopify de nieuwe waarde echt?).
pub const KIND_PRIJS: &str = "prijs";
pub const KIND_VOORRAAD: &str = "voorraad";
pub const KIND_STATUS: &str = "status";

const READ_VARIANT: &str = "query ArnetVariant($id: ID!) { productVariant(id: $id) { id price product { id } } }";
const READ_STOCK: &str = "query ArnetStock($id: ID!) { inventoryItem(id: $id) { id tracked inventoryLevels(first: 10) { nodes { location { id name } quantities(names: [\"available\"]) { name quantity } } } } }";
// Vanaf API-versie 2026-04 verplicht: @idempotent (zelfde sleutel = niet twee keer) en changeFromQuantity
// (alleen als de voorraad nog het verwachte oude aantal is).
const SET_STOCK: &str = "mutation ArnetSetStock($input: InventorySetQuantitiesInput!, $key: String!) { \
inventorySetQuantities(input: $input) @idempotent(key: $key) { inventoryAdjustmentGroup { id } userErrors { field message code } } }";
const READ_STATUS: &str = "query ArnetStatus($id: ID!) { product(id: $id) { id status } }";
const SET_STATUS: &str = "mutation ArnetStatus($product: ProductUpdateInput!) { productUpdate(product: $product) { product { id status } userErrors { field message } } }";

/// "12,95", "12.95", "€ 12,95" of "12" → centen. Leeg = geen prijs (Shopify zet dan 0,00; de gebruiker
/// past het in het concept aan). Negatief of onzin = fout.
pub fn parse_price(input: &str) -> Result<Option<Cents>, String> {
    let t = input.trim().trim_start_matches('€').trim().replace(' ', "");
    if t.is_empty() {
        return Ok(None);
    }
    let t = t.replace(',', ".");
    let (whole, frac) = t.split_once('.').unwrap_or((&t, ""));
    let ok = !whole.is_empty() && whole.len() <= 7 && whole.chars().all(|c| c.is_ascii_digit()) && frac.len() <= 2 && frac.chars().all(|c| c.is_ascii_digit());
    if !ok {
        return Err("Prijs: bijvoorbeeld 12,95".into());
    }
    let cents = whole.parse::<i64>().map_err(|_| "Prijs: bijvoorbeeld 12,95")? * 100 + format!("{frac:0<2}").parse::<i64>().unwrap_or(0);
    Ok(Some(cents))
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Tekst → eenvoudige HTML-alinea's (geen HTML van de gebruiker of het model doorgeven).
fn description_html(text: &str) -> String {
    text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).map(|p| format!("<p>{}</p>", html_escape(p).replace('\n', "<br>"))).collect()
}

/// Voorstel: product als concept in Shopify. Komt als goedkeuringskaart; er gebeurt nog niets.
#[allow(clippy::too_many_arguments)]
/// B517: munteenheid van de gekoppelde winkel volgens de laatste synchronisatie (standaard EUR).
pub fn shop_currency(conn: &Connection) -> String {
    conn.query_row("SELECT currency FROM shopify_sync WHERE id = 1", [], |r| r.get::<_, Option<String>>(0))
        .ok()
        .flatten()
        .map(|c| c.trim().to_ascii_uppercase())
        .filter(|c| c.len() == 3)
        .unwrap_or_else(|| "EUR".into())
}

#[allow(clippy::too_many_arguments)]
pub fn propose_product(conn: &Connection, paths: &Paths, settings: &Settings, agent_id: &str, title: &str, description: &str, price: &str, images: &[String], tags: &[String]) -> Result<apps::Action, String> {
    if !shopify::is_configured(settings) {
        return Err("Koppel eerst je Shopify-winkel bij Instellingen → Webshop".into());
    }
    let title = apps::one_line(title, "Titel", 255)?;
    if description.chars().count() > 20_000 {
        return Err("Beschrijving: hooguit 20.000 tekens".into());
    }
    let cents = parse_price(price)?;
    let images: Vec<String> = images.iter().map(|u| u.trim().to_string()).filter(|u| !u.is_empty()).collect();
    if images.len() > MAX_IMAGES {
        return Err(format!("Hooguit {MAX_IMAGES} foto's per product"));
    }
    // Een foto is een https-adres, of een bestand op deze computer in een vrijgegeven map of de Studio-map
    // (ARNET-modellen fase 2). Een lokaal bestand wordt hier gecontroleerd en pas na de goedkeuring naar Shopify gestuurd.
    let mut local = Vec::new();
    let images = images
        .into_iter()
        .map(|u| {
            if u.starts_with("https://") {
                return if u.len() > 2000 || u.chars().any(char::is_whitespace) { Err(format!("Foto's: ongeldig adres ({u})")) } else { Ok(u) };
            }
            if u.contains("://") {
                return Err(format!("Foto's: alleen volledige https-adressen of een bestand op deze computer ({u})"));
            }
            let file = crate::studio::allowed_image(paths, settings, &u)?;
            if std::fs::metadata(&file).map(|m| m.len()).unwrap_or(u64::MAX) > MAX_UPLOAD_BYTES {
                return Err(format!("Foto {}: groter dan 20 MB; dat neemt Shopify niet aan", file.display()));
            }
            local.push(file.file_name().and_then(|n| n.to_str()).unwrap_or("foto").to_string());
            Ok(file.to_string_lossy().into_owned())
        })
        .collect::<Result<Vec<String>, String>>()?;
    let tags: Vec<String> = tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).take(MAX_TAGS).collect();
    if tags.iter().any(|t| t.chars().count() > 255) {
        return Err("Labels: hooguit 255 tekens per label".into());
    }
    let price_text = cents.map(|c| format!("{}.{:02}", c / 100, c % 100));
    let payload = json!({ "title": title, "description": description.trim(), "price": price_text, "images": images, "tags": tags });
    // B517: Shopify zet het getal in de munteenheid van de winkel; nooit stil omrekenen, wel zeggen welke dat is.
    let currency = shop_currency(conn);
    let detail = format!(
        "Als CONCEPT in Shopify (niet zichtbaar voor klanten): {title} · prijs {} · {} foto('s){}{}{}",
        price_text.as_deref().map(|p| if currency == "EUR" { format!("€ {}", p.replace('.', ",")) } else { format!("{p} {currency}") }).unwrap_or_else(|| "nog niet ingevuld".into()),
        images.len(),
        if local.is_empty() { String::new() } else { format!(" (vanaf deze computer naar Shopify: {})", local.join(", ")) },
        if tags.is_empty() { String::new() } else { format!(" · labels: {}", tags.join(", ")) },
        if currency != "EUR" && price_text.is_some() { format!(" · Let op: je winkel rekent in {currency}; ARNET rekent niet om. Klopt het bedrag niet, wijs dit dan af en vraag een nieuw voorstel") } else { String::new() }
    );
    apps::propose(conn, paths, agent_id, APP, KIND, &format!("Product als concept in Shopify: {title}"), &detail, &payload, None)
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

/// Een variant zoals bij de laatste synchronisatie gelezen.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Variant {
    pub id: String,
    pub product_id: String,
    pub product_title: String,
    pub product_status: String,
    pub title: String,
    pub sku: Option<String>,
    pub price_cents: Option<Cents>,
    pub inventory: Option<i64>,
    pub inventory_item_id: Option<String>,
}

impl Variant {
    pub fn name(&self) -> String {
        if self.title.is_empty() || self.title == "Default Title" { self.product_title.clone() } else { format!("{} – {}", self.product_title, self.title) }
    }
}

pub fn variants(conn: &Connection) -> Result<Vec<Variant>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT v.id, v.product_id, COALESCE(p.title, ''), COALESCE(p.status, ''), v.title, v.sku, v.price_cents, v.inventory, v.inventory_item_id
             FROM shopify_variants v LEFT JOIN shopify_products p ON p.id = v.product_id ORDER BY p.title, v.title",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Variant {
                id: r.get(0)?,
                product_id: r.get(1)?,
                product_title: r.get(2)?,
                product_status: r.get(3)?,
                title: r.get(4)?,
                sku: r.get(5)?,
                price_cents: r.get(6)?,
                inventory: r.get(7)?,
                inventory_item_id: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

/// Variant op ID, SKU of (deel van de) naam; precies één, anders een duidelijke fout.
pub fn find_variant(conn: &Connection, what: &str) -> Result<Variant, String> {
    let w = what.trim();
    if w.is_empty() {
        return Err("Welk product? Geef de naam, SKU of variant-ID".into());
    }
    let all = variants(conn)?;
    if all.is_empty() {
        return Err("Nog geen producten met varianten gelezen; synchroniseer eerst de webshop (Webshop → Nu bijwerken)".into());
    }
    if let Some(v) = all.iter().find(|v| v.id == w || v.sku.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(w))) {
        return Ok(v.clone());
    }
    let low = w.to_lowercase();
    let hits: Vec<&Variant> = all.iter().filter(|v| v.name().to_lowercase().contains(&low)).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(format!("Geen product gevonden voor \"{w}\"")),
        many => Err(format!("Meerdere producten passen bij \"{w}\": {}. Geef de SKU of de volledige naam", many.iter().take(5).map(|v| v.name()).collect::<Vec<_>>().join(", "))),
    }
}

/// Product (voor publiceren): zoals `find_variant`, maar meerdere varianten van hetzelfde product tellen als één.
pub fn find_product(conn: &Connection, what: &str) -> Result<Variant, String> {
    match find_variant(conn, what) {
        Ok(v) => Ok(v),
        Err(e) if e.starts_with("Meerdere") => {
            let low = what.trim().to_lowercase();
            let hits: Vec<Variant> = variants(conn)?.into_iter().filter(|v| v.product_title.to_lowercase().contains(&low)).collect();
            let first = hits.first().cloned().ok_or(e.clone())?;
            if hits.iter().all(|v| v.product_id == first.product_id) { Ok(first) } else { Err(e) }
        }
        Err(e) => Err(e),
    }
}

fn need_shop(settings: &Settings) -> Result<(), String> {
    if shopify::is_configured(settings) { Ok(()) } else { Err("Koppel eerst je Shopify-winkel bij Instellingen → Webshop".into()) }
}

/// Prijs van een variant aanpassen (routine binnen de regels, anders goedkeuring).
pub fn propose_price(conn: &Connection, paths: &Paths, settings: &Settings, agent_id: &str, variant: &str, price: &str) -> Result<crate::bedrijfsacties::Proposed, String> {
    need_shop(settings)?;
    let v = find_variant(conn, variant)?;
    let new = parse_price(price)?.filter(|c| *c > 0).ok_or("Nieuwe prijs: bijvoorbeeld 12,95 (meer dan 0)")?;
    if v.price_cents == Some(new) {
        return Err(format!("{} kost al {}", v.name(), euro(new)));
    }
    let old = v.price_cents;
    let title = format!("Prijs {}: {} → {}", v.name(), old.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new));
    let payload = json!({ "variant_id": v.id, "product_id": v.product_id, "name": v.name(), "old_price": old.map(money), "new_price": money(new) });
    let key = format!("{}:{}:{}", crate::bedrijfsacties::PRIJS, v.id, new);
    crate::bedrijfsacties::propose(conn, paths, agent_id, crate::bedrijfsacties::PRIJS, APP, KIND_PRIJS, &title, &format!("In Shopify, zichtbaar voor klanten. {title}"), &payload, crate::bedrijfsacties::Change::Price { old, new }, &key)
}

/// Voorraad (beschikbaar) van een variant op een nieuw aantal zetten.
pub fn propose_stock(conn: &Connection, paths: &Paths, settings: &Settings, agent_id: &str, variant: &str, quantity: i64) -> Result<crate::bedrijfsacties::Proposed, String> {
    need_shop(settings)?;
    let v = find_variant(conn, variant)?;
    if !(0..=1_000_000).contains(&quantity) {
        return Err("Voorraad: een aantal van 0 tot 1.000.000".into());
    }
    let item = v.inventory_item_id.clone().ok_or_else(|| format!("Shopify gaf geen voorraadgegevens voor {}", v.name()))?;
    let old = v.inventory.ok_or_else(|| format!("Huidige voorraad van {} onbekend; synchroniseer eerst", v.name()))?;
    if old == quantity {
        return Err(format!("{} heeft al {quantity} op voorraad", v.name()));
    }
    let title = format!("Voorraad {}: {old} → {quantity}", v.name());
    let key = format!("{}:{}:{}:{}", crate::bedrijfsacties::VOORRAAD, item, old, quantity);
    let payload = json!({ "inventory_item_id": item, "name": v.name(), "old": old, "new": quantity, "key": key });
    crate::bedrijfsacties::propose(conn, paths, agent_id, crate::bedrijfsacties::VOORRAAD, APP, KIND_VOORRAAD, &title, &format!("In Shopify (beschikbare voorraad). {title}"), &payload, crate::bedrijfsacties::Change::Stock { old, new: quantity }, &key)
}

/// Product publiceren (ACTIVE) of terugzetten naar concept (DRAFT).
pub fn propose_status(conn: &Connection, paths: &Paths, settings: &Settings, agent_id: &str, product: &str, publish: bool) -> Result<crate::bedrijfsacties::Proposed, String> {
    need_shop(settings)?;
    let v = find_product(conn, product)?;
    let target = if publish { "ACTIVE" } else { "DRAFT" };
    if v.product_status == target {
        return Err(format!("{} is al {}", v.product_title, if publish { "gepubliceerd" } else { "een concept" }));
    }
    if v.product_status == "ARCHIVED" {
        return Err(format!("{} is gearchiveerd; haal het eerst zelf uit het archief in Shopify", v.product_title));
    }
    let title = format!("{} {}", if publish { "Publiceren:" } else { "Terug naar concept:" }, v.product_title);
    let payload = json!({ "product_id": v.product_id, "name": v.product_title, "old": v.product_status, "new": target });
    let key = format!("{}:{}:{}", crate::bedrijfsacties::STATUS, v.product_id, target);
    let detail = if publish { "Het product wordt zichtbaar voor klanten in je winkel." } else { "Het product is daarna niet meer zichtbaar voor klanten." };
    crate::bedrijfsacties::propose(conn, paths, agent_id, crate::bedrijfsacties::STATUS, APP, KIND_STATUS, &title, detail, &payload, crate::bedrijfsacties::Change::Status, &key)
}

pub struct ShopifyWriter {
    pub base: String,
    pub token: String,
}

pub fn writer(settings: &Settings) -> Result<ShopifyWriter, String> {
    Ok(ShopifyWriter { base: shopify::shop_url(settings)?, token: shopify::access_token(settings)? })
}

impl ShopifyWriter {
    fn post(&self, query: &str, variables: Value) -> Result<Value, String> {
        for attempt in 0..3 {
            let resp: Value = match crate::http::agent(Duration::from_secs(30))
                .post(&format!("{}/admin/api/{}/graphql.json", self.base, shopify::API_VERSION))
                .set("X-Shopify-Access-Token", &self.token)
                .send_json(json!({ "query": query, "variables": variables }))
            {
                Ok(r) => r.into_json().map_err(|_| "Shopify gaf een onverwacht antwoord")?,
                Err(ureq::Error::Status(429, r)) if attempt < 2 => {
                    std::thread::sleep(shopify::retry_delay(attempt, r.header("Retry-After")));
                    continue;
                }
                Err(ureq::Error::Status(429, _)) => return Err("Shopify: te veel verzoeken, later opnieuw".into()),
                Err(ureq::Error::Transport(t)) => return Err(format!("Shopify is niet bereikbaar (time-out of geen internet: {t})")),
                Err(ureq::Error::Status(code, _)) => return Err(format!("Shopify gaf foutcode {code}")),
            };
            if shopify::is_throttled_error(&resp) && attempt < 2 {
                std::thread::sleep(shopify::retry_delay(attempt, None));
                continue;
            }
            if let Some(errors) = resp["errors"].as_array().filter(|e| !e.is_empty()) {
                let msg = errors[0]["message"].as_str().unwrap_or("onbekende fout");
                if msg.contains("write_inventory") || (msg.contains("Access denied") && msg.to_lowercase().contains("inventory")) {
                    return Err("Shopify: geen toegang om voorraad aan te passen. Geef de Shopify-app ook de rechten read_inventory en write_inventory (Shopify Dev Dashboard → je app → Versions → Create version → Release, daarna de app op je winkel bijwerken) en probeer opnieuw; er is niets aangepast".into());
                }
                if msg.contains("Access denied") || msg.contains("write_products") {
                    return Err("Shopify: geen toegang om producten te maken of aan te passen. Geef de Shopify-app ook het recht write_products (Shopify Dev Dashboard → je app → Versions → Create version → Release, daarna de app op je winkel bijwerken) en probeer opnieuw".into());
                }
                return Err(format!("Shopify: {msg}"));
            }
            return Ok(resp["data"].clone());
        }
        Err("Shopify: te veel verzoeken, later opnieuw".into())
    }

    /// Eén foto vanaf deze computer naar Shopify: uploadadres vragen, bestand sturen, het adres teruggeven dat
    /// bij het product hoort. Mislukt er iets, dan is er nog geen product gemaakt.
    fn upload_image(&self, path: &str) -> Result<String, String> {
        let file = std::path::Path::new(path);
        let name = file.file_name().and_then(|n| n.to_str()).ok_or("Foto: ongeldige bestandsnaam")?;
        let mime = match file.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            _ => return Err(format!("Foto {name}: alleen PNG, JPG of WebP")),
        };
        let bytes = std::fs::read(file).map_err(|_| format!("Foto {name}: het bestand is er niet meer"))?;
        if bytes.is_empty() || bytes.len() as u64 > MAX_UPLOAD_BYTES {
            return Err(format!("Foto {name}: leeg of groter dan 20 MB"));
        }
        let data = self.post(STAGE, json!({ "input": [{ "filename": name, "mimeType": mime, "httpMethod": "PUT", "resource": "IMAGE" }] }))?;
        let r = &data["stagedUploadsCreate"];
        Self::user_errors(r).map_err(|e| format!("Foto {name}: {e}"))?;
        let target = &r["stagedTargets"][0];
        let (url, resource) = (target["url"].as_str().unwrap_or(""), target["resourceUrl"].as_str().unwrap_or(""));
        // Alleen een beveiligd adres; in de tests staat de nagebootste server op http://127.0.0.1.
        let safe = |u: &str| u.starts_with("https://") || (cfg!(test) && u.starts_with("http://127.0.0.1"));
        if !safe(url) || !safe(resource) {
            return Err(format!("Foto {name}: Shopify gaf geen geldig uploadadres"));
        }
        let mut req = crate::http::agent(Duration::from_secs(120)).put(url);
        for param in target["parameters"].as_array().into_iter().flatten() {
            if let (Some(k), Some(v)) = (param["name"].as_str(), param["value"].as_str()) {
                req = req.set(k, v);
            }
        }
        match req.send_bytes(&bytes) {
            Ok(_) => Ok(resource.to_string()),
            Err(ureq::Error::Status(code, _)) => Err(format!("Foto {name}: uploaden mislukt (foutcode {code}); er is geen product gemaakt")),
            Err(ureq::Error::Transport(t)) => Err(format!("Foto {name}: uploaden mislukt (time-out of geen internet: {t}); er is geen product gemaakt")),
        }
    }

    fn create(&self, p: &Value) -> Result<String, String> {
        let mut media = Vec::new();
        for u in p["images"].as_array().into_iter().flatten().filter_map(|u| u.as_str()) {
            let source = if u.starts_with("https://") { u.to_string() } else { self.upload_image(u)? };
            media.push(json!({ "originalSource": source, "mediaContentType": "IMAGE" }));
        }
        let product = json!({
            "title": p["title"],
            "descriptionHtml": description_html(p["description"].as_str().unwrap_or("")),
            "status": "DRAFT",
            "tags": p["tags"],
        });
        let data = self.post(CREATE, json!({ "product": product, "media": media }))?;
        let r = &data["productCreate"];
        if let Some(e) = r["userErrors"].as_array().and_then(|e| e.first()) {
            return Err(format!("Shopify weigerde het product: {}", e["message"].as_str().unwrap_or("onbekende reden")));
        }
        let id = r["product"]["id"].as_str().ok_or("Shopify gaf geen product terug; kijk in Shopify of het er toch staat")?;
        let legacy = r["product"]["legacyResourceId"].as_str().unwrap_or("");
        let link = if legacy.is_empty() { String::new() } else { format!(" — {}/admin/products/{legacy}", self.base) };
        let mut note = String::new();
        if let (Some(price), Some(variant)) = (p["price"].as_str(), r["product"]["variants"]["nodes"][0]["id"].as_str()) {
            match self.post(PRICE, json!({ "productId": id, "variants": [{ "id": variant, "price": price }] })) {
                Ok(d) if d["productVariantsBulkUpdate"]["userErrors"].as_array().is_none_or(|e| e.is_empty()) => {}
                Ok(d) => note = format!(" (prijs niet gezet: {}; vul hem in Shopify in)", d["productVariantsBulkUpdate"]["userErrors"][0]["message"].as_str().unwrap_or("onbekend")),
                Err(e) => note = format!(" (prijs niet gezet: {e}; vul hem in Shopify in)"),
            }
        }
        // B353 (eindtest D/H): teruglezen of het product er echt als concept staat; alleen dan "gecontroleerd".
        let check = match self.post(READ_STATUS, json!({ "id": id })) {
            Ok(d) if d["product"]["status"].as_str() == Some("DRAFT") => " en gecontroleerd".to_string(),
            Ok(d) => format!(" (bij teruglezen stond het niet als concept maar als {}; kijk in Shopify)", d["product"]["status"].as_str().unwrap_or("onbekend")),
            Err(e) => format!(" (teruglezen lukte niet: {e}; kijk in Shopify)"),
        };
        Ok(format!("concept aangemaakt{check} in Shopify: {} (niet zichtbaar voor klanten){note}{link}", p["title"].as_str().unwrap_or("")))
    }
}

impl ShopifyWriter {
    fn user_errors(r: &Value) -> Result<(), String> {
        match r["userErrors"].as_array().and_then(|e| e.first()) {
            Some(e) => Err(format!("Shopify weigerde de wijziging: {}", e["message"].as_str().unwrap_or("onbekende reden"))),
            None => Ok(()),
        }
    }

    fn variant_price(&self, id: &str) -> Result<Option<Cents>, String> {
        let d = self.post(READ_VARIANT, json!({ "id": id }))?;
        if d["productVariant"].is_null() {
            return Err("Deze variant bestaat niet meer in Shopify; niets aangepast".into());
        }
        Ok(d["productVariant"]["price"].as_str().and_then(shopify::parse_money))
    }

    fn price(&self, p: &Value) -> Result<String, String> {
        let id = p["variant_id"].as_str().ok_or("Variant ontbreekt")?;
        let new = p["new_price"].as_str().and_then(shopify::parse_money).ok_or("Nieuwe prijs ontbreekt")?;
        let expected = p["old_price"].as_str().and_then(shopify::parse_money);
        let now_price = self.variant_price(id)?;
        if now_price == Some(new) {
            return Ok(format!("{} kostte al {} in Shopify; niets veranderd", p["name"].as_str().unwrap_or(""), euro(new)));
        }
        // Was de oude prijs onbekend bij het klaarzetten (dan is het nooit routine en heeft de gebruiker
        // de huidige prijs niet gezien), dan alleen vergelijken als hij wél bekend was.
        if expected.is_some() && now_price != expected {
            return Err(format!(
                "De prijs is intussen in Shopify veranderd (nu {}, verwacht {}); ARNET heeft niets aangepast",
                now_price.map(euro).unwrap_or_else(|| "onbekend".into()),
                expected.map(euro).unwrap_or_else(|| "onbekend".into())
            ));
        }
        let product = p["product_id"].as_str().ok_or("Product ontbreekt")?;
        let d = self.post(PRICE, json!({ "productId": product, "variants": [{ "id": id, "price": money(new) }] }))?;
        Self::user_errors(&d["productVariantsBulkUpdate"])?;
        match self.variant_price(id) {
            Ok(Some(c)) if c == new => Ok(format!("Prijs {} aangepast en gecontroleerd in Shopify: {} → {}", p["name"].as_str().unwrap_or(""), expected.map(euro).unwrap_or_default(), euro(new))),
            Ok(other) => Err(format!("{}Shopify meldde geen fout, maar de prijs is nu {}; kijk in Shopify", apps::ONZEKER, other.map(euro).unwrap_or_else(|| "onbekend".into()))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in Shopify", apps::ONZEKER)),
        }
    }

    /// (locatie-ID, locatienaam, beschikbaar) per locatie.
    fn levels(&self, item: &str) -> Result<Vec<(String, String, i64)>, String> {
        let d = self.post(READ_STOCK, json!({ "id": item }))?;
        let it = &d["inventoryItem"];
        if it.is_null() {
            return Err("Dit voorraaditem bestaat niet meer in Shopify; niets aangepast".into());
        }
        if it["tracked"].as_bool() == Some(false) {
            return Err("Shopify houdt voor dit product geen voorraad bij (zet \"Voorraad bijhouden\" aan in Shopify); niets aangepast".into());
        }
        Ok(it["inventoryLevels"]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|l| {
                let q = l["quantities"].as_array().into_iter().flatten().find(|q| q["name"] == "available").and_then(|q| q["quantity"].as_i64()).unwrap_or(0);
                (l["location"]["id"].as_str().unwrap_or("").to_string(), l["location"]["name"].as_str().unwrap_or("").to_string(), q)
            })
            .collect())
    }

    fn stock(&self, p: &Value) -> Result<String, String> {
        let item = p["inventory_item_id"].as_str().ok_or("Voorraaditem ontbreekt")?;
        let (old, new) = (p["old"].as_i64().ok_or("Oud aantal ontbreekt")?, p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?);
        let name = p["name"].as_str().unwrap_or("");
        let levels = self.levels(item)?;
        let (loc, loc_name, now_qty) = match levels.as_slice() {
            [one] => one.clone(),
            [] => return Err("Dit product heeft geen voorraadlocatie in Shopify; niets aangepast".into()),
            _ => return Err(format!("{name} ligt op {} locaties; ARNET past voorraad nu alleen aan bij één locatie. Niets aangepast", levels.len())),
        };
        if now_qty == new {
            return Ok(format!("{name} had al {new} op voorraad in Shopify; niets veranderd"));
        }
        if now_qty != old {
            return Err(format!("De voorraad is intussen veranderd (nu {now_qty}, verwacht {old}); ARNET heeft niets aangepast"));
        }
        let key = p["key"].as_str().unwrap_or(item);
        let input = json!({
            "name": "available",
            "reason": "correction",
            "referenceDocumentUri": format!("arnet://bedrijfsactie/{}", key.replace(['/', ':'], "-")),
            "quantities": [{ "inventoryItemId": item, "locationId": loc, "quantity": new, "changeFromQuantity": old }],
        });
        let d = self.post(SET_STOCK, json!({ "input": input, "key": key }))?;
        Self::user_errors(&d["inventorySetQuantities"])?;
        match self.levels(item) {
            Ok(l) if l.iter().any(|(id, _, q)| *id == loc && *q == new) => Ok(format!("Voorraad {name} aangepast en gecontroleerd in Shopify ({loc_name}): {old} → {new}")),
            Ok(l) => Err(format!("{}Shopify meldde geen fout, maar de voorraad is nu {}; kijk in Shopify", apps::ONZEKER, l.iter().find(|(id, _, _)| *id == loc).map(|x| x.2.to_string()).unwrap_or_else(|| "onbekend".into()))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in Shopify", apps::ONZEKER)),
        }
    }

    fn product_status(&self, id: &str) -> Result<String, String> {
        let d = self.post(READ_STATUS, json!({ "id": id }))?;
        d["product"]["status"].as_str().map(str::to_string).ok_or_else(|| "Dit product bestaat niet meer in Shopify; niets aangepast".into())
    }

    fn status(&self, p: &Value) -> Result<String, String> {
        let id = p["product_id"].as_str().ok_or("Product ontbreekt")?;
        let target = p["new"].as_str().filter(|t| *t == "ACTIVE" || *t == "DRAFT").ok_or("Alleen publiceren of concept")?;
        let name = p["name"].as_str().unwrap_or("");
        let now_status = self.product_status(id)?;
        if now_status == target {
            return Ok(format!("{name} had in Shopify al de status {target}; niets veranderd"));
        }
        if now_status == "ARCHIVED" {
            return Err(format!("{name} is intussen gearchiveerd in Shopify; niets aangepast"));
        }
        let d = self.post(SET_STATUS, json!({ "product": { "id": id, "status": target } }))?;
        Self::user_errors(&d["productUpdate"])?;
        match self.product_status(id) {
            Ok(s) if s == target => Ok(format!("{name} {} en gecontroleerd in Shopify", if target == "ACTIVE" { "gepubliceerd" } else { "teruggezet naar concept" })),
            Ok(s) => Err(format!("{}Shopify meldde geen fout, maar de status is nu {s}; kijk in Shopify", apps::ONZEKER)),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in Shopify", apps::ONZEKER)),
        }
    }
}

impl Performer for ShopifyWriter {
    fn perform(&self, kind: &str, payload: &Value) -> Result<String, String> {
        match kind {
            KIND => self.create(payload),
            KIND_PRIJS => self.price(payload),
            KIND_VOORRAAD => self.stock(payload),
            KIND_STATUS => self.status(payload),
            other => Err(format!("Onbekende Shopify-actie: {other}")),
        }
    }

    fn verify(&self, kind: &str, p: &Value) -> Option<Result<String, String>> {
        match kind {
            KIND_PRIJS => Some((|| {
                let id = p["variant_id"].as_str().ok_or("Variant ontbreekt")?;
                let new = p["new_price"].as_str().and_then(shopify::parse_money).ok_or("Nieuwe prijs ontbreekt")?;
                let name = p["name"].as_str().unwrap_or("");
                match self.variant_price(id)? {
                    Some(c) if c == new => Ok(format!("Nacontrole Shopify ok: prijs {name} is {}", euro(new))),
                    other => Err(format!("Nacontrole Shopify: prijs {name} is nu {}, verwacht {}", other.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new))),
                }
            })()),
            KIND_VOORRAAD => Some((|| {
                let item = p["inventory_item_id"].as_str().ok_or("Voorraaditem ontbreekt")?;
                let new = p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?;
                let name = p["name"].as_str().unwrap_or("");
                let levels = self.levels(item)?;
                match levels.as_slice() {
                    [(_, _, q)] if *q == new => Ok(format!("Nacontrole Shopify ok: voorraad {name} is {new}")),
                    [(_, _, q)] => Err(format!("Nacontrole Shopify: voorraad {name} is nu {q}, verwacht {new}")),
                    _ => Err(format!("Nacontrole Shopify: voorraadlocatie voor {name} is niet eenduidig ({} locaties)", levels.len())),
                }
            })()),
            KIND_STATUS => Some((|| {
                let id = p["product_id"].as_str().ok_or("Product ontbreekt")?;
                let target = p["new"].as_str().filter(|t| *t == "ACTIVE" || *t == "DRAFT").ok_or("Status ontbreekt")?;
                let name = p["name"].as_str().unwrap_or("");
                let cur = self.product_status(id)?;
                if cur == target {
                    Ok(format!("Nacontrole Shopify ok: status {name} is {target}"))
                } else {
                    Err(format!("Nacontrole Shopify: status {name} is nu {cur}, verwacht {target}"))
                }
            })()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    #[test]
    fn prijs_lezen() {
        assert_eq!(parse_price("12,95").unwrap(), Some(1295));
        assert_eq!(parse_price("€ 12.5").unwrap(), Some(1250));
        assert_eq!(parse_price("12").unwrap(), Some(1200));
        assert_eq!(parse_price("").unwrap(), None);
        assert!(parse_price("-3").is_err() && parse_price("12,999").is_err() && parse_price("twaalf").is_err());
    }

    #[test]
    fn beschrijving_wordt_veilige_html() {
        assert_eq!(description_html("Mooi <b>shirt</b>\nkatoen\n\nWasbaar"), "<p>Mooi &lt;b&gt;shirt&lt;/b&gt;<br>katoen</p><p>Wasbaar</p>");
    }

    #[test]
    fn voorstel_wacht_op_goedkeuring_en_controleert_invoer() {
        let (_d, p, conn) = setup();
        let mut s = Settings::default();
        assert!(propose_product(&conn, &p, &s, AGENT_ID, "Shirt", "", "10", &[], &[]).unwrap_err().contains("Koppel eerst"));
        s.shopify_shop = "mijnwinkel".into();
        assert!(propose_product(&conn, &p, &s, AGENT_ID, "Shirt", "", "10", &["http://x.nl/a.jpg".into()], &[]).unwrap_err().contains("https"));
        assert!(propose_product(&conn, &p, &s, AGENT_ID, "Shirt", "", "tien", &[], &[]).unwrap_err().contains("Prijs"));
        let a = propose_product(&conn, &p, &s, AGENT_ID, "Zomershirt", "Katoen", "19,95", &["https://cdn.x.nl/s.jpg".into()], &["zomer".into()]).unwrap();
        assert_eq!((a.app.as_str(), a.kind.as_str(), a.status.as_str()), (APP, KIND, "wacht_op_goedkeuring"));
        let ap = crate::approvals::get(&conn, a.approval_id).unwrap();
        assert_eq!(ap.status, crate::approvals::WACHT);
        assert!(ap.detail.contains("CONCEPT") && ap.detail.contains("€ 19,95"), "{}", ap.detail);
        assert_eq!(a.payload["price"], "19.95");
    }

    /// Nagebootste Shopify: onthoudt de verzoeken en geeft vaste antwoorden.
    fn server(replies: Vec<String>) -> (String, Arc<Mutex<Vec<String>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        std::thread::spawn(move || {
            for reply in replies {
                let (mut c, _) = l.accept().unwrap();
                let mut buf = vec![0u8; 65536];
                let mut req = Vec::new();
                loop {
                    let n = c.read(&mut buf).unwrap();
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
                // "__500__" = de server geeft een fout (voor een mislukte upload).
                let (status, reply) = if reply == "__500__" { ("500 Internal Server Error", String::new()) } else { ("200 OK", reply) };
                let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len());
            }
        });
        (base, seen)
    }

    #[test]
    fn maakt_een_concept_en_zet_de_prijs() {
        let created = r#"{"data":{"productCreate":{"product":{"id":"gid://shopify/Product/7","legacyResourceId":"7","title":"Zomershirt","variants":{"nodes":[{"id":"gid://shopify/ProductVariant/70"}]}},"userErrors":[]}}}"#;
        let priced = r#"{"data":{"productVariantsBulkUpdate":{"userErrors":[]}}}"#;
        let draft = r#"{"data":{"product":{"id":"gid://shopify/Product/7","status":"DRAFT"}}}"#;
        let (base, seen) = server(vec![created.into(), priced.into(), draft.into()]);
        let w = ShopifyWriter { base: base.clone(), token: "t".into() };
        let out = w.perform(KIND, &json!({ "title": "Zomershirt", "description": "Katoen", "price": "19.95", "images": ["https://cdn.x.nl/s.jpg"], "tags": ["zomer"] })).unwrap();
        assert!(out.contains("concept aangemaakt en gecontroleerd") && out.contains("niet zichtbaar voor klanten") && out.ends_with(&format!("{base}/admin/products/7")), "{out}");
        // B353: teruggelezen staat het niet als concept: nooit "gecontroleerd".
        let active = r#"{"data":{"product":{"id":"gid://shopify/Product/7","status":"ACTIVE"}}}"#;
        let (base2, _) = server(vec![created.into(), priced.into(), active.into()]);
        let out2 = ShopifyWriter { base: base2, token: "t".into() }.perform(KIND, &json!({ "title": "Zomershirt", "description": "", "price": "19.95", "images": [], "tags": [] })).unwrap();
        assert!(!out2.contains("gecontroleerd") && out2.contains("niet als concept maar als ACTIVE"), "{out2}");
        let reqs = seen.lock().unwrap();
        let first = reqs[0].to_ascii_lowercase();
        assert!(first.contains("\"status\":\"draft\"") && first.contains("productcreate") && first.contains("x-shopify-access-token: t"), "{first}");
        assert!(reqs[1].contains("productVariantsBulkUpdate") && reqs[1].contains("19.95"));
    }

    #[test]
    fn foto_vanaf_de_computer_alleen_uit_vrijgegeven_map_en_pas_na_goedkeuring_naar_shopify() {
        let (_d, p, conn) = setup();
        let dir = tempfile::tempdir().unwrap();
        let (vrij, elders) = (dir.path().join("vrij"), dir.path().join("elders"));
        for d in [&vrij, &elders] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("jas.jpg"), b"JPGDATA").unwrap();
        }
        crate::computer::grant(&p, &vrij.to_string_lossy(), false).unwrap();
        let s = Settings { shopify_shop: "mijnwinkel".into(), studio_output_dir: dir.path().join("studio").to_string_lossy().into_owned(), ..Settings::default() };
        let pad = |d: &std::path::Path| d.join("jas.jpg").to_string_lossy().into_owned();
        // Buiten de vrijgegeven map, of een ander soort adres: geweigerd, er komt geen voorstel.
        assert!(propose_product(&conn, &p, &s, AGENT_ID, "Jas", "", "", &[pad(&elders)], &[]).unwrap_err().starts_with("Foto:"));
        assert!(propose_product(&conn, &p, &s, AGENT_ID, "Jas", "", "", &["http://x.nl/a.jpg".into()], &[]).unwrap_err().contains("https"));
        assert!(propose_product(&conn, &p, &s, AGENT_ID, "Jas", "", "", &["file:///etc/passwd".into()], &[]).unwrap_err().contains("https"));
        // Binnen de vrijgegeven map: een voorstel dat zegt welk bestand naar Shopify gaat; nog niets verstuurd.
        let a = propose_product(&conn, &p, &s, AGENT_ID, "Jas", "Warm", "", &[pad(&vrij), "https://cdn.x.nl/s.jpg".into()], &[]).unwrap();
        let detail = crate::approvals::get(&conn, a.approval_id).unwrap().detail;
        assert!(detail.contains("2 foto('s)") && detail.contains("vanaf deze computer naar Shopify: jas.jpg"), "{detail}");
        // Na goedkeuring: uploadadres vragen, bestand sturen (PUT, kopregels van Shopify), dan het product.
        let (upload, uploaded) = server(vec![String::new()]);
        let staged = format!(r#"{{"data":{{"stagedUploadsCreate":{{"stagedTargets":[{{"url":"{upload}/put/jas","resourceUrl":"{upload}/files/jas.jpg","parameters":[{{"name":"content_type","value":"image/jpeg"}},{{"name":"acl","value":"private"}}]}}],"userErrors":[]}}}}}}"#);
        let created = r#"{"data":{"productCreate":{"product":{"id":"gid://shopify/Product/9","legacyResourceId":"9","title":"Jas","variants":{"nodes":[]}},"userErrors":[]}}}"#;
        let (base, seen) = server(vec![staged.clone(), created.into()]);
        let make = |app: &str| -> Result<Box<dyn Performer>, String> {
            assert_eq!(app, APP);
            Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() }))
        };
        assert!(crate::approvals::to_execute(&conn).unwrap().is_empty(), "zonder goedkeuring gaat er niets naar Shopify");
        let ap = crate::approvals::decide(&conn, &p, a.approval_id, true, "test").unwrap();
        assert!(apps::execute(&conn, &p, &ap, &make).unwrap());
        let done = apps::get_action(&conn, a.id).unwrap();
        assert_eq!(done.status, "gedaan", "{:?}", done.error);
        let put = uploaded.lock().unwrap()[0].clone();
        let lower = put.to_ascii_lowercase();
        assert!(put.starts_with("PUT /put/jas") && lower.contains("acl: private") && lower.contains("content_type: image/jpeg") && put.ends_with("JPGDATA"), "{put}");
        assert!(!lower.contains("x-shopify-access-token"), "de winkelsleutel gaat niet mee naar het uploadadres");
        let reqs = seen.lock().unwrap().clone();
        assert!(reqs[0].contains("stagedUploadsCreate") && reqs[0].contains("\"httpMethod\":\"PUT\"") && reqs[0].contains("\"resource\":\"IMAGE\"") && reqs[0].contains("jas.jpg"), "{}", reqs[0]);
        assert!(reqs[1].contains("productCreate") && reqs[1].contains("/files/jas.jpg") && reqs[1].contains("https://cdn.x.nl/s.jpg") && !reqs[1].contains("vrij"), "{}", reqs[1]);
        // Upload mislukt: een eerlijke fout en geen product (er komt geen derde verzoek bij de winkel).
        let (upload, _u) = server(vec!["__500__".into()]);
        let staged = staged.replace(&staged[staged.find("http://").unwrap()..staged.find("/put/jas").unwrap()], &upload);
        let (base, seen) = server(vec![staged]);
        let err = ShopifyWriter { base, token: "t".into() }.perform(KIND, &json!({ "title": "Jas", "description": "", "price": null, "images": [pad(&vrij)], "tags": [] })).unwrap_err();
        assert!(err.contains("uploaden mislukt") && err.contains("geen product gemaakt"), "{err}");
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Shopify geeft een onveilig uploadadres: niet gebruiken.
        let bad = r#"{"data":{"stagedUploadsCreate":{"stagedTargets":[{"url":"ftp://x/put","resourceUrl":"ftp://x/f","parameters":[]}],"userErrors":[]}}}"#;
        let (base, _s) = server(vec![bad.into()]);
        assert!(ShopifyWriter { base, token: "t".into() }.perform(KIND, &json!({ "title": "Jas", "images": [pad(&vrij)] })).unwrap_err().contains("geen geldig uploadadres"));
    }

    #[test]
    fn hele_route_pas_na_goedkeuring_en_maar_een_keer() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        let a = propose_product(&conn, &p, &s, AGENT_ID, "Pet", "", "", &[], &[]).unwrap();
        let created = r#"{"data":{"productCreate":{"product":{"id":"gid://shopify/Product/9","legacyResourceId":"9","title":"Pet","variants":{"nodes":[]}},"userErrors":[]}}}"#;
        let (base, seen) = server(vec![created.into()]);
        let make = |app: &str| -> Result<Box<dyn Performer>, String> {
            assert_eq!(app, APP);
            Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() }))
        };
        // Zonder goedkeuring: niets naar Shopify.
        assert!(crate::approvals::to_execute(&conn).unwrap().is_empty());
        let ap = crate::approvals::decide(&conn, &p, a.approval_id, true, "test").unwrap();
        assert!(apps::execute(&conn, &p, &ap, &make).unwrap());
        let done = apps::get_action(&conn, a.id).unwrap();
        assert_eq!(done.status, "gedaan", "{:?}", done.error);
        assert!(done.result.unwrap().contains("concept aangemaakt"));
        assert_eq!(seen.lock().unwrap().len(), 1, "geen prijs = geen tweede verzoek");
        // Nog een ronde van de runtime: niet opnieuw.
        assert!(crate::approvals::to_execute(&conn).unwrap().iter().all(|x| x.id != a.approval_id));
    }

    #[test]
    fn zonder_schrijfrecht_een_duidelijke_melding() {
        let (base, _seen) = server(vec![r#"{"errors":[{"message":"Access denied for productCreate field. Required access: `write_products` access scope."}]}"#.into()]);
        let w = ShopifyWriter { base, token: "t".into() };
        let e = w.perform(KIND, &json!({ "title": "X", "description": "", "price": null, "images": [], "tags": [] })).unwrap_err();
        assert!(e.contains("write_products") && e.contains("Dev Dashboard"), "{e}");
        assert!(w.perform("product_verwijderen", &json!({})).is_err(), "alleen de vaste actie");
    }

    #[test]
    fn b517_zonder_schrijfrecht_wacht_het_en_gaat_vanzelf_door_als_het_recht_er_is() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        // De laatste controle zei: alleen lezen.
        crate::winkelrechten::store(&conn, "shopify", Ok(&["read_products".to_string(), "read_orders".to_string()])).unwrap();
        let a = propose_product(&conn, &p, &s, AGENT_ID, "TEST Pet", "", "", &[], &[]).unwrap();
        let geen_winkel = |_: &str| -> Result<Box<dyn Performer>, String> { panic!("zonder recht gaat er niets naar Shopify") };
        let ap = crate::approvals::decide(&conn, &p, a.approval_id, true, "test").unwrap();
        assert!(apps::execute(&conn, &p, &ap, &geen_winkel).unwrap());
        let wacht = apps::get_action(&conn, a.id).unwrap();
        assert_eq!(wacht.status, apps::WACHT_OP_RECHT);
        assert!(wacht.error.as_deref().unwrap_or("").contains("write_products"));
        assert_eq!(crate::tasks::get(&conn, wacht.task_id).unwrap().status, crate::tasks::GEBLOKKEERD);
        assert!(crate::approvals::to_execute(&conn).unwrap().iter().all(|x| x.id != a.approval_id), "de goedkeuring is gebruikt; niet nog eens");
        // Geen nieuwe controle: niets proberen.
        assert_eq!(apps::resume_waiting(&conn, &p, &geen_winkel).unwrap(), 0);
        // De gebruiker zet het recht aan; een nieuwe controle (na het wachten) ziet het.
        conn.execute("UPDATE app_actions SET updated_at = '2000-01-01 00:00:00' WHERE id = ?1", [a.id]).unwrap();
        crate::winkelrechten::store(&conn, "shopify", Ok(&["write_products".to_string(), "read_orders".to_string()])).unwrap();
        let created = r#"{"data":{"productCreate":{"product":{"id":"gid://shopify/Product/9","legacyResourceId":"9","title":"TEST Pet","variants":{"nodes":[]}},"userErrors":[]}}}"#;
        let (base, seen) = server(vec![created.into()]);
        let make = |_: &str| -> Result<Box<dyn Performer>, String> { Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() })) };
        assert_eq!(apps::resume_waiting(&conn, &p, &make).unwrap(), 1);
        assert_eq!(apps::get_action(&conn, a.id).unwrap().status, "gedaan");
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert_eq!(apps::resume_waiting(&conn, &p, &make).unwrap(), 0, "maar één keer");
    }

    #[test]
    fn b517_prijs_in_de_munteenheid_van_de_winkel_zonder_omrekenen() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        let eur = propose_product(&conn, &p, &s, AGENT_ID, "TEST A", "", "49,95", &[], &[]).unwrap();
        assert!(crate::approvals::get(&conn, eur.approval_id).unwrap().detail.contains("€ 49,95"));
        conn.execute("INSERT OR REPLACE INTO shopify_sync (id, currency) VALUES (1, 'USD')", []).unwrap();
        let usd = propose_product(&conn, &p, &s, AGENT_ID, "TEST B", "", "49,95", &[], &[]).unwrap();
        let detail = crate::approvals::get(&conn, usd.approval_id).unwrap().detail;
        assert!(detail.contains("49.95 USD") && detail.contains("rekent niet om") && !detail.contains('€'), "{detail}");
    }

    #[test]
    fn b517_shopify_weigert_om_rechten_dan_wachten_in_plaats_van_mislukt() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        let a = propose_product(&conn, &p, &s, AGENT_ID, "TEST Sjaal", "", "", &[], &[]).unwrap();
        let (base, _seen) = server(vec![r#"{"errors":[{"message":"Access denied for productCreate field. Required access: `write_products` access scope."}]}"#.into()]);
        let make = |_: &str| -> Result<Box<dyn Performer>, String> { Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() })) };
        let ap = crate::approvals::decide(&conn, &p, a.approval_id, true, "test").unwrap();
        assert!(apps::execute(&conn, &p, &ap, &make).unwrap());
        assert_eq!(apps::get_action(&conn, a.id).unwrap().status, apps::WACHT_OP_RECHT);
    }

    // --- B204: prijs, voorraad, publiceren ---

    fn variant(price: &str) -> String {
        format!(r#"{{"data":{{"productVariant":{{"id":"gid://shopify/ProductVariant/11","price":"{price}","product":{{"id":"gid://shopify/Product/1"}}}}}}}}"#)
    }
    fn levels(qs: &[(&str, i64)]) -> String {
        let nodes: Vec<String> = qs.iter().map(|(loc, q)| format!(r#"{{"location":{{"id":"gid://shopify/Location/{loc}","name":"Magazijn {loc}"}},"quantities":[{{"name":"available","quantity":{q}}}]}}"#)).collect();
        format!(r#"{{"data":{{"inventoryItem":{{"id":"gid://shopify/InventoryItem/111","tracked":true,"inventoryLevels":{{"nodes":[{}]}}}}}}}}"#, nodes.join(","))
    }
    const OK_BULK: &str = r#"{"data":{"productVariantsBulkUpdate":{"userErrors":[]}}}"#;
    const OK_SET: &str = r#"{"data":{"inventorySetQuantities":{"inventoryAdjustmentGroup":{"id":"gid://shopify/InventoryAdjustmentGroup/1"},"userErrors":[]}}}"#;

    fn price_payload() -> Value {
        json!({ "variant_id": "gid://shopify/ProductVariant/11", "product_id": "gid://shopify/Product/1", "name": "Bamboe telefoonhoes", "old_price": "24.95", "new_price": "26.95" })
    }
    fn stock_payload() -> Value {
        json!({ "inventory_item_id": "gid://shopify/InventoryItem/111", "name": "Bamboe telefoonhoes", "old": 3, "new": 8, "key": "shopify.voorraad:111:3:8" })
    }

    #[test]
    fn prijs_wordt_gecontroleerd_voor_en_na() {
        let (base, seen) = server(vec![variant("24.95"), OK_BULK.into(), variant("26.95")]);
        let w = ShopifyWriter { base, token: "t".into() };
        let out = w.perform(KIND_PRIJS, &price_payload()).unwrap();
        assert!(out.contains("gecontroleerd") && out.contains("€ 24,95 → € 26,95"), "{out}");
        let reqs = seen.lock().unwrap();
        assert_eq!(reqs.len(), 3);
        assert!(reqs[1].contains("productVariantsBulkUpdate") && reqs[1].contains("26.95"));
    }

    #[test]
    fn prijs_intussen_veranderd_dan_niets_aanpassen() {
        let (base, seen) = server(vec![variant("22.00")]);
        let w = ShopifyWriter { base, token: "t".into() };
        let e = w.perform(KIND_PRIJS, &price_payload()).unwrap_err();
        assert!(e.contains("intussen") && e.contains("niets aangepast"), "{e}");
        assert_eq!(seen.lock().unwrap().len(), 1, "geen schrijfverzoek");
    }

    #[test]
    fn controle_achteraf_klopt_niet_dan_onzeker() {
        let (base, _seen) = server(vec![variant("24.95"), OK_BULK.into(), variant("24.95")]);
        let w = ShopifyWriter { base, token: "t".into() };
        let e = w.perform(KIND_PRIJS, &price_payload()).unwrap_err();
        assert!(e.starts_with(apps::ONZEKER), "{e}");
    }

    #[test]
    fn voorraad_met_idempotentiesleutel_en_oud_aantal() {
        let (base, seen) = server(vec![levels(&[("1", 3)]), OK_SET.into(), levels(&[("1", 8)])]);
        let w = ShopifyWriter { base, token: "t".into() };
        let out = w.perform(KIND_VOORRAAD, &stock_payload()).unwrap();
        assert!(out.contains("3 → 8") && out.contains("gecontroleerd"), "{out}");
        let reqs = seen.lock().unwrap();
        let set = &reqs[1];
        assert!(set.contains("@idempotent(key: $key)") && set.contains("\"changeFromQuantity\":3") && set.contains("\"quantity\":8") && set.contains("shopify.voorraad:111:3:8"), "{set}");
    }

    #[test]
    fn voorraad_weigert_bij_twijfel() {
        // Meerdere locaties.
        let (base, seen) = server(vec![levels(&[("1", 3), ("2", 4)])]);
        let e = ShopifyWriter { base, token: "t".into() }.perform(KIND_VOORRAAD, &stock_payload()).unwrap_err();
        assert!(e.contains("2 locaties") && e.contains("Niets aangepast"), "{e}");
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Intussen verkocht.
        let (base, _) = server(vec![levels(&[("1", 2)])]);
        assert!(ShopifyWriter { base, token: "t".into() }.perform(KIND_VOORRAAD, &stock_payload()).unwrap_err().contains("nu 2, verwacht 3"));
        // Geen voorraad bijgehouden.
        let (base, _) = server(vec![r#"{"data":{"inventoryItem":{"id":"x","tracked":false,"inventoryLevels":{"nodes":[]}}}}"#.into()]);
        assert!(ShopifyWriter { base, token: "t".into() }.perform(KIND_VOORRAAD, &stock_payload()).unwrap_err().contains("geen voorraad bij"));
        // Geen schrijfrecht op voorraad.
        let (base, _) = server(vec![levels(&[("1", 3)]), r#"{"errors":[{"message":"Access denied for inventorySetQuantities field. Required access: `write_inventory` access scope."}]}"#.into()]);
        let e = ShopifyWriter { base, token: "t".into() }.perform(KIND_VOORRAAD, &stock_payload()).unwrap_err();
        assert!(e.contains("write_inventory") && e.contains("niets aangepast"), "{e}");
    }

    #[test]
    fn publiceren_en_terug() {
        let st = |s: &str| format!(r#"{{"data":{{"product":{{"id":"gid://shopify/Product/1","status":"{s}"}}}}}}"#);
        let upd = r#"{"data":{"productUpdate":{"product":{"id":"gid://shopify/Product/1","status":"ACTIVE"},"userErrors":[]}}}"#;
        let (base, seen) = server(vec![st("DRAFT"), upd.into(), st("ACTIVE")]);
        let out = ShopifyWriter { base, token: "t".into() }.perform(KIND_STATUS, &json!({ "product_id": "gid://shopify/Product/1", "name": "Hoes", "old": "DRAFT", "new": "ACTIVE" })).unwrap();
        assert!(out.contains("gepubliceerd en gecontroleerd"), "{out}");
        assert!(seen.lock().unwrap()[1].contains("\"status\":\"ACTIVE\""));
        let (base, _) = server(vec![st("ARCHIVED")]);
        assert!(ShopifyWriter { base, token: "t".into() }.perform(KIND_STATUS, &json!({ "product_id": "p", "name": "Hoes", "new": "ACTIVE" })).unwrap_err().contains("gearchiveerd"));
        assert!(ShopifyWriter { base: "http://127.0.0.1:9".into(), token: "t".into() }.perform(KIND_STATUS, &json!({ "product_id": "p", "new": "ARCHIVED" })).is_err());
    }

    fn seed_variant(conn: &Connection) {
        conn.execute("INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES ('gid://shopify/Product/1', 'Bamboe telefoonhoes', 'DRAFT', 3, 1, 2495)", []).unwrap();
        conn.execute(
            "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES ('gid://shopify/ProductVariant/11', 'gid://shopify/Product/1', 'Default Title', 'HOES-1', 2495, 3, 'gid://shopify/InventoryItem/111')",
            [],
        )
        .unwrap();
    }

    /// B249 (masterdirectief, hoofdstuk 6): de hele keten "verhoog de verkoop van mijn best verkopende product"
    /// met een nagebootste AI en een nagebootste Shopify: doel → echte verkoopcijfers → voorstel → jouw
    /// akkoord → uitvoeren → teruglezen ter controle → niet nog eens.
    #[test]
    fn b249_keten_van_doel_tot_gecontroleerde_wijziging() {
        let (_d, p, conn) = setup();
        seed_variant(&conn);
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Winkel', 'EUR', '2026-11-06T08:00:00Z')", []).unwrap();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        conn.execute("INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES ('o1', 'o1', '', ?1, 'paid', 0, 12475)", [&today]).unwrap();
        conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES ('o1', 'gid://shopify/Product/1', 'Bamboe telefoonhoes', 5, 12475)", []).unwrap();
        // De AI (nagebootst) kiest drie stappen; ARNET voert ze uit.
        let step = |v: Value| json!({ "response": v.to_string(), "prompt_eval_count": 10, "eval_count": 5 }).to_string();
        let (ollama, asked) = server(vec![
            step(json!({"actie": "gereedschap", "naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}})),
            step(json!({"actie": "gereedschap", "naam": "winkel.prijs", "invoer": {"product": "HOES-1", "prijs": "26,95"}, "waarom": "best verkopend product; kleine prijsverhoging"})),
            step(json!({"actie": "klaar", "resultaat": "Prijsvoorstel voor de Bamboe telefoonhoes klaargezet; wacht op akkoord.", "bewijs": ["winkel.bestverkocht", "winkel.prijs"]})),
        ]);
        let s = Settings { shopify_shop: "mijnwinkel".into(), ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: ollama, ..Settings::default() };
        let work = crate::werk::create(&conn, &p, &crate::werk::NewWork {
            agent_id: AGENT_ID.into(), title: "Verkoop best verkopende product verhogen".into(),
            description: "Ik wil de verkoop van mijn best verkopende product verhogen".into(), required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2,
        }).unwrap();
        crate::werk::step(&conn, &p, &s, &crate::ai::Endpoints::default()).unwrap();
        let steps = crate::werk::steps(&conn, work.id).unwrap();
        // 1. Echte cijfers: het best verkopende product komt uit de bestelregels
        let best = steps.iter().find(|x| x.tool.as_deref() == Some("winkel.bestverkocht")).expect("bestverkocht gebruikt");
        assert!(best.ok && best.output.contains("1. Bamboe telefoonhoes: 5 stuks"), "{}", best.output);
        // 2. Voorstel klaargezet, nog niets in de winkel veranderd, wacht op de gebruiker
        let price = steps.iter().find(|x| x.kind == "gereedschap" && x.tool.as_deref() == Some("winkel.prijs")).unwrap_or_else(|| panic!("{steps:#?}"));
        assert!(price.ok && price.output.contains("wacht op goedkeuring") && price.output.contains("nog niets in de winkel veranderd"), "{}", price.output);
        assert_eq!(crate::werk::get(&conn, work.id).unwrap().state, crate::werk::COMPLETED);
        assert_eq!(asked.lock().unwrap().len(), 3, "drie AI-stappen, geen extra aanroepen");
        assert!(crate::approvals::to_execute(&conn).unwrap().is_empty(), "zonder akkoord gebeurt er niets");
        // 3. De gebruiker keurt goed; ARNET voert uit en leest terug ter controle
        let waiting = crate::approvals::list(&conn, Some(crate::approvals::WACHT), 10).unwrap();
        assert_eq!(waiting.len(), 1);
        crate::approvals::decide(&conn, &p, waiting[0].id, true, "gebruiker").unwrap();
        let (base, shop) = server(vec![variant("24.95"), OK_BULK.into(), variant("26.95")]);
        let make = |_: &str| -> Result<Box<dyn Performer>, String> { Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() })) };
        let todo = crate::approvals::to_execute(&conn).unwrap();
        assert_eq!(todo.len(), 1);
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        let action = apps::actions(&conn, 10).unwrap().into_iter().find(|a| a.kind == KIND_PRIJS).unwrap();
        assert_eq!(action.status, "gedaan", "{:?}", action.error);
        assert!(action.result.unwrap().contains("aangepast en gecontroleerd in Shopify: € 24,95 → € 26,95"));
        assert_eq!(shop.lock().unwrap().len(), 3, "lezen, wijzigen, teruglezen");
        // 4. Niet nog eens, en alles staat in het logboek
        assert!(crate::approvals::to_execute(&conn).unwrap().is_empty());
        let log = crate::store::read_log(&p, 50).unwrap();
        assert!(log.iter().any(|e| e.action == "Werkstroom afgerond"), "{log:#?}");
    }

    #[test]
    fn product_met_meerdere_varianten_publiceren_op_naam() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        seed_variant(&conn);
        conn.execute("INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES ('gid://shopify/ProductVariant/12', 'gid://shopify/Product/1', 'Groen', 'HOES-2', 2495, 1, 'gid://shopify/InventoryItem/112')", []).unwrap();
        assert!(find_variant(&conn, "telefoonhoes").unwrap_err().starts_with("Meerdere"), "prijs/voorraad: kies de variant");
        let r = propose_status(&conn, &p, &s, AGENT_ID, "telefoonhoes", true).unwrap();
        assert_eq!(r.action.payload["product_id"], "gid://shopify/Product/1");
    }

    #[test]
    fn onbekende_oude_prijs_wordt_niet_als_veranderd_geweigerd() {
        let (base, _) = server(vec![variant("24.95"), OK_BULK.into(), variant("26.95")]);
        let mut pl = price_payload();
        pl["old_price"] = Value::Null;
        assert!(ShopifyWriter { base, token: "t".into() }.perform(KIND_PRIJS, &pl).unwrap().contains("gecontroleerd"));
    }

    #[test]
    fn product_zoeken_op_sku_of_naam() {
        let (_d, _p, conn) = setup();
        assert!(find_variant(&conn, "hoes").unwrap_err().contains("synchroniseer"));
        seed_variant(&conn);
        assert_eq!(find_variant(&conn, "hoes-1").unwrap().name(), "Bamboe telefoonhoes");
        assert_eq!(find_variant(&conn, "telefoon").unwrap().id, "gid://shopify/ProductVariant/11");
        assert!(find_variant(&conn, "fiets").unwrap_err().contains("Geen product"));
    }

    #[test]
    fn zonder_routine_wacht_het_en_er_gaat_niets_naar_shopify() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        seed_variant(&conn);
        let r = propose_price(&conn, &p, &s, AGENT_ID, "HOES-1", "26,95").unwrap();
        assert!(r.waits_because.unwrap().contains("autonomie"));
        assert_eq!(crate::approvals::get(&conn, r.action.approval_id).unwrap().status, crate::approvals::WACHT);
        assert!(crate::approvals::to_execute(&conn).unwrap().is_empty(), "niets uit te voeren zonder jouw akkoord");
        assert!(propose_price(&conn, &p, &s, AGENT_ID, "HOES-1", "24,95").unwrap_err().contains("kost al"));
        assert!(propose_stock(&conn, &p, &s, AGENT_ID, "HOES-1", 3).unwrap_err().contains("al 3"));
        assert!(propose_status(&conn, &p, &s, AGENT_ID, "HOES-1", false).unwrap_err().contains("al een concept"));
    }

    /// B351: de proefwijziging met de echte uitvoercode tegen een nagebootste Shopify: +1 goedkeuren, uitvoeren en
    /// teruglezen (C, E, H), daarna terugzetten (T), ook al staat lokaal nog het oude aantal.
    #[test]
    fn b351_proefwijziging_van_goedkeuren_tot_teruggezet() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        seed_variant(&conn);
        let up = crate::proef::start(&conn, &p, &s, "HOES-1").unwrap();
        assert!(up.waits_because.is_some());
        crate::approvals::decide(&conn, &p, up.action.approval_id, true, "gebruiker").unwrap();
        let (base, seen) = server(vec![levels(&[("1", 3)]), OK_SET.into(), levels(&[("1", 4)]), levels(&[("1", 4)]), OK_SET.into(), levels(&[("1", 3)])]);
        let make = |_: &str| -> Result<Box<dyn Performer>, String> { Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() })) };
        let todo = crate::approvals::to_execute(&conn).unwrap();
        assert_eq!(todo.len(), 1);
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        let st = crate::proef::status(&conn).unwrap();
        assert_eq!(st.checks.iter().map(|c| c.state.as_str()).collect::<Vec<_>>(), vec!["ja", "ja", "ja", "nog niet", "nog niet"], "{:?}", st.up);
        assert!(st.evidence.contains("3 → 4") && st.evidence.contains("gecontroleerd in Shopify"), "{}", st.evidence);
        let back = crate::proef::revert(&conn, &p, &s).unwrap();
        crate::approvals::decide(&conn, &p, back.action.approval_id, true, "gebruiker").unwrap();
        let todo = crate::approvals::to_execute(&conn).unwrap();
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        let st = crate::proef::status(&conn).unwrap();
        assert!(st.checks.iter().filter(|c| c.code != "D").all(|c| c.state == "ja"), "{:?} {:?}", st.checks, st.back);
        let reqs = seen.lock().unwrap();
        assert_eq!(reqs.len(), 6);
        assert!(reqs[4].contains("changeFromQuantity") && reqs[4].contains(":4"), "terugzetten verwacht 4 als huidige stand: {}", reqs[4]);
    }

    #[test]
    fn routine_voorraad_gaat_zelf_door_gecontroleerd_en_maar_een_keer() {
        let (_d, p, conn) = setup();
        let s = Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() };
        seed_variant(&conn);
        crate::bedrijfsacties::tests::grant(&conn, &p, AGENT_ID, 3);
        crate::bedrijfsacties::tests::enable(&conn, &p, AGENT_ID, crate::bedrijfsacties::VOORRAAD);
        let r = propose_stock(&conn, &p, &s, AGENT_ID, "HOES-1", 8).unwrap();
        assert!(r.waits_because.is_none());
        let (base, seen) = server(vec![levels(&[("1", 3)]), OK_SET.into(), levels(&[("1", 8)])]);
        let make = |_: &str| -> Result<Box<dyn Performer>, String> { Ok(Box::new(ShopifyWriter { base: base.clone(), token: "t".into() })) };
        let todo = crate::approvals::to_execute(&conn).unwrap();
        assert_eq!(todo.len(), 1, "routine: zonder kaart klaar om uit te voeren");
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        let done = apps::get_action(&conn, r.action.id).unwrap();
        assert_eq!(done.status, "gedaan", "{:?}", done.error);
        assert!(done.result.unwrap().contains("gecontroleerd"));
        assert_eq!(seen.lock().unwrap().len(), 3);
        // Nog een ronde: niets opnieuw; dezelfde wijziging kan niet nog eens worden klaargezet.
        assert!(crate::approvals::to_execute(&conn).unwrap().is_empty());
        assert!(propose_stock(&conn, &p, &s, AGENT_ID, "HOES-1", 8).unwrap_err().contains("niets dubbel"));
        // Te grote sprong: wacht op de gebruiker.
        assert!(propose_stock(&conn, &p, &s, AGENT_ID, "HOES-1", 500).unwrap().waits_because.unwrap().contains("grens"));
    }
}
