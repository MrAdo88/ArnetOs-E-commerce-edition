//! Eigen inlog voor de online AI-koppeling (B121): OAuth 2.1 volgens de MCP-autorisatiespecificatie,
//! zodat ChatGPT en Claude (ook op telefoon en web) via een https-adres met ARNET kunnen praten.
//!
//! Hoe het werkt, in gewone taal:
//! 1. Een AI-app meldt zich aan (`register`, RFC 7591) en krijgt een app-nummer.
//! 2. De gebruiker wordt naar de inlogpagina van ARNET gestuurd (`authorize`). Daar staat GEEN
//!    wachtwoordveld: de pagina zegt "open ARNET op je computer en klik Toestaan" en toont een
//!    controlecode. Alleen wie achter de computer met ARNET zit, kan dus toestaan.
//! 3. Na "Toestaan" in ARNET gaat de browser terug naar de AI-app met een eenmalige code; die ruilt
//!    de app (met PKCE, RFC 7636) in voor een toegangssleutel (`token`).
//! 4. Met die sleutel mag de app MCP gebruiken, binnen de rechten van Instellingen → AI Connect.
//!
//! Veiligheid:
//! - Sleutels en codes staan alleen **gehasht** (SHA-256) in de database.
//! - Toegangssleutel 1 uur, vernieuwsleutel 30 dagen en bij elk gebruik vervangen (rotatie);
//!   een al gebruikte vernieuwsleutel trekt alle sleutels van die app in (diefstaldetectie).
//! - Codes: 2 minuten, één keer bruikbaar, gebonden aan app, terugkeeradres en PKCE (alleen S256).
//! - Terugkeeradressen alleen https (of http op deze computer), exact zoals aangemeld.
//! - Grenzen tegen misbruik vanaf internet: hooguit 20 apps, 10 aanmeldingen per uur, 5 wachtende
//!   inlogverzoeken; verzoeken verlopen na 10 minuten.
//! - Intrekken per app werkt meteen.

use crate::store::{append_log, now};
use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const ACCESS_SECS: i64 = 3600;
const REFRESH_SECS: i64 = 30 * 24 * 3600;
const CODE_SECS: i64 = 120;
const REQUEST_SECS: i64 = 600;
const MAX_CLIENTS: i64 = 20;
const MAX_REGISTRATIONS_PER_HOUR: i64 = 10;
const MAX_WAITING: i64 = 5;
const MAX_REDIRECTS: usize = 5;
const ACTOR: &str = "AI-koppeling (online)";

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn at(secs: i64) -> String {
    (chrono::Utc::now() + chrono::Duration::seconds(secs)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn ago(secs: i64) -> String {
    at(-secs)
}

/// 32 willekeurige bytes als base64url: 256 bits, zonder voorkeur voor bepaalde tekens.
fn secret() -> String {
    use rand_core::{OsRng, RngCore};
    let mut b = [0u8; 32];
    OsRng.fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

fn hash(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Zes cijfers om op de inlogpagina en in ARNET te vergelijken.
fn match_code() -> String {
    use rand_core::{OsRng, RngCore};
    format!("{:06}", OsRng.next_u32() % 1_000_000)
}

/// Fout voor de app, in de vorm van RFC 6749 (`error`, `error_description`).
#[derive(Debug, Clone, PartialEq)]
pub struct OAuthError {
    pub code: &'static str,
    pub description: String,
}

impl OAuthError {
    fn new(code: &'static str, description: impl Into<String>) -> Self {
        Self { code, description: description.into() }
    }
    pub fn json(&self) -> Value {
        json!({ "error": self.code, "error_description": self.description })
    }
}

fn internal(e: impl std::fmt::Display) -> OAuthError {
    OAuthError::new("server_error", e.to_string())
}

// ------------------------------------------------------------------ metadata

/// RFC 9728: welke inlogserver hoort bij `<base>/mcp`.
pub fn protected_resource_metadata(base: &str) -> Value {
    json!({
        "resource": format!("{base}/mcp"),
        "authorization_servers": [base],
        "bearer_methods_supported": ["header"],
        "resource_name": "ARNET OS",
    })
}

/// RFC 8414: hoe de inlog werkt.
pub fn authorization_server_metadata(base: &str) -> Value {
    json!({
        "issuer": base,
        "authorization_endpoint": format!("{base}/authorize"),
        "token_endpoint": format!("{base}/token"),
        "registration_endpoint": format!("{base}/register"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "scopes_supported": ["arnet"],
    })
}

// ------------------------------------------------------------------ apps

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Client {
    pub id: String,
    pub name: String,
    /// Waar de inlog naar terugkeert (laat zien wie de app is, bijv. chatgpt.com of claude.ai).
    pub redirect_hosts: Vec<String>,
    pub created_at: String,
    pub approved_at: Option<String>,
    pub last_used_at: Option<String>,
}

fn redirect_ok(uri: &str) -> bool {
    if uri.len() > 500 || uri.contains('#') || uri.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let Some(rest) = uri.strip_prefix("https://").or_else(|| uri.strip_prefix("http://")) else { return false };
    let host = rest.split(['/', '?']).next().unwrap_or("");
    if host.is_empty() || host.contains('@') {
        return false;
    }
    if uri.starts_with("http://") {
        // Alleen apps op deze computer mogen zonder https terugkeren.
        let name = host.rsplit_once(':').map(|(h, _)| h).unwrap_or(host);
        return name == "localhost" || name == "127.0.0.1" || name == "[::1]";
    }
    true
}

fn host_of(uri: &str) -> String {
    uri.split_once("://").map(|(_, r)| r).unwrap_or(uri).split(['/', '?']).next().unwrap_or("").to_string()
}

/// RFC 7591: een AI-app meldt zich aan.
pub fn register(conn: &Connection, paths: &crate::store::Paths, body: &Value) -> Result<Value, OAuthError> {
    let uris: Vec<String> = body["redirect_uris"].as_array().map(|a| a.iter().filter_map(|u| u.as_str().map(str::to_string)).collect()).unwrap_or_default();
    if uris.is_empty() || uris.len() > MAX_REDIRECTS || !uris.iter().all(|u| redirect_ok(u)) {
        return Err(OAuthError::new("invalid_redirect_uri", "Terugkeeradressen moeten https zijn (of http op deze computer), hooguit 5"));
    }
    if let Some(method) = body["token_endpoint_auth_method"].as_str() {
        if method != "none" {
            return Err(OAuthError::new("invalid_client_metadata", "Alleen publieke apps met PKCE (token_endpoint_auth_method none)"));
        }
    }
    let active: i64 = conn.query_row("SELECT COUNT(*) FROM mcp_oauth_clients WHERE revoked_at IS NULL", [], |r| r.get(0)).map_err(internal)?;
    if active >= MAX_CLIENTS {
        return Err(OAuthError::new("invalid_client_metadata", "Te veel aangemelde apps; trek er eerst een in bij ARNET → AI Connect"));
    }
    let recent: i64 = conn.query_row("SELECT COUNT(*) FROM mcp_oauth_clients WHERE created_at >= ?1", [ago(3600)], |r| r.get(0)).map_err(internal)?;
    if recent >= MAX_REGISTRATIONS_PER_HOUR {
        return Err(OAuthError::new("invalid_client_metadata", "Te veel aanmeldingen; probeer het over een uur opnieuw"));
    }
    let name: String = body["client_name"].as_str().unwrap_or("Onbekende app").chars().filter(|c| !c.is_control()).take(60).collect();
    let name = if name.trim().is_empty() { "Onbekende app".to_string() } else { name.trim().to_string() };
    let id = format!("app_{}", &secret()[..24]);
    let issued = chrono::Utc::now().timestamp();
    conn.execute(
        "INSERT INTO mcp_oauth_clients (id, name, redirect_uris, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, name, serde_json::to_string(&uris).map_err(internal)?, now()],
    )
    .map_err(internal)?;
    let _ = append_log(paths, ACTOR, "AI-app aangemeld", &format!("{name} (wacht nog op toestemming)"));
    Ok(json!({
        "client_id": id,
        "client_id_issued_at": issued,
        "client_name": name,
        "redirect_uris": uris,
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    }))
}

fn client(conn: &Connection, id: &str) -> Result<Option<(String, Vec<String>, bool)>, OAuthError> {
    conn.query_row("SELECT name, redirect_uris, revoked_at IS NOT NULL FROM mcp_oauth_clients WHERE id = ?1", [id], |r| {
        let uris: String = r.get(1)?;
        Ok((r.get::<_, String>(0)?, serde_json::from_str(&uris).unwrap_or_default(), r.get::<_, bool>(2)?))
    })
    .optional()
    .map_err(internal)
}

pub fn clients(conn: &Connection) -> Result<Vec<Client>, String> {
    let mut st = conn
        .prepare("SELECT id, name, redirect_uris, created_at, approved_at, last_used_at FROM mcp_oauth_clients WHERE revoked_at IS NULL AND approved_at IS NOT NULL ORDER BY created_at")
        .map_err(err)?;
    let rows = st
        .query_map([], |r| {
            let uris: Vec<String> = serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default();
            let mut hosts: Vec<String> = uris.iter().map(|u| host_of(u)).collect();
            hosts.dedup();
            Ok(Client { id: r.get(0)?, name: r.get(1)?, redirect_hosts: hosts, created_at: r.get(3)?, approved_at: r.get(4)?, last_used_at: r.get(5)? })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Een app intrekken: al zijn sleutels werken meteen niet meer.
pub fn revoke(conn: &Connection, paths: &crate::store::Paths, id: &str) -> Result<(), String> {
    let n = conn.execute("UPDATE mcp_oauth_clients SET revoked_at = ?1 WHERE id = ?2 AND revoked_at IS NULL", params![now(), id]).map_err(err)?;
    if n == 0 {
        return Err("Deze app is niet (meer) gekoppeld".into());
    }
    conn.execute("UPDATE mcp_oauth_tokens SET revoked = 1 WHERE client_id = ?1", [id]).map_err(err)?;
    conn.execute("UPDATE mcp_oauth_requests SET status = 'verlopen' WHERE client_id = ?1 AND status IN ('wacht', 'toegestaan')", [id]).map_err(err)?;
    let name: String = conn.query_row("SELECT name FROM mcp_oauth_clients WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
    append_log(paths, "gebruiker", "AI-app ingetrokken", &name)?;
    Ok(())
}

// ------------------------------------------------------------------ inlogverzoek

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Pending {
    pub id: String,
    pub client_name: String,
    pub redirect_host: String,
    pub match_code: String,
    pub created_at: String,
}

/// Wat de inlogpagina met het verzoek doet.
#[derive(Debug, Clone, PartialEq)]
pub enum Authorize {
    /// Wacht op "Toestaan" in ARNET. `request_id` is geheim (alleen in deze browser).
    Waiting { request_id: String, client_name: String, match_code: String },
    /// Terug naar de app (met code of met een weigering).
    Redirect(String),
}

fn query_get<'a>(q: &'a [(String, String)], k: &str) -> Option<&'a str> {
    q.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// Percent-decoderen van een query of formulier (`a=b&c=d`). Ongeldige tekens worden geweigerd.
pub fn parse_form(s: &str) -> Option<Vec<(String, String)>> {
    let dec = |x: &str| -> Option<String> {
        let b = x.as_bytes();
        let mut out = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'+' => out.push(b' '),
                b'%' => {
                    let h = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?;
                    out.push(u8::from_str_radix(h, 16).ok()?);
                    i += 2;
                }
                c => out.push(c),
            }
            i += 1;
        }
        String::from_utf8(out).ok()
    };
    let mut v = Vec::new();
    for pair in s.split('&').filter(|p| !p.is_empty()) {
        let (k, val) = pair.split_once('=').unwrap_or((pair, ""));
        let (k, val) = (dec(k)?, dec(val)?);
        // Dubbele parameters zijn verdacht (parameter-vervuiling): weigeren.
        if v.iter().any(|(n, _): &(String, String)| *n == k) {
            return None;
        }
        v.push((k, val));
    }
    Some(v)
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn with_query(uri: &str, params: &[(&str, &str)]) -> String {
    let q: Vec<String> = params.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}={}", enc(v))).collect();
    format!("{uri}{}{}", if uri.contains('?') { "&" } else { "?" }, q.join("&"))
}

/// GET /authorize: een nieuw inlogverzoek. Fouten over app of terugkeeradres worden NIET naar de app
/// teruggestuurd (dat adres is dan niet te vertrouwen), maar als `Err` getoond.
pub fn authorize(conn: &Connection, paths: &crate::store::Paths, base: &str, q: &[(String, String)]) -> Result<Authorize, OAuthError> {
    let client_id = query_get(q, "client_id").unwrap_or("");
    let redirect = query_get(q, "redirect_uri").unwrap_or("");
    let Some((name, uris, revoked)) = client(conn, client_id)? else {
        return Err(OAuthError::new("invalid_client", "Onbekende app"));
    };
    if revoked {
        return Err(OAuthError::new("invalid_client", "Deze app is ingetrokken in ARNET"));
    }
    if !uris.iter().any(|u| u == redirect) {
        return Err(OAuthError::new("invalid_request", "Dit terugkeeradres hoort niet bij deze app"));
    }
    let state = query_get(q, "state").unwrap_or("").chars().take(500).collect::<String>();
    let back = |e: &str, d: &str| Authorize::Redirect(with_query(redirect, &[("error", e), ("error_description", d), ("state", &state), ("iss", base)]));
    if query_get(q, "response_type") != Some("code") {
        return Ok(back("unsupported_response_type", "alleen code"));
    }
    let challenge = query_get(q, "code_challenge").unwrap_or("");
    if query_get(q, "code_challenge_method") != Some("S256") || challenge.len() < 43 || challenge.len() > 128 || !challenge.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)) {
        return Ok(back("invalid_request", "PKCE met S256 is verplicht"));
    }
    if let Some(res) = query_get(q, "resource") {
        if res.trim_end_matches('/') != format!("{base}/mcp") && res.trim_end_matches('/') != base {
            return Ok(back("invalid_target", "onbekende resource"));
        }
    }
    conn.execute("UPDATE mcp_oauth_requests SET status = 'verlopen' WHERE status = 'wacht' AND expires_at < ?1", [now()]).map_err(internal)?;
    let waiting: i64 = conn.query_row("SELECT COUNT(*) FROM mcp_oauth_requests WHERE status = 'wacht'", [], |r| r.get(0)).map_err(internal)?;
    if waiting >= MAX_WAITING {
        return Ok(back("temporarily_unavailable", "er wachten al te veel inlogverzoeken in ARNET"));
    }
    let id = secret();
    let code = match_code();
    conn.execute(
        "INSERT INTO mcp_oauth_requests (id, client_id, redirect_uri, state, code_challenge, match_code, status, created_at, expires_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'wacht', ?7, ?8)",
        params![id, client_id, redirect, state, challenge, code, now(), at(REQUEST_SECS)],
    )
    .map_err(internal)?;
    let _ = append_log(paths, ACTOR, "Inlogverzoek AI-app", &format!("{name} wacht op Toestaan (controlecode {code})"));
    Ok(Authorize::Waiting { request_id: id, client_name: name, match_code: code })
}

/// Opnieuw kijken (de inlogpagina ververst zichzelf): nog wachten, of terug naar de app.
pub fn poll(conn: &Connection, base: &str, request_id: &str) -> Result<Authorize, OAuthError> {
    let row: Option<(String, String, String, String, String, String, String)> = conn
        .query_row(
            "SELECT r.client_id, r.redirect_uri, r.state, r.match_code, r.status, r.expires_at, c.name FROM mcp_oauth_requests r JOIN mcp_oauth_clients c ON c.id = r.client_id WHERE r.id = ?1",
            [request_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
        )
        .optional()
        .map_err(internal)?;
    let Some((_client_id, redirect, state, mcode, status, expires, name)) = row else {
        return Err(OAuthError::new("invalid_request", "Onbekend of verlopen inlogverzoek"));
    };
    match status.as_str() {
        "wacht" if expires >= now() => Ok(Authorize::Waiting { request_id: request_id.to_string(), client_name: name, match_code: mcode }),
        "toegestaan" => {
            // De code wordt pas nu gemaakt en maar één keer meegegeven.
            let code = secret();
            let n = conn
                .execute(
                    "UPDATE mcp_oauth_requests SET status = 'gebruikt', code_hash = ?1, code_expires_at = ?2 WHERE id = ?3 AND status = 'toegestaan'",
                    params![hash(&code), at(CODE_SECS), request_id],
                )
                .map_err(internal)?;
            if n == 0 {
                return Err(OAuthError::new("invalid_request", "Dit inlogverzoek is al gebruikt"));
            }
            Ok(Authorize::Redirect(with_query(&redirect, &[("code", &code), ("state", &state), ("iss", base)])))
        }
        "geweigerd" => {
            conn.execute("UPDATE mcp_oauth_requests SET status = 'verlopen' WHERE id = ?1", [request_id]).map_err(internal)?;
            Ok(Authorize::Redirect(with_query(&redirect, &[("error", "access_denied"), ("error_description", "geweigerd in ARNET"), ("state", &state), ("iss", base)])))
        }
        _ => {
            conn.execute("UPDATE mcp_oauth_requests SET status = 'verlopen' WHERE id = ?1 AND status = 'wacht'", [request_id]).map_err(internal)?;
            Err(OAuthError::new("invalid_request", "Dit inlogverzoek is verlopen of al gebruikt; begin opnieuw in de AI-app"))
        }
    }
}

/// Inlogverzoeken die op de gebruiker wachten (voor het scherm in ARNET).
pub fn pending(conn: &Connection) -> Result<Vec<Pending>, String> {
    let mut st = conn
        .prepare("SELECT r.id, c.name, r.redirect_uri, r.match_code, r.created_at FROM mcp_oauth_requests r JOIN mcp_oauth_clients c ON c.id = r.client_id WHERE r.status = 'wacht' AND r.expires_at >= ?1 AND c.revoked_at IS NULL ORDER BY r.created_at")
        .map_err(err)?;
    let rows = st
        .query_map([now()], |r| Ok(Pending { id: r.get(0)?, client_name: r.get(1)?, redirect_host: host_of(&r.get::<_, String>(2)?), match_code: r.get(3)?, created_at: r.get(4)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// "Toestaan" of "Weigeren" in ARNET. Kan alleen de gebruiker (Tauri-commando, niet via internet).
pub fn decide(conn: &Connection, paths: &crate::store::Paths, request_id: &str, allow: bool) -> Result<(), String> {
    let row: Option<(String, String)> = conn
        .query_row(
            "SELECT r.client_id, c.name FROM mcp_oauth_requests r JOIN mcp_oauth_clients c ON c.id = r.client_id WHERE r.id = ?1 AND r.status = 'wacht' AND r.expires_at >= ?2 AND c.revoked_at IS NULL",
            params![request_id, now()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((client_id, name)) = row else {
        return Err("Dit inlogverzoek bestaat niet meer of is verlopen".into());
    };
    conn.execute("UPDATE mcp_oauth_requests SET status = ?1 WHERE id = ?2", params![if allow { "toegestaan" } else { "geweigerd" }, request_id]).map_err(err)?;
    if allow {
        conn.execute("UPDATE mcp_oauth_clients SET approved_at = COALESCE(approved_at, ?1) WHERE id = ?2", params![now(), client_id]).map_err(err)?;
    }
    append_log(paths, "gebruiker", if allow { "AI-app toegestaan" } else { "AI-app geweigerd" }, &name)?;
    Ok(())
}

// ------------------------------------------------------------------ sleutels

fn issue(conn: &Connection, client_id: &str) -> Result<Value, OAuthError> {
    let access = secret();
    let refresh = secret();
    let created = now();
    for (t, kind, secs) in [(&access, "access", ACCESS_SECS), (&refresh, "refresh", REFRESH_SECS)] {
        conn.execute(
            "INSERT INTO mcp_oauth_tokens (hash, client_id, kind, expires_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![hash(t), client_id, kind, at(secs), created],
        )
        .map_err(internal)?;
    }
    Ok(json!({ "access_token": access, "token_type": "Bearer", "expires_in": ACCESS_SECS, "refresh_token": refresh, "scope": "arnet" }))
}

fn pkce_ok(verifier: &str, challenge: &str) -> bool {
    if verifier.len() < 43 || verifier.len() > 128 || !verifier.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)) {
        return false;
    }
    let calc = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    calc.len() == challenge.len() && calc.bytes().zip(challenge.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0
}

/// POST /token (formulier).
pub fn token(conn: &Connection, paths: &crate::store::Paths, form: &[(String, String)]) -> Result<Value, OAuthError> {
    let client_id = query_get(form, "client_id").unwrap_or("");
    match query_get(form, "grant_type") {
        Some("authorization_code") => {
            let code = query_get(form, "code").unwrap_or("");
            let row: Option<(String, String, String, String, Option<String>)> = conn
                .query_row(
                    "SELECT id, client_id, redirect_uri, code_challenge, code_expires_at FROM mcp_oauth_requests WHERE code_hash = ?1 AND status = 'gebruikt'",
                    [hash(code)],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()
                .map_err(internal)?;
            let Some((req_id, owner, redirect, challenge, expires)) = row else {
                return Err(OAuthError::new("invalid_grant", "Onbekende of al gebruikte code"));
            };
            // Altijd eenmalig: ook een mislukte poging maakt de code ongeldig.
            conn.execute("UPDATE mcp_oauth_requests SET code_hash = NULL, status = 'verlopen' WHERE id = ?1", [&req_id]).map_err(internal)?;
            if owner != client_id || query_get(form, "redirect_uri").is_some_and(|r| r != redirect) || !expires.is_some_and(|e| e >= now()) {
                return Err(OAuthError::new("invalid_grant", "Code hoort niet bij deze app of is verlopen"));
            }
            if !pkce_ok(query_get(form, "code_verifier").unwrap_or(""), &challenge) {
                return Err(OAuthError::new("invalid_grant", "PKCE-controle mislukt"));
            }
            match client(conn, client_id)? {
                Some((_, _, false)) => {}
                _ => return Err(OAuthError::new("invalid_client", "App ingetrokken")),
            }
            let out = issue(conn, client_id)?;
            let _ = append_log(paths, ACTOR, "AI-app ingelogd", client_id);
            Ok(out)
        }
        Some("refresh_token") => {
            let given = query_get(form, "refresh_token").unwrap_or("");
            let row: Option<(String, String, bool)> = conn
                .query_row("SELECT client_id, expires_at, revoked FROM mcp_oauth_tokens WHERE hash = ?1 AND kind = 'refresh'", [hash(given)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()
                .map_err(internal)?;
            let Some((owner, expires, used)) = row else {
                return Err(OAuthError::new("invalid_grant", "Onbekende vernieuwsleutel"));
            };
            if used {
                // Een al vervangen sleutel opnieuw gebruiken = mogelijk gestolen: alles van deze app intrekken.
                conn.execute("UPDATE mcp_oauth_tokens SET revoked = 1 WHERE client_id = ?1", [&owner]).map_err(internal)?;
                let _ = append_log(paths, ACTOR, "AI-app: verdachte vernieuwsleutel", &format!("{owner}: alle sleutels ingetrokken; opnieuw inloggen nodig"));
                return Err(OAuthError::new("invalid_grant", "Vernieuwsleutel al gebruikt"));
            }
            if owner != client_id || expires < now() {
                return Err(OAuthError::new("invalid_grant", "Vernieuwsleutel hoort niet bij deze app of is verlopen"));
            }
            match client(conn, client_id)? {
                Some((_, _, false)) => {}
                _ => return Err(OAuthError::new("invalid_client", "App ingetrokken")),
            }
            conn.execute("UPDATE mcp_oauth_tokens SET revoked = 1 WHERE hash = ?1", [hash(given)]).map_err(internal)?;
            issue(conn, client_id)
        }
        _ => Err(OAuthError::new("unsupported_grant_type", "alleen authorization_code en refresh_token")),
    }
}

/// Is dit een geldige toegangssleutel? Geeft de naam van de app (voor het logboek).
pub fn verify(conn: &Connection, access: &str) -> Option<String> {
    if access.is_empty() || access.len() > 100 {
        return None;
    }
    let row: Option<(String, String)> = conn
        .query_row(
            "SELECT t.client_id, c.name FROM mcp_oauth_tokens t JOIN mcp_oauth_clients c ON c.id = t.client_id WHERE t.hash = ?1 AND t.kind = 'access' AND t.revoked = 0 AND t.expires_at >= ?2 AND c.revoked_at IS NULL AND c.approved_at IS NOT NULL",
            params![hash(access), now()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .ok()
        .flatten();
    let (id, name) = row?;
    let _ = conn.execute("UPDATE mcp_oauth_clients SET last_used_at = ?1 WHERE id = ?2", params![now(), id]);
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Paths;

    const BASE: &str = "https://pc.voorbeeld.ts.net";
    const REDIRECT: &str = "https://chatgpt.com/connector_platform_oauth_redirect";

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        (d, p, conn)
    }

    fn q(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    fn pkce() -> (String, String) {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".to_string();
        let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        (verifier, challenge)
    }

    fn registered(conn: &Connection, p: &Paths) -> String {
        register(conn, p, &json!({"client_name": "ChatGPT", "redirect_uris": [REDIRECT], "token_endpoint_auth_method": "none"})).unwrap()["client_id"].as_str().unwrap().to_string()
    }

    fn start(conn: &Connection, p: &Paths, id: &str, challenge: &str) -> String {
        match authorize(conn, p, BASE, &q(&[("response_type", "code"), ("client_id", id), ("redirect_uri", REDIRECT), ("code_challenge", challenge), ("code_challenge_method", "S256"), ("state", "xyz"), ("resource", "https://pc.voorbeeld.ts.net/mcp")])).unwrap() {
            Authorize::Waiting { request_id, client_name, match_code } => {
                assert_eq!(client_name, "ChatGPT");
                assert_eq!(match_code.len(), 6);
                request_id
            }
            other => panic!("{other:?}"),
        }
    }

    fn code_from(redirect: &str) -> String {
        let (_, query) = redirect.split_once('?').unwrap();
        let form = parse_form(query).unwrap();
        assert_eq!(query_get(&form, "state"), Some("xyz"));
        assert_eq!(query_get(&form, "iss"), Some(BASE));
        query_get(&form, "code").unwrap().to_string()
    }

    #[test]
    fn volledige_inlog_met_toestaan_pkce_sleutel_vernieuwen_en_intrekken() {
        let (_d, p, conn) = setup();
        let id = registered(&conn, &p);
        let (verifier, challenge) = pkce();
        let req = start(&conn, &p, &id, &challenge);
        // Nog niet toegestaan: blijft wachten, geen code; en nog niet in de lijst met gekoppelde apps.
        assert!(matches!(poll(&conn, BASE, &req).unwrap(), Authorize::Waiting { .. }));
        assert!(clients(&conn).unwrap().is_empty());
        assert_eq!(pending(&conn).unwrap().len(), 1);
        decide(&conn, &p, &req, true).unwrap();
        let Authorize::Redirect(url) = poll(&conn, BASE, &req).unwrap() else { panic!() };
        assert!(url.starts_with(REDIRECT));
        let code = code_from(&url);
        // De code komt maar één keer.
        assert!(poll(&conn, BASE, &req).is_err());
        // Verkeerde PKCE: geweigerd, en daarna is de code ook voor de echte app ongeldig.
        let bad = token(&conn, &p, &q(&[("grant_type", "authorization_code"), ("code", &code), ("client_id", &id), ("redirect_uri", REDIRECT), ("code_verifier", &"x".repeat(43))]));
        assert_eq!(bad.unwrap_err().code, "invalid_grant");
        let again = token(&conn, &p, &q(&[("grant_type", "authorization_code"), ("code", &code), ("client_id", &id), ("redirect_uri", REDIRECT), ("code_verifier", &verifier)]));
        assert_eq!(again.unwrap_err().code, "invalid_grant", "eenmalig, ook na een mislukte poging");
        // Opnieuw, nu goed.
        let req = start(&conn, &p, &id, &challenge);
        decide(&conn, &p, &req, true).unwrap();
        let Authorize::Redirect(url) = poll(&conn, BASE, &req).unwrap() else { panic!() };
        let tok = token(&conn, &p, &q(&[("grant_type", "authorization_code"), ("code", &code_from(&url)), ("client_id", &id), ("redirect_uri", REDIRECT), ("code_verifier", &verifier)])).unwrap();
        let access = tok["access_token"].as_str().unwrap().to_string();
        let refresh = tok["refresh_token"].as_str().unwrap().to_string();
        assert_eq!(tok["token_type"], "Bearer");
        assert_eq!(verify(&conn, &access).as_deref(), Some("ChatGPT"));
        assert!(verify(&conn, "verzonnen").is_none());
        // Niets in de database is leesbaar als sleutel.
        let stored: i64 = conn.query_row("SELECT COUNT(*) FROM mcp_oauth_tokens WHERE hash = ?1 OR hash = ?2", params![access, refresh], |r| r.get(0)).unwrap();
        assert_eq!(stored, 0, "alleen hashes opgeslagen");
        // Vernieuwen geeft nieuwe sleutels; de oude vernieuwsleutel nog eens = alles ingetrokken.
        let tok2 = token(&conn, &p, &q(&[("grant_type", "refresh_token"), ("refresh_token", &refresh), ("client_id", &id)])).unwrap();
        let access2 = tok2["access_token"].as_str().unwrap().to_string();
        assert!(verify(&conn, &access2).is_some());
        assert_eq!(token(&conn, &p, &q(&[("grant_type", "refresh_token"), ("refresh_token", &refresh), ("client_id", &id)])).unwrap_err().code, "invalid_grant");
        assert!(verify(&conn, &access2).is_none(), "diefstaldetectie trekt alle sleutels in");
        // Gekoppelde apps en intrekken.
        assert_eq!(clients(&conn).unwrap()[0].redirect_hosts, vec!["chatgpt.com"]);
        revoke(&conn, &p, &id).unwrap();
        assert!(clients(&conn).unwrap().is_empty());
        assert_eq!(authorize(&conn, &p, BASE, &q(&[("client_id", &id), ("redirect_uri", REDIRECT)])).unwrap_err().code, "invalid_client");
    }

    #[test]
    fn weigeren_stuurt_access_denied_terug_en_geeft_geen_toegang() {
        let (_d, p, conn) = setup();
        let id = registered(&conn, &p);
        let (_, challenge) = pkce();
        let req = start(&conn, &p, &id, &challenge);
        decide(&conn, &p, &req, false).unwrap();
        let Authorize::Redirect(url) = poll(&conn, BASE, &req).unwrap() else { panic!() };
        assert!(url.contains("error=access_denied") && !url.contains("code="));
        assert!(clients(&conn).unwrap().is_empty());
        assert!(decide(&conn, &p, &req, true).is_err(), "na weigeren niet alsnog toestaan");
    }

    #[test]
    fn aanmelden_en_inloggen_weigeren_onveilige_verzoeken() {
        let (_d, p, conn) = setup();
        for bad in [json!({"redirect_uris": ["http://evil.example/cb"]}), json!({"redirect_uris": []}), json!({"redirect_uris": ["https://a@b.example/cb"]}), json!({"redirect_uris": ["https://x.example/cb#frag"]}), json!({"redirect_uris": ["javascript:alert(1)"]}), json!({"redirect_uris": [REDIRECT], "token_endpoint_auth_method": "client_secret_basic"})] {
            assert!(register(&conn, &p, &bad).is_err(), "{bad}");
        }
        assert!(register(&conn, &p, &json!({"redirect_uris": ["http://127.0.0.1:33418/callback"]})).is_ok(), "app op deze computer");
        let id = registered(&conn, &p);
        let (_, challenge) = pkce();
        // Ander terugkeeradres: geen redirect (niet te vertrouwen), gewoon een fout.
        assert!(authorize(&conn, &p, BASE, &q(&[("response_type", "code"), ("client_id", &id), ("redirect_uri", "https://evil.example/cb"), ("code_challenge", &challenge), ("code_challenge_method", "S256")])).is_err());
        // Zonder PKCE of met plain: terug naar de app met een fout, geen verzoek.
        for method in ["plain", ""] {
            let r = authorize(&conn, &p, BASE, &q(&[("response_type", "code"), ("client_id", &id), ("redirect_uri", REDIRECT), ("code_challenge", &challenge), ("code_challenge_method", method)])).unwrap();
            assert!(matches!(r, Authorize::Redirect(ref u) if u.contains("error=invalid_request")), "{r:?}");
        }
        let r = authorize(&conn, &p, BASE, &q(&[("response_type", "code"), ("client_id", &id), ("redirect_uri", REDIRECT), ("code_challenge", &challenge), ("code_challenge_method", "S256"), ("resource", "https://ander.example/mcp")])).unwrap();
        assert!(matches!(r, Authorize::Redirect(ref u) if u.contains("invalid_target")));
        assert!(pending(&conn).unwrap().is_empty());
        // Hooguit 5 wachtende verzoeken.
        for _ in 0..5 {
            start(&conn, &p, &id, &challenge);
        }
        let r = authorize(&conn, &p, BASE, &q(&[("response_type", "code"), ("client_id", &id), ("redirect_uri", REDIRECT), ("code_challenge", &challenge), ("code_challenge_method", "S256")])).unwrap();
        assert!(matches!(r, Authorize::Redirect(ref u) if u.contains("temporarily_unavailable")));
        // Hooguit 10 aanmeldingen per uur (2 al gedaan).
        let made = (0..20).filter(|_| register(&conn, &p, &json!({"redirect_uris": [REDIRECT]})).is_ok()).count();
        assert_eq!(made, 8);
    }

    #[test]
    fn verlopen_codes_en_formulieren_met_dubbele_velden_worden_geweigerd() {
        let (_d, p, conn) = setup();
        let id = registered(&conn, &p);
        let (verifier, challenge) = pkce();
        let req = start(&conn, &p, &id, &challenge);
        decide(&conn, &p, &req, true).unwrap();
        let Authorize::Redirect(url) = poll(&conn, BASE, &req).unwrap() else { panic!() };
        conn.execute("UPDATE mcp_oauth_requests SET code_expires_at = ?1", [ago(5)]).unwrap();
        assert!(token(&conn, &p, &q(&[("grant_type", "authorization_code"), ("code", &code_from(&url)), ("client_id", &id), ("code_verifier", &verifier)])).is_err());
        assert!(parse_form("a=1&a=2").is_none());
        assert!(parse_form("a=%zz").is_none());
        assert_eq!(parse_form("redirect_uri=https%3A%2F%2Fx.example%2Fcb&b=c+d").unwrap(), q(&[("redirect_uri", "https://x.example/cb"), ("b", "c d")]));
        // Verlopen verzoek kan niet meer worden toegestaan.
        let req = start(&conn, &p, &id, &challenge);
        conn.execute("UPDATE mcp_oauth_requests SET expires_at = ?1 WHERE id = ?2", params![ago(5), req]).unwrap();
        assert!(decide(&conn, &p, &req, true).is_err());
        assert!(poll(&conn, BASE, &req).is_err());
    }

    #[test]
    fn metadata_volgt_de_mcp_specificatie() {
        let m = authorization_server_metadata(BASE);
        assert_eq!(m["code_challenge_methods_supported"], json!(["S256"]));
        assert_eq!(m["registration_endpoint"], "https://pc.voorbeeld.ts.net/register");
        let r = protected_resource_metadata(BASE);
        assert_eq!(r["resource"], "https://pc.voorbeeld.ts.net/mcp");
        assert_eq!(r["authorization_servers"], json!([BASE]));
    }
}
