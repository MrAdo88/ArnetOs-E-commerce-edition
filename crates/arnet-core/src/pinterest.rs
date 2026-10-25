//! Pinterest-koppeling voor de Growth Commander (fase 10.5): een pin maken met de omslagafbeelding van
//! een video en een link naar het product, via de officiële Pinterest API v5. Altijd na goedkeuring.
//!
//! - Inloggen met OAuth 2.0: browser naar Pinterest, terug naar http://localhost:8085/ op deze pc.
//!   Pinterest wil het terugkeeradres exact zo geregistreerd zien (vaste poort). Voor de sandbox wordt
//!   dezelfde code bij api-sandbox.pinterest.com ingewisseld: dat geeft een sandbox-sleutel.
//! - Rechten: borden lezen/schrijven (Pinterest vraagt boards:write ook voor een pin op een bord),
//!   pins lezen/schrijven en het account lezen. Geen advertenties, niets met geld.
//! - Een nieuwe Pinterest-app heeft eerst **Trial**-toegang: pins zijn dan alleen voor jou zichtbaar en
//!   echte pins maken kan pas met Standard-toegang. Daarom staat ARNET standaard op de **sandbox**
//!   (api-sandbox.pinterest.com): een testomgeving waar niemand de pins ziet.
//! - Een pin telt pas als geplaatst als Pinterest een ID teruggeeft én de pin daarna op te vragen is.

use base64::Engine;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

pub const AUTH_URL: &str = "https://www.pinterest.com/oauth/";
pub const API_BASE: &str = "https://api.pinterest.com";
pub const SANDBOX_BASE: &str = "https://api-sandbox.pinterest.com";
pub const SCOPES: &str = "boards:read,boards:write,pins:read,pins:write,user_accounts:read";
/// Vast terugkeeradres; registreer precies dit adres in je Pinterest-app.
pub const REDIRECT: &str = "http://localhost:8085/";
pub const REDIRECT_PORT: u16 = 8085;
pub const MAX_TITLE: usize = 100;
pub const MAX_DESCRIPTION: usize = 500;
/// Grootste afbeelding die ARNET meestuurt.
pub const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

fn agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(timeout_secs)).build()
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = body["message"].as_str().or(body["error_description"].as_str()).unwrap_or("onbekende fout").to_string();
            let lower = msg.to_lowercase();
            match code {
                401 => "De Pinterest-toegang is verlopen of ingetrokken — koppel Pinterest opnieuw".into(),
                403 if lower.contains("trial") => {
                    "Je Pinterest-app heeft alleen Trial-toegang: echte pins maken kan pas met Standard-toegang. Gebruik de testomgeving (sandbox) of vraag Standard-toegang aan.".into()
                }
                403 if lower.contains("scope") || lower.contains("permission") => "Pinterest gaf geen toestemming voor deze actie; koppel opnieuw en sta alles toe".into(),
                429 => "Te veel verzoeken aan Pinterest; probeer het later opnieuw".into(),
                404 => format!("Pinterest vond het niet (404): {msg}"),
                _ => format!("Pinterest gaf foutcode {code}: {msg}"),
            }
        }
        ureq::Error::Transport(t) => format!("Pinterest is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
    }
}

pub fn auth_url(app_id: &str, state: &str) -> String {
    let enc = crate::utm::encode;
    format!("{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}", enc(app_id), enc(REDIRECT), enc(SCOPES), enc(state))
}

fn basic(app_id: &str, secret: &str) -> String {
    format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{app_id}:{secret}")))
}

#[derive(Debug, PartialEq)]
pub struct Tokens {
    pub access: String,
    /// Bij vernieuwen soms leeg: dan blijft de oude geldig.
    pub refresh: Option<String>,
}

fn token_request(token_base: &str, app_id: &str, secret: &str, form: &[(&str, &str)]) -> Result<Tokens, String> {
    let r: Value = agent(30)
        .post(&format!("{token_base}/v5/oauth/token"))
        .set("Authorization", &basic(app_id, secret))
        .send_form(form)
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    let access = r["access_token"].as_str().ok_or("Pinterest gaf geen toegangssleutel terug")?.to_string();
    Ok(Tokens { access, refresh: r["refresh_token"].as_str().map(String::from) })
}

/// `token_base`: api.pinterest.com, of api-sandbox.pinterest.com voor een sandbox-sleutel.
pub fn exchange_code(token_base: &str, app_id: &str, secret: &str, code: &str) -> Result<Tokens, String> {
    token_request(token_base, app_id, secret, &[("grant_type", "authorization_code"), ("code", code), ("redirect_uri", REDIRECT)])
}

pub fn refresh(token_base: &str, app_id: &str, secret: &str, refresh_token: &str) -> Result<Tokens, String> {
    token_request(token_base, app_id, secret, &[("grant_type", "refresh_token"), ("refresh_token", refresh_token)])
}

fn get(url: &str, token: &str) -> Result<Value, String> {
    agent(30).get(url).set("Authorization", &format!("Bearer {token}")).call().map_err(http_error)?.into_json().map_err(|e| e.to_string())
}

pub fn username(api: &str, token: &str) -> Result<String, String> {
    Ok(get(&format!("{api}/v5/user_account"), token)?["username"].as_str().unwrap_or("Pinterest-account").to_string())
}

#[derive(Clone, Debug, Serialize, serde::Deserialize, PartialEq)]
pub struct Board {
    pub id: String,
    pub name: String,
}

pub fn boards(api: &str, token: &str) -> Result<Vec<Board>, String> {
    let v = get(&format!("{api}/v5/boards?page_size=100"), token)?;
    Ok(v["items"]
        .as_array()
        .map(|a| a.iter().filter_map(|b| Some(Board { id: b["id"].as_str()?.into(), name: b["name"].as_str().unwrap_or("").into() })).collect())
        .unwrap_or_default())
}

/// Maakt een bord (bijv. in de sandbox, waar nog geen borden zijn).
pub fn create_board(api: &str, token: &str, name: &str) -> Result<Board, String> {
    let v: Value = agent(30)
        .post(&format!("{api}/v5/boards"))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(json!({ "name": name, "privacy": "PUBLIC" }))
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(Board { id: v["id"].as_str().ok_or("Pinterest gaf geen bord-ID terug")?.into(), name: v["name"].as_str().unwrap_or(name).into() })
}

pub struct NewPin<'a> {
    pub board_id: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    pub link: &'a str,
    pub image: &'a std::path::Path,
}

pub fn validate(p: &NewPin) -> Result<(), String> {
    let t = p.title.trim();
    if t.is_empty() || t.chars().count() > MAX_TITLE {
        return Err(format!("De titel van een pin is 1 tot {MAX_TITLE} tekens"));
    }
    if p.description.chars().count() > MAX_DESCRIPTION {
        return Err(format!("De beschrijving van een pin is hooguit {MAX_DESCRIPTION} tekens"));
    }
    if !p.link.starts_with("https://") {
        return Err("De link onder de pin moet met https:// beginnen (vul de productlink in)".into());
    }
    if p.board_id.trim().is_empty() {
        return Err("Kies eerst een Pinterest-bord".into());
    }
    Ok(())
}

/// Maakt de pin; geeft het pin-ID terug.
pub fn create_pin(api: &str, token: &str, p: &NewPin) -> Result<String, String> {
    validate(p)?;
    let meta = std::fs::metadata(p.image).map_err(|_| "De afbeelding bestaat niet meer; maak de video (en omslag) opnieuw".to_string())?;
    if meta.len() == 0 || meta.len() > MAX_IMAGE_BYTES {
        return Err("De afbeelding is leeg of te groot voor Pinterest".into());
    }
    let content_type = match p.image.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => return Err("Pinterest accepteert hier alleen JPG of PNG".into()),
    };
    let data = base64::engine::general_purpose::STANDARD.encode(std::fs::read(p.image).map_err(|e| e.to_string())?);
    let v: Value = agent(120)
        .post(&format!("{api}/v5/pins"))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(json!({
            "board_id": p.board_id,
            "title": p.title.trim(),
            "description": p.description,
            "link": p.link,
            "alt_text": p.title.trim(),
            "media_source": { "source_type": "image_base64", "content_type": content_type, "data": data }
        }))
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    v["id"].as_str().map(String::from).ok_or_else(|| "Pinterest gaf geen pin-ID terug".into())
}

/// Bestaat de pin echt? `Ok(None)` als Pinterest hem niet (meer) kent.
pub fn pin_exists(api: &str, token: &str, id: &str) -> Result<bool, String> {
    match agent(30).get(&format!("{api}/v5/pins/{}", crate::utm::encode(id))).set("Authorization", &format!("Bearer {token}")).call() {
        Ok(_) => Ok(true),
        Err(ureq::Error::Status(404, _)) => Ok(false),
        Err(e) => Err(http_error(e)),
    }
}

pub fn pin_url(id: &str) -> String {
    format!("https://www.pinterest.com/pin/{id}/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn pin<'a>(img: &'a std::path::Path) -> NewPin<'a> {
        NewPin { board_id: "b1", title: "Bamboe hoes in gebruik", description: "Stevig en duurzaam.", link: "https://winkel.nl/products/hoes?utm_source=pinterest", image: img }
    }

    #[test]
    fn inloggen_adres_en_sleutels() {
        let url = auth_url("app1", "st");
        assert!(url.starts_with("https://www.pinterest.com/oauth/?client_id=app1&redirect_uri=http%3A%2F%2Flocalhost%3A8085%2F&response_type=code"));
        assert!(url.contains("scope=boards%3Aread%2Cboards%3Awrite%2Cpins%3Aread%2Cpins%3Awrite%2Cuser_accounts%3Aread"));
        let (api, seen) = server(vec![
            ("200 OK", vec![], json!({"access_token": "pina_1", "refresh_token": "pinr_1", "expires_in": 2592000}).to_string()),
            ("200 OK", vec![], json!({"access_token": "pina_2"}).to_string()),
            ("401 Unauthorized", vec![], json!({"code": 1, "message": "invalid"}).to_string()),
        ]);
        assert_eq!(exchange_code(&api, "app1", "geheim", "c1").unwrap(), Tokens { access: "pina_1".into(), refresh: Some("pinr_1".into()) });
        assert_eq!(refresh(&api, "app1", "geheim", "pinr_1").unwrap().refresh, None);
        assert!(refresh(&api, "app1", "geheim", "x").unwrap_err().contains("koppel Pinterest opnieuw"));
        let s = seen.lock().unwrap();
        assert_eq!(s[0].1, "/v5/oauth/token");
        // Basic-authenticatie met app-ID en secret, nooit in de URL
        assert!(s[0].2.to_lowercase().contains(&format!("authorization: basic {}", base64::engine::general_purpose::STANDARD.encode("app1:geheim")).to_lowercase()));
        assert!(s[0].2.contains("grant_type=authorization_code") && s[0].2.contains("redirect_uri=http%3A%2F%2Flocalhost%3A8085%2F"));
    }

    #[test]
    fn pin_maken_en_controleren() {
        let dir = tempfile::tempdir().unwrap();
        let img = dir.path().join("omslag.jpg");
        std::fs::write(&img, b"\xff\xd8jpeg").unwrap();
        let (api, seen) = server(vec![
            ("201 Created", vec![], json!({"id": "813744", "board_id": "b1"}).to_string()),
            ("200 OK", vec![], json!({"id": "813744"}).to_string()),
            ("404 Not Found", vec![], json!({"code": 50, "message": "Pin not found."}).to_string()),
            ("200 OK", vec![], json!({"items": [{"id": "b1", "name": "Producten"}, {"id": "b2", "name": "Ideeën"}]}).to_string()),
        ]);
        assert_eq!(create_pin(&api, "tok", &pin(&img)).unwrap(), "813744");
        assert!(pin_exists(&api, "tok", "813744").unwrap());
        assert!(!pin_exists(&api, "tok", "813744").unwrap());
        assert_eq!(boards(&api, "tok").unwrap()[1], Board { id: "b2".into(), name: "Ideeën".into() });
        let s = seen.lock().unwrap();
        assert_eq!((s[0].0.as_str(), s[0].1.as_str()), ("POST", "/v5/pins"));
        assert!(s[0].2.contains("\"source_type\":\"image_base64\"") && s[0].2.contains("\"content_type\":\"image/jpeg\"") && s[0].2.contains("\"board_id\":\"b1\""), "{}", s[0].2);
        assert!(s[0].2.contains(&base64::engine::general_purpose::STANDARD.encode(b"\xff\xd8jpeg")));
        assert_eq!(s[1].1, "/v5/pins/813744");
    }

    #[test]
    fn controles_en_fouten() {
        let dir = tempfile::tempdir().unwrap();
        let img = dir.path().join("omslag.jpg");
        std::fs::write(&img, b"x").unwrap();
        assert!(validate(&NewPin { title: &"x".repeat(101), ..pin(&img) }).is_err());
        assert!(validate(&NewPin { link: "", ..pin(&img) }).unwrap_err().contains("productlink"));
        assert!(validate(&NewPin { board_id: "", ..pin(&img) }).unwrap_err().contains("bord"));
        let gif = dir.path().join("a.gif");
        std::fs::write(&gif, b"x").unwrap();
        assert!(create_pin("http://127.0.0.1:9", "t", &pin(&gif)).unwrap_err().contains("JPG of PNG"));
        let (api, _) = server(vec![("403 Forbidden", vec![], json!({"code": 29, "message": "Apps with Trial access may not create Pins in production."}).to_string())]);
        assert!(create_pin(&api, "tok", &pin(&img)).unwrap_err().contains("Trial-toegang"));
    }
}
