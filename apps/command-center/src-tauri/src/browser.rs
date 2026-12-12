//! ARNET Browser (B72): webpagina's in eigen vensters van de systeem-WebView (Edge WebView2 op
//! Windows, WebKit op macOS en Linux). De regels (adressen, bladwijzers, geschiedenis, werkruimtes,
//! agent en pagina) staan in de kern (arnet-core/browser.rs).
//!
//! Veiligheid:
//! - Websites krijgen **geen** toegang tot ARNET-opdrachten: de rechten (capabilities) gelden alleen
//!   voor het hoofdvenster "main"; browservensters heten "web-<n>".
//! - Navigeren alleen naar http(s) (en about:blank); andere soorten adressen worden geblokkeerd.
//! - Een profiel per map op Windows en Linux; privévensters bewaren niets (geen geschiedenis, geen
//!   cookies na sluiten). Op macOS delen gewone vensters één profiel (beperking van het systeem).
//! - Downloads gaan naar Downloads/ARNET, staan in het logboek en met voortgang in Activiteit.
//! - Links die een nieuw venster willen (target="_blank", window.open) openen in ARNET zelf.
//!
//! Ingebouwd op het Dashboard (B72, ontwerp founder): tabbladen als "child webviews" in het
//! hoofdvenster ("embed-<n>"), op de plek die de interface doorgeeft. Alleen het actieve tabblad is
//! zichtbaar. Ook daar geldt: een website kan geen ARNET-opdrachten aanroepen (echt getest).

use super::{blocking, paths};
use arnet_core::ai::Endpoints;
use arnet_core::browser::{self, Bookmark, PageAnswer, Visit, Workspace};
use arnet_core::store::Paths;
use arnet_core::{db, store};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Clone, Serialize)]
pub struct Tab {
    label: String,
    url: String,
    title: String,
    private: bool,
    profile: String,
    /// De pagina laadt nog: `url` is dan nog het gevraagde adres, niet waar de site uitkomt
    /// (bijv. een doorverwijzing naar de inlogpagina). ARIA wacht hierop voor "gelukt".
    loading: bool,
    /// Er is ooit een echte webpagina (http/https) geladen in dit venster.
    #[serde(skip)]
    had_page: bool,
    /// Venster dat alleen voor een download openging (bijv. een downloadknop met target="_blank"):
    /// verborgen tijdens de download en daarna gesloten, zodat er geen leeg wit venster blijft staan.
    #[serde(skip)]
    alleen_download: bool,
}

fn tabs() -> &'static Mutex<BTreeMap<String, Tab>> {
    static T: OnceLock<Mutex<BTreeMap<String, Tab>>> = OnceLock::new();
    T.get_or_init(|| Mutex::new(BTreeMap::new()))
}

static NEXT: AtomicU32 = AtomicU32::new(1);

fn profile_name(p: &str) -> String {
    let p: String = p.trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(30).collect();
    if p.is_empty() {
        "standaard".into()
    } else {
        p.to_lowercase()
    }
}

fn update(label: &str, f: impl FnOnce(&mut Tab)) {
    if let Ok(mut t) = tabs().lock() {
        if let Some(tab) = t.get_mut(label) {
            f(tab);
        }
    }
}

fn open_window(app: &AppHandle, url: &str, private: bool, profile: &str) -> Result<Tab, String> {
    let url = browser::check_url(url)?;
    let parsed: tauri::Url = url.parse().map_err(|_| "Dit is geen geldig webadres".to_string())?;
    let label = format!("web-{}", NEXT.fetch_add(1, Ordering::SeqCst));
    let profile = if private { "privé".to_string() } else { profile_name(profile) };
    let p = paths()?;
    let mut b = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed))
        .title(format!("ARNET Browser — {}", browser::host(&url)))
        .inner_size(1200.0, 820.0)
        .on_navigation(|u| matches!(u.scheme(), "http" | "https") || u.as_str() == "about:blank")
        .on_new_window({
            // Links met target="_blank" of window.open (bijv. de downloadknop van Microsoft) deden niets:
            // zonder deze afhandeling gooit WebView2 ze stil weg. Nu: nieuw ARNET-venster met dezelfde regels.
            let app = app.clone();
            let profile = profile.clone();
            move |u, _features| {
                if matches!(u.scheme(), "http" | "https") {
                    let (app, profile, u) = (app.clone(), profile.clone(), u.to_string());
                    std::thread::spawn(move || {
                        let _ = open_window(&app, &u, private, &profile);
                    });
                }
                tauri::webview::NewWindowResponse::Deny
            }
        })
        .on_download({
            let p = p.clone();
            move |w, event| {
                let label = w.label().to_string();
                let app = w.app_handle().clone();
                let start_leeg = matches!(&event, tauri::webview::DownloadEvent::Requested { url, .. } if leeg_venster(&label, url.as_str()));
                let klaar = matches!(event, tauri::webview::DownloadEvent::Finished { .. });
                let door = on_download_event(&p, event);
                if start_leeg {
                    update(&label, |t| t.alleen_download = true);
                    std::thread::spawn(move || {
                        if let Some(win) = app.get_webview_window(&label) {
                            let _ = win.hide();
                        }
                    });
                } else if klaar && tabs().lock().map(|t| t.get(&label).is_some_and(|t| t.alleen_download)).unwrap_or(false) {
                    std::thread::spawn(move || {
                        if let Some(win) = app.get_webview_window(&label) {
                            let _ = win.close();
                        }
                    });
                }
                door
            }
        })
        .on_document_title_changed({
            let p = p.clone();
            move |w, title| {
                let label = w.label().to_string();
                let (mut url, mut private_tab) = (String::new(), true);
                update(&label, |t| {
                    t.title = title.clone();
                    url = t.url.clone();
                    private_tab = t.private;
                });
                if !private_tab {
                    if let Ok(conn) = db::open(&p) {
                        let _ = browser::record_visit(&conn, &url, &title);
                    }
                }
            }
        })
        .on_page_load({
            let p = p.clone();
            move |w, payload| {
                let label = w.label().to_string();
                if payload.event() != tauri::webview::PageLoadEvent::Finished {
                    update(&label, |t| t.loading = true);
                    return;
                }
                let url = payload.url().to_string();
                let mut private_tab = true;
                let mut title = String::new();
                let echte_pagina = url.starts_with("http://") || url.starts_with("https://");
                update(&label, |t| {
                    t.url = url.clone();
                    t.loading = false;
                    t.had_page |= echte_pagina;
                    title = t.title.clone();
                    private_tab = t.private;
                });
                if !private_tab {
                    if let Ok(conn) = db::open(&p) {
                        let _ = browser::record_visit(&conn, &url, &title);
                    }
                }
            }
        });
    if private {
        b = b.incognito(true);
    } else {
        #[cfg(not(target_os = "macos"))]
        {
            b = b.data_directory(p.data_dir.join("browser").join(&profile));
        }
    }
    let window = b.build().map_err(|e| format!("Het browservenster kon niet openen: {e}"))?;
    let tab = Tab { label: label.clone(), url: url.clone(), title: String::new(), private, profile, loading: true, had_page: false, alleen_download: false };
    tabs().lock().map_err(|e| e.to_string())?.insert(label.clone(), tab.clone());
    window.on_window_event(move |e| {
        if let tauri::WindowEvent::Destroyed = e {
            if let Ok(mut t) = tabs().lock() {
                t.remove(&label);
            }
        }
    });
    Ok(tab)
}

// --- Downloads (zichtbaar in Activiteit, rechts in het ARIA-gesprek) ---
//
// WebView2 meldt alleen "gestart" en "klaar". De voortgang lezen we van de schijf: hoe groot het bestand
// (of het tijdelijke .crdownload-bestand ernaast) al is. De totale grootte komt uit een HEAD-verzoek als de
// server die geeft; anders toont de interface alleen hoeveel er al binnen is.

#[derive(Clone, Serialize)]
pub struct Download {
    id: u32,
    url: String,
    name: String,
    path: String,
    received: u64,
    /// 0 = onbekend.
    total: u64,
    /// "bezig", "klaar" of "mislukt".
    state: String,
    started_at: String,
}

fn downloads() -> &'static Mutex<Vec<Download>> {
    static D: OnceLock<Mutex<Vec<Download>>> = OnceLock::new();
    D.get_or_init(|| Mutex::new(Vec::new()))
}

static NEXT_DOWNLOAD: AtomicU32 = AtomicU32::new(1);

fn update_download(id: u32, f: impl FnOnce(&mut Download)) {
    if let Ok(mut d) = downloads().lock() {
        if let Some(x) = d.iter_mut().find(|x| x.id == id) {
            f(x);
        }
    }
}

/// `naam.exe`, en als die al bestaat `naam (1).exe`, `naam (2).exe`, …
fn unique_path(dir: &std::path::Path, name: &std::ffi::OsStr) -> std::path::PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let p = std::path::Path::new(name);
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "download".into());
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (1..1000).map(|n| dir.join(format!("{stem} ({n}){ext}"))).find(|c| !c.exists()).unwrap_or(first)
}

/// Hoeveel er al op schijf staat: het doelbestand zelf of een tijdelijk bestand dat sinds de start groeit.
fn bytes_on_disk(dest: &std::path::Path, since: std::time::SystemTime) -> u64 {
    let own = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    let temp = dest
        .parent()
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".crdownload") || n.ends_with(".partial") || n.ends_with(".tmp") || n.starts_with("unconfirmed")
        })
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.modified().map(|t| t >= since).unwrap_or(false))
        .map(|m| m.len())
        .max()
        .unwrap_or(0);
    own.max(temp)
}

fn content_length(url: &str) -> u64 {
    ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .head(url)
        .call()
        .ok()
        .and_then(|r| r.header("Content-Length").and_then(|v| v.parse().ok()))
        .unwrap_or(0)
}

fn watch_download(id: u32, url: String, dest: std::path::PathBuf) {
    std::thread::spawn(move || {
        let since = std::time::SystemTime::now() - std::time::Duration::from_secs(2);
        let total = content_length(&url);
        if total > 0 {
            update_download(id, |d| d.total = total);
        }
        // Hooguit 12 uur volgen; stopt zodra WebView2 "klaar" of "mislukt" meldt.
        for _ in 0..(12 * 3600 * 2) {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let mut running = false;
            let got = bytes_on_disk(&dest, since);
            update_download(id, |d| {
                running = d.state == "bezig";
                if running && got > d.received {
                    d.received = got;
                }
            });
            if !running {
                break;
            }
        }
    });
}

/// Toont dit venster niets anders dan de download? Geen titel en geen echte pagina (of alleen het adres
/// van het bestand zelf). Een gewone pagina met een downloadknop blijft dus altijd open.
fn leeg_venster(label: &str, download_url: &str) -> bool {
    let Ok(t) = tabs().lock() else { return false };
    let Some(t) = t.get(label) else { return false };
    leeg(t.title.trim().is_empty(), t.had_page, &t.url, download_url)
}

fn leeg(geen_titel: bool, had_page: bool, url: &str, download_url: &str) -> bool {
    geen_titel && (!had_page || url == "about:blank" || url == download_url)
}

fn on_download_event(p: &Paths, event: tauri::webview::DownloadEvent<'_>) -> bool {
    match event {
        tauri::webview::DownloadEvent::Requested { url, destination } => {
            if let Some(dir) = browser::download_dir() {
                let _ = std::fs::create_dir_all(&dir);
                let name = destination.file_name().map(|n| n.to_owned()).unwrap_or_else(|| "download".into());
                *destination = unique_path(&dir, &name);
            }
            let id = NEXT_DOWNLOAD.fetch_add(1, Ordering::SeqCst);
            let d = Download {
                id,
                url: url.to_string(),
                name: destination.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "download".into()),
                path: destination.to_string_lossy().to_string(),
                received: 0,
                total: 0,
                state: "bezig".into(),
                started_at: store::now(),
            };
            if let Ok(mut list) = downloads().lock() {
                list.insert(0, d);
                list.truncate(30);
            }
            watch_download(id, url.to_string(), destination.clone());
            let _ = store::append_log(p, "gebruiker", "Download gestart (browser)", url.as_str());
        }
        tauri::webview::DownloadEvent::Finished { url, path, success } => {
            let url_s = url.to_string();
            let id = downloads().lock().ok().and_then(|l| l.iter().find(|d| d.url == url_s && d.state == "bezig").map(|d| d.id));
            if let Some(id) = id {
                update_download(id, |d| {
                    d.state = if success { "klaar" } else { "mislukt" }.into();
                    if let Some(path) = &path {
                        if !path.as_os_str().is_empty() {
                            d.path = path.to_string_lossy().to_string();
                            if let Some(n) = path.file_name() {
                                d.name = n.to_string_lossy().to_string();
                            }
                        }
                    }
                    if success {
                        let size = std::fs::metadata(&d.path).map(|m| m.len()).unwrap_or(d.received);
                        d.received = size;
                        if d.total == 0 || d.total < size {
                            d.total = size;
                        }
                    }
                });
            }
            let _ = store::append_log(p, "gebruiker", if success { "Download klaar (browser)" } else { "Download mislukt (browser)" }, url.as_str());
        }
        _ => {}
    }
    true
}

/// Downloads van de ARNET Browser in deze sessie van de app (nieuwste eerst).
#[tauri::command]
pub fn browser_downloads() -> Vec<Download> {
    downloads().lock().map(|d| d.clone()).unwrap_or_default()
}

/// Een klaar gedownload bestand openen, of de map waar het staat (`folder`).
#[tauri::command]
pub fn browser_download_open(id: u32, folder: bool) -> Result<(), String> {
    let d = downloads().lock().map_err(|e| e.to_string())?.iter().find(|d| d.id == id).cloned().ok_or("Deze download staat niet meer in de lijst")?;
    let path = std::path::PathBuf::from(&d.path);
    if folder {
        let dir = path.parent().map(|p| p.to_path_buf()).or_else(browser::download_dir).ok_or("Map niet gevonden")?;
        return crate::openen::open(dir).map_err(|e| format!("De map kon niet geopend worden: {e}"));
    }
    if d.state != "klaar" {
        return Err("De download is nog niet klaar".into());
    }
    if !path.exists() {
        return Err("Het bestand staat niet meer op die plek".into());
    }
    crate::openen::open(path).map_err(|e| format!("Het bestand kon niet geopend worden: {e}"))
}

/// Bij het starten met `--browser <adres>`.
pub fn open_from_start(app: &AppHandle, url: &str) -> Result<Tab, String> {
    open_window(app, &browser::check_url(url)?, false, "standaard")
}

fn engine() -> String {
    paths().and_then(|p| store::load_settings(&p)).map(|s| s.browser_engine).unwrap_or_else(|_| "duckduckgo".into())
}

/// Adres of zoekwoorden openen in een nieuw venster.
/// WebView2 kan vastlopen wanneer een nieuw venster vanuit een synchrone IPC-opdracht
/// wordt gemaakt. Houd de native constructie buiten de UI-thread (ook voor de fallback).
#[tauri::command]
pub async fn browser_open(app: AppHandle, input: String, private: bool, profile: String) -> Result<Tab, String> {
    blocking(move || {
        let url = browser::resolve_input(&input, &engine())?;
        open_window(&app, &url, private, &profile)
    })
    .await
}

/// Fallback voor websites die de systeem-WebView niet kan openen of inloggen.
#[tauri::command]
pub fn browser_external_open(input: String) -> Result<String, String> {
    let url = browser::resolve_input(&input, &engine())?;
    crate::openen::open(&url).map_err(|e| format!("De standaardbrowser kon niet geopend worden: {e}"))?;
    Ok(url)
}

#[tauri::command]
pub fn browser_tabs(app: AppHandle) -> Result<Vec<Tab>, String> {
    let mut t = tabs().lock().map_err(|e| e.to_string())?;
    t.retain(|label, _| app.get_webview_window(label).is_some());
    Ok(t.values().cloned().collect())
}

fn window(app: &AppHandle, label: &str) -> Result<tauri::WebviewWindow, String> {
    if !label.starts_with("web-") {
        return Err("Dit is geen browservenster".into());
    }
    app.get_webview_window(label).ok_or_else(|| "Dit venster is al gesloten".into())
}

/// Navigeren in een bestaand venster: adres of zoekwoorden; terug, vooruit, herladen.
#[tauri::command]
pub fn browser_go(app: AppHandle, label: String, input: String) -> Result<(), String> {
    let w = window(&app, &label)?;
    let url = browser::resolve_input(&input, &engine())?;
    let parsed = url.parse().map_err(|_| "Dit is geen geldig webadres".to_string())?;
    // Tot de nieuwe pagina geladen is, hoort de oude url niet als "aangekomen" te tellen.
    update(&label, |t| t.loading = true);
    w.navigate(parsed).map_err(|e| e.to_string())
}

const SCROLL_OMLAAG: &str = "window.scrollBy({top: Math.round(innerHeight * 0.8), behavior: 'smooth'})";
const SCROLL_OMHOOG: &str = "window.scrollBy({top: -Math.round(innerHeight * 0.8), behavior: 'smooth'})";

#[tauri::command]
pub fn browser_action(app: AppHandle, label: String, action: String) -> Result<(), String> {
    let w = window(&app, &label)?;
    match action.as_str() {
        "terug" => w.eval("history.back()").map_err(|e| e.to_string()),
        "vooruit" => w.eval("history.forward()").map_err(|e| e.to_string()),
        "herladen" => w.eval("location.reload()").map_err(|e| e.to_string()),
        // B480: ARIA scrolt in ARNET's eigen browser (vaste stap, geen vrije code).
        "omlaag" => w.eval(SCROLL_OMLAAG).map_err(|e| e.to_string()),
        "omhoog" => w.eval(SCROLL_OMHOOG).map_err(|e| e.to_string()),
        "voorgrond" => w.set_focus().map_err(|e| e.to_string()),
        "sluiten" => w.close().map_err(|e| e.to_string()),
        other => Err(format!("Onbekende actie: {other}")),
    }
}

#[tauri::command]
pub fn browser_bookmarks() -> Result<Vec<Bookmark>, String> {
    browser::bookmarks(&db::open(&paths()?)?)
}

#[tauri::command]
pub fn browser_add_bookmark(title: String, url: String) -> Result<Bookmark, String> {
    browser::add_bookmark(&db::open(&paths()?)?, &title, &url)
}

#[tauri::command]
pub fn browser_delete_bookmark(id: i64) -> Result<(), String> {
    browser::delete_bookmark(&db::open(&paths()?)?, id)
}

#[tauri::command]
pub fn browser_history(query: String) -> Result<Vec<Visit>, String> {
    browser::history(&db::open(&paths()?)?, &query, 100)
}

#[tauri::command]
pub fn browser_clear_history() -> Result<usize, String> {
    let p = paths()?;
    browser::clear_history(&db::open(&p)?, &p)
}

#[tauri::command]
pub fn browser_workspaces() -> Result<Vec<Workspace>, String> {
    browser::workspaces(&db::open(&paths()?)?)
}

#[tauri::command]
pub fn browser_save_workspace(name: String, urls: Vec<String>, agent_id: String) -> Result<Workspace, String> {
    let p = paths()?;
    browser::save_workspace(&db::open(&p)?, &p, &name, &urls, &agent_id)
}

#[tauri::command]
pub fn browser_delete_workspace(id: String) -> Result<(), String> {
    browser::delete_workspace(&db::open(&paths()?)?, &id)
}

/// Alle pagina's van een werkruimte openen.
#[tauri::command]
pub async fn browser_open_workspace(app: AppHandle, id: String) -> Result<Vec<Tab>, String> {
    blocking(move || {
        let w = browser::workspaces(&db::open(&paths()?)?)?.into_iter().find(|w| w.id == id).ok_or("Werkruimte niet gevonden")?;
        w.urls.iter().map(|u| open_window(&app, u, false, "standaard")).collect()
    })
    .await
}

#[tauri::command]
pub async fn browser_ask(agent_id: String, url: String, question: String) -> Result<PageAnswer, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || browser::ask_about_page(&db::open(&p)?, &p, &settings, &Endpoints::default(), &agent_id, &url, &question)).await
}

#[tauri::command]
pub async fn browser_assign(agent_id: String, url: String, instruction: String) -> Result<i64, String> {
    let p = paths()?;
    blocking(move || browser::assign_research(&db::open(&p)?, &p, &agent_id, &url, &instruction).map(|w| w.id)).await
}

// --- Ingebouwd in het hoofdvenster (Dashboard) ---
//
// Op Windows en macOS komt het tabblad als webweergave op een vaste plek in het hoofdvenster. Op Linux
// zet Tauri (onderdeel "unstable") zo'n webweergave in een stapel in plaats van op de plek: daar opent
// het tabblad in een eigen venster (gezien in de echte app op een virtueel scherm, 31-10).

/// Ingebouwd mogelijk op dit systeem?
pub const EMBED: bool = cfg!(not(target_os = "linux"));

#[tauri::command]
pub fn browser_embed_mode() -> &'static str {
    if EMBED {
        "ingebouwd"
    } else {
        "venster"
    }
}

#[derive(Clone, Copy, serde::Deserialize)]
pub struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn embeds() -> &'static Mutex<BTreeMap<String, Tab>> {
    static E: OnceLock<Mutex<BTreeMap<String, Tab>>> = OnceLock::new();
    E.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn update_embed(label: &str, f: impl FnOnce(&mut Tab)) {
    if let Ok(mut t) = embeds().lock() {
        if let Some(tab) = t.get_mut(label) {
            f(tab);
        }
    }
}

fn embed_view(app: &AppHandle, label: &str) -> Result<tauri::Webview, String> {
    if !label.starts_with("embed-") {
        return Err("Dit is geen ingebouwd tabblad".into());
    }
    app.get_webview(label).ok_or_else(|| "Dit tabblad is al gesloten".into())
}

fn place(view: &tauri::Webview, b: Bounds) -> Result<(), String> {
    view.set_position(tauri::LogicalPosition::new(b.x, b.y)).map_err(|e| e.to_string())?;
    view.set_size(tauri::LogicalSize::new(b.width.max(50.0), b.height.max(50.0))).map_err(|e| e.to_string())
}

/// Alleen `label` tonen (op `bounds`); alle andere ingebouwde tabbladen verbergen.
fn show_only(app: &AppHandle, label: Option<&str>, bounds: Option<Bounds>) -> Result<(), String> {
    let labels: Vec<String> = embeds().lock().map_err(|e| e.to_string())?.keys().cloned().collect();
    for l in labels {
        if let Some(v) = app.get_webview(&l) {
            if Some(l.as_str()) == label {
                if let Some(b) = bounds {
                    place(&v, b)?;
                }
                v.show().map_err(|e| e.to_string())?;
            } else {
                v.hide().map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

/// Nieuw ingebouwd tabblad op het Dashboard.
#[tauri::command]
pub async fn browser_embed_open(app: AppHandle, input: String, bounds: Bounds) -> Result<Tab, String> {
    blocking(move || open_embed(app, input, bounds)).await
}

fn open_embed(app: AppHandle, input: String, bounds: Bounds) -> Result<Tab, String> {
    let url = browser::resolve_input(&input, &engine())?;
    if !EMBED {
        return open_window(&app, &url, false, "standaard");
    }
    let parsed: tauri::Url = url.parse().map_err(|_| "Dit is geen geldig webadres".to_string())?;
    let window = app.get_window("main").ok_or("Het hoofdvenster is niet gevonden")?;
    let label = format!("embed-{}", NEXT.fetch_add(1, Ordering::SeqCst));
    let p = paths()?;
    #[allow(unused_mut)]
    let mut b = tauri::webview::WebviewBuilder::new(&label, WebviewUrl::External(parsed))
        .on_navigation(|u| matches!(u.scheme(), "http" | "https") || u.as_str() == "about:blank")
        .on_new_window({
            // Nieuw-venster-links (target="_blank", window.open) openen in hetzelfde tabblad. Is het een
            // download, dan blijft de pagina staan en start de download gewoon.
            let app = app.clone();
            let label = label.clone();
            move |u, _features| {
                if matches!(u.scheme(), "http" | "https") {
                    let (app, label) = (app.clone(), label.clone());
                    std::thread::spawn(move || {
                        if let Some(v) = app.get_webview(&label) {
                            let _ = v.navigate(u.clone());
                            update_embed(&label, |t| t.url = u.to_string());
                        }
                    });
                }
                tauri::webview::NewWindowResponse::Deny
            }
        })
        .on_download({
            let p = p.clone();
            move |_w, event| on_download_event(&p, event)
        })
        .on_document_title_changed({
            let p = p.clone();
            move |w, title| {
                let label = w.label().to_string();
                let mut url = String::new();
                update_embed(&label, |t| {
                    t.title = title.clone();
                    url = t.url.clone();
                });
                if let Ok(conn) = db::open(&p) {
                    let _ = browser::record_visit(&conn, &url, &title);
                }
            }
        })
        .on_page_load({
            let p = p.clone();
            move |w, payload| {
                if payload.event() != tauri::webview::PageLoadEvent::Finished {
                    return;
                }
                let url = payload.url().to_string();
                let label = w.label().to_string();
                let mut title = String::new();
                update_embed(&label, |t| {
                    t.url = url.clone();
                    title = t.title.clone();
                });
                if let Ok(conn) = db::open(&p) {
                    let _ = browser::record_visit(&conn, &url, &title);
                }
            }
        });
    #[cfg(not(target_os = "macos"))]
    {
        b = b.data_directory(p.data_dir.join("browser").join("standaard"));
    }
    window
        .add_child(b, tauri::LogicalPosition::new(bounds.x, bounds.y), tauri::LogicalSize::new(bounds.width.max(50.0), bounds.height.max(50.0)))
        .map_err(|e| format!("Het ingebouwde tabblad kon niet openen: {e}. Gebruik het pijltje voor een eigen venster."))?;
    let tab = Tab { label: label.clone(), url: url.clone(), title: browser::host(&url), private: false, profile: "standaard".into(), loading: false, had_page: true, alleen_download: false };
    embeds().lock().map_err(|e| e.to_string())?.insert(label.clone(), tab.clone());
    show_only(&app, Some(&label), Some(bounds))?;
    Ok(tab)
}

#[tauri::command]
pub fn browser_embed_tabs(app: AppHandle) -> Result<Vec<Tab>, String> {
    if !EMBED {
        return browser_tabs(app);
    }
    let mut t = embeds().lock().map_err(|e| e.to_string())?;
    t.retain(|label, _| app.get_webview(label).is_some());
    Ok(t.values().cloned().collect())
}

/// Tabblad tonen op deze plek (bij wisselen, scrollen of een ander venstergrootte); `label` leeg =
/// alles verbergen (bijv. als het blok uit beeld is of je naar een andere pagina gaat).
#[tauri::command]
pub fn browser_embed_show(app: AppHandle, label: String, bounds: Option<Bounds>) -> Result<(), String> {
    if !EMBED {
        // Eigen vensters: niets te verplaatsen (en geen focus stelen bij scrollen).
        return Ok(());
    }
    if label.is_empty() {
        return show_only(&app, None, None);
    }
    embed_view(&app, &label)?;
    show_only(&app, Some(&label), bounds)
}

#[tauri::command]
pub fn browser_embed_go(app: AppHandle, label: String, input: String) -> Result<(), String> {
    if !EMBED {
        return browser_go(app, label, input);
    }
    let v = embed_view(&app, &label)?;
    let url = browser::resolve_input(&input, &engine())?;
    v.navigate(url.parse().map_err(|_| "Dit is geen geldig webadres".to_string())?).map_err(|e| e.to_string())?;
    update_embed(&label, |t| t.url = url.clone());
    Ok(())
}

/// terug, vooruit, herladen, sluiten, of "venster": in een eigen venster verder (en hier sluiten).
#[tauri::command]
pub async fn browser_embed_action(app: AppHandle, label: String, action: String) -> Result<(), String> {
    blocking(move || embed_action(app, label, action)).await
}

fn embed_action(app: AppHandle, label: String, action: String) -> Result<(), String> {
    if !EMBED {
        let action = if action == "venster" { "voorgrond".to_string() } else { action };
        return browser_action(app, label, action);
    }
    let v = embed_view(&app, &label)?;
    let remove = || {
        if let Ok(mut t) = embeds().lock() {
            t.remove(&label);
        }
    };
    match action.as_str() {
        "terug" => v.eval("history.back()").map_err(|e| e.to_string()),
        "vooruit" => v.eval("history.forward()").map_err(|e| e.to_string()),
        "herladen" => v.eval("location.reload()").map_err(|e| e.to_string()),
        "omlaag" => v.eval(SCROLL_OMLAAG).map_err(|e| e.to_string()),
        "omhoog" => v.eval(SCROLL_OMHOOG).map_err(|e| e.to_string()),
        "sluiten" => {
            remove();
            v.close().map_err(|e| e.to_string())
        }
        "venster" => {
            let url = v.url().map_err(|e| e.to_string())?.to_string();
            open_window(&app, &url, false, "standaard")?;
            remove();
            v.close().map_err(|e| e.to_string())
        }
        other => Err(format!("Onbekende actie: {other}")),
    }
}

#[cfg(test)]
mod leeg_venster_tests {
    use super::leeg;

    #[test]
    fn alleen_een_leeg_downloadvenster_gaat_dicht() {
        let f = "https://download.visualstudio.microsoft.com/x/vs_BuildTools.exe";
        // Downloadknop met target="_blank": nieuw venster zonder pagina of titel.
        assert!(leeg(true, false, "https://aka.ms/vs/17/release/vs_BuildTools.exe", f));
        assert!(leeg(true, true, "about:blank", f));
        assert!(leeg(true, true, f, f));
        // Gewone pagina met een downloadknop: blijft open.
        assert!(!leeg(false, true, "https://visualstudio.microsoft.com/visual-cpp-build-tools/", f));
        assert!(!leeg(true, true, "https://example.com/pagina-zonder-titel", f));
    }
}

#[cfg(test)]
mod security_capability_tests {
    #[test]
    fn alleen_eigen_hoofdwebview_heeft_tauri_capability() {
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        assert_eq!(capability["webviews"], serde_json::json!(["main"]));
        assert!(capability.get("windows").is_none(), "Window-wide permissions geven ook externe child-WebViews toegang");
        assert!(capability.get("remote").is_none(), "Externe websites mogen geen ARNET IPC-rechten krijgen");
    }
}
