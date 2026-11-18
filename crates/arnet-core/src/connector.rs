//! Universal Software Connector (B165): agents gebruiken software van buiten via het Model Context
//! Protocol (MCP), met rechten per tool die de gebruiker zelf zet.
//!
//! Routes (zie ook het softwareregister, B161):
//! - **API**: de bestaande koppelingen (Shopify, Google, Microsoft, Meta, Notion, webhooks);
//! - **MCP** (dit bestand): een MCP-server die de gebruiker toevoegt, als **programma op deze computer**
//!   (stdio, zonder zichtbaar venster) of als **https-adres** (Streamable HTTP, met een optioneel token
//!   uit de keyring);
//! - **Browser**: agents lezen openbare pagina's (`web.lezen`). Een browser echt bedienen (klikken,
//!   formulieren) zit hier bewust niet in: dat vraagt een aparte download en een apart besluit.
//!
//! Veiligheid:
//! - alleen de gebruiker voegt servers toe; agents kunnen dat niet;
//! - elke tool staat standaard **uit**. "lezen" (zonder goedkeuring) kan alleen voor tools die de server
//!   als alleen-lezen aanmerkt; al het andere gaat per keer via jouw goedkeuring;
//! - uitvoer van een tool is onbetrouwbare tekst: die gaat door de bestaande injectiecontrole (B137) en
//!   wordt ingekort; tokens staan alleen in de keyring en komen nooit in de database of het logboek.

use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Stdio as Pipe};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

pub const PROTOCOL: &str = "2025-06-18";
pub const TOKEN_SLOTS: usize = 5;
const MAX_OUTPUT: usize = 8_000;
const MAX_TOOLS: usize = 100;

pub const UIT: &str = "uit";
pub const LEZEN: &str = "lezen";
pub const AKKOORD: &str = "akkoord";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NewServer {
    pub name: String,
    /// "programma" of "https".
    pub kind: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub url: String,
    /// Keyring-plek connector_token_1..5 voor een https-server met token.
    #[serde(default)]
    pub token_slot: Option<i64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    /// Zegt de server dat deze tool alleen leest? (Een opgave van de server; ARNET kan dat niet controleren.)
    pub read_only: bool,
    /// "uit", "lezen" of "akkoord".
    pub permission: String,
    pub input_schema: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Server {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub command: String,
    pub args: Vec<String>,
    pub url: String,
    pub token_slot: Option<i64>,
    pub last_checked_at: Option<String>,
    pub last_error: Option<String>,
    pub tools: Vec<ToolInfo>,
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn token_name(slot: i64) -> String {
    format!("connector_token_{slot}")
}

fn is_local_http(url: &str) -> bool {
    ["http://localhost", "http://127.0.0.1", "http://[::1]"].iter().any(|p| url.starts_with(p) && url[p.len()..].chars().next().is_none_or(|c| c == ':' || c == '/'))
}

fn validate(n: &NewServer) -> Result<NewServer, String> {
    let name = n.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 80 || name.contains('/') {
        return Err("Geef de connector een korte naam zonder / (max. 80 tekens)".into());
    }
    match n.kind.as_str() {
        "programma" => {
            let command = n.command.trim().to_string();
            if command.is_empty() || command.chars().count() > 500 {
                return Err("Vul het programma in dat de MCP-server start (bijv. npx)".into());
            }
            if n.args.len() > 20 || n.args.iter().any(|a| a.chars().count() > 500 || a.contains('\0')) {
                return Err("Hooguit 20 onderdelen, elk max. 500 tekens".into());
            }
            Ok(NewServer { name, kind: "programma".into(), command, args: n.args.iter().map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect(), url: String::new(), token_slot: None })
        }
        "https" => {
            let url = n.url.trim().to_string();
            if !(url.starts_with("https://") || is_local_http(&url)) || url.chars().count() > 500 || url.contains(char::is_whitespace) {
                return Err("Gebruik een https-adres (http mag alleen voor localhost)".into());
            }
            if let Some(s) = n.token_slot {
                if !(1..=TOKEN_SLOTS as i64).contains(&s) {
                    return Err("Kies tokenplek 1 tot 5".into());
                }
            }
            Ok(NewServer { name, kind: "https".into(), command: String::new(), args: Vec::new(), url, token_slot: n.token_slot })
        }
        _ => Err("Kies 'programma' (op deze computer) of 'https' (een adres)".into()),
    }
}

// --- Opslag ---

fn tools_of(conn: &Connection, server: i64) -> Result<Vec<ToolInfo>, String> {
    let mut stmt = conn.prepare("SELECT name, description, read_only, permission, input_schema FROM connector_tools WHERE server_id = ?1 ORDER BY name").map_err(err)?;
    let rows = stmt
        .query_map([server], |r| Ok(ToolInfo { name: r.get(0)?, description: r.get(1)?, read_only: r.get(2)?, permission: r.get(3)?, input_schema: r.get(4)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn server_row(r: &rusqlite::Row) -> rusqlite::Result<Server> {
    let args: String = r.get(4)?;
    Ok(Server {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: r.get(2)?,
        command: r.get(3)?,
        args: serde_json::from_str(&args).unwrap_or_default(),
        url: r.get(5)?,
        token_slot: r.get(6)?,
        last_checked_at: r.get(7)?,
        last_error: r.get(8)?,
        tools: Vec::new(),
    })
}

const SERVER_COLS: &str = "id, name, kind, command, args, url, token_slot, last_checked_at, last_error";

pub fn servers(conn: &Connection) -> Result<Vec<Server>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {SERVER_COLS} FROM connector_servers ORDER BY name COLLATE NOCASE, id")).map_err(err)?;
    let mut out: Vec<Server> = stmt.query_map([], server_row).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    for s in &mut out {
        s.tools = tools_of(conn, s.id)?;
    }
    Ok(out)
}

pub fn server(conn: &Connection, id: i64) -> Result<Server, String> {
    let mut s = conn
        .query_row(&format!("SELECT {SERVER_COLS} FROM connector_servers WHERE id = ?1"), [id], server_row)
        .optional()
        .map_err(err)?
        .ok_or("Deze connector bestaat niet (meer)")?;
    s.tools = tools_of(conn, id)?;
    Ok(s)
}

pub fn add_server(conn: &Connection, paths: &Paths, n: &NewServer) -> Result<Server, String> {
    let n = validate(n)?;
    let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM connector_servers WHERE name = ?1 COLLATE NOCASE)", [&n.name], |r| r.get(0)).map_err(err)?;
    if exists {
        return Err("Er is al een connector met deze naam".into());
    }
    let t = now();
    conn.execute(
        "INSERT INTO connector_servers (name, kind, command, args, url, token_slot, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![n.name, n.kind, n.command, serde_json::to_string(&n.args).unwrap_or_else(|_| "[]".into()), n.url, n.token_slot, t],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    // Nooit het token zelf; alleen wat er is toegevoegd.
    append_log(paths, crate::agentconfig::USER, "Connector toegevoegd", &format!("#{id} {} ({})", n.name, if n.kind == "programma" { n.command.clone() } else { n.url.clone() }))?;
    server(conn, id)
}

pub fn delete_server(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let s = server(conn, id)?;
    conn.execute("DELETE FROM connector_tools WHERE server_id = ?1", [id]).map_err(err)?;
    conn.execute("DELETE FROM connector_servers WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, crate::agentconfig::USER, "Connector verwijderd", &format!("#{id} {}", s.name))
}

/// Recht per tool zetten. "lezen" alleen als de server de tool als alleen-lezen aanmerkt.
pub fn set_permission(conn: &Connection, paths: &Paths, id: i64, tool: &str, permission: &str) -> Result<Server, String> {
    let s = server(conn, id)?;
    let t = s.tools.iter().find(|t| t.name == tool).ok_or("Deze tool bestaat niet (meer) bij de connector")?;
    match permission {
        UIT | AKKOORD => {}
        LEZEN if t.read_only => {}
        LEZEN => return Err("Deze tool kan iets veranderen; kies 'met jouw akkoord'".into()),
        _ => return Err("Kies uit, lezen of met jouw akkoord".into()),
    }
    conn.execute("UPDATE connector_tools SET permission = ?1, updated_at = ?2 WHERE server_id = ?3 AND name = ?4", params![permission, now(), id, tool]).map_err(err)?;
    append_log(paths, crate::agentconfig::USER, "Connectorrecht gewijzigd", &format!("{}/{tool}: {permission}", s.name))?;
    server(conn, id)
}

/// Tools opnieuw ophalen; bekende tools houden hun recht, nieuwe staan uit, verdwenen tools gaan weg.
pub fn store_tools(conn: &Connection, id: i64, found: &[(String, String, bool, String)]) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    let t = now();
    let names: Vec<&String> = found.iter().map(|f| &f.0).collect();
    for old in tools_of(conn, id)? {
        if !names.contains(&&old.name) {
            conn.execute("DELETE FROM connector_tools WHERE server_id = ?1 AND name = ?2", params![id, old.name]).map_err(err)?;
        }
    }
    for (name, description, read_only, schema) in found {
        conn.execute(
            "INSERT INTO connector_tools (server_id, name, description, read_only, permission, input_schema, updated_at) VALUES (?1, ?2, ?3, ?4, 'uit', ?5, ?6)
             ON CONFLICT(server_id, name) DO UPDATE SET description = excluded.description, read_only = excluded.read_only, input_schema = excluded.input_schema, updated_at = excluded.updated_at,
               permission = CASE WHEN connector_tools.permission = 'lezen' AND excluded.read_only = 0 THEN 'akkoord' ELSE connector_tools.permission END",
            params![id, name, description, read_only, schema, t],
        )
        .map_err(err)?;
    }
    conn.execute("UPDATE connector_servers SET last_checked_at = ?1, last_error = NULL, updated_at = ?1 WHERE id = ?2", params![t, id]).map_err(err)?;
    tx.commit().map_err(err)
}

/// Verbinden en de tools ophalen. Een fout wordt bewaard en eerlijk getoond.
pub fn refresh(conn: &Connection, paths: &Paths, id: i64) -> Result<Server, String> {
    let s = server(conn, id)?;
    match connect(&s, Duration::from_secs(30)).and_then(|mut t| list_tools(t.as_mut())) {
        Ok(found) => {
            store_tools(conn, id, &found)?;
            append_log(paths, crate::agentconfig::USER, "Connector bijgewerkt", &format!("{}: {} tool(s)", s.name, found.len()))?;
            server(conn, id)
        }
        Err(e) => {
            conn.execute("UPDATE connector_servers SET last_checked_at = ?1, last_error = ?2 WHERE id = ?3", params![now(), e, id]).map_err(err)?;
            Err(e)
        }
    }
}

// --- Voor agents ---

/// Wat een agent mag gebruiken (alles wat niet uit staat), als tekst voor de agent.
pub fn agent_list(conn: &Connection) -> Result<String, String> {
    let mut lines = Vec::new();
    for s in servers(conn)? {
        for t in s.tools.iter().filter(|t| t.permission != UIT) {
            let how = if t.permission == LEZEN { "lezen (connector.lezen, geen goedkeuring)" } else { "met goedkeuring (connector.gebruiken)" };
            lines.push(format!("- server \"{}\", tool \"{}\" [{how}]: {} | invoer: {}", s.name, t.name, t.description.chars().take(300).collect::<String>(), t.input_schema.chars().take(400).collect::<String>()));
        }
    }
    Ok(if lines.is_empty() { "Er staan geen connector-tools open. De gebruiker zet ze aan bij Apps → Connectors.".into() } else { lines.join("\n") })
}

/// Een tool aanroepen namens een agent. `need`: LEZEN (connector.lezen) of AKKOORD (connector.gebruiken,
/// waarvoor de takenmotor al goedkeuring heeft gevraagd). Een tool die uit staat, kan nooit.
pub fn use_tool(conn: &Connection, server_name: &str, tool: &str, args: &Value, need: &str) -> Result<String, String> {
    let s = servers(conn)?.into_iter().find(|s| s.name.eq_ignore_ascii_case(server_name.trim())).ok_or("Onbekende connector")?;
    let t = s.tools.iter().find(|t| t.name == tool).ok_or("Onbekende tool bij deze connector")?;
    match (need, t.permission.as_str()) {
        (_, UIT) => return Err("Deze tool staat uit; de gebruiker moet hem eerst openzetten".into()),
        (LEZEN, AKKOORD) => return Err("Deze tool vraagt goedkeuring; gebruik connector.gebruiken".into()),
        _ => {}
    }
    if !args.is_object() && !args.is_null() {
        return Err("De invoer moet een JSON-object zijn".into());
    }
    let mut tr = connect(&s, Duration::from_secs(60))?;
    call_tool(tr.as_mut(), tool, if args.is_null() { json!({}) } else { args.clone() })
}

// --- MCP-protocol ---

pub trait Transport {
    /// Verzoek met antwoord (het "result"-deel); een MCP-fout wordt een Err.
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String>;
    fn notify(&mut self, method: &str, params: Value) -> Result<(), String>;
}

fn result_of(v: Value, id: u64) -> Option<Result<Value, String>> {
    if v.get("id").and_then(Value::as_u64) != Some(id) {
        return None;
    }
    Some(match (v.get("result"), v.get("error")) {
        (Some(r), _) => Ok(r.clone()),
        (_, Some(e)) => Err(format!("De server gaf een fout: {}", e.get("message").and_then(Value::as_str).unwrap_or("onbekend").chars().take(300).collect::<String>())),
        _ => Err("Ongeldig antwoord van de server".into()),
    })
}

fn initialize(t: &mut dyn Transport) -> Result<(), String> {
    t.request("initialize", json!({"protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "ARNET", "version": env!("CARGO_PKG_VERSION")}}))?;
    t.notify("notifications/initialized", json!({}))
}

/// (naam, omschrijving, alleen-lezen volgens de server, invoerschema als tekst); met paginering.
pub fn list_tools(t: &mut dyn Transport) -> Result<Vec<(String, String, bool, String)>, String> {
    let mut out = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..20 {
        let params = cursor.as_ref().map(|c| json!({"cursor": c})).unwrap_or_else(|| json!({}));
        let r = t.request("tools/list", params)?;
        for tool in r.get("tools").and_then(Value::as_array).cloned().unwrap_or_default() {
            let Some(name) = tool.get("name").and_then(Value::as_str) else { continue };
            if name.is_empty() || name.chars().count() > 128 || out.len() >= MAX_TOOLS {
                continue;
            }
            let desc = tool.get("description").and_then(Value::as_str).unwrap_or("").chars().take(1_000).collect::<String>();
            let ro = tool.pointer("/annotations/readOnlyHint").and_then(Value::as_bool).unwrap_or(false);
            let schema = tool.get("inputSchema").map(|s| s.to_string()).unwrap_or_else(|| "{}".into()).chars().take(4_000).collect();
            out.push((name.to_string(), crate::liveshell::clean(&desc), ro, schema));
        }
        cursor = r.get("nextCursor").and_then(Value::as_str).map(str::to_string);
        if cursor.is_none() {
            break;
        }
    }
    Ok(out)
}

/// Roept een tool aan en geeft de tekst van het resultaat (andere inhoud wordt benoemd, niet getoond).
pub fn call_tool(t: &mut dyn Transport, name: &str, args: Value) -> Result<String, String> {
    let r = t.request("tools/call", json!({"name": name, "arguments": args}))?;
    let mut parts = Vec::new();
    for c in r.get("content").and_then(Value::as_array).cloned().unwrap_or_default() {
        match c.get("type").and_then(Value::as_str) {
            Some("text") => parts.push(c.get("text").and_then(Value::as_str).unwrap_or("").to_string()),
            Some(other) => parts.push(format!("[{other} niet getoond]")),
            None => {}
        }
    }
    if parts.is_empty() {
        if let Some(s) = r.get("structuredContent") {
            parts.push(s.to_string());
        }
    }
    let text = parts.join("\n");
    let text = if text.chars().count() > MAX_OUTPUT { format!("{}… (ingekort)", text.chars().take(MAX_OUTPUT).collect::<String>()) } else { text };
    if r.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(format!("De tool meldde een fout: {}", text.chars().take(500).collect::<String>()));
    }
    Ok(text)
}

/// Verbinden en de MCP-handdruk doen.
pub fn connect(s: &Server, timeout: Duration) -> Result<Box<dyn Transport>, String> {
    let mut t: Box<dyn Transport> = match s.kind.as_str() {
        "programma" => Box::new(Stdio::start(&s.command, &s.args, timeout)?),
        "https" => {
            let token = match s.token_slot {
                Some(slot) => crate::secrets::get(&token_name(slot))?,
                None => None,
            };
            Box::new(Https { url: s.url.clone(), token, session: None, next: 0, http: crate::http::agent(timeout) })
        }
        _ => return Err("Onbekende soort connector".into()),
    };
    initialize(t.as_mut())?;
    Ok(t)
}

/// MCP-server als programma: één JSON-bericht per regel via stdin/stdout. Het programma stopt als de
/// verbinding wordt gesloten.
pub struct Stdio {
    child: Child,
    stdin: std::process::ChildStdin,
    lines: Receiver<String>,
    next: u64,
    timeout: Duration,
}

impl Stdio {
    pub fn start(command: &str, args: &[String], timeout: Duration) -> Result<Self, String> {
        let mut child = crate::proces::stil(command)
            .args(args)
            .stdin(Pipe::piped())
            .stdout(Pipe::piped())
            .stderr(Pipe::null())
            .spawn()
            .map_err(|e| format!("Kon '{command}' niet starten: {e}"))?;
        let stdin = child.stdin.take().ok_or("Geen invoer naar het programma")?;
        let stdout = child.stdout.take().ok_or("Geen uitvoer van het programma")?;
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self { child, stdin, lines, next: 0, timeout })
    }

    fn send(&mut self, msg: &Value) -> Result<(), String> {
        writeln!(self.stdin, "{msg}").and_then(|_| self.stdin.flush()).map_err(|e| format!("Het programma neemt geen invoer aan: {e}"))
    }
}

impl Transport for Stdio {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next += 1;
        let id = self.next;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let deadline = std::time::Instant::now() + self.timeout;
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let line = self.lines.recv_timeout(left).map_err(|_| format!("Geen antwoord van het programma binnen {} s", self.timeout.as_secs()))?;
            // Regels die geen antwoord op dit verzoek zijn (meldingen, logregels) slaan we over.
            if let Some(r) = serde_json::from_str::<Value>(&line).ok().and_then(|v| result_of(v, id)) {
                return r;
            }
        }
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.send(&json!({"jsonrpc": "2.0", "method": method, "params": params}))
    }
}

impl Drop for Stdio {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// MCP-server via https (Streamable HTTP): elk bericht een POST; het antwoord is JSON of een korte
/// event-stream. Altijd via `http::agent` (proxy en systeemcertificaten).
pub struct Https {
    url: String,
    token: Option<String>,
    session: Option<String>,
    next: u64,
    http: crate::http::Http,
}

impl Https {
    fn post(&mut self, body: &Value) -> Result<(Option<String>, String), String> {
        let mut req = self.http.post(&self.url).set("Content-Type", "application/json").set("Accept", "application/json, text/event-stream").set("MCP-Protocol-Version", PROTOCOL);
        if let Some(t) = &self.token {
            req = req.set("Authorization", &format!("Bearer {t}"));
        }
        if let Some(s) = &self.session {
            req = req.set("Mcp-Session-Id", s);
        }
        match req.send_string(&body.to_string()) {
            Ok(resp) => {
                let session = resp.header("Mcp-Session-Id").map(str::to_string);
                let mut text = String::new();
                use std::io::Read;
                resp.into_reader().take(4_000_000).read_to_string(&mut text).map_err(|e| format!("Antwoord van de server onleesbaar: {e}"))?;
                Ok((session, text))
            }
            Err(ureq::Error::Status(401 | 403, _)) => Err("De server weigert de toegang (token ontbreekt of klopt niet)".into()),
            Err(ureq::Error::Status(code, _)) => Err(format!("De server antwoordde met fout {code}")),
            Err(e) => Err(format!("Geen verbinding met de server: {}", crate::liveshell::clean(&e.to_string()))),
        }
    }
}

/// JSON-berichten uit een antwoord: gewone JSON, of de `data:`-regels van een event-stream.
fn messages(text: &str) -> Vec<Value> {
    if let Ok(v) = serde_json::from_str::<Value>(text.trim()) {
        return if let Value::Array(a) = v { a } else { vec![v] };
    }
    text.lines().filter_map(|l| l.strip_prefix("data:")).filter_map(|d| serde_json::from_str::<Value>(d.trim()).ok()).collect()
}

impl Transport for Https {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next += 1;
        let id = self.next;
        let (session, text) = self.post(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        if session.is_some() {
            self.session = session;
        }
        messages(&text).into_iter().find_map(|v| result_of(v, id)).unwrap_or_else(|| Err("Geen antwoord op het verzoek van ARNET".into()))
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.post(&json!({"jsonrpc": "2.0", "method": method, "params": params})).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::youtube::tests::server as http_server;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        (dir, paths, db::open_in_memory().unwrap())
    }

    fn ok(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    #[test]
    fn invoer_wordt_gecontroleerd() {
        let p = |kind: &str, command: &str, url: &str| NewServer { name: "Test".into(), kind: kind.into(), command: command.into(), args: vec![], url: url.into(), token_slot: None };
        assert!(validate(&p("programma", "npx", "")).is_ok());
        assert!(validate(&p("programma", " ", "")).is_err());
        assert!(validate(&p("https", "", "https://mcp.example.com/mcp")).is_ok());
        assert!(validate(&p("https", "", "http://localhost:3000/mcp")).is_ok());
        assert!(validate(&p("https", "", "http://example.com/mcp")).is_err(), "http alleen lokaal");
        assert!(validate(&p("https", "", "http://localhost.evil.com/mcp")).is_err());
        assert!(validate(&p("ftp", "", "")).is_err());
        assert!(validate(&NewServer { token_slot: Some(9), ..p("https", "", "https://a.b/c") }).is_err());
        assert!(validate(&NewServer { name: "a/b".into(), ..p("programma", "npx", "") }).is_err());
    }

    #[test]
    fn https_handdruk_tools_en_aanroep_met_eventstream() {
        let (url, seen) = http_server(vec![
            ("200 OK", vec![("Content-Type", "application/json".to_string()), ("Mcp-Session-Id", "sessie-1".to_string())], json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":PROTOCOL,"capabilities":{}}}).to_string()),
            ("202 Accepted", vec![], String::new()),
            ok(json!({"jsonrpc":"2.0","id":2,"result":{"tools":[
                {"name":"zoek","description":"Zoek in documenten","annotations":{"readOnlyHint":true},"inputSchema":{"type":"object"}},
                {"name":"maak","description":"Maak een document\u{1b}[31m"}
            ]}})),
            ("200 OK", vec![("Content-Type", "text/event-stream".to_string())], format!("event: message\ndata: {}\n\n", json!({"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"3 treffers"},{"type":"image","data":"..."}]}}))),
        ]);
        let s = Server { id: 1, name: "Docs".into(), kind: "https".into(), command: String::new(), args: vec![], url: format!("{url}/mcp"), token_slot: None, last_checked_at: None, last_error: None, tools: vec![] };
        let mut t = connect(&s, Duration::from_secs(5)).unwrap();
        let tools = list_tools(t.as_mut()).unwrap();
        assert_eq!(tools.len(), 2);
        assert!(tools[0].2 && !tools[1].2, "alleen-lezen volgens de server");
        assert_eq!(tools[1].1, "Maak een document", "stuurtekens uit de omschrijving");
        assert_eq!(call_tool(t.as_mut(), "zoek", json!({"q": "x"})).unwrap(), "3 treffers\n[image niet getoond]");
        let seen = seen.lock().unwrap();
        assert!(seen.iter().skip(1).all(|r| r.2.to_lowercase().contains("mcp-session-id: sessie-1")), "sessie-id meegestuurd");
    }

    #[test]
    fn rechten_per_tool_en_gebruik_door_agent() {
        let (_d, paths, conn) = setup();
        let s = add_server(&conn, &paths, &NewServer { name: "Docs".into(), kind: "https".into(), command: String::new(), args: vec![], url: "https://mcp.example.com/mcp".into(), token_slot: None }).unwrap();
        assert!(add_server(&conn, &paths, &NewServer { name: "docs".into(), kind: "programma".into(), command: "npx".into(), args: vec![], url: String::new(), token_slot: None }).is_err(), "dubbele naam");
        store_tools(&conn, s.id, &[("zoek".into(), "Zoeken".into(), true, "{}".into()), ("maak".into(), "Maken".into(), false, "{}".into())]).unwrap();
        let s = server(&conn, s.id).unwrap();
        assert!(s.tools.iter().all(|t| t.permission == UIT), "standaard uit");
        assert!(agent_list(&conn).unwrap().contains("geen connector-tools open"));
        assert!(use_tool(&conn, "Docs", "zoek", &json!({}), LEZEN).unwrap_err().contains("staat uit"));
        assert!(set_permission(&conn, &paths, s.id, "maak", LEZEN).unwrap_err().contains("akkoord"), "schrijvende tool niet zonder goedkeuring");
        set_permission(&conn, &paths, s.id, "zoek", LEZEN).unwrap();
        set_permission(&conn, &paths, s.id, "maak", AKKOORD).unwrap();
        let list = agent_list(&conn).unwrap();
        assert!(list.contains("\"zoek\" [lezen") && list.contains("\"maak\" [met goedkeuring"), "{list}");
        assert!(use_tool(&conn, "Docs", "maak", &json!({}), LEZEN).unwrap_err().contains("goedkeuring"));
        // Opnieuw ophalen: recht blijft; zegt de server ineens dat 'zoek' kan schrijven, dan wordt het 'akkoord'.
        store_tools(&conn, s.id, &[("zoek".into(), "Zoeken".into(), false, "{}".into())]).unwrap();
        let s = server(&conn, s.id).unwrap();
        assert_eq!(s.tools.len(), 1, "verdwenen tool weg");
        assert_eq!(s.tools[0].permission, AKKOORD);
        delete_server(&conn, &paths, s.id).unwrap();
        assert!(servers(&conn).unwrap().is_empty());
        let log = crate::store::read_log(&paths, 20).unwrap();
        assert!(log.iter().any(|e| e.action == "Connectorrecht gewijzigd"));
    }

    #[cfg(unix)]
    #[test]
    fn programma_via_stdio() {
        // Een nagebootste MCP-server als shellscript: leest een regel, geeft het vaste antwoord.
        let init = json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":PROTOCOL,"capabilities":{}}});
        let list = json!({"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"tijd","description":"Hoe laat","annotations":{"readOnlyHint":true}}]}});
        let script = format!("read a; echo 'log: opgestart'; echo '{init}'; read b; read c; echo '{list}'; read d");
        let mut t = Stdio::start("sh", &["-c".into(), script], Duration::from_secs(5)).unwrap();
        initialize(&mut t).unwrap();
        let tools = list_tools(&mut t).unwrap();
        assert_eq!(tools[0].0, "tijd");
        // Programma dat niet antwoordt: nette fout na de tijdsgrens.
        let mut slow = Stdio::start("sh", &["-c".into(), "read a; sleep 5".into()], Duration::from_millis(300)).unwrap();
        assert!(slow.request("initialize", json!({})).unwrap_err().contains("Geen antwoord"));
        assert!(Stdio::start("bestaat-zeker-niet-xyz", &[], Duration::from_secs(1)).is_err());
    }
}
