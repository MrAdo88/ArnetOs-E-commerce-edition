//! Growth Commander fase 10.5: plaatsen op TikTok en Pinterest, zoals YouTube in fase 10.2.
//!
//! - Eerst een voorstel met goedkeuring (pagina Goedkeuringen); pas na "ja" plaatst de agent-runtime.
//! - TikTok: de video gaat via Direct Post. Een niet-gecontroleerde (niet-geaudite) TikTok-app plaatst
//!   alleen **privé**, en alleen op een privé-account. Na het uploaden verwerkt TikTok de video: de
//!   status is dan "verwerken"; de runtime vraagt elke paar minuten na hoe het staat. Geplaatst = TikTok
//!   meldt PUBLISH_COMPLETE.
//! - Pinterest: een pin met de omslagafbeelding van de video en een link naar het product (met
//!   UTM-codes, zodat je in Analytics ziet wat Pinterest oplevert). Geplaatst = Pinterest gaf een ID
//!   én de pin is daarna op te vragen. Standaard in de sandbox (testomgeving, niemand ziet de pins).
//! - Mislukt of onzeker is nooit "geplaatst". Hetzelfde bestand gaat hooguit één keer naar hetzelfde
//!   platform. Niets hiervan kost geld.

use crate::approvals::{self, Approval};
use crate::db::err;
use crate::growth::{self, AGENT_ID};
use crate::growth_content::{self, get_asset, get_publication, has_placeholder, pub_row, Publication, PUB_COLS};
use crate::pinterest::{self, Board, NewPin};
use crate::store::{append_log, now, Paths, Settings};
use crate::tasks;
use crate::tiktok::{self, CreatorInfo, PostStatus};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::path::Path;

/// Na zoveel minuten opnieuw navragen hoe het met een TikTok-video staat.
const POLL_MINUTES: i64 = 2;
/// Langer dan dit "verwerken": onzeker (kijk zelf in de app).
const PROCESSING_HOURS: i64 = 24;

// --- Accounts ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TiktokAccount {
    pub open_id: String,
    pub display_name: String,
    pub connected_at: String,
}

pub fn tiktok_account(conn: &Connection) -> Result<Option<TiktokAccount>, String> {
    conn.query_row("SELECT open_id, display_name, connected_at FROM tiktok_account WHERE id = 1", [], |r| {
        Ok(TiktokAccount { open_id: r.get(0)?, display_name: r.get(1)?, connected_at: r.get(2)? })
    })
    .optional()
    .map_err(err)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PinterestAccount {
    pub username: String,
    /// true = testomgeving (sandbox): niemand ziet de pins.
    pub sandbox: bool,
    pub board_id: Option<String>,
    pub board_name: Option<String>,
    pub connected_at: String,
}

pub fn pinterest_account(conn: &Connection) -> Result<Option<PinterestAccount>, String> {
    conn.query_row("SELECT username, sandbox, board_id, board_name, connected_at FROM pinterest_account WHERE id = 1", [], |r| {
        Ok(PinterestAccount { username: r.get(0)?, sandbox: r.get(1)?, board_id: r.get(2)?, board_name: r.get(3)?, connected_at: r.get(4)? })
    })
    .optional()
    .map_err(err)
}

/// Adres voor alles (sleutels, borden, pins): de sandbox heeft eigen sleutels via een eigen adres.
fn pinterest_api(sandbox: bool, endpoints: &crate::ai::Endpoints) -> &str {
    if sandbox {
        &endpoints.pinterest_sandbox
    } else {
        &endpoints.pinterest
    }
}

// --- TikTok koppelen ---

#[allow(clippy::too_many_arguments)]
pub fn tiktok_finish_connect(
    conn: &Connection,
    paths: &Paths,
    api: &str,
    client_key: &str,
    secret: &str,
    code: &str,
    verifier: &str,
    redirect: &str,
    store_refresh: &dyn Fn(&str) -> Result<(), String>,
) -> Result<TiktokAccount, String> {
    let t = tiktok::exchange_code(api, client_key, secret, code, verifier, redirect)?;
    store_refresh(&t.refresh)?;
    let name = tiktok::display_name(api, &t.access)?;
    // B350: een ander account? Dan horen de bewaarde cijfers niet meer bij dit account.
    if tiktok_account(conn)?.is_some_and(|a| a.open_id != t.open_id) {
        crate::sociale_cijfers::vergeet(paths, "tiktok")?;
    }
    conn.execute(
        "INSERT INTO tiktok_account (id, open_id, display_name, connected_at) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET open_id = ?1, display_name = ?2, connected_at = ?3",
        params![t.open_id, name, now()],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "TikTok gekoppeld", &format!("account {name} (plaatsen alleen na goedkeuring)"))?;
    tiktok_account(conn).map(|a| a.expect("net opgeslagen"))
}

/// `met_cijfers` (B350): ook de rechten om cijfers te lezen vragen (`tiktok::STATS_SCOPES`).
pub fn tiktok_connect(
    conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, met_cijfers: bool, open_browser: &dyn Fn(&str) -> Result<(), String>,
) -> Result<TiktokAccount, String> {
    if settings.tiktok_client_key.trim().is_empty() {
        return Err("Vul eerst de client key van je TikTok-app in".into());
    }
    let secret = crate::secrets::get("tiktok_client_secret")?.ok_or("Sla eerst het client secret van je TikTok-app op")?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{}{}", listener.local_addr().map_err(|e| e.to_string())?.port(), tiktok::CALLBACK_PATH);
    let (verifier, challenge) = tiktok::pkce();
    let state = tiktok::pkce().0;
    open_browser(&tiktok::auth_url(settings.tiktok_client_key.trim(), &redirect, &challenge, &state, met_cijfers))?;
    let code = crate::youtube::wait_for_code_from(&listener, &state, crate::youtube::LOGIN_TIMEOUT, "TikTok", "TikTok")?;
    tiktok_finish_connect(conn, paths, &endpoints.tiktok, settings.tiktok_client_key.trim(), &secret, &code, &verifier, &redirect, &|r| {
        crate::secrets::set("tiktok_refresh_token", r)
    })
}

pub fn tiktok_disconnect(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<(), String> {
    if let (Ok(Some(secret)), Ok(Some(refresh))) = (crate::secrets::get("tiktok_client_secret"), crate::secrets::get("tiktok_refresh_token")) {
        if let Ok(t) = tiktok::refresh(&endpoints.tiktok, settings.tiktok_client_key.trim(), &secret, &refresh) {
            let _ = tiktok::revoke(&endpoints.tiktok, settings.tiktok_client_key.trim(), &secret, &t.access);
        }
    }
    let _ = crate::secrets::delete("tiktok_refresh_token");
    conn.execute("DELETE FROM tiktok_account", []).map_err(err)?;
    // B350: de oude cijfers niet meer als huidige stand tonen.
    crate::sociale_cijfers::vergeet(paths, "tiktok")?;
    append_log(paths, "gebruiker", "TikTok ontkoppeld", "toegang ingetrokken")
}

// --- Pinterest koppelen ---

#[allow(clippy::too_many_arguments)]
pub fn pinterest_finish_connect(
    conn: &Connection,
    paths: &Paths,
    api: &str,
    sandbox: bool,
    app_id: &str,
    secret: &str,
    code: &str,
    store_refresh: &dyn Fn(&str) -> Result<(), String>,
) -> Result<PinterestAccount, String> {
    // Dezelfde code levert bij de sandbox een sandbox-sleutel op (eigen adres).
    let t = pinterest::exchange_code(api, app_id, secret, code)?;
    store_refresh(t.refresh.as_deref().ok_or("Pinterest gaf geen vernieuwingssleutel terug; koppel opnieuw")?)?;
    let name = pinterest::username(api, &t.access)?;
    // Eerste bord van het account (in de sandbox maken we er één).
    let mut boards = pinterest::boards(api, &t.access)?;
    if boards.is_empty() && sandbox {
        boards.push(pinterest::create_board(api, &t.access, "ARNET test")?);
    }
    let board = boards.first().cloned();
    conn.execute(
        "INSERT INTO pinterest_account (id, username, sandbox, board_id, board_name, connected_at) VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET username = ?1, sandbox = ?2, board_id = ?3, board_name = ?4, connected_at = ?5",
        params![name, sandbox, board.as_ref().map(|b| &b.id), board.as_ref().map(|b| &b.name), now()],
    )
    .map_err(err)?;
    let mode = if sandbox { " in de testomgeving (sandbox)" } else { "" };
    append_log(paths, "gebruiker", "Pinterest gekoppeld", &format!("account {name}{mode} (pins alleen na goedkeuring)"))?;
    pinterest_account(conn).map(|a| a.expect("net opgeslagen"))
}

pub fn pinterest_connect(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, open_browser: &dyn Fn(&str) -> Result<(), String>) -> Result<PinterestAccount, String> {
    if settings.pinterest_app_id.trim().is_empty() {
        return Err("Vul eerst het app-ID van je Pinterest-app in".into());
    }
    let secret = crate::secrets::get("pinterest_app_secret")?.ok_or("Sla eerst het app secret van je Pinterest-app op")?;
    let listener = std::net::TcpListener::bind(("127.0.0.1", pinterest::REDIRECT_PORT))
        .map_err(|_| format!("Poort {} is bezet; sluit het programma dat hem gebruikt en probeer opnieuw", pinterest::REDIRECT_PORT))?;
    let state = tiktok::pkce().0;
    open_browser(&pinterest::auth_url(settings.pinterest_app_id.trim(), &state))?;
    let code = crate::youtube::wait_for_code_from(&listener, &state, crate::youtube::LOGIN_TIMEOUT, "Pinterest", "Pinterest")?;
    pinterest_finish_connect(conn, paths, pinterest_api(settings.pinterest_sandbox, endpoints), settings.pinterest_sandbox, settings.pinterest_app_id.trim(), &secret, &code, &|r| {
        crate::secrets::set("pinterest_refresh_token", r)
    })
}

pub fn pinterest_disconnect(conn: &Connection, paths: &Paths) -> Result<(), String> {
    let _ = crate::secrets::delete("pinterest_refresh_token");
    conn.execute("DELETE FROM pinterest_account", []).map_err(err)?;
    append_log(paths, "gebruiker", "Pinterest ontkoppeld", "sleutel gewist; trek de toegang ook in bij Pinterest → Instellingen → Beveiliging")
}

pub fn pinterest_set_board(conn: &Connection, paths: &Paths, board: &Board) -> Result<PinterestAccount, String> {
    let n = conn
        .execute("UPDATE pinterest_account SET board_id = ?1, board_name = ?2 WHERE id = 1", params![board.id, board.name])
        .map_err(err)?;
    if n == 0 {
        return Err("Koppel eerst Pinterest".into());
    }
    append_log(paths, "gebruiker", "Pinterest-bord gekozen", &board.name)?;
    pinterest_account(conn).map(|a| a.expect("bestaat"))
}

// --- Clients (in tests nagebootst) ---

pub trait TikTokApi {
    fn creator(&self) -> Result<CreatorInfo, String>;
    fn publish(&self, file: &Path, title: &str, privacy: &str) -> Result<String, String>;
    fn status(&self, publish_id: &str) -> Result<PostStatus, String>;
}

pub struct TikTokClient {
    pub(crate) api: String,
    pub(crate) token: String,
}

impl TikTokApi for TikTokClient {
    fn creator(&self) -> Result<CreatorInfo, String> {
        tiktok::creator_info(&self.api, &self.token)
    }
    fn publish(&self, file: &Path, title: &str, privacy: &str) -> Result<String, String> {
        tiktok::publish(&self.api, &self.token, file, title, privacy)
    }
    fn status(&self, publish_id: &str) -> Result<PostStatus, String> {
        tiktok::status(&self.api, &self.token, publish_id)
    }
}

/// Verse toegangssleutel; een nieuwe vernieuwingssleutel van TikTok wordt meteen bewaard.
pub fn tiktok_client(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<TikTokClient, String> {
    if settings.tiktok_client_key.trim().is_empty() {
        return Err("Geen TikTok client key ingesteld".into());
    }
    let secret = crate::secrets::get("tiktok_client_secret")?.ok_or("Het TikTok client secret ontbreekt in de keyring")?;
    let refresh = crate::secrets::get("tiktok_refresh_token")?.ok_or("TikTok is niet (meer) gekoppeld")?;
    let t = tiktok::refresh(&endpoints.tiktok, settings.tiktok_client_key.trim(), &secret, &refresh)?;
    if t.refresh != refresh {
        crate::secrets::set("tiktok_refresh_token", &t.refresh)?;
    }
    Ok(TikTokClient { api: endpoints.tiktok.clone(), token: t.access })
}

pub trait PinterestApi {
    fn create(&self, pin: &NewPin) -> Result<String, String>;
    fn exists(&self, id: &str) -> Result<bool, String>;
}

pub struct PinterestClient {
    api: String,
    token: String,
}

impl PinterestApi for PinterestClient {
    fn create(&self, pin: &NewPin) -> Result<String, String> {
        pinterest::create_pin(&self.api, &self.token, pin)
    }
    fn exists(&self, id: &str) -> Result<bool, String> {
        pinterest::pin_exists(&self.api, &self.token, id)
    }
}

/// Verse toegangssleutel voor het gekoppelde account (sandbox of echt, zoals bij het koppelen gekozen).
pub fn pinterest_token(conn: &Connection, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<(String, bool), String> {
    if settings.pinterest_app_id.trim().is_empty() {
        return Err("Geen Pinterest app-ID ingesteld".into());
    }
    let account = pinterest_account(conn)?.ok_or("Pinterest is niet (meer) gekoppeld")?;
    let secret = crate::secrets::get("pinterest_app_secret")?.ok_or("Het Pinterest app secret ontbreekt in de keyring")?;
    let refresh = crate::secrets::get("pinterest_refresh_token")?.ok_or("Pinterest is niet (meer) gekoppeld")?;
    let t = pinterest::refresh(pinterest_api(account.sandbox, endpoints), settings.pinterest_app_id.trim(), &secret, &refresh)?;
    if let Some(r) = t.refresh.filter(|r| r != &refresh) {
        crate::secrets::set("pinterest_refresh_token", &r)?;
    }
    Ok((t.access, account.sandbox))
}

pub fn pinterest_client(conn: &Connection, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<PinterestClient, String> {
    let (token, sandbox) = pinterest_token(conn, settings, endpoints)?;
    Ok(PinterestClient { api: pinterest_api(sandbox, endpoints).to_string(), token })
}

pub fn pinterest_boards(conn: &Connection, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<Vec<Board>, String> {
    let (token, sandbox) = pinterest_token(conn, settings, endpoints)?;
    pinterest::boards(pinterest_api(sandbox, endpoints), &token)
}

// --- Voorstellen (goedkeuring vragen) ---

fn busy(conn: &Connection, asset_id: i64, platform: &str) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT status FROM growth_publications WHERE asset_id = ?1 AND platform = ?2 AND status NOT IN ('afgewezen', 'mislukt')",
        params![asset_id, platform],
        |r| r.get(0),
    )
    .optional()
    .map_err(err)
}

#[allow(clippy::too_many_arguments)]
fn insert(
    conn: &Connection,
    paths: &Paths,
    asset: &growth_content::Asset,
    platform: &str,
    title: &str,
    description: &str,
    privacy: &str,
    target: Option<&str>,
    link: Option<&str>,
    task_title: &str,
    approval_title: &str,
    detail: &str,
) -> Result<Publication, String> {
    let product = growth::get_product(conn, asset.product_id)?;
    let short: String = title.chars().take(80).collect();
    let task = tasks::create(conn, AGENT_ID, task_title, &format!("{} · {short}", product.name), false)?;
    let approval = approvals::request(
        conn,
        paths,
        approvals::Request { task_id: task.id, agent_id: AGENT_ID, kind: approvals::ACTIE, title: approval_title, detail, amount_cents: None, platform: None },
    )?;
    let t = now();
    conn.execute(
        "INSERT INTO growth_publications (product_id, asset_id, plan_item_id, platform, title, description, privacy, status, task_id, approval_id, target, link, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'wacht_op_goedkeuring', ?8, ?9, ?10, ?11, ?12, ?12)",
        params![asset.product_id, asset.id, asset.plan_item_id, platform, title, description, privacy, task.id, approval.id, target, link, t],
    )
    .map_err(err)?;
    get_publication(conn, conn.last_insert_rowid())
}

/// Bereidt een TikTok-plaatsing voor en vraagt goedkeuring. `caption` is de tekst onder de video.
pub fn propose_tiktok(conn: &Connection, paths: &Paths, asset_id: i64, caption: &str, privacy: &str) -> Result<Publication, String> {
    let asset = get_asset(conn, asset_id)?;
    if asset.kind != "video" {
        return Err("Alleen een video kan op TikTok geplaatst worden".into());
    }
    if !Path::new(&asset.path).is_file() {
        return Err("Het videobestand bestaat niet meer; maak de video opnieuw".into());
    }
    let account = tiktok_account(conn)?.ok_or("Koppel eerst TikTok (Groei → TikTok)")?;
    let caption = caption.trim();
    if caption.is_empty() || caption.encode_utf16().count() > tiktok::MAX_TITLE {
        return Err(format!("De tekst onder de video is 1 tot {} tekens", tiktok::MAX_TITLE));
    }
    if has_placeholder(caption) {
        return Err("Vul eerst de woorden tussen [haken] in".into());
    }
    tiktok::privacy_level(privacy)?;
    if let Some(s) = busy(conn, asset_id, "tiktok")? {
        return Err(format!("Deze video staat al op de lijst voor TikTok (status: {s}); dezelfde video gaat er niet twee keer op"));
    }
    let detail = format!(
        "Account \"{}\" · zichtbaarheid: {}. Let op: zolang je TikTok-app niet door TikTok is gecontroleerd (audit), plaatst TikTok alles privé en alleen op een privé-account.",
        account.display_name,
        if privacy == "public" { "openbaar" } else { "privé (alleen jij)" }
    );
    let short: String = caption.chars().take(60).collect();
    insert(conn, paths, &asset, "tiktok", caption, "", privacy, None, None, "Video plaatsen op TikTok", &format!("Video plaatsen op TikTok: \"{short}\""), &detail)
}

/// Link onder een pin: de productlink met UTM-codes voor Pinterest.
pub fn pin_link(product_url: &str) -> Result<String, String> {
    if product_url.trim().is_empty() {
        return Err("Vul eerst de productlink in (Gegevens aanpassen): een pin verwijst naar je product".into());
    }
    crate::utm::build(&crate::utm::NewLink {
        base: product_url.trim().into(),
        source: "pinterest".into(),
        medium: "social".into(),
        campaign: "arnet-groei".into(),
        term: String::new(),
        content: String::new(),
    })
}

/// Bereidt een pin voor (omslagafbeelding + link naar het product) en vraagt goedkeuring.
pub fn propose_pinterest(conn: &Connection, paths: &Paths, asset_id: i64, title: &str, description: &str) -> Result<Publication, String> {
    let asset = get_asset(conn, asset_id)?;
    if asset.kind != "omslag" {
        return Err("Op Pinterest komt de omslagafbeelding van een video (maak eerst de video)".into());
    }
    let account = pinterest_account(conn)?.ok_or("Koppel eerst Pinterest (Groei → Pinterest)")?;
    let board = account.board_id.clone().ok_or("Kies eerst een Pinterest-bord")?;
    let product = growth::get_product(conn, asset.product_id)?;
    let link = pin_link(&product.url)?;
    let (title, description) = (title.trim(), description.trim());
    pinterest::validate(&NewPin { board_id: &board, title, description, link: &link, image: Path::new(&asset.path) })?;
    if !Path::new(&asset.path).is_file() {
        return Err("De afbeelding bestaat niet meer; maak de video (en omslag) opnieuw".into());
    }
    if has_placeholder(title) || has_placeholder(description) {
        return Err("Vul eerst de woorden tussen [haken] in".into());
    }
    if let Some(s) = busy(conn, asset_id, "pinterest")? {
        return Err(format!("Deze afbeelding staat al op de lijst voor Pinterest (status: {s}); dezelfde pin komt er niet twee keer op"));
    }
    let place = if account.sandbox { "de testomgeving (sandbox) — niemand ziet deze pin" } else { "je echte Pinterest-account" };
    let detail = format!("Account \"{}\" · bord \"{}\" · in {place} · link: {link}", account.username, account.board_name.clone().unwrap_or_default());
    insert(conn, paths, &asset, "pinterest", title, description, "public", Some(&board), Some(&link), "Pin maken op Pinterest", &format!("Pin maken op Pinterest: \"{title}\""), &detail)
}

// --- Uitvoeren (door de agent-runtime, na goedkeuring) ---

#[allow(clippy::too_many_arguments)]
fn finish(conn: &Connection, paths: &Paths, p: &Publication, task_id: i64, status: &str, url: Option<&str>, platform_status: Option<&str>, error: Option<&str>, log: (&str, String)) -> Result<(), String> {
    let published = (status == "geplaatst").then(now);
    conn.execute(
        "UPDATE growth_publications SET status = ?1, url = COALESCE(?2, url), platform_status = COALESCE(?3, platform_status), error = ?4,
         published_at = COALESCE(?5, published_at), updated_at = ?6 WHERE id = ?7",
        params![status, url, platform_status, error, published, now(), p.id],
    )
    .map_err(err)?;
    let task_status = match status {
        "geplaatst" => Some(tasks::KLAAR),
        "mislukt" | "onzeker" => Some(tasks::MISLUKT),
        _ => None,
    };
    if let Some(ts) = task_status {
        tasks::set_status(conn, task_id, ts, Some(error.unwrap_or(&log.1)))?;
    }
    append_log(paths, AGENT_ID, log.0, &log.1)
}

fn tiktok_status_update(conn: &Connection, paths: &Paths, p: &Publication, task_id: i64, account: &str, s: &PostStatus) -> Result<(), String> {
    match s.status.as_str() {
        "PUBLISH_COMPLETE" => {
            let url = s.post_id.as_ref().map(|id| tiktok::video_url(account, id));
            let note = if p.privacy == "private" { " (privé: alleen jij ziet hem in de TikTok-app)" } else { "" };
            finish(conn, paths, p, task_id, "geplaatst", url.as_deref(), Some("PUBLISH_COMPLETE"), None, ("Video geplaatst op TikTok", format!("\"{}\"{note}", p.title.chars().take(60).collect::<String>())))
        }
        "FAILED" => {
            let e = tiktok::fail_text(s.fail_reason.as_deref().unwrap_or("onbekend"));
            finish(conn, paths, p, task_id, "mislukt", None, Some("FAILED"), Some(&e), ("Plaatsen op TikTok mislukt", e.clone()))
        }
        "SEND_TO_USER_INBOX" => {
            let e = "TikTok zette de video als concept in je inbox in de app; plaats hem daar zelf".to_string();
            finish(conn, paths, p, task_id, "onzeker", None, Some("SEND_TO_USER_INBOX"), Some(&e), ("TikTok: concept in je inbox", e.clone()))
        }
        other => {
            conn.execute("UPDATE growth_publications SET status = 'verwerken', platform_status = ?1, updated_at = ?2 WHERE id = ?3", params![other, now(), p.id])
                .map_err(err)?;
            Ok(())
        }
    }
}

/// Voert een goedgekeurde TikTok- of Pinterest-plaatsing uit. Geeft false als de goedkeuring daar niet bij hoort.
pub fn execute(
    conn: &Connection,
    paths: &Paths,
    a: &Approval,
    tiktok_api: &dyn Fn() -> Result<Box<dyn TikTokApi>, String>,
    pinterest_api: &dyn Fn() -> Result<Box<dyn PinterestApi>, String>,
) -> Result<bool, String> {
    let Some(p) = conn
        .query_row(&format!("SELECT {PUB_COLS} FROM growth_publications WHERE approval_id = ?1 AND platform IN ('tiktok', 'pinterest')"), [a.id], pub_row)
        .optional()
        .map_err(err)?
    else {
        return Ok(false);
    };
    // Eerst als uitgevoerd markeren: een herstart of tweede ronde voert dit nooit nog eens uit.
    approvals::mark_executed(conn, a.id)?;
    let claimed = conn
        .execute(
            "UPDATE growth_publications SET status = 'bezig', updated_at = ?1 WHERE id = ?2 AND status = 'wacht_op_goedkeuring' AND external_id IS NULL",
            params![now(), p.id],
        )
        .map_err(err)?;
    if claimed == 0 {
        append_log(paths, AGENT_ID, "Plaatsing overgeslagen", &format!("publicatie {} had status {}", p.id, p.status))?;
        return Ok(true);
    }
    let asset = get_asset(conn, p.asset_id)?;
    let fail = |e: String, what: &str| finish(conn, paths, &p, a.task_id, "mislukt", None, None, Some(&e), (what, e.clone()));
    if p.platform == "tiktok" {
        let level = tiktok::privacy_level(&p.privacy)?;
        let started = tiktok_api().and_then(|c| {
            let info = c.creator()?;
            if !info.privacy_options.iter().any(|o| o == level) {
                return Err(format!(
                    "Dit TikTok-account staat \"{}\" niet toe (wel: {}). Zet je account op privé, of plaats privé.",
                    if level == "SELF_ONLY" { "privé" } else { "openbaar" },
                    info.privacy_options.join(", ")
                ));
            }
            if let (Some(max), Some(secs)) = (info.max_seconds, asset.seconds) {
                if secs > max as f64 {
                    return Err(format!("De video is {secs:.0} seconden; dit account mag hooguit {max} seconden plaatsen"));
                }
            }
            let id = c.publish(Path::new(&asset.path), &p.title, &p.privacy)?;
            Ok((c, id))
        });
        match started {
            Ok((c, publish_id)) => {
                conn.execute(
                    "UPDATE growth_publications SET external_id = ?1, status = 'verwerken', updated_at = ?2 WHERE id = ?3",
                    params![publish_id, now(), p.id],
                )
                .map_err(err)?;
                append_log(paths, AGENT_ID, "Video geüpload naar TikTok", &format!("TikTok verwerkt de video (publish_id {publish_id})"))?;
                let account = tiktok_account(conn)?.map(|x| x.display_name).unwrap_or_default();
                // Lukt navragen nu niet, dan later opnieuw (poll).
                if let Ok(s) = c.status(&publish_id) {
                    tiktok_status_update(conn, paths, &p, a.task_id, &account, &s)?;
                }
            }
            Err(e) => fail(e, "Plaatsen op TikTok mislukt")?,
        }
    } else {
        let board = p.target.clone().unwrap_or_default();
        let link = p.link.clone().unwrap_or_default();
        let pin = NewPin { board_id: &board, title: &p.title, description: &p.description, link: &link, image: Path::new(&asset.path) };
        match pinterest_api().and_then(|c| c.create(&pin).map(|id| (c, id))) {
            Ok((c, id)) => {
                let url = pinterest::pin_url(&id);
                conn.execute("UPDATE growth_publications SET external_id = ?1, url = ?2, updated_at = ?3 WHERE id = ?4", params![id, url, now(), p.id]).map_err(err)?;
                match c.exists(&id) {
                    Ok(true) => finish(conn, paths, &p, a.task_id, "geplaatst", Some(&url), Some("aangemaakt"), None, ("Pin geplaatst op Pinterest", format!("\"{}\": {url}", p.title)))?,
                    Ok(false) => {
                        let e = format!("Pinterest gaf pin-ID {id}, maar de pin is (nog) niet op te vragen; kijk op Pinterest");
                        finish(conn, paths, &p, a.task_id, "onzeker", Some(&url), None, Some(&e), ("Pin onzeker", e.clone()))?
                    }
                    Err(e) => {
                        let e = format!("Geplaatst met ID {id}, maar controleren lukte niet: {e}");
                        finish(conn, paths, &p, a.task_id, "onzeker", Some(&url), None, Some(&e), ("Pin onzeker", e.clone()))?
                    }
                }
            }
            Err(e) => fail(e, "Pin maken op Pinterest mislukt")?,
        }
    }
    Ok(true)
}

/// Zijn er TikTok-video's die TikTok nog verwerkt en die nu nagevraagd mogen worden?
pub fn poll_due(conn: &Connection) -> Result<bool, String> {
    let limit = (chrono::Utc::now() - chrono::Duration::minutes(POLL_MINUTES)).format("%Y-%m-%dT%H:%M:%S").to_string();
    conn.query_row("SELECT COUNT(*) > 0 FROM growth_publications WHERE platform = 'tiktok' AND status = 'verwerken' AND updated_at < ?1", [limit], |r| r.get(0))
        .map_err(err)
}

/// Vraagt na hoe het met TikTok-video's in verwerking staat. Na 24 uur: onzeker.
pub fn poll_tiktok(conn: &Connection, paths: &Paths, client: &dyn TikTokApi) -> Result<usize, String> {
    let limit = (chrono::Utc::now() - chrono::Duration::minutes(POLL_MINUTES)).format("%Y-%m-%dT%H:%M:%S").to_string();
    let old = (chrono::Utc::now() - chrono::Duration::hours(PROCESSING_HOURS)).format("%Y-%m-%dT%H:%M:%S").to_string();
    let list: Vec<(Publication, i64)> = {
        let mut stmt = conn
            .prepare(&format!("SELECT {PUB_COLS}, task_id FROM growth_publications WHERE platform = 'tiktok' AND status = 'verwerken' AND updated_at < ?1"))
            .map_err(err)?;
        let rows = stmt.query_map([&limit], |r| Ok((pub_row(r)?, r.get::<_, Option<i64>>(23)?.unwrap_or(0)))).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)?
    };
    let account = tiktok_account(conn)?.map(|x| x.display_name).unwrap_or_default();
    let mut n = 0;
    for (p, task_id) in list {
        if p.created_at < old {
            let e = "TikTok is na 24 uur nog bezig; kijk in de TikTok-app of de video er staat".to_string();
            finish(conn, paths, &p, task_id, "onzeker", None, None, Some(&e), ("TikTok-plaatsing onzeker", e.clone()))?;
            continue;
        }
        let Some(id) = p.external_id.clone() else { continue };
        match client.status(&id) {
            Ok(s) => tiktok_status_update(conn, paths, &p, task_id, &account, &s)?,
            Err(e) => {
                conn.execute("UPDATE growth_publications SET updated_at = ?1, error = ?2 WHERE id = ?3", params![now(), e, p.id]).map_err(err)?;
            }
        }
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::growth::{save_product, ProductInput};
    use crate::growth_content::add_asset;
    use crate::store::{read_log, set_emergency_stop};
    use std::cell::RefCell;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn product(conn: &Connection, p: &Paths, url: &str) -> i64 {
        save_product(conn, p, None, ProductInput { name: "Bamboe hoes".into(), url: url.into(), ..Default::default() }).unwrap().id
    }

    fn file(conn: &Connection, dir: &Path, product: i64, kind: &str, name: &str) -> growth_content::Asset {
        let f = dir.join(name);
        std::fs::write(&f, b"data").unwrap();
        add_asset(conn, product, None, kind, &f, Some(12.0)).unwrap()
    }

    fn connect(conn: &Connection) {
        conn.execute("INSERT INTO tiktok_account (id, open_id, display_name, connected_at) VALUES (1, 'o1', 'bamboewinkel', 'x')", []).unwrap();
        conn.execute("INSERT INTO pinterest_account (id, username, sandbox, board_id, board_name, connected_at) VALUES (1, 'bamboe', 1, 'b1', 'Producten', 'x')", []).unwrap();
    }

    struct FakeTikTok {
        options: Vec<String>,
        publish: Result<String, String>,
        statuses: RefCell<Vec<Result<PostStatus, String>>>,
        published: RefCell<usize>,
    }

    impl TikTokApi for FakeTikTok {
        fn creator(&self) -> Result<CreatorInfo, String> {
            Ok(CreatorInfo { nickname: "b".into(), privacy_options: self.options.clone(), max_seconds: Some(600) })
        }
        fn publish(&self, _: &Path, _: &str, _: &str) -> Result<String, String> {
            *self.published.borrow_mut() += 1;
            // Echte publish_id's zijn uniek; elke upload krijgt een eigen ID. (Niet het geheugenadres
            // van de client gebruiken: dat kan na het opruimen van een client opnieuw voorkomen.)
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.publish.clone().map(|id| format!("{id}_{n}"))
        }
        fn status(&self, _: &str) -> Result<PostStatus, String> {
            self.statuses.borrow_mut().remove(0)
        }
    }

    fn st(s: &str) -> Result<PostStatus, String> {
        Ok(PostStatus { status: s.into(), fail_reason: (s == "FAILED").then(|| "duration_check_failed".into()), post_id: None })
    }

    fn fake(options: &[&str], statuses: Vec<Result<PostStatus, String>>) -> FakeTikTok {
        FakeTikTok { options: options.iter().map(|s| s.to_string()).collect(), publish: Ok("pub_1".into()), statuses: RefCell::new(statuses), published: RefCell::new(0) }
    }

    struct FakePin {
        create: Result<String, String>,
        exists: Result<bool, String>,
    }
    impl PinterestApi for FakePin {
        fn create(&self, _: &NewPin) -> Result<String, String> {
            self.create.clone()
        }
        fn exists(&self, _: &str) -> Result<bool, String> {
            self.exists.clone()
        }
    }

    fn no_pin() -> Result<Box<dyn PinterestApi>, String> {
        Err("niet gebruikt".into())
    }

    fn approve(conn: &Connection, p: &Paths, pub_: &Publication) -> Approval {
        approvals::decide(conn, p, pub_.approval_id.unwrap(), true, "gebruiker").unwrap()
    }

    #[test]
    fn tiktok_eerst_goedkeuring_dan_verwerken_en_geplaatst() {
        let (d, p, conn) = setup();
        let id = product(&conn, &p, "https://winkel.nl/products/hoes");
        let v = file(&conn, d.path(), id, "video", "v.mp4");
        assert!(propose_tiktok(&conn, &p, v.id, "Zo werkt de hoes", "private").unwrap_err().contains("Koppel eerst TikTok"));
        connect(&conn);
        assert!(propose_tiktok(&conn, &p, v.id, "[Vraag]? Het antwoord", "private").unwrap_err().contains("[haken]"));
        assert!(propose_tiktok(&conn, &p, v.id, "Zo werkt de hoes", "unlisted").is_err());
        let pub_ = propose_tiktok(&conn, &p, v.id, "Zo werkt de hoes #bamboe", "private").unwrap();
        assert_eq!((pub_.status.as_str(), pub_.platform.as_str()), ("wacht_op_goedkeuring", "tiktok"));
        assert!(propose_tiktok(&conn, &p, v.id, "Nog eens", "private").unwrap_err().contains("niet twee keer"));
        // Zonder goedkeuring gebeurt niets
        assert!(approvals::to_execute(&conn).unwrap().is_empty());
        let a = approve(&conn, &p, &pub_);
        let tt = fake(&["SELF_ONLY"], vec![st("PROCESSING_UPLOAD"), st("PUBLISH_COMPLETE")]);
        let client = || Ok(Box::new(fake(&["SELF_ONLY"], vec![st("PROCESSING_UPLOAD")])) as Box<dyn TikTokApi>);
        assert!(execute(&conn, &p, &a, &client, &no_pin).unwrap());
        let now_ = get_publication(&conn, pub_.id).unwrap();
        assert_eq!(now_.status, "verwerken");
        assert!(now_.external_id.unwrap().starts_with("pub_1_"));
        // Tweede keer uitvoeren doet niets (al uitgevoerd)
        assert!(approvals::to_execute(&conn).unwrap().is_empty());
        // Navragen: nog niet (te kort geleden), daarna wel
        assert!(!poll_due(&conn).unwrap());
        conn.execute("UPDATE growth_publications SET updated_at = '2020-01-01T00:00:00Z' WHERE id = ?1", [pub_.id]).unwrap();
        conn.execute("UPDATE growth_publications SET created_at = ?1 WHERE id = ?2", params![now(), pub_.id]).unwrap();
        assert!(poll_due(&conn).unwrap());
        let _ = tt.statuses.borrow_mut().remove(0);
        assert_eq!(poll_tiktok(&conn, &p, &tt).unwrap(), 1);
        let done = get_publication(&conn, pub_.id).unwrap();
        assert_eq!(done.status, "geplaatst");
        assert!(done.published_at.is_some());
        let log = read_log(&p, 100).unwrap();
        assert!(log.iter().any(|l| l.action == "Video geplaatst op TikTok" && l.detail.contains("privé")));
    }

    #[test]
    fn tiktok_mislukt_nooit_als_geplaatst() {
        let (d, p, conn) = setup();
        let id = product(&conn, &p, "");
        connect(&conn);
        // Account staat openbaar plaatsen niet toe (niet-geaudite app)
        let v = file(&conn, d.path(), id, "video", "v1.mp4");
        let pub_ = propose_tiktok(&conn, &p, v.id, "Tekst", "public").unwrap();
        let a = approve(&conn, &p, &pub_);
        let client = || Ok(Box::new(fake(&["SELF_ONLY"], vec![])) as Box<dyn TikTokApi>);
        execute(&conn, &p, &a, &client, &no_pin).unwrap();
        let x = get_publication(&conn, pub_.id).unwrap();
        assert_eq!(x.status, "mislukt");
        assert!(x.error.unwrap().contains("niet toe"));
        // TikTok meldt FAILED
        let v2 = file(&conn, d.path(), id, "video", "v2.mp4");
        let pub2 = propose_tiktok(&conn, &p, v2.id, "Tekst", "private").unwrap();
        let a2 = approve(&conn, &p, &pub2);
        let client = || Ok(Box::new(fake(&["SELF_ONLY"], vec![st("FAILED")])) as Box<dyn TikTokApi>);
        execute(&conn, &p, &a2, &client, &no_pin).unwrap();
        let x = get_publication(&conn, pub2.id).unwrap();
        assert_eq!((x.status.as_str(), x.error.as_deref()), ("mislukt", Some("De video is te lang of te kort voor TikTok")));
        // Na 24 uur verwerken: onzeker
        let v3 = file(&conn, d.path(), id, "video", "v3.mp4");
        let pub3 = propose_tiktok(&conn, &p, v3.id, "Tekst", "private").unwrap();
        let a3 = approve(&conn, &p, &pub3);
        let client = || Ok(Box::new(fake(&["SELF_ONLY"], vec![Err("netwerk".into())])) as Box<dyn TikTokApi>);
        execute(&conn, &p, &a3, &client, &no_pin).unwrap();
        assert_eq!(get_publication(&conn, pub3.id).unwrap().status, "verwerken");
        conn.execute("UPDATE growth_publications SET created_at = '2020-01-01T00:00:00Z', updated_at = '2020-01-01T00:00:00Z' WHERE id = ?1", [pub3.id]).unwrap();
        poll_tiktok(&conn, &p, &fake(&[], vec![])).unwrap();
        assert_eq!(get_publication(&conn, pub3.id).unwrap().status, "onzeker");
    }

    #[test]
    fn pinterest_pin_met_link_en_controle() {
        let (d, p, conn) = setup();
        let zonder = product(&conn, &p, "");
        connect(&conn);
        let img0 = file(&conn, d.path(), zonder, "omslag", "a.jpg");
        assert!(propose_pinterest(&conn, &p, img0.id, "Titel", "").unwrap_err().contains("productlink"));
        let id = save_product(&conn, &p, None, ProductInput { name: "Mat".into(), url: "https://winkel.nl/products/mat".into(), ..Default::default() }).unwrap().id;
        let video = file(&conn, d.path(), id, "video", "m.mp4");
        assert!(propose_pinterest(&conn, &p, video.id, "Titel", "").unwrap_err().contains("omslag"));
        let img = file(&conn, d.path(), id, "omslag", "m.jpg");
        let pub_ = propose_pinterest(&conn, &p, img.id, "Yogamat in gebruik", "Stevig en antislip.").unwrap();
        assert_eq!(pub_.target.as_deref(), Some("b1"));
        assert_eq!(pub_.link.as_deref(), Some("https://winkel.nl/products/mat?utm_source=pinterest&utm_medium=social&utm_campaign=arnet-groei"));
        let a = approvals::get(&conn, pub_.approval_id.unwrap()).unwrap();
        assert!(a.detail.contains("sandbox"));
        let a = approve(&conn, &p, &pub_);
        let pin = || Ok(Box::new(FakePin { create: Ok("99".into()), exists: Ok(true) }) as Box<dyn PinterestApi>);
        let no_tt = || Err::<Box<dyn TikTokApi>, String>("niet gebruikt".into());
        assert!(execute(&conn, &p, &a, &no_tt, &pin).unwrap());
        let x = get_publication(&conn, pub_.id).unwrap();
        assert_eq!((x.status.as_str(), x.url.as_deref()), ("geplaatst", Some("https://www.pinterest.com/pin/99/")));
        // Pin niet op te vragen → onzeker
        let img2 = file(&conn, d.path(), id, "omslag", "m2.jpg");
        let pub2 = propose_pinterest(&conn, &p, img2.id, "Tweede", "").unwrap();
        let a2 = approve(&conn, &p, &pub2);
        let pin = || Ok(Box::new(FakePin { create: Ok("100".into()), exists: Ok(false) }) as Box<dyn PinterestApi>);
        execute(&conn, &p, &a2, &no_tt, &pin).unwrap();
        assert_eq!(get_publication(&conn, pub2.id).unwrap().status, "onzeker");
        // Fout van Pinterest → mislukt
        let img3 = file(&conn, d.path(), id, "omslag", "m3.jpg");
        let pub3 = propose_pinterest(&conn, &p, img3.id, "Derde", "").unwrap();
        let a3 = approve(&conn, &p, &pub3);
        let pin = || Ok(Box::new(FakePin { create: Err("Trial-toegang".into()), exists: Ok(true) }) as Box<dyn PinterestApi>);
        execute(&conn, &p, &a3, &no_tt, &pin).unwrap();
        assert_eq!(get_publication(&conn, pub3.id).unwrap().status, "mislukt");
        // YouTube-goedkeuringen horen hier niet bij
        assert!(growth_content::publications(&conn, None).unwrap().iter().all(|x| x.platform == "pinterest"));
    }

    #[test]
    fn afwijzen_en_noodstop() {
        let (d, p, conn) = setup();
        let id = product(&conn, &p, "https://winkel.nl/x");
        connect(&conn);
        let v = file(&conn, d.path(), id, "video", "v.mp4");
        let pub_ = propose_tiktok(&conn, &p, v.id, "Tekst", "private").unwrap();
        approvals::decide(&conn, &p, pub_.approval_id.unwrap(), false, "gebruiker").unwrap();
        growth_content::step(&conn).unwrap();
        assert_eq!(get_publication(&conn, pub_.id).unwrap().status, "afgewezen");
        // Afgewezen mag opnieuw voorgesteld worden
        assert!(propose_tiktok(&conn, &p, v.id, "Tekst 2", "private").is_ok());
        set_emergency_stop(&p, true, "test").unwrap();
        let v2 = file(&conn, d.path(), id, "video", "v2.mp4");
        assert!(propose_tiktok(&conn, &p, v2.id, "Tekst", "private").unwrap_err().contains("Noodstop"));
    }

    #[test]
    fn koppelen_afronden_tiktok_en_pinterest() {
        use crate::youtube::tests::server;
        use serde_json::json;
        let (_d, p, conn) = setup();
        let (api, _) = server(vec![
            ("200 OK", vec![], json!({"access_token": "act", "refresh_token": "rft", "open_id": "o9"}).to_string()),
            ("200 OK", vec![], json!({"data": {"user": {"open_id": "o9", "display_name": "Bamboe Shop"}}, "error": {"code": "ok"}}).to_string()),
        ]);
        let stored = RefCell::new(String::new());
        let a = tiktok_finish_connect(&conn, &p, &api, "key", "sec", "code", "ver", "http://127.0.0.1:1/callback/", &|r| {
            *stored.borrow_mut() = r.into();
            Ok(())
        })
        .unwrap();
        assert_eq!((a.display_name.as_str(), stored.borrow().as_str()), ("Bamboe Shop", "rft"));
        // B350: hetzelfde account opnieuw koppelen houdt de cijfers; een ander account niet.
        std::fs::create_dir_all(&p.data_dir).unwrap();
        let stand = r#"{"tiktok":{"poging_op":"x","opgehaald_op":"x","fout":null,"cijfers":null},"instagram":null}"#;
        std::fs::write(p.data_dir.join(crate::sociale_cijfers::BESTAND), stand).unwrap();
        let opnieuw = |open_id: &str| {
            let (api, _) = server(vec![
                ("200 OK", vec![], json!({"access_token": "act", "refresh_token": "rft", "open_id": open_id}).to_string()),
                ("200 OK", vec![], json!({"data": {"user": {"display_name": "Bamboe Shop"}}, "error": {"code": "ok"}}).to_string()),
            ]);
            tiktok_finish_connect(&conn, &p, &api, "key", "sec", "code", "ver", "http://127.0.0.1:1/callback/", &|_| Ok(())).unwrap();
        };
        opnieuw("o9");
        assert!(crate::sociale_cijfers::lees(&p).tiktok.is_some());
        opnieuw("o10");
        assert!(crate::sociale_cijfers::lees(&p).tiktok.is_none());
        // Pinterest in de sandbox: nog geen bord → ARNET maakt "ARNET test"
        let (pin_api, seen) = server(vec![
            ("200 OK", vec![], json!({"access_token": "pina", "refresh_token": "pinr"}).to_string()),
            ("200 OK", vec![], json!({"username": "bamboewinkel"}).to_string()),
            ("200 OK", vec![], json!({"items": []}).to_string()),
            ("201 Created", vec![], json!({"id": "sb1", "name": "ARNET test"}).to_string()),
        ]);
        let acc = pinterest_finish_connect(&conn, &p, &pin_api, true, "app", "sec", "code", &|_| Ok(())).unwrap();
        assert_eq!((acc.username.as_str(), acc.sandbox, acc.board_id.as_deref()), ("bamboewinkel", true, Some("sb1")));
        assert_eq!(seen.lock().unwrap()[3].1, "/v5/boards");
        let acc = pinterest_set_board(&conn, &p, &Board { id: "b7".into(), name: "Zomer".into() }).unwrap();
        assert_eq!(acc.board_name.as_deref(), Some("Zomer"));
        let log = read_log(&p, 100).unwrap();
        assert!(log.iter().any(|l| l.action == "TikTok gekoppeld") && log.iter().any(|l| l.action == "Pinterest gekoppeld" && l.detail.contains("sandbox")));
    }
}
