//! Tauri-commando's voor bronnen zoeken (K7). Alleen doorgeven aan de kern (arnet-core/onderzoek.rs).

use super::{blocking, paths};
use arnet_core::ai::Endpoints;
use arnet_core::edutools::{self, Made};
use arnet_core::onderzoek::{self, Answer, Card, SearchResult, Source};
use arnet_core::{db, store};

fn lessons() -> Result<std::path::PathBuf, String> {
    let base = edutools::lessons_dir().ok_or("Persoonlijke map niet gevonden")?;
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    Ok(base)
}

#[tauri::command]
pub async fn research_search(query: String, origins: Vec<String>) -> Result<SearchResult, String> {
    let p = paths()?;
    blocking(move || onderzoek::search(&p, &Endpoints::default(), &query, &origins)).await
}

#[tauri::command]
pub async fn research_answer(question: String, sources: Vec<Source>) -> Result<Answer, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || onderzoek::answer(&db::open(&p)?, &p, &settings, &Endpoints::default(), &question, &sources)).await
}

#[tauri::command]
pub async fn research_cards(text: String) -> Result<Vec<Card>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || onderzoek::make_cards(&db::open(&p)?, &settings, &Endpoints::default(), &text)).await
}

#[tauri::command]
pub async fn research_save_bibtex(sources: Vec<Source>) -> Result<Made, String> {
    let p = paths()?;
    blocking(move || onderzoek::save_bibtex(&p, &lessons()?, &sources)).await
}

#[tauri::command]
pub async fn research_save_anki(cards: Vec<Card>) -> Result<Made, String> {
    let p = paths()?;
    blocking(move || onderzoek::save_anki(&p, &lessons()?, &cards)).await
}
