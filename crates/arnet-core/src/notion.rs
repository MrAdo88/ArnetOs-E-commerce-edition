//! Notion-koppeling (B71, app 5): pagina's zoeken en lezen (bijv. als bron voor de Learning Studio)
//! en, na goedkeuring, een nieuwe pagina maken (notities, plannen, verslagen).
//!
//! De gebruiker maakt in Notion een "interne integratie" en deelt daarna zelf de pagina's die ARNET
//! mag zien met die integratie. ARNET ziet dus alleen wat de gebruiker deelt. De sleutel staat in de
//! keyring (`notion_token`).

use crate::apps::{self, http, http_error, Performer};
use crate::store::Paths;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{json, Value};

pub const API_URL: &str = "https://api.notion.com/v1";
pub const VERSION: &str = "2022-06-28";
pub const SECRET: &str = "notion_token";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub url: String,
    pub edited: String,
}

fn call(method: &str, api: &str, token: &str, path: &str) -> ureq::Request {
    let url = format!("{}{path}", api.trim_end_matches('/'));
    let req = if method == "POST" { http(30).post(&url) } else { http(30).get(&url) };
    req.set("Authorization", &format!("Bearer {token}")).set("Notion-Version", VERSION)
}

fn json_of(r: Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
    r.map_err(|e| http_error("Notion", e))?.into_json().map_err(|_| "Notion gaf een onverwacht antwoord".into())
}

pub fn token() -> Result<String, String> {
    crate::secrets::get(SECRET)?.ok_or_else(|| "Sla eerst de Notion-integratiesleutel op (pagina Apps)".into())
}

/// Alleen lezen (B414): haalt de naam van het gekoppelde Notion-werkgebied op zonder iets te wijzigen.
pub fn me(api: &str, token: &str) -> Result<String, String> {
    let me = json_of(call("GET", api, token, "/users/me").call())?;
    Ok(me["bot"]["workspace_name"].as_str().or(me["name"].as_str()).unwrap_or("Notion").to_string())
}

/// Controleert de sleutel en bewaart het gekoppelde werkgebied.
pub fn connect(conn: &Connection, paths: &Paths, api: &str, token: &str) -> Result<apps::AppAccount, String> {
    let workspace = me(api, token)?;
    apps::set_account(conn, paths, "notion", &workspace, "alleen pagina's die je in Notion met de integratie deelt; nieuwe pagina's alleen na goedkeuring")
}

pub fn disconnect(conn: &Connection, paths: &Paths) -> Result<(), String> {
    apps::disconnect(conn, paths, "notion", &[SECRET])
}

fn title_of(page: &Value) -> String {
    let props = page["properties"].as_object();
    let t = props.and_then(|p| p.values().find(|v| v["type"] == "title")).map(|v| plain(&v["title"])).unwrap_or_default();
    if t.trim().is_empty() {
        "(zonder titel)".into()
    } else {
        t
    }
}

fn plain(rich: &Value) -> String {
    rich.as_array().into_iter().flatten().filter_map(|t| t["plain_text"].as_str()).collect()
}

pub fn search(api: &str, token: &str, query: &str) -> Result<Vec<Page>, String> {
    let body = json!({ "query": query.trim(), "filter": { "property": "object", "value": "page" }, "page_size": 25 });
    let v = json_of(call("POST", api, token, "/search").send_json(body))?;
    Ok(v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| Page { id: p["id"].as_str().unwrap_or("").into(), title: title_of(p), url: p["url"].as_str().unwrap_or("").into(), edited: p["last_edited_time"].as_str().unwrap_or("").into() })
        .collect())
}

/// Tekst van een pagina (eerste niveau; tot 500 blokken).
pub fn page_text(api: &str, token: &str, id: &str) -> Result<(String, String), String> {
    let id = crate::utm::encode(id);
    let page = json_of(call("GET", api, token, &format!("/pages/{id}")).call())?;
    let mut lines = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..5 {
        let path = format!("/blocks/{id}/children?page_size=100{}", cursor.as_deref().map(|c| format!("&start_cursor={}", crate::utm::encode(c))).unwrap_or_default());
        let v = json_of(call("GET", api, token, &path).call())?;
        for b in v["results"].as_array().into_iter().flatten() {
            let kind = b["type"].as_str().unwrap_or("");
            let text = plain(&b[kind]["rich_text"]);
            if text.trim().is_empty() {
                continue;
            }
            lines.push(match kind {
                "heading_1" => format!("# {text}"),
                "heading_2" => format!("## {text}"),
                "heading_3" => format!("### {text}"),
                "bulleted_list_item" | "numbered_list_item" => format!("- {text}"),
                "to_do" => format!("[{}] {text}", if b["to_do"]["checked"] == true { "x" } else { " " }),
                _ => text,
            });
        }
        match v["next_cursor"].as_str() {
            Some(c) if v["has_more"] == true => cursor = Some(c.to_string()),
            _ => break,
        }
    }
    Ok((title_of(&page), lines.join("\n")))
}

/// Tekst in alinea-blokken (Notion: hooguit 2.000 tekens per stukje, 100 blokken per keer).
fn paragraphs(text: &str) -> Vec<Value> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .flat_map(|p| {
            let chars: Vec<char> = p.chars().collect();
            chars.chunks(2000).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>()
        })
        .take(100)
        .map(|t| json!({ "object": "block", "type": "paragraph", "paragraph": { "rich_text": [{ "type": "text", "text": { "content": t } }] } }))
        .collect()
}

pub fn create_page(api: &str, token: &str, p: &Value) -> Result<String, String> {
    let body = json!({
        "parent": { "page_id": p["parent"] },
        "properties": { "title": { "title": [{ "type": "text", "text": { "content": p["title"] } }] } },
        "children": paragraphs(p["text"].as_str().unwrap_or("")),
    });
    let v = json_of(call("POST", api, token, "/pages").send_json(body))?;
    v["url"].as_str().map(|u| format!("pagina gemaakt: {u}")).ok_or_else(|| "Notion gaf geen pagina terug; kijk in Notion".into())
}

/// Voorstel: nieuwe pagina onder een gedeelde pagina (`parent`).
pub fn propose_page(conn: &Connection, paths: &Paths, agent_id: &str, parent: &str, parent_title: &str, title: &str, text: &str) -> Result<apps::Action, String> {
    apps::require(conn, "notion")?;
    let parent = parent.trim();
    if parent.is_empty() || parent.len() > 64 || !parent.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err("Kies de Notion-pagina waaronder de nieuwe pagina komt".into());
    }
    let title = apps::one_line(title, "Titel", 200)?;
    if text.trim().is_empty() || text.chars().count() > 100_000 {
        return Err("Tekst: 1 tot 100.000 tekens".into());
    }
    let payload = json!({ "parent": parent, "title": title, "text": text.trim() });
    let detail = format!("Onder \"{}\": {} ({} tekens)", parent_title.trim(), title, text.trim().chars().count());
    apps::propose(conn, paths, agent_id, "notion", "notion_pagina", &format!("Notion-pagina maken: {title}"), &detail, &payload, None)
}

pub struct NotionClient {
    pub api: String,
    pub token: String,
}

impl Performer for NotionClient {
    fn perform(&self, kind: &str, p: &Value) -> Result<String, String> {
        match kind {
            "notion_pagina" => create_page(&self.api, &self.token, p),
            other => Err(format!("Onbekende Notion-actie: {other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn ok(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    #[test]
    fn koppelen_zoeken_en_lezen() {
        let (_d, p, conn) = crate::apps::tests::setup();
        let (url, seen) = server(vec![
            ok(json!({"object": "user", "type": "bot", "bot": {"workspace_name": "Groene Tanden"}})),
            ok(json!({"results": [{"id": "p1", "url": "https://notion.so/p1", "last_edited_time": "2026-10-30T00:00:00Z", "properties": {"Name": {"type": "title", "title": [{"plain_text": "Merk"}, {"plain_text": "stem"}]}}}]})),
            ok(json!({"id": "p1", "properties": {"title": {"type": "title", "title": [{"plain_text": "Merkstem"}]}}})),
            ok(json!({"results": [
                {"type": "heading_1", "heading_1": {"rich_text": [{"plain_text": "Toon"}]}},
                {"type": "paragraph", "paragraph": {"rich_text": [{"plain_text": "Vriendelijk en kort."}]}},
                {"type": "to_do", "to_do": {"checked": true, "rich_text": [{"plain_text": "Geen jargon"}]}},
                {"type": "image", "image": {}}], "has_more": true, "next_cursor": "c2"})),
            ok(json!({"results": [{"type": "bulleted_list_item", "bulleted_list_item": {"rich_text": [{"plain_text": "Je, niet u"}]}}], "has_more": false})),
        ]);
        assert_eq!(connect(&conn, &p, &url, "secret_x").unwrap().account, "Groene Tanden");
        let pages = search(&url, "secret_x", "merk").unwrap();
        assert_eq!((pages[0].id.as_str(), pages[0].title.as_str()), ("p1", "Merkstem"));
        let (title, text) = page_text(&url, "secret_x", "p1").unwrap();
        assert_eq!((title.as_str(), text.as_str()), ("Merkstem", "# Toon\nVriendelijk en kort.\n[x] Geen jargon\n- Je, niet u"));
        let reqs = seen.lock().unwrap();
        assert!(reqs[1].0 == "POST" && reqs[1].2.contains("\"value\":\"page\""));
        assert!(reqs[4].1.contains("start_cursor=c2"), "volgende bladzijde");
    }

    #[test]
    fn pagina_maken_alleen_via_goedkeuring() {
        let (_d, p, conn) = crate::apps::tests::setup();
        assert!(propose_page(&conn, &p, "assistent", "p1", "Plannen", "Weekplan", "x").unwrap_err().contains("Koppel eerst"));
        crate::apps::set_account(&conn, &p, "notion", "Groene Tanden", "").unwrap();
        assert!(propose_page(&conn, &p, "assistent", "../x", "Plannen", "Weekplan", "x").is_err());
        let a = propose_page(&conn, &p, "assistent", "1f2e-ab", "Plannen", "Weekplan", "Maandag: posts.\n\nDinsdag: mail.").unwrap();
        assert_eq!(a.status, "wacht_op_goedkeuring");
        let (url, seen) = server(vec![ok(json!({"url": "https://notion.so/nieuw"}))]);
        let c = NotionClient { api: url, token: "t".into() };
        assert_eq!(c.perform("notion_pagina", &a.payload).unwrap(), "pagina gemaakt: https://notion.so/nieuw");
        let req = &seen.lock().unwrap()[0];
        assert!(req.2.contains("\"page_id\":\"1f2e-ab\"") && req.2.matches("\"type\":\"paragraph\"").count() == 2, "{}", req.2);
    }
}
