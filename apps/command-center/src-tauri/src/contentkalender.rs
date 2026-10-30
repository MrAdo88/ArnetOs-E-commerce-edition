//! Tauri-commando's voor de contentkalender (B69). Alleen doorgeven aan de kern (arnet-core/contentkalender.rs).

use super::{blocking, paths};
use arnet_core::ai::Endpoints;
use arnet_core::contentkalender::{self as kalender, Post};
use arnet_core::db;
use arnet_core::store;

#[tauri::command]
pub async fn content_make(date: String, topic: String, audience: String, channels: Vec<String>) -> Result<Vec<Post>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || kalender::make_week(&db::open(&p)?, &p, &settings, &Endpoints::default(), &date, &topic, &audience, &channels)).await
}

#[tauri::command]
pub async fn content_week(date: String) -> Result<Vec<Post>, String> {
    let p = paths()?;
    blocking(move || kalender::list(&db::open(&p)?, &kalender::week_of(&date)?)).await
}

#[tauri::command]
pub async fn content_weeks() -> Result<Vec<String>, String> {
    let p = paths()?;
    blocking(move || kalender::weeks(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn content_update(id: i64, text: String, hashtags: Vec<String>) -> Result<Post, String> {
    let p = paths()?;
    blocking(move || kalender::update(&db::open(&p)?, id, &text, &hashtags)).await
}

#[tauri::command]
pub async fn content_status(id: i64, status: String) -> Result<Post, String> {
    let p = paths()?;
    blocking(move || kalender::set_status(&db::open(&p)?, &p, id, &status)).await
}

#[tauri::command]
pub async fn content_delete_week(week: String) -> Result<usize, String> {
    let p = paths()?;
    blocking(move || kalender::delete_week(&db::open(&p)?, &p, &week)).await
}
