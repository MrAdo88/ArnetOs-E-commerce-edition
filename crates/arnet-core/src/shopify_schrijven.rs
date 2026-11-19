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
const PRICE: &str = "mutation ArnetProductPrice($productId: ID!, $variants: [ProductVariantsBulkInput!]!) { \
productVariantsBulkUpdate(productId: $productId, variants: $variants) { userErrors { field message } } }";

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
    if let Some(bad) = images.iter().find(|u| !u.starts_with("https://") || u.len() > 2000 || u.chars().any(char::is_whitespace)) {
        return Err(format!("Foto's: alleen volledige https-adressen ({bad})"));
    }
    let tags: Vec<String> = tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).take(MAX_TAGS).collect();
    if tags.iter().any(|t| t.chars().count() > 255) {
        return Err("Labels: hooguit 255 tekens per label".into());
    }
    let price_text = cents.map(|c| format!("{}.{:02}", c / 100, c % 100));
    let payload = json!({ "title": title, "description": description.trim(), "price": price_text, "images": images, "tags": tags });
    let detail = format!(
        "Als CONCEPT in Shopify (niet zichtbaar voor klanten): {title} · prijs {} · {} foto('s){}",
        price_text.as_deref().map(|p| format!("€ {}", p.replace('.', ","))).unwrap_or_else(|| "nog niet ingevuld".into()),
        images.len(),
        if tags.is_empty() { String::new() } else { format!(" · labels: {}", tags.join(", ")) }
    );
    apps::propose(conn, paths, agent_id, APP, KIND, &format!("Product als concept in Shopify: {title}"), &detail, &payload, None)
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
        let resp: Value = crate::http::agent(Duration::from_secs(30))
            .post(&format!("{}/admin/api/{}/graphql.json", self.base, shopify::API_VERSION))
            .set("X-Shopify-Access-Token", &self.token)
            .send_json(json!({ "query": query, "variables": variables }))
            .map_err(|e| match e {
                ureq::Error::Transport(t) => format!("Shopify is niet bereikbaar (time-out of geen internet: {t})"),
                ureq::Error::Status(code, _) => format!("Shopify gaf foutcode {code}"),
            })?
            .into_json()
            .map_err(|_| "Shopify gaf een onverwacht antwoord")?;
        if let Some(errors) = resp["errors"].as_array().filter(|e| !e.is_empty()) {
            let msg = errors[0]["message"].as_str().unwrap_or("onbekende fout");
            if msg.contains("Access denied") || msg.contains("write_products") {
                return Err("Shopify: geen toegang om producten te maken. Geef de Shopify-app ook het recht write_products (Shopify Dev Dashboard → je app → Configuratie → Admin API-rechten) en probeer opnieuw".into());
            }
            return Err(format!("Shopify: {msg}"));
        }
        Ok(resp["data"].clone())
    }

    fn create(&self, p: &Value) -> Result<String, String> {
        let media: Vec<Value> = p["images"].as_array().cloned().unwrap_or_default().iter().filter_map(|u| u.as_str()).map(|u| json!({ "originalSource": u, "mediaContentType": "IMAGE" })).collect();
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
        Ok(format!("concept aangemaakt in Shopify: {} (niet zichtbaar voor klanten){note}{link}", p["title"].as_str().unwrap_or("")))
    }
}

impl Performer for ShopifyWriter {
    fn perform(&self, kind: &str, payload: &Value) -> Result<String, String> {
        match kind {
            KIND => self.create(payload),
            other => Err(format!("Onbekende Shopify-actie: {other}")),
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
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len());
            }
        });
        (base, seen)
    }

    #[test]
    fn maakt_een_concept_en_zet_de_prijs() {
        let created = r#"{"data":{"productCreate":{"product":{"id":"gid://shopify/Product/7","legacyResourceId":"7","title":"Zomershirt","variants":{"nodes":[{"id":"gid://shopify/ProductVariant/70"}]}},"userErrors":[]}}}"#;
        let priced = r#"{"data":{"productVariantsBulkUpdate":{"userErrors":[]}}}"#;
        let (base, seen) = server(vec![created.into(), priced.into()]);
        let w = ShopifyWriter { base: base.clone(), token: "t".into() };
        let out = w.perform(KIND, &json!({ "title": "Zomershirt", "description": "Katoen", "price": "19.95", "images": ["https://cdn.x.nl/s.jpg"], "tags": ["zomer"] })).unwrap();
        assert!(out.contains("concept aangemaakt") && out.contains("niet zichtbaar voor klanten") && out.ends_with(&format!("{base}/admin/products/7")), "{out}");
        let reqs = seen.lock().unwrap();
        let first = reqs[0].to_ascii_lowercase();
        assert!(first.contains("\"status\":\"draft\"") && first.contains("productcreate") && first.contains("x-shopify-access-token: t"), "{first}");
        assert!(reqs[1].contains("productVariantsBulkUpdate") && reqs[1].contains("19.95"));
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
}
