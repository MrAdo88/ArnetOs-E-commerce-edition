//! bol.com Retailer API (B205): aanbiedingen lezen en prijs/voorraad aanpassen via de Business Action
//! Orchestrator (`bedrijfsacties`). Offer API v11: wijzigingen zijn synchroon (geen process-status meer),
//! dus ARNET leest na elke wijziging de aanbieding terug ter controle.
//!
//! - Inloggen: Client ID + Client secret (Seller Dashboard → API-instellingen), beide in de keyring.
//!   Token via https://login.bol.com/token (client_credentials, ±5 minuten geldig, in het geheugen bewaard).
//! - Lezen: GET /retailer/offers (per 50, met cursor) → momentopname in `bol_offers`.
//! - Schrijven: PATCH /retailer/offers/{id} met alleen `pricing` of alleen `stock`. Staffelprijzen (meer dan één
//!   bundelprijs) past ARNET niet aan: een PATCH vervangt de hele lijst en zou de staffels wissen.
//! - Prijs alleen tussen € 1 en € 9.999 (regel van bol). Verwijderen en nieuwe aanbiedingen: niet.

use crate::apps::{self, Performer};
use crate::bedrijfsacties::{self, Change, Proposed};
use crate::db::Cents;
use crate::store::{now, Paths};
use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const APP: &str = "bol";
pub const KIND_PRIJS: &str = "prijs";
pub const KIND_VOORRAAD: &str = "voorraad";
pub const LOGIN: &str = "https://login.bol.com";
pub const API: &str = "https://api.bol.com";
const MEDIA: &str = "application/vnd.retailer.v11+json";
pub const ID_SECRET: &str = "bol_client_id";
pub const SECRET: &str = "bol_client_secret";

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

fn euro(c: Cents) -> String {
    format!("€ {},{:02}", c / 100, c % 100)
}

/// Bedrag van bol (getal, bijv. 12.99) → centen.
fn cents(v: &Value) -> Option<Cents> {
    v.as_f64().map(|f| (f * 100.0).round() as Cents)
}

/// Procent-codering voor een cursor in de URL (alleen letters, cijfers en -_.~ blijven staan).
fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

static TOKEN: Mutex<Option<(String, String, Instant)>> = Mutex::new(None);

fn http_err(what: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) => format!("{what}: bol.com weigert de inlog (Client ID of secret klopt niet)"),
        ureq::Error::Status(403, _) => format!("{what}: bol.com geeft geen toegang (rechten van je API-sleutel in het Seller Dashboard)"),
        ureq::Error::Status(429, r) => format!("{what}: te veel verzoeken bij bol.com; probeer over {} seconden opnieuw", r.header("Retry-After").unwrap_or("60")),
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let detail = body["violations"][0]["reason"].as_str().or(body["detail"].as_str()).unwrap_or("onbekende fout");
            format!("{what}: bol.com gaf foutcode {code} ({detail})")
        }
        ureq::Error::Transport(t) => format!("{what}: bol.com is niet bereikbaar (time-out of geen internet: {t})"),
    }
}

/// Toegangssleutel (gecached tot 30 s voor het verlopen).
pub fn token(login: &str, id: &str, secret: &str) -> Result<String, String> {
    if let Some((cid, tok, until)) = TOKEN.lock().map_err(|_| "Interne fout")?.as_ref() {
        if cid == id && Instant::now() < *until {
            return Ok(tok.clone());
        }
    }
    use base64::Engine;
    let basic = base64::engine::general_purpose::STANDARD.encode(format!("{id}:{secret}"));
    let resp: Value = crate::http::agent(Duration::from_secs(20))
        .post(&format!("{login}/token"))
        .set("Authorization", &format!("Basic {basic}"))
        .set("Accept", "application/json")
        .send_form(&[("grant_type", "client_credentials")])
        .map_err(|e| http_err("Inloggen bij bol.com lukt niet", e))?
        .into_json()
        .map_err(|_| "bol.com gaf een onverwacht antwoord bij het inloggen")?;
    let tok = resp["access_token"].as_str().ok_or("bol.com gaf geen toegangssleutel terug")?.to_string();
    let secs = resp["expires_in"].as_u64().unwrap_or(299).saturating_sub(30).max(10);
    *TOKEN.lock().map_err(|_| "Interne fout")? = Some((id.to_string(), tok.clone(), Instant::now() + Duration::from_secs(secs)));
    Ok(tok)
}

pub fn is_configured() -> bool {
    matches!(crate::secrets::get(ID_SECRET), Ok(Some(_))) && matches!(crate::secrets::get(SECRET), Ok(Some(_)))
}

pub struct Bol {
    pub api: String,
    pub token: String,
}

/// Klant met de sleutels uit de keyring.
pub fn client() -> Result<Bol, String> {
    client_at(LOGIN, API)
}

pub fn client_at(login: &str, api: &str) -> Result<Bol, String> {
    let id = crate::secrets::get(ID_SECRET)?.ok_or("Vul eerst je bol.com Client ID in (Instellingen → Webshop → bol.com)")?;
    let secret = crate::secrets::get(SECRET)?.ok_or("Vul eerst je bol.com Client secret in (Instellingen → Webshop → bol.com)")?;
    Ok(Bol { api: api.to_string(), token: token(login, &id, &secret)? })
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Offer {
    pub offer_id: String,
    pub ean: String,
    pub reference: String,
    /// Prijs per stuk (eerste bundelprijs); None als er geen prijs is.
    pub price_cents: Option<Cents>,
    /// Meer dan één bundelprijs (staffel): ARNET past de prijs dan niet aan.
    pub tiered: bool,
    pub stock: Option<i64>,
    pub corrected_stock: Option<i64>,
    pub on_hold: bool,
}

fn offer_from(v: &Value) -> Offer {
    let prices = v["pricing"]["bundlePrices"].as_array().cloned().unwrap_or_default();
    Offer {
        offer_id: v["offerId"].as_str().unwrap_or_default().to_string(),
        ean: v["ean"].as_str().unwrap_or_default().to_string(),
        reference: v["reference"].as_str().unwrap_or_default().to_string(),
        price_cents: prices.iter().find(|p| p["quantity"].as_i64() == Some(1)).and_then(|p| cents(&p["unitPrice"])),
        tiered: prices.len() > 1,
        stock: v["stock"]["amount"].as_i64(),
        corrected_stock: v["stock"]["correctedStock"].as_i64(),
        on_hold: v["onHoldByRetailer"].as_bool().unwrap_or(false),
    }
}

impl Bol {
    fn get(&self, path: &str) -> Result<Value, String> {
        crate::http::agent(Duration::from_secs(30))
            .get(&format!("{}{path}", self.api))
            .set("Authorization", &format!("Bearer {}", self.token))
            .set("Accept", MEDIA)
            .call()
            .map_err(|e| http_err("Ophalen bij bol.com lukt niet", e))?
            .into_json()
            .map_err(|_| "bol.com gaf een onverwacht antwoord".to_string())
    }

    fn patch(&self, offer: &str, body: Value) -> Result<(), String> {
        crate::http::agent(Duration::from_secs(30))
            .request("PATCH", &format!("{}/retailer/offers/{offer}", self.api))
            .set("Authorization", &format!("Bearer {}", self.token))
            .set("Accept", MEDIA)
            .set("Content-Type", MEDIA)
            .send_string(&body.to_string())
            .map_err(|e| http_err("Aanpassen bij bol.com lukt niet", e))?;
        Ok(())
    }

    pub fn offer(&self, id: &str) -> Result<Offer, String> {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err("Ongeldig aanbiedings-ID".into());
        }
        let v = self.get(&format!("/retailer/offers/{id}")).map_err(|e| if e.contains("404") { "Deze aanbieding bestaat niet (meer) bij bol.com; niets aangepast".into() } else { e })?;
        Ok(offer_from(&v))
    }

    /// Alle aanbiedingen (per 50, hooguit 200 pagina's).
    pub fn offers(&self) -> Result<Vec<Offer>, String> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..200 {
            let path = match &cursor {
                Some(c) => format!("/retailer/offers?page-size=50&cursor={}", encode(c)),
                None => "/retailer/offers?page-size=50".to_string(),
            };
            let v = self.get(&path)?;
            out.extend(v["offers"].as_array().into_iter().flatten().map(offer_from));
            match v["page"]["nextCursor"].as_str() {
                Some(c) if !c.is_empty() => cursor = Some(c.to_string()),
                _ => return Ok(out),
            }
        }
        Ok(out)
    }
}

impl Bol {
    /// Bestellingen (Orders API v10, alle statussen en verzendwijzen; bol.com toont afgehandelde regels 48 uur).
    pub fn orders(&self) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        for page in 1..=20 {
            let v: Value = crate::http::agent(Duration::from_secs(30))
                .get(&format!("{}/retailer/orders?status=ALL&fulfilment-method=ALL&page={page}", self.api))
                .set("Authorization", &format!("Bearer {}", self.token))
                .set("Accept", "application/vnd.retailer.v10+json")
                .call()
                .map_err(|e| http_err("Bestellingen ophalen bij bol.com lukt niet", e))?
                .into_json()
                .map_err(|_| "bol.com gaf een onverwacht antwoord bij de bestellingen".to_string())?;
            let list = v["orders"].as_array().cloned().unwrap_or_default();
            let n = list.len();
            out.extend(list);
            if n < 50 {
                break;
            }
        }
        Ok(out)
    }
}

/// Leest alle aanbiedingen en bewaart een momentopname. Schrijft niets naar bol.com.
pub fn sync(conn: &Connection, bol: &Bol) -> Result<usize, String> {
    let offers = bol.offers()?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM bol_offers", []).map_err(err)?;
    for o in &offers {
        tx.execute(
            "INSERT OR REPLACE INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![o.offer_id, o.ean, o.reference, o.price_cents, o.tiered, o.stock, o.corrected_stock, o.on_hold],
        )
        .map_err(err)?;
    }
    tx.execute(
        "INSERT INTO bol_sync (id, last_sync, last_error) VALUES (1, ?1, NULL) ON CONFLICT(id) DO UPDATE SET last_sync = ?1, last_error = NULL",
        [now()],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(offers.len())
}

pub fn offers(conn: &Connection) -> Result<Vec<Offer>, String> {
    let mut stmt = conn
        .prepare("SELECT offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold FROM bol_offers ORDER BY reference, ean")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok(Offer { offer_id: r.get(0)?, ean: r.get(1)?, reference: r.get(2)?, price_cents: r.get(3)?, tiered: r.get(4)?, stock: r.get(5)?, corrected_stock: r.get(6)?, on_hold: r.get(7)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Aanbieding op ID, EAN of eigen referentie (bijv. je SKU).
pub fn find(conn: &Connection, what: &str) -> Result<Offer, String> {
    let w = what.trim();
    if w.is_empty() {
        return Err("Welke aanbieding? Geef het EAN, je referentie of het aanbiedings-ID".into());
    }
    let all = offers(conn)?;
    if all.is_empty() {
        return Err("Nog geen bol.com-aanbiedingen gelezen; klik eerst op bol.com → Nu ophalen".into());
    }
    let hits: Vec<&Offer> = all.iter().filter(|o| o.offer_id == w || o.ean == w || (!o.reference.is_empty() && o.reference.eq_ignore_ascii_case(w))).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(format!("Geen bol.com-aanbieding gevonden voor \"{w}\" (gebruik EAN, referentie of aanbiedings-ID)")),
        _ => Err(format!("Meerdere bol.com-aanbiedingen passen bij \"{w}\"; gebruik het aanbiedings-ID")),
    }
}

fn label(o: &Offer) -> String {
    if o.reference.is_empty() { format!("EAN {}", o.ean) } else { format!("{} (EAN {})", o.reference, o.ean) }
}

pub fn propose_price(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, price: &str) -> Result<Proposed, String> {
    let o = find(conn, what)?;
    if o.tiered {
        return Err(format!("{} heeft staffelprijzen; die past ARNET niet aan (pas ze zelf aan in het Seller Dashboard)", label(&o)));
    }
    let new = crate::shopify_schrijven::parse_price(price)?.ok_or("Nieuwe prijs: bijvoorbeeld 12,95")?;
    if !(100..=999_900).contains(&new) {
        return Err("bol.com accepteert een prijs van € 1 tot € 9.999".into());
    }
    if o.price_cents == Some(new) {
        return Err(format!("{} kost al {}", label(&o), euro(new)));
    }
    let title = format!("bol.com prijs {}: {} → {}", label(&o), o.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new));
    let payload = json!({ "offer_id": o.offer_id, "name": label(&o), "old_cents": o.price_cents, "new_cents": new });
    let key = format!("{}:{}:{}", bedrijfsacties::BOL_PRIJS, o.offer_id, new);
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::BOL_PRIJS, APP, KIND_PRIJS, &title, &format!("Op bol.com, zichtbaar voor klanten. {title}"), &payload, Change::Price { old: o.price_cents, new }, &key)
}

pub fn propose_stock(conn: &Connection, paths: &Paths, agent_id: &str, what: &str, quantity: i64) -> Result<Proposed, String> {
    let o = find(conn, what)?;
    if !(0..=999).contains(&quantity) {
        return Err("bol.com-voorraad: een aantal van 0 tot 999".into());
    }
    let old = o.stock.ok_or_else(|| format!("Huidige voorraad van {} onbekend; haal eerst de aanbiedingen op", label(&o)))?;
    if old == quantity {
        return Err(format!("{} heeft al {quantity} op voorraad bij bol.com", label(&o)));
    }
    let title = format!("bol.com voorraad {}: {old} → {quantity}", label(&o));
    let payload = json!({ "offer_id": o.offer_id, "name": label(&o), "old": old, "new": quantity });
    let key = format!("{}:{}:{}:{}", bedrijfsacties::BOL_VOORRAAD, o.offer_id, old, quantity);
    bedrijfsacties::propose(conn, paths, agent_id, bedrijfsacties::BOL_VOORRAAD, APP, KIND_VOORRAAD, &title, &format!("Op bol.com. {title}"), &payload, Change::Stock { old, new: quantity }, &key)
}

impl Bol {
    fn price(&self, p: &Value) -> Result<String, String> {
        let id = p["offer_id"].as_str().ok_or("Aanbieding ontbreekt")?;
        let new = p["new_cents"].as_i64().ok_or("Nieuwe prijs ontbreekt")?;
        let expected = p["old_cents"].as_i64();
        let name = p["name"].as_str().unwrap_or(id);
        let now_o = self.offer(id)?;
        if now_o.tiered {
            return Err("Deze aanbieding heeft intussen staffelprijzen; ARNET heeft niets aangepast".into());
        }
        if now_o.price_cents == Some(new) {
            return Ok(format!("{name} kostte al {} op bol.com; niets veranderd", euro(new)));
        }
        if expected.is_some() && now_o.price_cents != expected {
            return Err(format!(
                "De prijs is intussen op bol.com veranderd (nu {}, verwacht {}); ARNET heeft niets aangepast",
                now_o.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()),
                expected.map(euro).unwrap_or_default()
            ));
        }
        self.patch(id, json!({ "pricing": { "bundlePrices": [{ "quantity": 1, "unitPrice": new as f64 / 100.0 }] } }))?;
        match self.offer(id) {
            Ok(o) if o.price_cents == Some(new) => Ok(format!("Prijs {name} aangepast en gecontroleerd op bol.com: {} → {}", expected.map(euro).unwrap_or_default(), euro(new))),
            Ok(o) => Err(format!("{}bol.com meldde geen fout, maar de prijs is nu {}; kijk in het Seller Dashboard", apps::ONZEKER, o.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in het Seller Dashboard", apps::ONZEKER)),
        }
    }

    fn stock(&self, p: &Value) -> Result<String, String> {
        let id = p["offer_id"].as_str().ok_or("Aanbieding ontbreekt")?;
        let (old, new) = (p["old"].as_i64().ok_or("Oud aantal ontbreekt")?, p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?);
        let name = p["name"].as_str().unwrap_or(id);
        let now_o = self.offer(id)?;
        if now_o.stock == Some(new) {
            return Ok(format!("{name} had al {new} op voorraad bij bol.com; niets veranderd"));
        }
        if now_o.stock != Some(old) {
            return Err(format!("De voorraad is intussen veranderd (nu {}, verwacht {old}); ARNET heeft niets aangepast", now_o.stock.map(|s| s.to_string()).unwrap_or_else(|| "onbekend".into())));
        }
        self.patch(id, json!({ "stock": { "amount": new } }))?;
        match self.offer(id) {
            Ok(o) if o.stock == Some(new) => Ok(format!("Voorraad {name} aangepast en gecontroleerd op bol.com: {old} → {new}")),
            Ok(o) => Err(format!("{}bol.com meldde geen fout, maar de voorraad is nu {}; kijk in het Seller Dashboard", apps::ONZEKER, o.stock.map(|s| s.to_string()).unwrap_or_else(|| "onbekend".into()))),
            Err(e) => Err(format!("{}de wijziging is verstuurd maar niet te controleren ({e}); kijk in het Seller Dashboard", apps::ONZEKER)),
        }
    }
}

impl Performer for Bol {
    fn perform(&self, kind: &str, payload: &Value) -> Result<String, String> {
        match kind {
            KIND_PRIJS => self.price(payload),
            KIND_VOORRAAD => self.stock(payload),
            other => Err(format!("Onbekende bol.com-actie: {other}")),
        }
    }

    fn verify(&self, kind: &str, p: &Value) -> Option<Result<String, String>> {
        match kind {
            KIND_PRIJS => Some((|| {
                let id = p["offer_id"].as_str().ok_or("Aanbieding ontbreekt")?;
                let new = p["new_cents"].as_i64().ok_or("Nieuwe prijs ontbreekt")?;
                let name = p["name"].as_str().unwrap_or(id);
                let o = self.offer(id)?;
                if o.price_cents == Some(new) {
                    Ok(format!("Nacontrole bol.com ok: prijs {name} is {}", euro(new)))
                } else {
                    Err(format!("Nacontrole bol.com: prijs {name} is nu {}, verwacht {}", o.price_cents.map(euro).unwrap_or_else(|| "onbekend".into()), euro(new)))
                }
            })()),
            KIND_VOORRAAD => Some((|| {
                let id = p["offer_id"].as_str().ok_or("Aanbieding ontbreekt")?;
                let new = p["new"].as_i64().ok_or("Nieuw aantal ontbreekt")?;
                let name = p["name"].as_str().unwrap_or(id);
                let o = self.offer(id)?;
                if o.stock == Some(new) {
                    Ok(format!("Nacontrole bol.com ok: voorraad {name} is {new}"))
                } else {
                    Err(format!("Nacontrole bol.com: voorraad {name} is nu {}, verwacht {new}", o.stock.map(|q| q.to_string()).unwrap_or_else(|| "onbekend".into())))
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
    pub offers: usize,
}

pub fn status(conn: &Connection) -> Result<Status, String> {
    use rusqlite::OptionalExtension;
    let (last_sync, last_error): (Option<String>, Option<String>) =
        conn.query_row("SELECT last_sync, last_error FROM bol_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(err)?.unwrap_or((None, None));
    Ok(Status { configured: is_configured(), last_sync, last_error, offers: offers(conn)?.len() })
}

pub fn record_error(conn: &Connection, e: &str) -> Result<(), String> {
    conn.execute("INSERT INTO bol_sync (id, last_error) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_error = ?1", [e]).map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;

    /// Nagebootste bol.com (inlog + API): vaste antwoorden (status, body), onthoudt de verzoeken.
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
                let extra = if status.starts_with("429") { "Retry-After: 7\r\n" } else { "" };
                let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Type: application/vnd.retailer.v11+json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (base, seen)
    }

    fn offer(price: f64, stock: i64) -> String {
        json!({ "offerId": "6ff736b5-cdd0-4150-8c67-78269ee986f5", "ean": "8712345678906", "reference": "HOES-1",
            "onHoldByRetailer": false, "stock": { "amount": stock, "correctedStock": stock, "managedByRetailer": false },
            "pricing": { "bundlePrices": [{ "quantity": 1, "unitPrice": price }] } })
        .to_string()
    }
    const ID: &str = "6ff736b5-cdd0-4150-8c67-78269ee986f5";

    fn bol(base: &str) -> Bol {
        Bol { api: base.to_string(), token: "tok".into() }
    }

    #[test]
    fn bestellingen_met_v10_en_alle_statussen() {
        let o = json!({ "orders": [{ "orderId": "A1", "orderPlacedDateTime": "2026-11-19T10:00:00+01:00", "orderItems": [{ "orderItemId": "I1", "ean": "871", "quantity": 1, "quantityCancelled": 0 }] }] }).to_string();
        let (base, seen) = server(vec![("200 OK", o)]);
        let list = bol(&base).orders().unwrap();
        assert_eq!(list.len(), 1, "minder dan 50: één pagina");
        let r = &seen.lock().unwrap()[0];
        assert!(r.starts_with("GET /retailer/orders?status=ALL&fulfilment-method=ALL&page=1 ") && r.to_lowercase().contains("accept: application/vnd.retailer.v10+json"), "{r}");
    }

    #[test]
    fn inloggen_met_basic_en_sleutel_wordt_bewaard() {
        let (base, seen) = server(vec![("200 OK", json!({"access_token": "jwt-1", "token_type": "Bearer", "expires_in": 299}).to_string())]);
        assert_eq!(token(&base, "test-id-inlog", "geheim").unwrap(), "jwt-1");
        assert_eq!(token(&base, "test-id-inlog", "geheim").unwrap(), "jwt-1", "tweede keer uit het geheugen");
        let reqs = seen.lock().unwrap();
        assert_eq!(reqs.len(), 1);
        assert!(reqs[0].starts_with("POST /token") && reqs[0].contains("grant_type=client_credentials"));
        use base64::Engine;
        let basic = base64::engine::general_purpose::STANDARD.encode("test-id-inlog:geheim");
        assert!(reqs[0].contains(&format!("Basic {basic}")), "{}", reqs[0]);
        // Foute sleutels: duidelijke melding.
        let (base, _) = server(vec![("401 Unauthorized", "{}".into())]);
        assert!(token(&base, "test-id-fout", "x").unwrap_err().contains("Client ID of secret klopt niet"));
    }

    #[test]
    fn alle_aanbiedingen_per_pagina_en_momentopname() {
        let p1 = json!({ "offers": [serde_json::from_str::<Value>(&offer(24.95, 3)).unwrap()], "page": { "pageSize": 50, "nextCursor": "abc+/=" } }).to_string();
        let mut second: Value = serde_json::from_str(&offer(9.5, 0)).unwrap();
        second["offerId"] = json!("b2");
        second["ean"] = json!("8712345678913");
        second["reference"] = json!("");
        second["pricing"]["bundlePrices"] = json!([{ "quantity": 1, "unitPrice": 9.5 }, { "quantity": 3, "unitPrice": 8.0 }]);
        let p2 = json!({ "offers": [second], "page": { "pageSize": 50, "nextCursor": null } }).to_string();
        let (base, seen) = server(vec![("200 OK", p1), ("200 OK", p2)]);
        let (_d, _p, conn) = setup();
        assert_eq!(sync(&conn, &bol(&base)).unwrap(), 2);
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].starts_with("GET /retailer/offers?page-size=50 ") && reqs[0].to_lowercase().contains("accept: application/vnd.retailer.v11+json"));
        assert!(reqs[1].contains("cursor=abc%2B%2F%3D"), "{}", reqs[1]);
        let o = find(&conn, "HOES-1").unwrap();
        assert_eq!((o.price_cents, o.stock, o.tiered), (Some(2495), Some(3), false));
        let t = find(&conn, "8712345678913").unwrap();
        assert!(t.tiered && t.price_cents == Some(950));
        assert!(find(&conn, "fiets").unwrap_err().contains("Geen bol.com-aanbieding"));
        assert_eq!(status(&conn).unwrap().offers, 2);
    }

    #[test]
    fn prijs_gecontroleerd_voor_en_na() {
        let (base, seen) = server(vec![("200 OK", offer(24.95, 3)), ("204 No Content", String::new()), ("200 OK", offer(26.95, 3))]);
        let out = bol(&base).perform(KIND_PRIJS, &json!({ "offer_id": ID, "name": "HOES-1", "old_cents": 2495, "new_cents": 2695 })).unwrap();
        assert!(out.contains("gecontroleerd") && out.contains("€ 24,95 → € 26,95"), "{out}");
        let reqs = seen.lock().unwrap();
        let patch = &reqs[1];
        assert!(patch.starts_with(&format!("PATCH /retailer/offers/{ID}")), "{patch}");
        assert!(patch.to_lowercase().contains("content-type: application/vnd.retailer.v11+json") && patch.contains(r#""unitPrice":26.95"#) && patch.contains(r#""quantity":1"#), "{patch}");
        assert!(!patch.contains("stock"), "alleen de prijs");
    }

    #[test]
    fn weigert_bij_twijfel_en_meldt_onzeker() {
        // Intussen veranderd: geen PATCH.
        let (base, seen) = server(vec![("200 OK", offer(22.0, 3))]);
        assert!(bol(&base).perform(KIND_PRIJS, &json!({ "offer_id": ID, "old_cents": 2495, "new_cents": 2695 })).unwrap_err().contains("intussen"));
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Voorraad: teruglezen klopt niet → onzeker.
        let (base, _) = server(vec![("200 OK", offer(24.95, 3)), ("204 No Content", String::new()), ("200 OK", offer(24.95, 3))]);
        assert!(bol(&base).perform(KIND_VOORRAAD, &json!({ "offer_id": ID, "old": 3, "new": 8 })).unwrap_err().starts_with(apps::ONZEKER));
        // Te veel verzoeken: eerlijke melding met wachttijd.
        let (base, _) = server(vec![("429 Too Many Requests", r#"{"title":"Too Many Requests","status":429}"#.into())]);
        assert!(bol(&base).perform(KIND_VOORRAAD, &json!({ "offer_id": ID, "old": 3, "new": 8 })).unwrap_err().contains("over 7 seconden"));
        // Fout van bol met reden.
        let (base, _) = server(vec![("200 OK", offer(24.95, 3)), ("400 Bad Request", r#"{"title":"Bad Request","status":400,"violations":[{"name":"stock.amount","reason":"Must be lower than 1000."}]}"#.into())]);
        assert!(bol(&base).perform(KIND_VOORRAAD, &json!({ "offer_id": ID, "old": 3, "new": 8 })).unwrap_err().contains("Must be lower than 1000"));
        // Ongeldig ID gaat nooit naar bol.
        assert!(bol("http://127.0.0.1:9").offer("../x").is_err());
    }

    #[test]
    fn voorstellen_routine_en_grenzen() {
        let (_d, p, conn) = setup();
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES (?1, '8712345678906', 'HOES-1', 2495, 0, 3, 3, 0)", [ID]).unwrap();
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES ('b2', '8712345678913', '', 950, 1, 0, 0, 0)", []).unwrap();
        assert!(propose_price(&conn, &p, "shopify", "8712345678913", "9,00").unwrap_err().contains("staffelprijzen"));
        assert!(propose_price(&conn, &p, "shopify", "HOES-1", "0,50").unwrap_err().contains("€ 1 tot € 9.999"));
        assert!(propose_stock(&conn, &p, "shopify", "HOES-1", 1000).unwrap_err().contains("0 tot 999"));
        // Zonder routine: wacht.
        let w = propose_price(&conn, &p, "shopify", "HOES-1", "26,95").unwrap();
        assert!(w.waits_because.is_some());
        // Routine voor voorraad aan: gaat zelf, en de uitvoering controleert.
        crate::bedrijfsacties::tests::grant(&conn, &p, "shopify", 3);
        crate::bedrijfsacties::tests::enable(&conn, &p, "shopify", bedrijfsacties::BOL_VOORRAAD);
        let r = propose_stock(&conn, &p, "shopify", "HOES-1", 8).unwrap();
        assert!(r.waits_because.is_none());
        let (base, _) = server(vec![("200 OK", offer(24.95, 3)), ("204 No Content", String::new()), ("200 OK", offer(24.95, 8))]);
        let make = |app: &str| -> Result<Box<dyn Performer>, String> {
            assert_eq!(app, APP);
            Ok(Box::new(bol(&base)))
        };
        let todo: Vec<_> = crate::approvals::to_execute(&conn).unwrap();
        assert_eq!(todo.len(), 1);
        assert!(apps::execute(&conn, &p, &todo[0], &make).unwrap());
        let done = apps::get_action(&conn, r.action.id).unwrap();
        assert_eq!(done.status, "gedaan", "{:?}", done.error);
        assert!(propose_stock(&conn, &p, "shopify", "HOES-1", 8).unwrap_err().contains("niets dubbel"));
    }
}
