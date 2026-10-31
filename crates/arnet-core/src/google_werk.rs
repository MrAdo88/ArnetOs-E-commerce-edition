//! Google-koppeling voor Gmail, Google Agenda en Google Drive (B71, app 1, 2 en 4).
//!
//! - Inloggen zoals bij YouTube: OAuth 2.0 voor desktop-apps met PKCE, via het eigen Google
//!   Cloud-project van de gebruiker (zelfde client-ID en client-secret als YouTube). De
//!   vernieuwingssleutel staat in de keyring (`google_workspace_refresh_token`).
//! - Rechten: mail lezen en versturen, afspraken lezen en maken, Drive alleen lezen. Geen recht om
//!   mail of bestanden te verwijderen.
//! - Versturen en afspraken maken gaan altijd via een goedkeuring (`apps::propose`).
//! - Let op: zolang het Google-project in "Testen" staat, werkt dit alleen voor de testgebruikers die
//!   de gebruiker zelf in Google Cloud toevoegt (tot 100). Dat is genoeg voor eigen gebruik.

use crate::apps::{self, http, http_error, EventItem, FileItem, MailItem, Performer};
use crate::store::{Paths, Settings};
use crate::youtube;
use base64::Engine;
use rusqlite::Connection;
use serde_json::{json, Value};

pub const SCOPES: &str = "https://www.googleapis.com/auth/gmail.readonly https://www.googleapis.com/auth/gmail.send https://www.googleapis.com/auth/calendar.events https://www.googleapis.com/auth/drive.readonly";
pub const SECRET: &str = "google_workspace_refresh_token";

fn client_creds(settings: &Settings) -> Result<(String, String), String> {
    let id = settings.youtube_client_id.trim();
    if id.is_empty() {
        return Err("Vul eerst de client-ID van je Google Cloud-project in (Instellingen → Groei → YouTube; dezelfde geldt voor Gmail, Agenda en Drive)".into());
    }
    let secret = crate::secrets::get("youtube_client_secret")?.ok_or("Sla eerst het client-secret van je Google Cloud-project op")?;
    Ok((id.to_string(), secret))
}

/// Koppelen: browser open bij Google, terug naar 127.0.0.1, sleutel in de keyring.
pub fn connect(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, open_browser: &dyn Fn(&str) -> Result<(), String>) -> Result<apps::AppAccount, String> {
    let (id, secret) = client_creds(settings)?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let (verifier, challenge) = youtube::pkce();
    let state = youtube::pkce().0;
    open_browser(&youtube::auth_url_scopes(&id, &redirect, &challenge, &state, SCOPES))?;
    let code = youtube::wait_for_code_from(&listener, &state, youtube::LOGIN_TIMEOUT, "Google", "Gmail, Agenda en Drive")?;
    let refresh = youtube::exchange_code(&endpoints.google_token, &id, &secret, &code, &verifier, &redirect)?;
    crate::secrets::set(SECRET, &refresh)?;
    let token = youtube::access_token(&endpoints.google_token, &id, &secret, &refresh)?;
    let email = profile(&endpoints.youtube, &token)?;
    apps::set_account(conn, paths, "google", &email, "Gmail, Agenda en Drive (lezen); versturen en afspraken alleen na goedkeuring")
}

pub fn disconnect(conn: &Connection, paths: &Paths, endpoints: &crate::ai::Endpoints) -> Result<(), String> {
    if let Ok(Some(refresh)) = crate::secrets::get(SECRET) {
        let _ = youtube::revoke(&endpoints.google_token, &refresh);
    }
    apps::disconnect(conn, paths, "google", &[SECRET])
}

pub fn token(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<String, String> {
    let (id, secret) = client_creds(settings)?;
    let refresh = crate::secrets::get(SECRET)?.ok_or("Google is niet (meer) gekoppeld (pagina Apps)")?;
    youtube::access_token(&endpoints.google_token, &id, &secret, &refresh)
}

fn get(api: &str, token: &str, path: &str) -> Result<Value, String> {
    http(30).get(&format!("{}{path}", api.trim_end_matches('/'))).set("Authorization", &format!("Bearer {token}")).call().map_err(|e| http_error("Google", e))?.into_json().map_err(|_| "Google gaf een onverwacht antwoord".into())
}

pub fn profile(api: &str, token: &str) -> Result<String, String> {
    let v = get(api, token, "/gmail/v1/users/me/profile")?;
    v["emailAddress"].as_str().map(str::to_string).ok_or_else(|| "Google gaf geen e-mailadres".into())
}

// --- Gmail ---

fn header(msg: &Value, name: &str) -> String {
    msg["payload"]["headers"].as_array().into_iter().flatten().find(|h| h["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(name))).and_then(|h| h["value"].as_str()).unwrap_or("").to_string()
}

/// Ongelezen mail in de inbox (nieuwste eerst, hooguit `max`).
pub fn inbox(api: &str, token: &str, max: usize) -> Result<Vec<MailItem>, String> {
    let list = get(api, token, &format!("/gmail/v1/users/me/messages?q=in%3Ainbox%20is%3Aunread&maxResults={}", max.clamp(1, 50)))?;
    let mut out = Vec::new();
    for m in list["messages"].as_array().into_iter().flatten() {
        let Some(id) = m["id"].as_str() else { continue };
        let msg = get(api, token, &format!("/gmail/v1/users/me/messages/{id}?format=metadata&metadataHeaders=From&metadataHeaders=Subject&metadataHeaders=Date"))?;
        let from = header(&msg, "From");
        out.push(MailItem {
            app: "google".into(),
            id: id.to_string(),
            thread: msg["threadId"].as_str().unwrap_or("").to_string(),
            from_address: apps::address_of(&from),
            from,
            subject: header(&msg, "Subject"),
            date: header(&msg, "Date"),
            snippet: msg["snippet"].as_str().map(apps::strip_html).unwrap_or_default(),
        });
    }
    Ok(out)
}

fn decode_b64url(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(clean.trim_end_matches('='))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

/// Eerste deel van dit soort (`mime`) in het bericht, ook in geneste delen.
fn find_part(part: &Value, mime: &str) -> Option<String> {
    if part["mimeType"] == mime {
        return part["body"]["data"].as_str().map(decode_b64url);
    }
    part["parts"].as_array().into_iter().flatten().find_map(|p| find_part(p, mime))
}

/// Liefst de platte tekst; anders de HTML zonder tags.
fn body_text(payload: &Value) -> Option<String> {
    find_part(payload, "text/plain").or_else(|| find_part(payload, "text/html").map(|h| apps::strip_html(&h)))
}

/// De tekst van één mail (voor samenvatten of een antwoord).
pub fn message_text(api: &str, token: &str, id: &str) -> Result<String, String> {
    let msg = get(api, token, &format!("/gmail/v1/users/me/messages/{}?format=full", crate::utm::encode(id)))?;
    Ok(body_text(&msg["payload"]).unwrap_or_else(|| msg["snippet"].as_str().unwrap_or("").to_string()).chars().take(20_000).collect())
}

fn mime_word(s: &str) -> String {
    if s.is_ascii() {
        s.to_string()
    } else {
        format!("=?UTF-8?B?{}?=", base64::engine::general_purpose::STANDARD.encode(s))
    }
}

/// Een mail als RFC 2822-bericht (UTF-8, base64), voor de Gmail API.
pub fn raw_message(to: &str, subject: &str, body: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(body.replace("\r\n", "\n").replace('\n', "\r\n"));
    let wrapped: Vec<String> = b64.as_bytes().chunks(76).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    format!(
        "To: {to}\r\nSubject: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
        mime_word(subject),
        wrapped.join("\r\n")
    )
}

pub fn send(api: &str, token: &str, p: &Value) -> Result<String, String> {
    let to = apps::email(p["to"].as_str().unwrap_or(""))?;
    let subject = apps::one_line(p["subject"].as_str().unwrap_or(""), "Onderwerp", 200)?;
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw_message(&to, &subject, p["body"].as_str().unwrap_or("")));
    let mut body = json!({ "raw": raw });
    if let Some(t) = p["thread"].as_str().filter(|t| !t.is_empty()) {
        body["threadId"] = json!(t);
    }
    let r: Value = http(30)
        .post(&format!("{}/gmail/v1/users/me/messages/send", api.trim_end_matches('/')))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(body)
        .map_err(|e| http_error("Gmail", e))?
        .into_json()
        .map_err(|_| "Gmail gaf een onverwacht antwoord")?;
    r["id"].as_str().map(|id| format!("verstuurd (Gmail-ID {id})")).ok_or_else(|| "Gmail gaf geen bericht-ID terug; kijk bij Verzonden of het gelukt is".into())
}

// --- Agenda ---

/// Afspraken tussen twee tijdstippen (RFC 3339, UTC).
pub fn events(api: &str, token: &str, from: &str, to: &str) -> Result<Vec<EventItem>, String> {
    let enc = crate::utm::encode;
    let v = get(api, token, &format!("/calendar/v3/calendars/primary/events?timeMin={}&timeMax={}&singleEvents=true&orderBy=startTime&maxResults=50", enc(from), enc(to)))?;
    Ok(v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["status"] != "cancelled")
        .map(|e| {
            let all_day = e["start"]["date"].is_string();
            let t = |k: &str| e[k]["dateTime"].as_str().or(e[k]["date"].as_str()).unwrap_or("").to_string();
            EventItem {
                app: "google".into(),
                id: e["id"].as_str().unwrap_or("").into(),
                title: e["summary"].as_str().unwrap_or("(zonder titel)").into(),
                start: t("start"),
                end: t("end"),
                location: e["location"].as_str().unwrap_or("").into(),
                all_day,
            }
        })
        .collect())
}

pub fn create_event(api: &str, token: &str, p: &Value) -> Result<String, String> {
    let body = json!({
        "summary": p["title"],
        "description": p["description"],
        "location": p["location"],
        "start": { "dateTime": p["start"] },
        "end": { "dateTime": p["end"] },
    });
    let r: Value = http(30)
        .post(&format!("{}/calendar/v3/calendars/primary/events", api.trim_end_matches('/')))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(body)
        .map_err(|e| http_error("Google Agenda", e))?
        .into_json()
        .map_err(|_| "Google Agenda gaf een onverwacht antwoord")?;
    r["htmlLink"].as_str().or(r["id"].as_str()).map(|l| format!("afspraak gemaakt: {l}")).ok_or_else(|| "Google Agenda gaf geen afspraak terug; kijk in je agenda".into())
}

// --- Drive ---

pub fn search_files(api: &str, token: &str, query: &str) -> Result<Vec<FileItem>, String> {
    let q = query.trim().replace('\\', "").replace('\'', "\\'");
    let filter = format!("name contains '{q}' and trashed = false and mimeType != 'application/vnd.google-apps.folder'");
    let v = get(api, token, &format!("/drive/v3/files?q={}&pageSize=25&orderBy=modifiedTime%20desc&fields=files(id,name,mimeType,modifiedTime,size)", crate::utm::encode(&filter)))?;
    Ok(v["files"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| FileItem {
            app: "google".into(),
            id: f["id"].as_str().unwrap_or("").into(),
            name: f["name"].as_str().unwrap_or("").into(),
            mime: f["mimeType"].as_str().unwrap_or("").into(),
            modified: f["modifiedTime"].as_str().unwrap_or("").into(),
            size: f["size"].as_str().and_then(|s| s.parse().ok()),
        })
        .collect())
}

/// Tekst van een Drive-bestand: Google-documenten worden geëxporteerd, andere bestanden gedownload.
pub fn file_text(paths: &Paths, api: &str, token: &str, id: &str) -> Result<(String, String), String> {
    let id = crate::utm::encode(id);
    let meta = get(api, token, &format!("/drive/v3/files/{id}?fields=name,mimeType,size"))?;
    let name = meta["name"].as_str().unwrap_or("bestand").to_string();
    let mime = meta["mimeType"].as_str().unwrap_or("");
    if meta["size"].as_str().and_then(|s| s.parse::<u64>().ok()).is_some_and(|s| s > 30 * 1024 * 1024) {
        return Err(format!("\"{name}\" is groter dan 30 MB"));
    }
    let export = match mime {
        "application/vnd.google-apps.document" | "application/vnd.google-apps.presentation" => Some("text/plain"),
        "application/vnd.google-apps.spreadsheet" => Some("text/csv"),
        m if m.starts_with("application/vnd.google-apps.") => return Err(format!("\"{name}\" is een soort Google-bestand dat ARNET niet leest")),
        _ => None,
    };
    let url = match export {
        Some(e) => format!("{}/drive/v3/files/{id}/export?mimeType={}", api.trim_end_matches('/'), crate::utm::encode(e)),
        None => format!("{}/drive/v3/files/{id}?alt=media", api.trim_end_matches('/')),
    };
    let r = http(60).get(&url).set("Authorization", &format!("Bearer {token}")).call().map_err(|e| http_error("Google Drive", e))?;
    let mut bytes = Vec::new();
    r.into_reader().take(30 * 1024 * 1024).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    let text = if export.is_some() { String::from_utf8_lossy(&bytes).into_owned() } else { apps::file_text(paths, &name, &bytes)? };
    Ok((name, text))
}

use std::io::Read as _;

// --- Uitvoeren na goedkeuring ---

pub struct GoogleClient {
    pub api: String,
    pub token: String,
}

impl Performer for GoogleClient {
    fn perform(&self, kind: &str, p: &Value) -> Result<String, String> {
        match kind {
            "mail_versturen" => send(&self.api, &self.token, p),
            "afspraak_maken" => create_event(&self.api, &self.token, p),
            other => Err(format!("Onbekende Google-actie: {other}")),
        }
    }
}

pub fn client(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<GoogleClient, String> {
    Ok(GoogleClient { api: endpoints.youtube.clone(), token: token(settings, endpoints)? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn ok(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    #[test]
    fn inbox_lezen_en_tekst_uit_een_mail() {
        let b64 = |s: &str| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(s);
        let (url, seen) = server(vec![
            ok(json!({"messages": [{"id": "m1", "threadId": "t1"}]})),
            ok(json!({"id": "m1", "threadId": "t1", "snippet": "Waar blijft &amp; mijn pakket?", "payload": {"headers": [
                {"name": "From", "value": "Jan de Vries <jan@bakkerij.nl>"}, {"name": "Subject", "value": "Bestelling 12"}, {"name": "Date", "value": "Fri, 30 Oct 2026 10:00:00 +0100"}]}})),
            ok(json!({"snippet": "x", "payload": {"mimeType": "multipart/alternative", "parts": [
                {"mimeType": "text/html", "body": {"data": b64("<p>HTML</p>")}},
                {"mimeType": "text/plain", "body": {"data": b64("Hallo,\nwaar blijft mijn pakket?")}}]}})),
        ]);
        let mails = inbox(&url, "tok", 10).unwrap();
        assert_eq!(mails.len(), 1);
        let m = &mails[0];
        assert_eq!((m.from_address.as_str(), m.subject.as_str(), m.thread.as_str(), m.snippet.as_str()), ("jan@bakkerij.nl", "Bestelling 12", "t1", "Waar blijft & mijn pakket?"));
        assert_eq!(message_text(&url, "tok", "m1").unwrap(), "Hallo,\nwaar blijft mijn pakket?");
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].1.contains("q=in%3Ainbox%20is%3Aunread") && reqs[0].3 == 0);
        assert!(reqs.iter().all(|r| r.0 == "GET"), "lezen verandert niets");
    }

    #[test]
    fn mail_versturen_als_utf8_bericht_in_hetzelfde_gesprek() {
        let raw = raw_message("jan@x.nl", "Uw bestelling ✓", "Beste Jan,\nhij komt morgen.");
        assert!(raw.contains("Subject: =?UTF-8?B?") && raw.contains("charset=UTF-8") && raw.contains("To: jan@x.nl\r\n"));
        let body_b64 = raw.split("\r\n\r\n").nth(1).unwrap().replace("\r\n", "");
        assert_eq!(String::from_utf8(base64::engine::general_purpose::STANDARD.decode(body_b64).unwrap()).unwrap(), "Beste Jan,\r\nhij komt morgen.");
        let (url, seen) = server(vec![ok(json!({"id": "s1"}))]);
        let r = send(&url, "tok", &json!({"to": "jan@x.nl", "subject": "Re: Bestelling 12", "body": "Komt morgen.", "thread": "t1"})).unwrap();
        assert_eq!(r, "verstuurd (Gmail-ID s1)");
        let req = &seen.lock().unwrap()[0];
        assert!(req.1 == "/gmail/v1/users/me/messages/send" && req.2.contains("\"threadId\":\"t1\""));
        // Kopregels inbouwen of een ongeldig adres: geweigerd vóór er iets verstuurd wordt.
        assert!(send(&url, "tok", &json!({"to": "jan@x.nl\r\nBcc: a@b.nl", "subject": "x", "body": ""})).is_err());
        assert!(send(&url, "tok", &json!({"to": "jan@x.nl", "subject": "x\nBcc: a@b.nl", "body": ""})).is_err());
    }

    #[test]
    fn agenda_lezen_en_afspraak_maken() {
        let (url, seen) = server(vec![
            ok(json!({"items": [
                {"id": "e1", "summary": "Overleg leverancier", "start": {"dateTime": "2026-11-02T10:00:00+01:00"}, "end": {"dateTime": "2026-11-02T11:00:00+01:00"}, "location": "Utrecht"},
                {"id": "e2", "summary": "Vrij", "start": {"date": "2026-11-03"}, "end": {"date": "2026-11-04"}},
                {"id": "e3", "status": "cancelled", "start": {"date": "2026-11-05"}, "end": {"date": "2026-11-06"}}]})),
            ok(json!({"id": "n1", "htmlLink": "https://calendar.google.com/event?eid=n1"})),
        ]);
        let ev = events(&url, "tok", "2026-11-02T00:00:00Z", "2026-11-09T00:00:00Z").unwrap();
        assert_eq!(ev.len(), 2, "geannuleerd telt niet");
        assert_eq!((ev[0].title.as_str(), ev[0].location.as_str(), ev[1].all_day), ("Overleg leverancier", "Utrecht", true));
        let r = create_event(&url, "tok", &json!({"title": "Bel Jan", "start": "2026-11-02T09:00:00Z", "end": "2026-11-02T09:30:00Z", "description": "", "location": ""})).unwrap();
        assert!(r.contains("calendar.google.com"));
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].1.contains("singleEvents=true") && reqs[0].1.contains("timeMin=2026-11-02T00%3A00%3A00Z"), "{:?}", reqs[0]);
        assert!(reqs[1].2.contains("\"dateTime\":\"2026-11-02T09:00:00Z\""));
    }

    #[test]
    fn drive_zoeken_en_lezen() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let (url, seen) = server(vec![
            ok(json!({"files": [{"id": "f1", "name": "Prijslijst 2026", "mimeType": "application/vnd.google-apps.document", "modifiedTime": "2026-10-01T00:00:00Z"}]})),
            ok(json!({"name": "Prijslijst 2026", "mimeType": "application/vnd.google-apps.document"})),
            ("200 OK", vec![("Content-Type", "text/plain".to_string())], "Bamboe tandenborstel: 4,95".into()),
            ok(json!({"name": "foto.png", "mimeType": "image/png", "size": "100"})),
        ]);
        let f = search_files(&url, "tok", "prijs'lijst").unwrap();
        assert_eq!((f[0].id.as_str(), f[0].name.as_str()), ("f1", "Prijslijst 2026"));
        assert_eq!(file_text(&p, &url, "tok", "f1").unwrap(), ("Prijslijst 2026".to_string(), "Bamboe tandenborstel: 4,95".to_string()));
        assert!(file_text(&p, &url, "tok", "f2").is_err(), "afbeelding: niet te lezen");
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].1.contains("prijs%5C%27lijst"), "aanhalingsteken ontsnapt: {}", reqs[0].1);
        assert!(reqs[2].1.contains("/export?mimeType=text%2Fplain"));
    }

    #[test]
    fn fouten_in_gewone_taal() {
        let (url, _) = server(vec![("401 Unauthorized", vec![], "{}".into())]);
        assert!(inbox(&url, "tok", 5).unwrap_err().contains("koppel opnieuw"));
        let c = GoogleClient { api: url, token: "t".into() };
        assert!(c.perform("verwijderen", &json!({})).is_err());
    }
}
