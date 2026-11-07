//! ARIA-acties fase 1 (B102): doelen, mappen openen, adres van een officiële website en de
//! inlogcontrole. Alleen doorgeven aan de kern (aria_acties.rs); niets vrijs naar het systeem.

use super::paths;
use arnet_core::aria_acties::{self, Destination, Folder, PageState};
use arnet_core::store;
use serde::Serialize;

#[derive(Serialize)]
pub struct Targets {
    folders: Vec<Folder>,
    destinations: Vec<Destination>,
}

#[tauri::command]
pub fn aria_targets() -> Targets {
    Targets { folders: aria_acties::folders(), destinations: aria_acties::destinations() }
}

/// Een bekende map openen in het bestandsbeheer van het systeem.
#[tauri::command]
pub fn aria_open_folder(id: String) -> Result<String, String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    let dir = aria_acties::folder(&id)?;
    crate::openen::open(&dir).map_err(|e| format!("Je computer kon de map niet openen: {e}"))?;
    Ok(dir.to_string_lossy().to_string())
}

/// Het officiële adres (de app opent het daarna in de ARNET Browser).
#[tauri::command]
pub fn aria_destination(id: String, sub: Option<String>) -> Result<(String, String), String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    aria_acties::check(&p, &settings, "navigeren")?;
    aria_acties::destination_url(&id, sub.as_deref(), &settings)
}

#[tauri::command]
pub fn aria_page_state(url: String) -> PageState {
    aria_acties::page_state(&url)
}

/// Mag ARIA lezen via koppelingen (niveau 2)?
#[tauri::command]
pub fn aria_check(niveau: String) -> Result<(), String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, &niveau)
}

#[tauri::command]
pub fn aria_log(kind: String, target: String, outcome: String, detail: String) -> Result<(), String> {
    aria_acties::record(&paths()?, &kind, &target, &outcome, &detail)
}
