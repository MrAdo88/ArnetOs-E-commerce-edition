//! App-koppelingen (B71, docs/KOPPELINGEN.md): Gmail en Outlook, Google Agenda en Outlook-agenda,
//! Instagram en Facebook, Google Drive en OneDrive, Notion, en webhooks naar Zapier, Make of n8n.
//!
//! Gemeenschappelijke basis:
//! - **Accounts**: welke app gekoppeld is (sleutels staan alleen in de keyring).
//! - **Acties met goedkeuring**: alles wat iets naar buiten doet (mail versturen, afspraak maken,
//!   post plaatsen, Notion-pagina maken, webhook sturen) wordt eerst een voorstel. Pas na "ja" bij
//!   Goedkeuringen voert de agent-runtime het uit, één keer. Mislukt of onzeker is nooit "gedaan".
//! - Lezen (mail, agenda, bestanden, Notion-pagina's) gebeurt alleen als de gebruiker erom vraagt.

use crate::approvals::{self, Approval};
use crate::db::err;
use crate::store::{append_log, now, Paths};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

/// (id, naam) van de koppelingen.
pub const APPS: [(&str, &str); 5] = [("google", "Google (Gmail, Agenda, Drive)"), ("microsoft", "Microsoft (Outlook, Agenda, OneDrive)"), ("meta", "Instagram en Facebook"), ("notion", "Notion"), ("webhook", "Zapier, Make of n8n")];
/// Aantal webhook-plekken (elk adres staat in de keyring als `webhook_url_<n>`).
pub const WEBHOOK_SLOTS: i64 = 5;

pub fn app_name(app: &str) -> &'static str {
    if app == crate::shopify_schrijven::APP {
        return "Shopify";
    }
    if app == crate::bol::APP {
        return "bol.com";
    }
    if app == crate::woo::APP {
        return "WooCommerce";
    }
    if app == crate::amazon::APP {
        return "Amazon";
    }
    APPS.iter().find(|(id, _)| *id == app).map(|(_, n)| *n).unwrap_or("onbekende app")
}

// --- Accounts ---

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AppAccount {
    pub app: String,
    /// Naam of e-mailadres van het gekoppelde account.
    pub account: String,
    /// Extra uitleg (bijv. de Facebook-pagina en het Instagram-account).
    pub detail: String,
    pub connected_at: String,
}

fn account_row(r: &Row) -> rusqlite::Result<AppAccount> {
    Ok(AppAccount { app: r.get(0)?, account: r.get(1)?, detail: r.get(2)?, connected_at: r.get(3)? })
}

pub fn accounts(conn: &Connection) -> Result<Vec<AppAccount>, String> {
    let mut stmt = conn.prepare("SELECT app, account, detail, connected_at FROM app_accounts ORDER BY app").map_err(err)?;
    let rows = stmt.query_map([], account_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn account(conn: &Connection, app: &str) -> Result<Option<AppAccount>, String> {
    conn.query_row("SELECT app, account, detail, connected_at FROM app_accounts WHERE app = ?1", [app], account_row).optional().map_err(err)
}

pub fn require(conn: &Connection, app: &str) -> Result<AppAccount, String> {
    account(conn, app)?.ok_or_else(|| format!("Koppel eerst {} (pagina Apps)", app_name(app)))
}

pub fn set_account(conn: &Connection, paths: &Paths, app: &str, account: &str, detail: &str) -> Result<AppAccount, String> {
    conn.execute(
        "INSERT INTO app_accounts (app, account, detail, connected_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(app) DO UPDATE SET account = ?2, detail = ?3, connected_at = ?4",
        params![app, account, detail, now()],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "App gekoppeld", &format!("{}: {account}{}", app_name(app), if detail.is_empty() { String::new() } else { format!(" ({detail})") }))?;
    require(conn, app)
}

/// Ontkoppelen: eerst de database bijwerken, daarna de sleutels uit de keyring.
pub fn disconnect(conn: &Connection, paths: &Paths, app: &str, secrets: &[&str]) -> Result<(), String> {
    disconnect_with(conn, paths, app, secrets, crate::secrets::delete)
}

// Een SQL-fout mag nooit eerst de enige opgeslagen accountcredentials wissen.
fn disconnect_with(
    conn: &Connection,
    paths: &Paths,
    app: &str,
    secrets: &[&str],
    mut delete_secret: impl FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    conn.execute("DELETE FROM app_accounts WHERE app = ?1", [app]).map_err(err)?;
    let mut failed = 0;
    // Probeer ook de overige sleutels op te ruimen als er één mislukt.
    for s in secrets {
        if delete_secret(s).is_err() {
            failed += 1;
        }
    }
    let log = append_log(paths, "gebruiker", if failed == 0 { "App ontkoppeld" } else { "App ontkoppeld (keyring onvolledig)" }, app_name(app));
    if failed > 0 {
        return Err(format!("App uit ARNET verwijderd, maar {failed} sleutel(s) konden niet uit de keyring worden gewist"));
    }
    log
}

// --- Acties met goedkeuring ---

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Action {
    pub id: i64,
    pub app: String,
    /// mail_versturen, afspraak_maken, facebook_post, instagram_post, notion_pagina, webhook
    pub kind: String,
    pub title: String,
    pub payload: Value,
    /// wacht_op_goedkeuring, bezig, gedaan, mislukt, onzeker, afgewezen
    pub status: String,
    /// Niet eerder uitvoeren dan dit (UTC); leeg = meteen na goedkeuring.
    pub due_at: Option<String>,
    pub result: Option<String>,
    pub error: Option<String>,
    pub approval_id: i64,
    pub task_id: i64,
    pub created_at: String,
    pub updated_at: String,
}

const ACTION_COLS: &str = "id, app, kind, title, payload, status, due_at, result, error, approval_id, task_id, created_at, updated_at";

fn action_row(r: &Row) -> rusqlite::Result<Action> {
    let payload: String = r.get(4)?;
    Ok(Action {
        id: r.get(0)?,
        app: r.get(1)?,
        kind: r.get(2)?,
        title: r.get(3)?,
        payload: serde_json::from_str(&payload).unwrap_or(Value::Null),
        status: r.get(5)?,
        due_at: r.get(6)?,
        result: r.get(7)?,
        error: r.get(8)?,
        approval_id: r.get(9)?,
        task_id: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
    })
}

pub fn actions(conn: &Connection, limit: usize) -> Result<Vec<Action>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {ACTION_COLS} FROM app_actions ORDER BY id DESC LIMIT ?1")).map_err(err)?;
    let rows = stmt.query_map([limit.min(500) as i64], action_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn get_action(conn: &Connection, id: i64) -> Result<Action, String> {
    conn.query_row(&format!("SELECT {ACTION_COLS} FROM app_actions WHERE id = ?1"), [id], action_row).optional().map_err(err)?.ok_or_else(|| format!("Actie #{id} bestaat niet"))
}

/// Een voorstel: taak + goedkeuring (wacht altijd op de gebruiker) + actie.
#[allow(clippy::too_many_arguments)]
pub fn propose(conn: &Connection, paths: &Paths, agent_id: &str, app: &str, kind: &str, title: &str, detail: &str, payload: &Value, due_at: Option<&str>) -> Result<Action, String> {
    propose_with(conn, paths, agent_id, app, kind, title, detail, payload, due_at, None)
}

/// Zoals `propose`, maar met `routine` = de reden waarom dit routinewerk binnen de regels van de
/// gebruiker valt (B204): dan geen wachtende kaart maar meteen uitvoeren in de volgende runtime-ronde.
#[allow(clippy::too_many_arguments)]
pub fn propose_with(conn: &Connection, paths: &Paths, agent_id: &str, app: &str, kind: &str, title: &str, detail: &str, payload: &Value, due_at: Option<&str>, routine: Option<&str>) -> Result<Action, String> {
    let agent = crate::agents::get(conn, agent_id)?;
    // Taak, goedkeuring en uitgaande actie horen bij één atomische databasebewerking.
    // Een fout in de laatste stap mag geen verweesde taak of goedkeuring achterlaten.
    let tx = conn.unchecked_transaction().map_err(err)?;
    let task = tasks::create(&tx, agent_id, title, detail, false)?;
    let req = approvals::Request { task_id: task.id, agent_id, kind: approvals::ACTIE, title, detail, amount_cents: None, platform: None };
    let approval = match routine {
        Some(why) => approvals::request_routine(&tx, paths, req, why)?,
        None => approvals::request(&tx, paths, req)?,
    };
    let t = now();
    tx.execute(
        "INSERT INTO app_actions (app, kind, title, payload, status, due_at, approval_id, task_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'wacht_op_goedkeuring', ?5, ?6, ?7, ?8, ?8)",
        params![app, kind, title, payload.to_string(), due_at, approval.id, task.id, t],
    )
    .map_err(err)?;
    let action_id = tx.last_insert_rowid();
    tx.commit().map_err(err)?;
    // ARIA kijkt concepten na (als de gebruiker dat aanzette): alleen aanmelden, de runtime kijkt het daarna na.
    crate::nakijken::aanmelden_stil(conn, paths, approval.id);
    let what = if routine.is_some() { "Routineactie (binnen jouw regels)" } else { "Voorstel (wacht op goedkeuring)" };
    append_log(paths, &agent.name, what, &format!("{}: {title}", app_name(app)))?;
    get_action(conn, action_id)
}

/// Voert iets uit bij een app; geeft een korte uitkomst (bijv. het ID of de link) terug.
/// Maakt de juiste uitvoerder voor een app (zie `apps_gebruik::performer`).
pub type MakePerformer<'a> = &'a dyn Fn(&str) -> Result<Box<dyn Performer>, String>;

/// Begin van een foutmelding van een uitvoerder die betekent: misschien wel gelukt, controleer zelf.
pub const ONZEKER: &str = "Onzeker: ";

pub trait Performer {
    fn perform(&self, kind: &str, payload: &Value) -> Result<String, String>;

    /// B415 (vervolg B397): alleen-lezen nacontrole van een eerder uitgevoerde actie (prijs, voorraad, status).
    /// Geeft `None` voor apps/soorten zonder terugleesbare doelwaarde, `Some(Ok(detail))` als de waarde nog klopt,
    /// of `Some(Err(reden))` als de waarde afwijkt of niet te lezen is. Wijzigt of herhaalt NOOIT iets.
    fn verify(&self, _kind: &str, _payload: &Value) -> Option<Result<String, String>> {
        None
    }
}

fn finish(conn: &Connection, paths: &Paths, a: &Action, status: &str, result: Option<&str>, error: Option<&str>) -> Result<(), String> {
    conn.execute("UPDATE app_actions SET status = ?1, result = ?2, error = ?3, updated_at = ?4 WHERE id = ?5", params![status, result, error, now(), a.id]).map_err(err)?;
    let (ts, what) = match status {
        "gedaan" => (tasks::KLAAR, "Actie uitgevoerd"),
        _ => (tasks::MISLUKT, "Actie mislukt"),
    };
    tasks::set_status(conn, a.task_id, ts, Some(result.or(error).unwrap_or("")))?;
    append_log(paths, app_name(&a.app), what, &format!("{}{}", a.title, error.or(result).map(|x| format!(": {x}")).unwrap_or_default()))
}

/// Voert een goedgekeurde actie uit (agent-runtime). False als de goedkeuring hier niet bij hoort,
/// of als het geplande moment nog niet daar is (dan later opnieuw).
pub fn execute(conn: &Connection, paths: &Paths, a: &Approval, make: MakePerformer) -> Result<bool, String> {
    if crate::store::emergency_active(paths) {
        return Ok(false);
    }
    let Some(act) = conn.query_row(&format!("SELECT {ACTION_COLS} FROM app_actions WHERE approval_id = ?1"), [a.id], action_row).optional().map_err(err)? else {
        return Ok(false);
    };
    if act.due_at.as_deref().is_some_and(|d| d > now().as_str()) {
        return Ok(false);
    }
    // Eerst als uitgevoerd markeren: een herstart of tweede ronde doet dit nooit twee keer.
    approvals::mark_executed(conn, a.id)?;
    let claimed = conn.execute("UPDATE app_actions SET status = 'bezig', updated_at = ?1 WHERE id = ?2 AND status = 'wacht_op_goedkeuring'", params![now(), act.id]).map_err(err)?;
    if claimed == 0 {
        append_log(paths, app_name(&act.app), "Actie overgeslagen", &format!("{} had status {}", act.title, act.status))?;
        return Ok(true);
    }
    // B517: weet ARNET al dat de winkel het recht niet geeft, dan niets proberen maar wachten tot het recht er is.
    let missing = crate::winkelrechten::bekend_ontbrekend(conn, nodig(&act))?;
    if !missing.is_empty() {
        park(conn, paths, &act, &missing.join(", "))?;
        return Ok(true);
    }
    run(conn, paths, &act, make)?;
    Ok(true)
}

/// B517: actie die wacht tot de winkel het nodige recht geeft (nog niets gedaan; gaat vanzelf door).
pub const WACHT_OP_RECHT: &str = "wacht_op_recht";
/// B517: zo lang wacht een actie op een recht; daarna "mislukt" (de gebruiker vraagt het dan opnieuw).
const WACHT_OP_RECHT_DAGEN: i64 = 7;

fn nodig(act: &Action) -> &'static [&'static str] {
    if act.app == crate::shopify_schrijven::APP { crate::winkelrechten::shopify_nodig(&act.kind) } else { &[] }
}

/// Een fout van de winkel die zegt dat een recht ontbreekt (Shopify: "Access denied … write_products").
fn rechtenfout(act: &Action, e: &str) -> bool {
    let l = e.to_lowercase();
    !nodig(act).is_empty() && (nodig(act).iter().any(|n| l.contains(n)) || l.contains("access denied") || l.contains("geen toegang om"))
}

fn park(conn: &Connection, paths: &Paths, act: &Action, missing: &str) -> Result<(), String> {
    let why = format!("Wacht op het Shopify-recht {missing}. Er is nog niets in je winkel veranderd; zodra het recht er is, gaat dit vanzelf door");
    conn.execute("UPDATE app_actions SET status = ?1, error = ?2, updated_at = ?3 WHERE id = ?4", params![WACHT_OP_RECHT, why, now(), act.id]).map_err(err)?;
    tasks::set_status(conn, act.task_id, tasks::GEBLOKKEERD, Some(&why))?;
    append_log(paths, app_name(&act.app), "Actie wacht op recht", &format!("{}: {missing}", act.title))
}

/// Echt uitvoeren (status staat al op "bezig").
fn run(conn: &Connection, paths: &Paths, act: &Action, make: MakePerformer) -> Result<(), String> {
    match make(&act.app).and_then(|p| p.perform(&act.kind, &act.payload)) {
        Ok(r) => finish(conn, paths, act, "gedaan", Some(&r), None)?,
        // Een time-out kan betekenen dat het tóch gelukt is: dan "onzeker", nooit "gedaan".
        // Ook als de controle achteraf niet klopt (B204: ONZEKER aan het begin).
        Err(e) if e.starts_with(ONZEKER) => finish(conn, paths, act, "onzeker", None, Some(&e))?,
        Err(e) if e.contains("niet bereikbaar") || e.contains("time-out") => finish(conn, paths, act, "onzeker", None, Some(&format!("{e} — kijk in de app zelf of het gelukt is")))?,
        // B517: de winkel weigerde om rechten. Er is niets veranderd: wachten op het recht in plaats van "mislukt".
        Err(e) if rechtenfout(act, &e) => park(conn, paths, act, &nodig(act).join(", "))?,
        Err(e) => finish(conn, paths, act, "mislukt", None, Some(&e))?,
    }
    Ok(())
}

/// B517: acties die op een recht wachten.
pub fn waiting_for_rights(conn: &Connection) -> Result<Vec<Action>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {ACTION_COLS} FROM app_actions WHERE status = ?1 ORDER BY id")).map_err(err)?;
    let rows = stmt.query_map([WACHT_OP_RECHT], action_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// B517: wachtende acties alsnog uitvoeren als een controle NA het wachten laat zien dat het recht er nu is.
/// Zonder nieuwe controle gebeurt er niets (geen herhaalde pogingen tegen de winkel). Geeft het aantal gestarte acties.
pub fn resume_waiting(conn: &Connection, paths: &Paths, make: MakePerformer) -> Result<usize, String> {
    if crate::store::emergency_active(paths) {
        return Ok(0);
    }
    let checked = crate::winkelrechten::laatst_gecontroleerd(conn)?.unwrap_or_default();
    let mut n = 0;
    for act in waiting_for_rights(conn)? {
        if checked <= act.updated_at || !crate::winkelrechten::bekend_ontbrekend(conn, nodig(&act))?.is_empty() {
            continue;
        }
        let claimed = conn.execute("UPDATE app_actions SET status = 'bezig', error = NULL, updated_at = ?1 WHERE id = ?2 AND status = ?3", params![now(), act.id, WACHT_OP_RECHT]).map_err(err)?;
        if claimed == 0 {
            continue;
        }
        tasks::set_status(conn, act.task_id, tasks::BEZIG, Some("Het recht is er nu; ARNET voert het uit"))?;
        append_log(paths, app_name(&act.app), "Actie hervat", &format!("{}: het recht is er nu", act.title))?;
        run(conn, paths, &act, make)?;
        n += 1;
    }
    Ok(n)
}

/// Afgewezen voorstellen bijwerken en afgebroken uitvoeringen eerlijk als "onzeker" markeren
/// (agent-runtime). Een actie die na een herstart of crash nog op "bezig" staat, kan bij de app
/// wel of niet gelukt zijn: nooit "gedaan" en nooit vanzelf opnieuw.
pub fn step(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let rejected = conn
        .execute(
            "UPDATE app_actions SET status = 'afgewezen', updated_at = ?1 WHERE status = 'wacht_op_goedkeuring'
             AND approval_id IN (SELECT id FROM approvals WHERE status IN ('afgewezen', 'geblokkeerd'))",
            [now()],
        )
        .map_err(err)?;
    let stale: Vec<Action> = {
        let mut stmt = conn
            .prepare(&format!("SELECT {ACTION_COLS} FROM app_actions WHERE status = 'bezig' AND updated_at < ?1"))
            .map_err(err)?;
        let rows = stmt.query_map([crate::store::minutes_ago(crate::store::STALE_SEND_MINUTES)], action_row).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)?
    };
    for a in &stale {
        finish(conn, paths, a, "onzeker", None, Some("De uitvoering is afgebroken (bijv. door een herstart) — kijk in de app zelf of het gelukt is voordat je het opnieuw doet"))?;
    }
    // B517: niet eeuwig op een recht wachten.
    let te_oud = crate::store::minutes_ago(WACHT_OP_RECHT_DAGEN * 24 * 60);
    let expired: Vec<Action> = waiting_for_rights(conn)?.into_iter().filter(|a| a.updated_at < te_oud).collect();
    for a in &expired {
        finish(conn, paths, a, "mislukt", None, Some(&format!("Het nodige recht kwam er niet binnen {WACHT_OP_RECHT_DAGEN} dagen; er is niets in je winkel veranderd. Vraag het opnieuw als het recht er is")))?;
    }
    Ok(rejected + stale.len() + expired.len())
}

// --- Gelezen gegevens (zelfde vorm voor Google en Microsoft) ---

#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct MailItem {
    pub app: String,
    pub id: String,
    /// Gesprek (Gmail: threadId), voor een antwoord in hetzelfde gesprek.
    pub thread: String,
    pub from: String,
    /// Alleen het e-mailadres van de afzender (voor een antwoord).
    pub from_address: String,
    pub subject: String,
    pub date: String,
    pub snippet: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventItem {
    pub app: String,
    pub id: String,
    pub title: String,
    /// RFC 3339, of JJJJ-MM-DD voor een hele dag.
    pub start: String,
    pub end: String,
    pub location: String,
    pub all_day: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FileItem {
    pub app: String,
    pub id: String,
    pub name: String,
    pub mime: String,
    pub modified: String,
    pub size: Option<u64>,
}

/// Adres uit "Jan de Vries <jan@x.nl>".
pub fn address_of(from: &str) -> String {
    match (from.rfind('<'), from.rfind('>')) {
        (Some(a), Some(b)) if a < b => from[a + 1..b].trim().to_string(),
        _ => from.trim().to_string(),
    }
}

pub(crate) fn strip_html(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    let lower = s.to_lowercase();
    // Stijl en scripts helemaal weg.
    let mut skip_until: Option<usize> = None;
    for (i, c) in s.char_indices() {
        if let Some(end) = skip_until {
            if i < end {
                continue;
            }
            skip_until = None;
        }
        if c == '<' {
            for tag in ["<style", "<script"] {
                if lower[i..].starts_with(tag) {
                    let close = tag.replace('<', "</");
                    skip_until = lower[i..].find(&close).map(|e| i + e + close.len());
                }
            }
            inside = true;
        } else if c == '>' {
            inside = false;
            out.push(' ');
        } else if !inside && skip_until.is_none() {
            out.push(c);
        }
    }
    let out = out.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Bestand uit Drive of OneDrive in de Learning Studio zetten (tekst eruit; bron blijft genoemd).
pub fn import_text(conn: &Connection, paths: &Paths, origin: &str, name: &str, text: &str, scope: &str, agents: &[String]) -> Result<crate::leren::Source, String> {
    if text.trim().is_empty() {
        return Err(format!("\"{name}\" bevat geen tekst die ARNET kan lezen"));
    }
    let n = crate::leren::NewSource { kind: "tekst".into(), title: format!("{origin}: {name}"), text: text.to_string(), scope: scope.to_string(), agents: agents.to_vec(), ..Default::default() };
    let s = crate::leren::add_source(conn, paths, &n)?;
    append_log(paths, "gebruiker", "Bestand in Learning Studio", &format!("{origin}: {name}"))?;
    Ok(s)
}

/// Tekst uit een gedownload bestand (PDF, Word, Excel, CSV, tekst) via de Learning Studio.
pub fn file_text(paths: &Paths, name: &str, bytes: &[u8]) -> Result<String, String> {
    let ext = std::path::Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("txt").to_lowercase();
    if !["pdf", "docx", "xlsx", "csv", "txt", "md"].contains(&ext.as_str()) {
        return Err(format!("\"{name}\": ARNET leest PDF, Word (.docx), Excel (.xlsx), CSV en tekst"));
    }
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = dir.path().join(format!("bestand.{ext}"));
    std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
    crate::leren::extract_file(paths, &file).map(|(_, t)| t)
}

// --- Gedeelde controles ---

/// Geen regeleinden of stuurtekens (kop van een mail, titel): voorkomt het inbouwen van extra koppen.
pub fn one_line(s: &str, what: &str, max: usize) -> Result<String, String> {
    let s = s.trim();
    if s.is_empty() || s.chars().count() > max || s.chars().any(char::is_control) {
        return Err(format!("{what}: 1 tot {max} tekens, op één regel"));
    }
    Ok(s.to_string())
}

pub fn email(s: &str) -> Result<String, String> {
    let s = s.trim();
    let ok = s.len() <= 254
        && !s.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | ',' | ';' | '"'))
        && s.split_once('@').is_some_and(|(l, d)| !l.is_empty() && d.contains('.') && !d.starts_with('.') && !d.ends_with('.'));
    if ok {
        Ok(s.to_string())
    } else {
        Err(format!("\"{s}\" is geen geldig e-mailadres"))
    }
}

/// Lokale datum-tijd ("2026-11-02T10:00") naar UTC (RFC 3339), voor afspraken en planning.
pub fn local_to_utc(local: &str) -> Result<String, String> {
    use chrono::TimeZone;
    let naive = chrono::NaiveDateTime::parse_from_str(local.trim(), "%Y-%m-%dT%H:%M").map_err(|_| "Geef datum en tijd als JJJJ-MM-DDTUU:MM".to_string())?;
    let local = chrono::Local.from_local_datetime(&naive).earliest().ok_or("Deze tijd bestaat niet (zomertijd); kies een andere")?;
    Ok(local.with_timezone(&chrono::Utc).format("%Y-%m-%dT%H:%M:%SZ").to_string())
}

pub(crate) fn http(timeout: u64) -> crate::http::Http {
    crate::http::agent(Duration::from_secs(timeout))
}

/// Foutmelding in gewone taal; `service` is de naam die de gebruiker kent.
pub(crate) fn http_error(service: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) => format!("{service}: de toegang is verlopen of ingetrokken — koppel opnieuw (pagina Apps)"),
        ureq::Error::Status(403, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = body["error"]["message"].as_str().or(body["message"].as_str()).unwrap_or("geen toestemming");
            format!("{service} weigert: {msg}")
        }
        ureq::Error::Status(429, _) => format!("{service}: te veel verzoeken, probeer het over een paar minuten opnieuw"),
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = body["error"]["message"].as_str().or(body["message"].as_str()).or(body["error_description"].as_str()).unwrap_or("");
            format!("{service} gaf foutcode {code}{}", if msg.is_empty() { String::new() } else { format!(": {msg}") })
        }
        ureq::Error::Transport(_) => format!("{service} is niet bereikbaar"),
    }
}

// --- Webhooks (Zapier, Make, n8n) ---

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Webhook {
    pub slot: i64,
    pub name: String,
    /// Alleen het domein (het volledige adres is geheim en staat in de keyring).
    pub host: String,
    pub created_at: String,
}

pub fn webhook_secret(slot: i64) -> String {
    format!("webhook_url_{slot}")
}

pub fn webhooks(conn: &Connection) -> Result<Vec<Webhook>, String> {
    let mut stmt = conn.prepare("SELECT slot, name, host, created_at FROM app_webhooks ORDER BY slot").map_err(err)?;
    let rows = stmt.query_map([], |r| Ok(Webhook { slot: r.get(0)?, name: r.get(1)?, host: r.get(2)?, created_at: r.get(3)? })).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Controleert een webhook-adres: HTTPS, behalve HTTP naar de exacte loopback-host.
/// Nooit een prefixmatch op localhost: localhost.attacker.tld is niet lokaal.
pub fn check_webhook_url(url: &str) -> Result<String, String> {
    let u = url.trim();
    let (scheme, rest) = u.split_once("://").ok_or("Een webhook-adres begint met https:// (alleen lokaal n8n mag http://)")?;
    if scheme != "https" && scheme != "http" {
        return Err("Een webhook-adres begint met https:// (alleen lokaal n8n mag http://)".into());
    }
    // Backslashes, credentials en ontbrekende/ongeldige poorten voorkomen URL-parser ambiguïteit.
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') || u.len() > 1000
        || u.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err("Dit is geen geldig webhook-adres".into());
    }
    // Alleen gewone DNS-hosts, localhost en 127.0.0.1; geen IPv6-literals of alternatieve IP-notatie.
    let (host, port) = authority.split_once(':').unwrap_or((authority, ""));
    if !host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        || host.is_empty() || host.starts_with('-') || host.ends_with('-') || host.ends_with('.')
        || host.contains("..") || authority.matches(':').count() > 1
        || (authority.contains(':') && (port.parse::<u16>().ok().filter(|p| *p > 0)).is_none())
    {
        return Err("Dit is geen geldig webhook-adres".into());
    }
    // Blokkeer directe IP-literals naar interne netwerken, ook over HTTPS.
    // DNS-resolutie en rebinding vereisen daarnaast bescherming op verbindingsniveau.
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        if ip != std::net::Ipv4Addr::LOCALHOST {
            return Err("Webhook-adressen met directe IP-adressen zijn niet toegestaan".into());
        }
        if scheme != "http" {
            return Err("Loopback-webhooks gebruiken http://127.0.0.1".into());
        }
    }
    if scheme == "http" && host != "localhost" && host != "127.0.0.1" {
        return Err("Onversleutelde webhooks mogen alleen naar localhost of 127.0.0.1".into());
    }
    Ok(host.to_string())
}

/// Een webhook bewaren (adres in de keyring, naam en domein in de database).
pub fn set_webhook(conn: &Connection, paths: &Paths, slot: i64, name: &str, url: &str, store: &dyn Fn(&str, &str) -> Result<(), String>) -> Result<Webhook, String> {
    set_webhook_with(conn, paths, slot, name, url, store, &crate::secrets::get, &crate::secrets::delete)
}

// Write all SQLite rows before replacing a keyring value. If storing or committing
// fails, restore the previous URL so an existing webhook remains usable.
#[allow(clippy::too_many_arguments)]
pub(crate) fn set_webhook_with(
    conn: &Connection,
    paths: &Paths,
    slot: i64,
    name: &str,
    url: &str,
    store: &dyn Fn(&str, &str) -> Result<(), String>,
    load: &dyn Fn(&str) -> Result<Option<String>, String>,
    remove: &dyn Fn(&str) -> Result<(), String>,
) -> Result<Webhook, String> {
    if !(1..=WEBHOOK_SLOTS).contains(&slot) {
        return Err(format!("Kies plek 1 tot {WEBHOOK_SLOTS}"));
    }
    let name = one_line(name, "Naam", 60)?;
    let host = check_webhook_url(url)?;
    let secret = webhook_secret(slot);
    let previous = load(&secret)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO app_webhooks (slot, name, host, created_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(slot) DO UPDATE SET name = ?2, host = ?3, created_at = ?4",
        params![slot, name, host, now()],
    )
    .map_err(err)?;
    let new_account = account(&tx, "webhook")?.is_none();
    if new_account {
        tx.execute(
            "INSERT INTO app_accounts (app, account, detail, connected_at) VALUES ('webhook', 'webhooks', '', ?1)",
            [now()],
        )
        .map_err(err)?;
    }

    let restore = || match previous.as_deref() {
        Some(old) => store(&secret, old),
        None => remove(&secret),
    };
    if let Err(e) = store(&secret, url.trim()) {
        return Err(match restore() {
            Ok(()) => e,
            Err(recovery) => format!("{e}; herstel van eerder webhook-adres mislukt: {recovery}"),
        });
    }
    if let Err(e) = tx.commit() {
        return Err(match restore() {
            Ok(()) => err(e),
            Err(recovery) => format!("Webhook-database niet opgeslagen: {}; herstel van eerder adres mislukt: {recovery}", err(e)),
        });
    }
    if new_account {
        append_log(paths, "gebruiker", "App gekoppeld", &format!("{}: webhooks", app_name("webhook")))?;
    } else {
        append_log(paths, "gebruiker", "Webhook bewaard", &format!("{name} ({host})"))?;
    }
    webhooks(conn)?.into_iter().find(|w| w.slot == slot).ok_or_else(|| "Webhook niet gevonden".into())
}

pub fn delete_webhook(conn: &Connection, paths: &Paths, slot: i64) -> Result<(), String> {
    delete_webhook_with(conn, paths, slot, || crate::secrets::delete(&webhook_secret(slot)))
}

// Commit the database change before touching the OS keyring. A failed SQL delete
// must never erase the only saved URL for a webhook that is still active.
fn delete_webhook_with(
    conn: &Connection,
    paths: &Paths,
    slot: i64,
    delete_secret: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM app_webhooks WHERE slot = ?1", [slot]).map_err(err)?;
    let remaining: i64 = tx.query_row("SELECT COUNT(*) FROM app_webhooks", [], |r| r.get(0)).map_err(err)?;
    if remaining == 0 {
        tx.execute("DELETE FROM app_accounts WHERE app = 'webhook'", []).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    // Do not silently claim that credentials were removed if the keyring fails.
    // De webhook is wel uit de database: dat moet altijd in het actielogboek staan.
    if let Err(e) = delete_secret() {
        append_log(paths, "gebruiker", "Webhook verwijderd (keyring onvolledig)", &format!("plek {slot}"))?;
        return Err(format!("Webhook uit ARNET verwijderd, maar het adres kon niet uit de keyring worden gewist: {e}"));
    }
    append_log(paths, "gebruiker", "Webhook verwijderd", &format!("plek {slot}"))
}

/// Voorstel: gegevens naar een webhook sturen (Zapier, Make of n8n doet er daarna iets mee).
pub fn propose_webhook(conn: &Connection, paths: &Paths, agent_id: &str, slot: i64, message: &str, data: &Value) -> Result<Action, String> {
    let hook = webhooks(conn)?.into_iter().find(|w| w.slot == slot).ok_or("Deze webhook bestaat niet (meer)")?;
    let message = message.trim();
    if message.is_empty() || message.chars().count() > 5_000 {
        return Err("Bericht: 1 tot 5.000 tekens".into());
    }
    if data.to_string().len() > 50_000 {
        return Err("Te veel gegevens (max. 50 KB)".into());
    }
    let payload = json!({ "slot": slot, "bericht": message, "gegevens": data });
    let title = format!("Naar {} sturen", hook.name);
    let detail = format!("Webhook \"{}\" ({}): {}", hook.name, hook.host, message.chars().take(200).collect::<String>());
    propose(conn, paths, agent_id, "webhook", "webhook", &title, &detail, &payload, None)
}

/// Stuurt naar het webhook-adres uit de keyring.
pub struct WebhookClient {
    pub url: Box<dyn Fn(i64) -> Result<String, String>>,
}

impl Performer for WebhookClient {
    fn perform(&self, kind: &str, p: &Value) -> Result<String, String> {
        if kind != "webhook" {
            return Err(format!("Onbekende webhook-actie: {kind}"));
        }
        let slot = p["slot"].as_i64().unwrap_or(0);
        let url = (self.url)(slot)?;
        check_webhook_url(&url)?;
        let body = json!({ "bron": "ARNET", "bericht": p["bericht"], "gegevens": p["gegevens"], "verstuurd_op": now() });
        // Een externe webhook mag geen redirect volgen naar een interne dienst.
        let agent = crate::http::webhook_agent(&url)?;
        let r = agent.post(&url).send_json(body).map_err(|e| http_error("De webhook", e))?;
        if !(200..300).contains(&r.status()) {
            return Err(format!("De webhook is niet bevestigd (HTTP {}); redirects worden niet gevolgd", r.status()));
        }
        Ok(format!("ontvangen (HTTP {})", r.status()))
    }
}

pub fn webhook_client() -> WebhookClient {
    WebhookClient { url: Box::new(|slot| crate::secrets::get(&webhook_secret(slot))?.ok_or_else(|| "Het webhook-adres staat niet (meer) in de keyring; bewaar het opnieuw".to_string())) }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::read_log;
    use crate::youtube::tests::server;

    pub fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    struct Fake(Result<String, String>);
    impl Performer for Fake {
        fn perform(&self, _: &str, _: &Value) -> Result<String, String> {
            self.0.clone()
        }
    }

    #[test]
    fn disconnect_sql_failure_preserves_credentials() {
        let (_d, paths, conn) = setup();
        conn.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('google', 'test', '', 'now')", []).unwrap();
        conn.execute_batch("CREATE TRIGGER reject_disconnect BEFORE DELETE ON app_accounts BEGIN SELECT RAISE(ABORT, 'teststoring'); END;").unwrap();
        let called = std::cell::Cell::new(0);
        let error = disconnect_with(&conn, &paths, "google", &["token1", "token2"], |_| {
            called.set(called.get() + 1);
            Ok(())
        }).unwrap_err();
        assert!(error.contains("teststoring"), "{error}");
        assert_eq!(called.get(), 0, "SQL-fout mag geen credentials wissen");
        assert!(account(&conn, "google").unwrap().is_some());
    }

    #[test]
    fn disconnect_keyring_failure_is_visible_and_other_keys_are_attempted() {
        let (_d, paths, conn) = setup();
        conn.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('google', 'test', '', 'now')", []).unwrap();
        let called = std::cell::RefCell::new(Vec::new());
        let error = disconnect_with(&conn, &paths, "google", &["token1", "token2"], |s| {
            called.borrow_mut().push(s.to_string());
            if s == "token1" { Err("keyring niet bereikbaar".into()) } else { Ok(()) }
        }).unwrap_err();
        assert!(error.contains("1 sleutel"), "{error}");
        assert_eq!(called.borrow().as_slice(), ["token1", "token2"]);
        assert!(account(&conn, "google").unwrap().is_none());
    }

    #[test]
    fn webhook_save_sql_failure_preserves_previous_url_and_rows() {
        let (_d, paths, conn) = setup();
        conn.execute("INSERT INTO app_webhooks(slot, name, host, created_at) VALUES(1, 'Oud', 'old.example', 'now')", []).unwrap();
        conn.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('webhook', 'webhooks', '', 'now')", []).unwrap();
        conn.execute_batch("CREATE TRIGGER reject_webhook_update BEFORE UPDATE ON app_webhooks BEGIN SELECT RAISE(ABORT, 'teststoring'); END;").unwrap();
        let stored = std::cell::RefCell::new(Some("https://old.example/hook".to_string()));
        let writes = std::cell::Cell::new(0);
        let save = |_: &str, value: &str| { writes.set(writes.get() + 1); *stored.borrow_mut() = Some(value.to_string()); Ok(()) };
        let load = |_: &str| Ok(stored.borrow().clone());
        let remove = |_: &str| { *stored.borrow_mut() = None; Ok(()) };
        let error = set_webhook_with(&conn, &paths, 1, "Nieuw", "https://new.example/hook", &save, &load, &remove).unwrap_err();
        assert!(error.contains("teststoring"), "{error}");
        assert_eq!(writes.get(), 0, "SQL-fout mag bestaande URL niet overschrijven");
        assert_eq!(stored.borrow().as_deref(), Some("https://old.example/hook"));
        assert_eq!(webhooks(&conn).unwrap()[0].host, "old.example");
    }

    #[test]
    fn webhook_save_account_failure_rolls_back_without_touching_keyring() {
        let (_d, paths, conn) = setup();
        conn.execute_batch("CREATE TRIGGER reject_webhook_account BEFORE INSERT ON app_accounts BEGIN SELECT RAISE(ABORT, 'teststoring'); END;").unwrap();
        let writes = std::cell::Cell::new(0);
        let save = |_: &str, _: &str| { writes.set(writes.get() + 1); Ok(()) };
        let load = |_: &str| Ok(None);
        let remove = |_: &str| Ok(());
        let error = set_webhook_with(&conn, &paths, 1, "Nieuw", "https://new.example/hook", &save, &load, &remove).unwrap_err();
        assert!(error.contains("teststoring"), "{error}");
        assert_eq!(writes.get(), 0);
        assert!(webhooks(&conn).unwrap().is_empty());
        assert!(account(&conn, "webhook").unwrap().is_none());
    }

    #[test]
    fn webhook_save_keyring_failure_rolls_back_database_and_restores_old_url() {
        let (_d, paths, conn) = setup();
        conn.execute("INSERT INTO app_webhooks(slot, name, host, created_at) VALUES(1, 'Oud', 'old.example', 'now')", []).unwrap();
        conn.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('webhook', 'webhooks', '', 'now')", []).unwrap();
        let stored = std::cell::RefCell::new(Some("https://old.example/hook".to_string()));
        let save = |_: &str, value: &str| {
            *stored.borrow_mut() = Some(value.to_string());
            if value == "https://new.example/hook" { Err("keyring teststoring".into()) } else { Ok(()) }
        };
        let load = |_: &str| Ok(stored.borrow().clone());
        let remove = |_: &str| { *stored.borrow_mut() = None; Ok(()) };
        let error = set_webhook_with(&conn, &paths, 1, "Nieuw", "https://new.example/hook", &save, &load, &remove).unwrap_err();
        assert!(error.contains("keyring teststoring"), "{error}");
        assert_eq!(stored.borrow().as_deref(), Some("https://old.example/hook"));
        assert_eq!(webhooks(&conn).unwrap()[0].host, "old.example");
    }

    #[test]
    fn webhook_delete_sql_failure_does_not_erase_saved_secret() {
        let (_d, paths, conn) = setup();
        conn.execute("INSERT INTO app_webhooks(slot, name, host, created_at) VALUES(1, 'Test', 'hooks.example', 'now')", []).unwrap();
        conn.execute_batch("CREATE TRIGGER reject_webhook_delete BEFORE DELETE ON app_webhooks BEGIN SELECT RAISE(ABORT, 'teststoring'); END;").unwrap();
        let called = std::cell::Cell::new(false);
        let error = delete_webhook_with(&conn, &paths, 1, || {
            called.set(true);
            Ok(())
        }).unwrap_err();
        assert!(error.contains("teststoring"));
        assert!(!called.get(), "databasefout mag de keyring niet wissen");
        assert_eq!(webhooks(&conn).unwrap().len(), 1);
    }

    #[test]
    fn webhook_delete_removes_db_then_keyring_and_reports_keyring_failure() {
        let (_d, paths, conn) = setup();
        conn.execute("INSERT INTO app_webhooks(slot, name, host, created_at) VALUES(1, 'Test', 'hooks.example', 'now')", []).unwrap();
        let error = delete_webhook_with(&conn, &paths, 1, || Err("keyring niet bereikbaar".into())).unwrap_err();
        assert!(error.contains("keyring"), "een achtergebleven sleutel mag niet stilzwijgend worden genegeerd");
        assert!(webhooks(&conn).unwrap().is_empty());
        let log = std::fs::read_to_string(paths.log_file()).unwrap();
        assert!(log.contains("Webhook verwijderd (keyring onvolledig)"),
            "verwijderen uit de database moet in het actielogboek staan, ook als de keyring faalt");

        // Dezelfde slot mag opnieuw worden opgeschoond nadat de keyring hersteld is.
        let called = std::cell::Cell::new(false);
        delete_webhook_with(&conn, &paths, 1, || {
            called.set(true);
            Ok(())
        }).unwrap();
        assert!(called.get());
    }

    #[test]
    fn controles() {
        assert!(email("jan@bakkerij.nl").is_ok());
        for bad in ["jan", "jan@nl", "a@b.nl\r\nBcc: x@y.nl", "a b@c.nl", "<a@b.nl>", "a@b.nl,c@d.nl"] {
            assert!(email(bad).is_err(), "{bad}");
        }
        assert!(one_line("Onderwerp\r\nBcc: x", "Onderwerp", 200).is_err());
        assert!(local_to_utc("2026-11-02T10:00").unwrap().ends_with('Z'));
        assert!(local_to_utc("2-11-2026 10:00").is_err());
        assert_eq!(check_webhook_url("https://hooks.zapier.com/hooks/catch/1/abc/").unwrap(), "hooks.zapier.com");
        assert_eq!(check_webhook_url("http://localhost:5678/webhook/x").unwrap(), "localhost");
        for bad in [
            "http://hooks.zapier.com/x", "https://user:pw@x.nl/h", "ftp://x", "https:// spatie",
            "http://localhost.evil.example/hook", "http://127.0.0.1.attacker.example/hook",
            "http://localhost@evil.example/hook", "http://localhost:abc/hook",
            "http://localhost:65536/hook", "http://localhost\\@evil.example/hook",
            "https://hooks.zapier.com:abc", "https://x.nl\\@evil.example",
        ] {
            assert!(check_webhook_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn voorstel_is_atomisch_ook_als_de_laatste_insert_mislukt() {
        let (_d, p, conn) = setup();
        conn.execute_batch(
            "CREATE TRIGGER reject_app_actions BEFORE INSERT ON app_actions BEGIN SELECT RAISE(ABORT, 'teststoring'); END;",
        ).unwrap();
        assert!(propose(&conn, &p, "assistent", "google", "mail_versturen", "Test", "details", &json!({"to":"x@y.nl"}), None).is_err());
        let task_count: i64 = conn.query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0)).unwrap();
        let approval_count: i64 = conn.query_row("SELECT COUNT(*) FROM approvals", [], |r| r.get(0)).unwrap();
        let action_count: i64 = conn.query_row("SELECT COUNT(*) FROM app_actions", [], |r| r.get(0)).unwrap();
        assert_eq!((task_count, approval_count, action_count), (0, 0, 0));
    }

    #[test]
    fn voorstel_goedkeuring_uitvoeren_en_nooit_dubbel() {
        let (_d, p, conn) = setup();
        let a = propose(&conn, &p, "assistent", "google", "mail_versturen", "Mail aan Jan", "aan jan@x.nl", &json!({"to": "jan@x.nl"}), None).unwrap();
        assert_eq!(a.status, "wacht_op_goedkeuring");
        let ap = approvals::get(&conn, a.approval_id).unwrap();
        assert_eq!(ap.status, approvals::WACHT, "acties wachten altijd op de gebruiker");
        // Nog niet goedgekeurd: niets uit te voeren.
        assert!(approvals::to_execute(&conn).unwrap().is_empty());
        approvals::decide(&conn, &p, a.approval_id, true, "gebruiker").unwrap();
        let ap = approvals::get(&conn, a.approval_id).unwrap();
        assert!(execute(&conn, &p, &ap, &|_| Ok(Box::new(Fake(Ok("id-1".into()))))).unwrap());
        let done = get_action(&conn, a.id).unwrap();
        assert_eq!((done.status.as_str(), done.result.as_deref()), ("gedaan", Some("id-1")));
        assert_eq!(tasks::get(&conn, a.task_id).unwrap().status, tasks::KLAAR);
        // Tweede keer: overgeslagen.
        assert!(execute(&conn, &p, &ap, &|_| panic!("niet nog een keer")).unwrap());
        assert!(read_log(&p, 10).unwrap().iter().any(|l| l.action == "Actie uitgevoerd"));
    }

    #[test]
    fn mislukt_onzeker_afgewezen_en_gepland() {
        let (_d, p, conn) = setup();
        let mk = |kind: &str, due: Option<&str>| propose(&conn, &p, "marketing", "meta", kind, "Post", "x", &json!({}), due).unwrap();
        let (fail, unsure, rejected) = (mk("facebook_post", None), mk("facebook_post", None), mk("facebook_post", None));
        let later = mk("facebook_post", Some("2999-01-01T00:00:00Z"));
        for a in [&fail, &unsure, &later] {
            approvals::decide(&conn, &p, a.approval_id, true, "gebruiker").unwrap();
        }
        approvals::decide(&conn, &p, rejected.approval_id, false, "gebruiker").unwrap();
        let run = |a: &Action, r: Result<String, String>| execute(&conn, &p, &approvals::get(&conn, a.approval_id).unwrap(), &move |_| Ok(Box::new(Fake(r.clone())))).unwrap();
        run(&fail, Err("Meta weigert: geen rechten".into()));
        run(&unsure, Err("Meta is niet bereikbaar".into()));
        assert!(!run(&later, Ok("x".into())), "gepland in de toekomst: nog niet");
        assert_eq!(get_action(&conn, fail.id).unwrap().status, "mislukt");
        assert_eq!(get_action(&conn, unsure.id).unwrap().status, "onzeker");
        assert_eq!(get_action(&conn, later.id).unwrap().status, "wacht_op_goedkeuring");
        assert_eq!(step(&conn, &p).unwrap(), 1);
        assert_eq!(get_action(&conn, rejected.id).unwrap().status, "afgewezen");
        assert_eq!(actions(&conn, 10).unwrap().len(), 4);
    }

    /// Acceptatie E (B93): herstart midden in een externe actie. De actie wordt nooit een tweede
    /// keer uitgevoerd en blijft niet eeuwig "bezig": na de grens heet ze eerlijk "onzeker".
    #[test]
    fn herstart_tijdens_uitvoering_wordt_onzeker_en_nooit_dubbel() {
        let (_d, p, conn) = setup();
        let a = propose(&conn, &p, "marketing", "meta", "facebook_post", "Post", "x", &json!({}), None).unwrap();
        approvals::decide(&conn, &p, a.approval_id, true, "gebruiker").unwrap();
        // Zo laat een crash het achter: goedkeuring als uitgevoerd gemarkeerd, actie op "bezig".
        approvals::mark_executed(&conn, a.approval_id).unwrap();
        conn.execute("UPDATE app_actions SET status = 'bezig', updated_at = '2020-01-01T00:00:00Z' WHERE id = ?1", [a.id]).unwrap();
        let calls = std::cell::Cell::new(0);
        let count = |_: &str| {
            calls.set(calls.get() + 1);
            Ok(Box::new(Fake(Ok("x".into()))) as Box<dyn Performer>)
        };
        // Na de herstart: de runtime krijgt deze goedkeuring niet meer aangeboden.
        assert!(approvals::to_execute(&conn).unwrap().iter().all(|x| x.id != a.approval_id));
        // En ook als iets hem tóch nog eens aanbiedt: niet opnieuw uitvoeren.
        assert!(execute(&conn, &p, &approvals::get(&conn, a.approval_id).unwrap(), &count).unwrap());
        assert_eq!(calls.get(), 0, "nooit een tweede keer bij de app");
        // Een verse "bezig" (net gestart) blijft staan; een oude wordt onzeker.
        let b = propose(&conn, &p, "marketing", "meta", "facebook_post", "Vers", "x", &json!({}), None).unwrap();
        conn.execute("UPDATE app_actions SET status = 'bezig', updated_at = ?1 WHERE id = ?2", params![now(), b.id]).unwrap();
        assert_eq!(step(&conn, &p).unwrap(), 1);
        let got = get_action(&conn, a.id).unwrap();
        assert_eq!(got.status, "onzeker");
        assert!(got.error.unwrap().contains("kijk in de app zelf"));
        assert_eq!(get_action(&conn, b.id).unwrap().status, "bezig");
        assert_eq!(tasks::get(&conn, a.task_id).unwrap().status, tasks::MISLUKT);
    }

    #[test]
    fn webhook_weigert_directe_interne_ip_adressen() {
        for url in [
            "https://127.0.0.1/hook",
            "https://10.0.0.1/hook",
            "https://192.168.1.10/hook",
            "https://169.254.169.254/latest/meta-data",
            "https://8.8.8.8/hook",
        ] {
            assert!(check_webhook_url(url).is_err(), "{url}");
        }
        assert!(check_webhook_url("http://127.0.0.1:5678/hook").is_ok());
        assert!(check_webhook_url("https://hooks.zapier.com/hook").is_ok());
    }

    #[test]
    fn webhook_bewaren_voorstellen_en_versturen() {
        let (_d, p, conn) = setup();
        let stored = std::cell::RefCell::new(Vec::new());
        let store = |k: &str, v: &str| {
            stored.borrow_mut().push((k.to_string(), v.to_string()));
            Ok(())
        };
        // Nagebootste keyring: de test mag de echte systeem-keyring niet nodig hebben.
        let (load, remove) = (|_: &str| Ok(None), |_: &str| Ok(()));
        assert!(set_webhook_with(&conn, &p, 9, "x", "https://a.nl", &store, &load, &remove).is_err());
        let w = set_webhook_with(&conn, &p, 1, "Zapier: Google Sheets", "https://hooks.zapier.com/hooks/catch/1/geheim/", &store, &load, &remove).unwrap();
        assert_eq!((w.host.as_str(), stored.borrow()[0].0.as_str()), ("hooks.zapier.com", "webhook_url_1"));
        assert!(account(&conn, "webhook").unwrap().is_some());
        let a = propose_webhook(&conn, &p, "assistent", 1, "Nieuwe bestelling", &json!({"order": 12})).unwrap();
        assert!(!a.payload.to_string().contains("geheim"), "het adres staat niet in de database");
        let (url, seen) = server(vec![("200 OK", vec![], "{}".into())]);
        let client = WebhookClient { url: Box::new(move |slot| Ok(format!("{url}/hook/{slot}"))) };
        assert_eq!(client.perform("webhook", &a.payload).unwrap(), "ontvangen (HTTP 200)");
        let req = &seen.lock().unwrap()[0];
        assert!(req.1 == "/hook/1" && req.2.contains("\"bron\":\"ARNET\"") && req.2.contains("\"order\":12"), "{req:?}");
        delete_webhook_with(&conn, &p, 1, || Ok(())).unwrap();
        assert!(account(&conn, "webhook").unwrap().is_none());
        assert!(propose_webhook(&conn, &p, "assistent", 1, "x", &json!({})).is_err());
    }

    #[test]
    fn b250_execute_stopt_bij_noodstop_zonder_uitvoering() {
        let (_d, p, conn) = setup();
        let a = propose(&conn, &p, "marketing", "meta", "facebook_post", "Post", "tekst", &json!({}), None).unwrap();
        let ap = approvals::decide(&conn, &p, a.approval_id, true, "gebruiker").unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = called.clone();
        let ran = execute(&conn, &p, &ap, &move |_| {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            Err("mag niet aangeroepen worden".into())
        })
        .unwrap();
        assert!(!ran);
        assert!(!called.load(std::sync::atomic::Ordering::SeqCst), "externe uitvoerder mag nooit draaien bij noodstop");
        assert_eq!(get_action(&conn, a.id).unwrap().status, "wacht_op_goedkeuring");
        assert!(approvals::get(&conn, ap.id).unwrap().executed_at.is_none());
    }
}

