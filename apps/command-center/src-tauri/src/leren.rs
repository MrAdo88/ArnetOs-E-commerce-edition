//! Tauri-commando's van de Learning Studio (B68). Alleen doorgeven aan de kern (arnet-core/leren.rs).

use super::{blocking, paths};
use arnet_core::ai::Endpoints;
use arnet_core::db;
use arnet_core::leren::{self, Lesson, NewSource, Source, Status};
use arnet_core::store;
use arnet_core::verbetering::Improvement;
use serde::Serialize;

#[derive(Serialize)]
pub struct Choice {
    id: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
pub struct EmbedModelOption {
    id: &'static str,
    label: &'static str,
    approx_mb: u64,
}

#[derive(Serialize)]
pub struct LearnOverview {
    status: Status,
    sources: Vec<Source>,
    lessons: Vec<Lesson>,
    kinds: Vec<Choice>,
    scopes: Vec<Choice>,
    default_embed_model: &'static str,
    detected_embed_model: Option<String>,
    embed_models: Vec<EmbedModelOption>,
}

fn choices(list: &[(&'static str, &'static str)]) -> Vec<Choice> {
    list.iter().map(|(id, label)| Choice { id, label }).collect()
}

fn embed_model_options() -> Vec<EmbedModelOption> {
    arnet_core::semantisch::EMBED_MODELS
        .iter()
        .map(|(id, label, approx_mb)| EmbedModelOption { id, label, approx_mb: *approx_mb })
        .collect()
}

#[tauri::command]
pub async fn learn_overview() -> Result<LearnOverview, String> {
    blocking(|| {
        let p = paths()?;
        let c = db::open(&p)?;
        let detected_embed_model = store::load_settings(&p)
            .ok()
            .and_then(|s| arnet_core::semantisch::detect_ollama_embed_model(&s.ollama_url));
        Ok(LearnOverview {
            status: leren::status(&c)?,
            sources: leren::list(&c)?,
            lessons: leren::lessons(&c, None)?,
            kinds: choices(&leren::KINDS),
            scopes: choices(&leren::SCOPES),
            default_embed_model: leren::DEFAULT_EMBED_MODEL,
            detected_embed_model,
            embed_models: embed_model_options(),
        })
    })
    .await
}

/// Een bron inlezen en daarna, als er een vectormodel is, de nieuwe stukken van vectoren voorzien.
#[tauri::command]
pub async fn learn_add(source: NewSource) -> Result<Source, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        let s = leren::add_source(&c, &p, &source)?;
        let _ = leren::embed_pending(&c, &settings, 2_000);
        leren::get(&c, s.id)
    })
    .await
}

#[tauri::command]
pub async fn learn_analyze(id: i64) -> Result<Vec<Lesson>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || leren::analyze(&db::open(&p)?, &p, &settings, &Endpoints::default(), id)).await
}

#[tauri::command]
pub async fn learn_set_active(id: i64, active: bool) -> Result<Source, String> {
    let p = paths()?;
    blocking(move || leren::set_active(&db::open(&p)?, &p, id, active)).await
}

#[tauri::command]
pub async fn learn_delete(id: i64) -> Result<(), String> {
    let p = paths()?;
    blocking(move || leren::delete_source(&db::open(&p)?, &p, id)).await
}

#[tauri::command]
pub async fn learn_lesson(id: i64, approve: bool) -> Result<Lesson, String> {
    let p = paths()?;
    blocking(move || {
        let c = db::open(&p)?;
        if approve {
            leren::approve_lesson(&c, &p, id)
        } else {
            leren::reject_lesson(&c, &p, id)
        }
    })
    .await
}

#[tauri::command]
pub async fn learn_skill(id: i64) -> Result<Improvement, String> {
    let p = paths()?;
    blocking(move || leren::propose_skill(&db::open(&p)?, &p, id)).await
}

#[tauri::command]
pub async fn learn_set_enabled(on: bool) -> Result<Status, String> {
    let p = paths()?;
    blocking(move || {
        let c = db::open(&p)?;
        leren::set_enabled(&c, &p, on)?;
        leren::status(&c)
    })
    .await
}

/// Model voor zoeken op betekenis activeren of downloaden (alleen na een klik) en zowel bibliotheek als agent-geheugen bijwerken.
#[tauri::command]
pub async fn learn_embed_model(model: String) -> Result<Status, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        leren::pull_embed_model(&c, &p, &settings.ollama_url, &model)?;
        leren::embed_all_pending(&c, &settings, 20_000)?;
        leren::status(&c)
    })
    .await
}

#[tauri::command]
pub async fn learn_search(agent_id: String, query: String) -> Result<Vec<leren::Hit>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || leren::search(&db::open(&p)?, &settings, &agent_id, &query, 5)).await
}

#[tauri::command]
pub async fn learn_export(agent_id: String) -> Result<(String, String), String> {
    let p = paths()?;
    blocking(move || leren::export_dataset(&db::open(&p)?, &p, &agent_id)).await
}

#[tauri::command]
pub async fn learn_pick_file(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    blocking(move || {
        let d = app
            .dialog()
            .file()
            .set_title("Kies een bron om van te leren")
            .add_filter("Kennisbronnen", &["pdf", "docx", "txt", "md", "csv", "tsv", "xlsx", "mp3", "wav", "m4a", "ogg", "flac", "mp4", "mov", "mkv", "webm"]);
        Ok(d.blocking_pick_file().and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
    })
    .await
}
