//! Microsoft-koppeling voor Outlook (mail), de Outlook-agenda en OneDrive (B71, app 1, 2 en 4),
//! via Microsoft Graph.
//!
//! - Inloggen met OAuth 2.0 voor desktop-apps (PKCE, zonder geheim): de gebruiker maakt zelf een
//!   gratis app-registratie in Microsoft Entra ("Mobiele en desktoptoepassingen", omleidings-URI
//!   http://localhost) en vult de toepassings-ID in. ARNET ziet het wachtwoord nooit.
//! - Werkt met persoonlijke accounts (outlook.com, hotmail) én werk- of schoolaccounts.
//! - Microsoft geeft bij elke vernieuwing een nieuwe vernieuwingssleutel: die gaat meteen de keyring in.
//! - Versturen en afspraken maken alleen na goedkeuring (`apps::propose`).

use crate::apps::{self, http, http_error, EventItem, FileItem, MailItem, Performer};
use crate::store::{Paths, Settings};
use crate::youtube;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::io::Read;

pub const LOGIN_URL: &str = "https://login.microsoftonline.com/common/oauth2/v2.0";
pub const GRAPH_URL: &str = "https://graph.microsoft.com/v1.0";
pub const SCOPES: &str = "offline_access User.Read Mail.Read Mail.Send Calendars.ReadWrite Files.Read";
pub const SECRET: &str = "microsoft_refresh_token";

fn client_id(settings: &Settings) -> Result<String, String> {
    let id = settings.microsoft_client_id.trim();
    if id.is_empty() {
        return Err("Vul eerst de toepassings-ID (client-ID) van je Microsoft-app in (pagina Apps)".into());
    }
    Ok(id.to_string())
}

pub fn auth_url(login: &str, client_id: &str, redirect: &str, challenge: &str, state: &str) -> String {
    let enc = crate::utm::encode;
    format!(
        "{login}/authorize?client_id={}&response_type=code&redirect_uri={}&response_mode=query&scope={}&code_challenge={}&code_challenge_method=S256&state={}&prompt=select_account",
        enc(client_id),
        enc(redirect),
        enc(SCOPES),
        enc(challenge),
        enc(state)
    )
}

/// (toegangssleutel, nieuwe vernieuwingssleutel)
fn token_call(login: &str, form: &[(&str, &str)]) -> Result<(String, String), String> {
    let r: Value = http(30).post(&format!("{}/token", login.trim_end_matches('/'))).send_form(form).map_err(|e| match e {
        ureq::Error::Status(_, r) => {
            let v: Value = r.into_json().unwrap_or(Value::Null);
            if v["error"] == "invalid_grant" {
                "De Microsoft-toegang is verlopen of ingetrokken — koppel opnieuw (pagina Apps)".to_string()
            } else {
                format!("Microsoft weigert: {}", v["error_description"].as_str().unwrap_or("onbekende fout").lines().next().unwrap_or(""))
            }
        }
        e => http_error("Microsoft", e),
    })?.into_json().map_err(|_| "Microsoft gaf een onverwacht antwoord")?;
    let access = r["access_token"].as_str().ok_or("Microsoft gaf geen toegangssleutel")?.to_string();
    Ok((access, r["refresh_token"].as_str().unwrap_or("").to_string()))
}

pub fn exchange_code(login: &str, client_id: &str, code: &str, verifier: &str, redirect: &str) -> Result<(String, String), String> {
    let t = token_call(login, &[("client_id", client_id), ("grant_type", "authorization_code"), ("code", code), ("redirect_uri", redirect), ("code_verifier", verifier), ("scope", SCOPES)])?;
    if t.1.is_empty() {
        return Err("Microsoft gaf geen vernieuwingssleutel terug; koppel opnieuw".into());
    }
    Ok(t)
}

/// Toegangssleutel; de nieuwe vernieuwingssleutel gaat via `store` de keyring in.
pub fn refresh(login: &str, client_id: &str, refresh: &str, store: &dyn Fn(&str) -> Result<(), String>) -> Result<String, String> {
    let (access, new_refresh) = token_call(login, &[("client_id", client_id), ("grant_type", "refresh_token"), ("refresh_token", refresh), ("scope", SCOPES)])?;
    if !new_refresh.is_empty() && new_refresh != refresh {
        store(&new_refresh)?;
    }
    Ok(access)
}

pub fn connect(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, open_browser: &dyn Fn(&str) -> Result<(), String>) -> Result<apps::AppAccount, String> {
    let id = client_id(settings)?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let redirect = format!("http://localhost:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let (verifier, challenge) = youtube::pkce();
    let state = youtube::pkce().0;
    open_browser(&auth_url(&endpoints.microsoft_login, &id, &redirect, &challenge, &state))?;
    let code = youtube::wait_for_code_from(&listener, &state, youtube::LOGIN_TIMEOUT, "Microsoft", "Outlook, Agenda en OneDrive")?;
    let (access, refresh_token) = exchange_code(&endpoints.microsoft_login, &id, &code, &verifier, &redirect)?;
    crate::secrets::set(SECRET, &refresh_token)?;
    let me = me(&endpoints.graph, &access)?;
    apps::set_account(conn, paths, "microsoft", &me, "Outlook, Agenda en OneDrive (lezen); versturen en afspraken alleen na goedkeuring")
}

pub fn disconnect(conn: &Connection, paths: &Paths) -> Result<(), String> {
    apps::disconnect(conn, paths, "microsoft", &[SECRET])
}

pub fn token(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<String, String> {
    let id = client_id(settings)?;
    let r = crate::secrets::get(SECRET)?.ok_or("Microsoft is niet (meer) gekoppeld (pagina Apps)")?;
    refresh(&endpoints.microsoft_login, &id, &r, &|n| crate::secrets::set(SECRET, n))
}

fn get(graph: &str, token: &str, path: &str) -> Result<Value, String> {
    http(30)
        .get(&format!("{}{path}", graph.trim_end_matches('/')))
        .set("Authorization", &format!("Bearer {token}"))
        .set("Prefer", "outlook.timezone=\"UTC\", outlook.body-content-type=\"text\"")
        .call()
        .map_err(|e| http_error("Microsoft", e))?
        .into_json()
        .map_err(|_| "Microsoft gaf een onverwacht antwoord".into())
}

fn post(graph: &str, token: &str, path: &str, body: Value, service: &str) -> Result<(u16, Value), String> {
    let r = http(30).post(&format!("{}{path}", graph.trim_end_matches('/'))).set("Authorization", &format!("Bearer {token}")).send_json(body).map_err(|e| http_error(service, e))?;
    let status = r.status();
    Ok((status, r.into_json().unwrap_or(Value::Null)))
}

pub fn me(graph: &str, token: &str) -> Result<String, String> {
    let v = get(graph, token, "/me?$select=mail,userPrincipalName,displayName")?;
    v["mail"].as_str().or(v["userPrincipalName"].as_str()).map(str::to_string).ok_or_else(|| "Microsoft gaf geen account terug".into())
}

// --- Outlook (mail) ---

pub fn inbox(graph: &str, token: &str, max: usize) -> Result<Vec<MailItem>, String> {
    let v = get(graph, token, &format!("/me/mailFolders/inbox/messages?$filter=isRead%20eq%20false&$top={}&$select=id,conversationId,subject,from,receivedDateTime,bodyPreview", max.clamp(1, 50)))?;
    Ok(v["value"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| {
            let name = m["from"]["emailAddress"]["name"].as_str().unwrap_or("");
            let address = m["from"]["emailAddress"]["address"].as_str().unwrap_or("").to_string();
            MailItem {
                app: "microsoft".into(),
                id: m["id"].as_str().unwrap_or("").into(),
                thread: m["conversationId"].as_str().unwrap_or("").into(),
                from: if name.is_empty() { address.clone() } else { format!("{name} <{address}>") },
                from_address: address,
                subject: m["subject"].as_str().unwrap_or("").into(),
                date: m["receivedDateTime"].as_str().unwrap_or("").into(),
                snippet: m["bodyPreview"].as_str().unwrap_or("").into(),
            }
        })
        .collect())
}

pub fn message_text(graph: &str, token: &str, id: &str) -> Result<String, String> {
    let v = get(graph, token, &format!("/me/messages/{}?$select=body", crate::utm::encode(id)))?;
    let content = v["body"]["content"].as_str().unwrap_or("");
    let text = if v["body"]["contentType"].as_str().is_some_and(|t| t.eq_ignore_ascii_case("html")) { apps::strip_html(content) } else { content.to_string() };
    Ok(text.chars().take(20_000).collect())
}

/// Versturen; met `reply_to` (bericht-ID) als antwoord in hetzelfde gesprek.
pub fn send(graph: &str, token: &str, p: &Value) -> Result<String, String> {
    let to = apps::email(p["to"].as_str().unwrap_or(""))?;
    let subject = apps::one_line(p["subject"].as_str().unwrap_or(""), "Onderwerp", 200)?;
    let body = p["body"].as_str().unwrap_or("");
    let (status, _) = match p["reply_to"].as_str().filter(|r| !r.is_empty()) {
        Some(id) => post(graph, token, &format!("/me/messages/{}/reply", crate::utm::encode(id)), json!({ "message": { "toRecipients": [{ "emailAddress": { "address": to } }] }, "comment": body }), "Outlook")?,
        None => post(
            graph,
            token,
            "/me/sendMail",
            json!({ "message": { "subject": subject, "body": { "contentType": "Text", "content": body }, "toRecipients": [{ "emailAddress": { "address": to } }] }, "saveToSentItems": true }),
            "Outlook",
        )?,
    };
    if status == 202 {
        Ok(format!("verstuurd aan {to} (Outlook)"))
    } else {
        Err(format!("Outlook gaf code {status} in plaats van 202; kijk bij Verzonden items of het gelukt is"))
    }
}

// --- Agenda ---

fn utc(s: &str) -> String {
    if s.is_empty() || s.ends_with('Z') || s.contains('+') {
        s.to_string()
    } else {
        format!("{}Z", s.split('.').next().unwrap_or(s))
    }
}

pub fn events(graph: &str, token: &str, from: &str, to: &str) -> Result<Vec<EventItem>, String> {
    let enc = crate::utm::encode;
    let v = get(graph, token, &format!("/me/calendarView?startDateTime={}&endDateTime={}&$top=50&$orderby=start/dateTime&$select=id,subject,start,end,location,isAllDay,isCancelled", enc(from), enc(to)))?;
    Ok(v["value"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["isCancelled"] != true)
        .map(|e| EventItem {
            app: "microsoft".into(),
            id: e["id"].as_str().unwrap_or("").into(),
            title: e["subject"].as_str().filter(|s| !s.is_empty()).unwrap_or("(zonder titel)").into(),
            start: utc(e["start"]["dateTime"].as_str().unwrap_or("")),
            end: utc(e["end"]["dateTime"].as_str().unwrap_or("")),
            location: e["location"]["displayName"].as_str().unwrap_or("").into(),
            all_day: e["isAllDay"] == true,
        })
        .collect())
}

pub fn create_event(graph: &str, token: &str, p: &Value) -> Result<String, String> {
    let t = |k: &str| p[k].as_str().unwrap_or("").trim_end_matches('Z').to_string();
    let body = json!({
        "subject": p["title"],
        "body": { "contentType": "Text", "content": p["description"] },
        "start": { "dateTime": t("start"), "timeZone": "UTC" },
        "end": { "dateTime": t("end"), "timeZone": "UTC" },
        "location": { "displayName": p["location"] },
    });
    let (_, r) = post(graph, token, "/me/events", body, "Outlook-agenda")?;
    r["webLink"].as_str().or(r["id"].as_str()).map(|l| format!("afspraak gemaakt: {l}")).ok_or_else(|| "Outlook gaf geen afspraak terug; kijk in je agenda".into())
}

// --- OneDrive ---

pub fn search_files(graph: &str, token: &str, query: &str) -> Result<Vec<FileItem>, String> {
    let q = query.trim().replace('\'', "''");
    let v = get(graph, token, &format!("/me/drive/root/search(q='{}')?$top=25&$select=id,name,file,lastModifiedDateTime,size", crate::utm::encode(&q)))?;
    Ok(v["value"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["file"].is_object())
        .map(|f| FileItem {
            app: "microsoft".into(),
            id: f["id"].as_str().unwrap_or("").into(),
            name: f["name"].as_str().unwrap_or("").into(),
            mime: f["file"]["mimeType"].as_str().unwrap_or("").into(),
            modified: f["lastModifiedDateTime"].as_str().unwrap_or("").into(),
            size: f["size"].as_u64(),
        })
        .collect())
}

pub fn file_text(paths: &Paths, graph: &str, token: &str, id: &str) -> Result<(String, String), String> {
    let id = crate::utm::encode(id);
    let meta = get(graph, token, &format!("/me/drive/items/{id}?$select=name,size"))?;
    let name = meta["name"].as_str().unwrap_or("bestand").to_string();
    if meta["size"].as_u64().is_some_and(|s| s > 30 * 1024 * 1024) {
        return Err(format!("\"{name}\" is groter dan 30 MB"));
    }
    let r = http(60).get(&format!("{}/me/drive/items/{id}/content", graph.trim_end_matches('/'))).set("Authorization", &format!("Bearer {token}")).call().map_err(|e| http_error("OneDrive", e))?;
    let mut bytes = Vec::new();
    r.into_reader().take(30 * 1024 * 1024).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok((name.clone(), apps::file_text(paths, &name, &bytes)?))
}

// --- Uitvoeren na goedkeuring ---

pub struct MicrosoftClient {
    pub graph: String,
    pub token: String,
}

impl Performer for MicrosoftClient {
    fn perform(&self, kind: &str, p: &Value) -> Result<String, String> {
        match kind {
            "mail_versturen" => send(&self.graph, &self.token, p),
            "afspraak_maken" => create_event(&self.graph, &self.token, p),
            other => Err(format!("Onbekende Microsoft-actie: {other}")),
        }
    }
}

pub fn client(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<MicrosoftClient, String> {
    Ok(MicrosoftClient { graph: endpoints.graph.clone(), token: token(settings, endpoints)? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn ok(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    #[test]
    fn inloggen_en_vernieuwen_bewaart_de_nieuwe_sleutel() {
        let u = auth_url(LOGIN_URL, "app-1", "http://localhost:5000", "ch", "st");
        assert!(u.contains("code_challenge_method=S256") && u.contains("offline_access") && u.contains("redirect_uri=http%3A%2F%2Flocalhost%3A5000"));
        let (url, seen) = server(vec![
            ok(json!({"access_token": "a1", "refresh_token": "r1"})),
            ok(json!({"access_token": "a2", "refresh_token": "r2"})),
            ("400 Bad Request", vec![], json!({"error": "invalid_grant"}).to_string()),
        ]);
        assert_eq!(exchange_code(&url, "app-1", "code", "ver", "http://localhost:5000").unwrap(), ("a1".to_string(), "r1".to_string()));
        let stored = std::cell::RefCell::new(String::new());
        assert_eq!(refresh(&url, "app-1", "r1", &|n| {
            *stored.borrow_mut() = n.to_string();
            Ok(())
        }).unwrap(), "a2");
        assert_eq!(*stored.borrow(), "r2", "Microsoft geeft een nieuwe vernieuwingssleutel");
        assert!(refresh(&url, "app-1", "r2", &|_| Ok(())).unwrap_err().contains("koppel opnieuw"));
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].2.contains("code_verifier=ver") && !reqs[0].2.contains("client_secret"), "zonder geheim (desktop-app)");
    }

    #[test]
    fn outlook_lezen_en_versturen() {
        let (url, seen) = server(vec![
            ok(json!({"value": [{"id": "m1", "conversationId": "c1", "subject": "Offerte", "from": {"emailAddress": {"name": "Piet", "address": "piet@x.nl"}}, "receivedDateTime": "2026-10-30T09:00:00Z", "bodyPreview": "Kunt u..."}]})),
            ok(json!({"body": {"contentType": "html", "content": "<html><style>p{}</style><p>Kunt u&nbsp;een offerte sturen?</p></html>"}})),
            ("202 Accepted", vec![], String::new()),
            ("202 Accepted", vec![], String::new()),
        ]);
        let m = inbox(&url, "tok", 10).unwrap();
        assert_eq!((m[0].from.as_str(), m[0].from_address.as_str(), m[0].thread.as_str()), ("Piet <piet@x.nl>", "piet@x.nl", "c1"));
        assert_eq!(message_text(&url, "tok", "m1").unwrap(), "Kunt u een offerte sturen?");
        assert_eq!(send(&url, "tok", &json!({"to": "piet@x.nl", "subject": "Re: Offerte", "body": "Volgt morgen.", "reply_to": "m1"})).unwrap(), "verstuurd aan piet@x.nl (Outlook)");
        send(&url, "tok", &json!({"to": "piet@x.nl", "subject": "Nieuw", "body": "Hallo"})).unwrap();
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].1.contains("isRead%20eq%20false"));
        assert!(reqs[2].1 == "/me/messages/m1/reply" && reqs[2].2.contains("\"comment\":\"Volgt morgen.\""));
        assert!(reqs[3].1 == "/me/sendMail" && reqs[3].2.contains("\"saveToSentItems\":true"));
    }

    #[test]
    fn agenda_en_onedrive() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let (url, seen) = server(vec![
            ok(json!({"value": [{"id": "e1", "subject": "Klant bellen", "start": {"dateTime": "2026-11-02T09:00:00.0000000"}, "end": {"dateTime": "2026-11-02T09:30:00.0000000"}, "location": {"displayName": ""}, "isAllDay": false},
                                {"id": "e2", "subject": "Weg", "isCancelled": true, "start": {"dateTime": "x"}, "end": {"dateTime": "x"}}]})),
            ok(json!({"id": "n1", "webLink": "https://outlook.live.com/calendar/item/n1"})),
            ok(json!({"value": [{"id": "f1", "name": "notities.txt", "file": {"mimeType": "text/plain"}, "size": 12}, {"id": "d1", "name": "Map", "folder": {}}]})),
            ok(json!({"name": "notities.txt", "size": 12})),
            ("200 OK", vec![], "Onze klanten: bakkerijen".into()),
        ]);
        let ev = events(&url, "tok", "2026-11-02T00:00:00Z", "2026-11-09T00:00:00Z").unwrap();
        assert_eq!((ev.len(), ev[0].start.as_str()), (1, "2026-11-02T09:00:00Z"));
        assert!(create_event(&url, "tok", &json!({"title": "Bel", "start": "2026-11-02T09:00:00Z", "end": "2026-11-02T09:30:00Z", "description": "", "location": ""})).unwrap().contains("outlook"));
        let f = search_files(&url, "tok", "notities").unwrap();
        assert_eq!(f.len(), 1, "mappen tellen niet");
        assert_eq!(file_text(&p, &url, "tok", "f1").unwrap().1, "Onze klanten: bakkerijen");
        let reqs = seen.lock().unwrap();
        assert!(reqs[1].2.contains("\"dateTime\":\"2026-11-02T09:00:00\"") && reqs[1].2.contains("\"timeZone\":\"UTC\""));
    }
}
