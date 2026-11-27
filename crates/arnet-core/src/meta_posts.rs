//! Instagram en Facebook (B71, app 3): posts plaatsen of inplannen, **elke post na goedkeuring**.
//!
//! - Facebook: een post op de eigen Facebook-pagina (tekst, eventueel met een foto van deze computer).
//! - Instagram: een foto-post op het Instagram-bedrijfs- of creatoraccount dat aan die pagina hangt.
//!   Instagram haalt de foto zelf op, dus die moet op een openbaar https-adres staan (bijv. de
//!   productfoto in je webshop). Tekst-only bestaat op Instagram niet.
//! - Inplannen: ARNET plaatst op het gekozen moment (ARNET moet dan aan staan). Zonder moment: meteen
//!   na goedkeuring.
//! - De gebruiker zet zelf een paginasleutel (Page access token) in de keyring en vult het
//!   pagina-ID in. Rechten: `pages_manage_posts`, `pages_read_engagement`, `instagram_basic`,
//!   `instagram_content_publish`. ARNET kan geen advertenties maken of geld uitgeven.

use crate::apps::{self, http, http_error, Performer};
use crate::store::{now, Paths, Settings};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::path::Path;

pub const SECRET: &str = "meta_page_token";
const MAX_IMAGE: u64 = 8 * 1024 * 1024;

fn page_token() -> Result<String, String> {
    crate::secrets::get(SECRET)?.ok_or_else(|| "Sla eerst de Facebook-paginasleutel op (pagina Apps)".into())
}

/// Controleert pagina-ID en sleutel; bewaart de pagina en (als die er is) het Instagram-account.
pub fn connect(conn: &Connection, paths: &Paths, graph: &str, page_id: &str, token: &str) -> Result<apps::AppAccount, String> {
    if page_id.trim().is_empty() {
        return Err("Vul eerst het Facebook-pagina-ID in".into());
    }
    let v: Value = http(30)
        .get(&format!("{}/{}", graph.trim_end_matches('/'), page_id.trim()))
        .query("fields", "name,instagram_business_account{id,username}")
        .query("access_token", token)
        .call()
        .map_err(|e| http_error("Facebook", e))?
        .into_json()
        .map_err(|_| "Facebook gaf een onverwacht antwoord")?;
    let name = v["name"].as_str().ok_or("Facebook gaf geen paginanaam; klopt het pagina-ID?")?;
    let ig = &v["instagram_business_account"];
    match (ig["id"].as_str(), ig["username"].as_str()) {
        (Some(id), Some(user)) => {
            // B350: een ander Instagram-account? Dan horen de bewaarde cijfers er niet meer bij.
            if instagram(conn)?.is_some_and(|(oud, _)| oud != id) {
                crate::sociale_cijfers::vergeet(paths, "instagram")?;
            }
            conn.execute(
                "INSERT INTO app_accounts (app, account, detail, connected_at) VALUES ('meta_instagram', ?1, ?2, ?3) ON CONFLICT(app) DO UPDATE SET account = ?1, detail = ?2, connected_at = ?3",
                rusqlite::params![user, id, now()],
            )
            .map_err(crate::db::err)?;
            apps::set_account(conn, paths, "meta", name, &format!("Facebook-pagina \"{name}\" en Instagram @{user}; elke post na goedkeuring"))
        }
        _ => {
            conn.execute("DELETE FROM app_accounts WHERE app = 'meta_instagram'", []).map_err(crate::db::err)?;
            crate::sociale_cijfers::vergeet(paths, "instagram")?;
            apps::set_account(conn, paths, "meta", name, &format!("Facebook-pagina \"{name}\" (geen Instagram-bedrijfsaccount aan deze pagina gekoppeld); elke post na goedkeuring"))
        }
    }
}

pub fn disconnect(conn: &Connection, paths: &Paths) -> Result<(), String> {
    conn.execute("DELETE FROM app_accounts WHERE app = 'meta_instagram'", []).map_err(crate::db::err)?;
    // B350: de oude Instagram-cijfers niet meer als huidige stand tonen.
    crate::sociale_cijfers::vergeet(paths, "instagram")?;
    apps::disconnect(conn, paths, "meta", &[SECRET])
}

/// (Instagram-ID, gebruikersnaam) als er een Instagram-account aan de pagina hangt.
pub fn instagram(conn: &Connection) -> Result<Option<(String, String)>, String> {
    Ok(apps::account(conn, "meta_instagram")?.map(|a| (a.detail, a.account)))
}

fn check_image_file(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    let ext = p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).unwrap_or_default();
    if !["jpg", "jpeg", "png"].contains(&ext.as_str()) {
        return Err("Een foto voor Facebook is een JPG of PNG".into());
    }
    let size = std::fs::metadata(p).map_err(|_| "De foto is niet gevonden".to_string())?.len();
    if size > MAX_IMAGE {
        return Err("De foto is groter dan 8 MB".into());
    }
    Ok(())
}

/// Voorstel voor een post. `network`: "facebook" of "instagram". `when`: lokale tijd
/// ("2026-11-02T10:00") of leeg voor meteen na goedkeuring.
#[allow(clippy::too_many_arguments)]
pub fn propose_post(conn: &Connection, paths: &Paths, network: &str, text: &str, image_file: &str, image_url: &str, when: &str) -> Result<apps::Action, String> {
    let page = apps::require(conn, "meta")?;
    let text = text.trim();
    let due = if when.trim().is_empty() {
        None
    } else {
        let utc = apps::local_to_utc(when)?;
        let t = chrono::DateTime::parse_from_rfc3339(&utc).map_err(|e| e.to_string())?;
        let ahead = t.signed_duration_since(chrono::Utc::now());
        if ahead < chrono::Duration::minutes(1) || ahead > chrono::Duration::days(60) {
            return Err("Kies een moment tussen nu en 60 dagen vooruit".into());
        }
        Some(utc)
    };
    let when_text = if due.is_some() { format!("op {} (ARNET moet dan aan staan)", when.trim().replace('T', " om ")) } else { "meteen na goedkeuring".into() };
    let (kind, payload, title, detail) = match network {
        "facebook" => {
            if text.is_empty() || text.chars().count() > 5_000 {
                return Err("Tekst voor Facebook: 1 tot 5.000 tekens".into());
            }
            if !image_file.trim().is_empty() {
                check_image_file(image_file.trim())?;
            }
            let title = format!("Facebook-post op \"{}\"", page.account);
            let detail = format!("{when_text}{}: {}", if image_file.trim().is_empty() { "" } else { ", met foto" }, text.chars().take(300).collect::<String>());
            ("facebook_post", json!({ "text": text, "image_file": image_file.trim() }), title, detail)
        }
        "instagram" => {
            let (ig, user) = instagram(conn)?.ok_or("Aan deze Facebook-pagina hangt geen Instagram-bedrijfs- of creatoraccount (koppel dat in de Instagram-app en koppel ARNET opnieuw)")?;
            if text.chars().count() > 2_200 {
                return Err("Tekst voor Instagram: hooguit 2.200 tekens".into());
            }
            let url = image_url.trim();
            if !url.starts_with("https://") || url.len() > 1000 || url.chars().any(char::is_whitespace) {
                return Err("Instagram haalt de foto zelf op: geef een openbaar https-adres van een JPG (bijv. de productfoto in je webshop)".into());
            }
            let title = format!("Instagram-post op @{user}");
            let detail = format!("{when_text}, foto {url}: {}", text.chars().take(300).collect::<String>());
            ("instagram_post", json!({ "text": text, "image_url": url, "ig_id": ig }), title, detail)
        }
        _ => return Err("Kies Facebook of Instagram".into()),
    };
    if crate::growth_content::has_placeholder(text) {
        return Err("Vul eerst de woorden tussen [haken] in".into());
    }
    apps::propose(conn, paths, crate::contentkalender::AGENT_ID, "meta", kind, &title, &detail, &payload, due.as_deref())
}

/// multipart/form-data met één bestand (Facebook-foto vanaf deze computer).
fn multipart(fields: &[(&str, &str)], file_field: &str, file_name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = format!("arnet{}", crate::youtube::random_token(24).replace(['-', '.', '~'], "x"));
    let mut body = Vec::new();
    for (k, v) in fields {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n").as_bytes());
    }
    let mime = if file_name.to_lowercase().ends_with(".png") { "image/png" } else { "image/jpeg" };
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{file_field}\"; filename=\"foto\"\r\nContent-Type: {mime}\r\n\r\n").as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

pub struct MetaClient {
    pub graph: String,
    pub page_id: String,
    pub token: String,
}

impl MetaClient {
    fn base(&self) -> &str {
        self.graph.trim_end_matches('/')
    }

    fn facebook(&self, p: &Value) -> Result<String, String> {
        let text = p["text"].as_str().unwrap_or("");
        let file = p["image_file"].as_str().unwrap_or("");
        let r: Value = if file.is_empty() {
            http(60).post(&format!("{}/{}/feed", self.base(), self.page_id)).send_form(&[("message", text), ("access_token", &self.token)]).map_err(|e| http_error("Facebook", e))?.into_json()
        } else {
            check_image_file(file)?;
            let bytes = std::fs::read(file).map_err(|e| format!("De foto is niet te lezen: {e}"))?;
            let (ct, body) = multipart(&[("caption", text), ("access_token", &self.token)], "source", file, &bytes);
            http(120).post(&format!("{}/{}/photos", self.base(), self.page_id)).set("Content-Type", &ct).send_bytes(&body).map_err(|e| http_error("Facebook", e))?.into_json()
        }
        .map_err(|_| "Facebook gaf een onverwacht antwoord".to_string())?;
        let id = r["post_id"].as_str().or(r["id"].as_str()).ok_or("Facebook gaf geen post-ID terug; kijk op je pagina of het gelukt is")?;
        Ok(format!("geplaatst: https://www.facebook.com/{id}"))
    }

    fn instagram(&self, p: &Value) -> Result<String, String> {
        let ig = p["ig_id"].as_str().unwrap_or("");
        let created: Value = http(60)
            .post(&format!("{}/{ig}/media", self.base()))
            .send_form(&[("image_url", p["image_url"].as_str().unwrap_or("")), ("caption", p["text"].as_str().unwrap_or("")), ("access_token", &self.token)])
            .map_err(|e| http_error("Instagram", e))?
            .into_json()
            .map_err(|_| "Instagram gaf een onverwacht antwoord")?;
        let container = created["id"].as_str().ok_or("Instagram nam de foto niet aan")?;
        let published: Value = http(60)
            .post(&format!("{}/{ig}/media_publish", self.base()))
            .send_form(&[("creation_id", container), ("access_token", &self.token)])
            .map_err(|e| http_error("Instagram", e))?
            .into_json()
            .map_err(|_| "Instagram gaf een onverwacht antwoord")?;
        let id = published["id"].as_str().ok_or("Instagram gaf geen post-ID terug; kijk in de app of het gelukt is")?;
        // Controle: de post bestaat echt (met link).
        let link = http(30)
            .get(&format!("{}/{id}", self.base()))
            .query("fields", "permalink")
            .query("access_token", &self.token)
            .call()
            .ok()
            .and_then(|r| r.into_json::<Value>().ok())
            .and_then(|v| v["permalink"].as_str().map(str::to_string));
        match link {
            Some(l) => Ok(format!("geplaatst: {l}")),
            None => Err(format!("Instagram gaf post-ID {id}, maar de post was niet op te vragen — niet bereikbaar om te controleren; kijk in de app")),
        }
    }
}

impl Performer for MetaClient {
    fn perform(&self, kind: &str, p: &Value) -> Result<String, String> {
        match kind {
            "facebook_post" => self.facebook(p),
            "instagram_post" => self.instagram(p),
            other => Err(format!("Onbekende Meta-actie: {other}")),
        }
    }
}

pub fn client(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<MetaClient, String> {
    Ok(MetaClient { graph: endpoints.meta.clone(), page_id: settings.meta_page_id.trim().to_string(), token: page_token()? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn ok(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    #[test]
    fn koppelen_met_en_zonder_instagram() {
        let (_d, p, conn) = crate::apps::tests::setup();
        let (url, seen) = server(vec![
            ok(json!({"name": "Groene Tanden", "instagram_business_account": {"id": "1784", "username": "groenetanden"}})),
            ok(json!({"name": "Groene Tanden"})),
        ]);
        let a = connect(&conn, &p, &url, "123", "tok").unwrap();
        assert!(a.detail.contains("@groenetanden"));
        assert_eq!(instagram(&conn).unwrap(), Some(("1784".to_string(), "groenetanden".to_string())));
        connect(&conn, &p, &url, "123", "tok").unwrap();
        assert_eq!(instagram(&conn).unwrap(), None, "Instagram losgekoppeld van de pagina");
        // B350: ontkoppelen haalt ook de bewaarde Instagram-cijfers weg.
        std::fs::create_dir_all(&p.data_dir).unwrap();
        std::fs::write(p.data_dir.join(crate::sociale_cijfers::BESTAND), r#"{"tiktok":null,"instagram":{"poging_op":"x","opgehaald_op":"x","fout":null,"cijfers":null}}"#).unwrap();
        assert!(crate::sociale_cijfers::lees(&p).instagram.is_some());
        // In de testomgeving is er geen keyring; het wissen van de sleutel mag daar mislukken.
        let _ = disconnect(&conn, &p);
        assert!(crate::sociale_cijfers::lees(&p).instagram.is_none());
        assert!(seen.lock().unwrap()[0].1.contains("instagram_business_account"));
    }

    #[test]
    fn voorstellen_controleert_alles_vooraf() {
        let (_d, p, conn) = crate::apps::tests::setup();
        assert!(propose_post(&conn, &p, "facebook", "x", "", "", "").unwrap_err().contains("Koppel eerst"));
        apps::set_account(&conn, &p, "meta", "Groene Tanden", "").unwrap();
        assert!(propose_post(&conn, &p, "instagram", "x", "", "https://a.nl/f.jpg", "").unwrap_err().contains("geen Instagram"));
        conn.execute("INSERT INTO app_accounts (app, account, detail, connected_at) VALUES ('meta_instagram', 'groenetanden', '1784', 'x')", []).unwrap();
        assert!(propose_post(&conn, &p, "instagram", "x", "", "http://a.nl/f.jpg", "").unwrap_err().contains("https"));
        assert!(propose_post(&conn, &p, "facebook", "", "", "", "").is_err());
        assert!(propose_post(&conn, &p, "facebook", "Actie voor [prijs]", "", "", "").unwrap_err().contains("haken"));
        assert!(propose_post(&conn, &p, "facebook", "x", "/bestaat/niet.jpg", "", "").is_err());
        assert!(propose_post(&conn, &p, "facebook", "x", "", "", "2020-01-01T10:00").unwrap_err().contains("60 dagen"));
        let later = (chrono::Local::now() + chrono::Duration::days(2)).format("%Y-%m-%dT10:00").to_string();
        let a = propose_post(&conn, &p, "instagram", "Nieuw: bamboe!", "", "https://winkel.nl/foto.jpg", &later).unwrap();
        assert!(a.due_at.is_some() && a.payload["ig_id"] == "1784");
        assert_eq!(crate::approvals::get(&conn, a.approval_id).unwrap().agent_id, "marketing");
    }

    #[test]
    fn facebook_en_instagram_plaatsen() {
        let d = tempfile::tempdir().unwrap();
        let foto = d.path().join("foto.png");
        std::fs::write(&foto, b"\x89PNG fake").unwrap();
        let (url, seen) = server(vec![
            ok(json!({"id": "123_9"})),
            ok(json!({"id": "9", "post_id": "123_10"})),
            ok(json!({"id": "c1"})),
            ok(json!({"id": "m1"})),
            ok(json!({"permalink": "https://www.instagram.com/p/abc/"})),
        ]);
        let c = MetaClient { graph: url, page_id: "123".into(), token: "tok".into() };
        assert_eq!(c.perform("facebook_post", &json!({"text": "Hallo", "image_file": ""})).unwrap(), "geplaatst: https://www.facebook.com/123_9");
        assert!(c.perform("facebook_post", &json!({"text": "Met foto", "image_file": foto.display().to_string()})).unwrap().ends_with("123_10"));
        assert_eq!(c.perform("instagram_post", &json!({"text": "Nieuw", "image_url": "https://w.nl/f.jpg", "ig_id": "1784"})).unwrap(), "geplaatst: https://www.instagram.com/p/abc/");
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].1 == "/123/feed" && reqs[0].2.contains("message=Hallo"));
        assert!(reqs[1].1 == "/123/photos" && reqs[1].2.contains("name=\"source\"") && reqs[1].2.contains("PNG fake"));
        assert!(reqs[2].1 == "/1784/media" && reqs[3].1 == "/1784/media_publish" && reqs[3].2.contains("creation_id=c1"));
    }
}
