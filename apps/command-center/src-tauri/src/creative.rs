//! Tauri-commando's van de Creative Studio (B65); voorvoegsel creative_ (studio_ is van de Design Edition). Alleen doorgeven aan de kern; de regels staan in
//! arnet-core (studio, studio_engine, studio_models, studio_video). Twee achtergronddraden voeren
//! de wachtrij uit: één voor maken/montage en één voor downloads.

use super::{blocking, conn, paths};
use arnet_core::db;
use arnet_core::store;
use arnet_core::studio::{self, Asset, GenParams, Job, Project, Scene};
use arnet_core::studio_engine::{self, EngineInfo, Hardware, Tier};
use arnet_core::studio_models::{self, ModelStatus};
use arnet_core::studio_video::{self, MontageParams};
use base64::Engine as _;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;

/// Hardware meten duurt een paar seconden; daarom bewaard tot "Opnieuw meten".
static HARDWARE: Mutex<Option<Hardware>> = Mutex::new(None);

fn hardware(refresh: bool) -> Result<Hardware, String> {
    let mut cache = HARDWARE.lock().map_err(|_| "Interne fout".to_string())?;
    if refresh || cache.is_none() {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        *cache = Some(studio_engine::detect(&studio_models::models_dir(&p, &settings)));
    }
    Ok(cache.clone().unwrap_or_default())
}

#[derive(Serialize)]
pub struct Choice {
    id: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
pub struct StudioOverview {
    hardware: Hardware,
    tier: Tier,
    /// Welke motorversie bij deze computer past (cuda12, vulkan, metal, cpu).
    variant: &'static str,
    engine: Option<EngineInfo>,
    engine_license: &'static str,
    models: Vec<ModelStatus>,
    models_dir: String,
    output_dir: String,
    styles: Vec<Choice>,
    camera: Vec<Choice>,
    motion: Vec<Choice>,
    montage: Vec<Choice>,
}

fn choices(list: &[(&'static str, &'static str, &'static str)]) -> Vec<Choice> {
    list.iter().map(|(id, label, _)| Choice { id, label }).collect()
}

#[tauri::command]
pub async fn creative_overview(refresh: bool) -> Result<StudioOverview, String> {
    blocking(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        let hw = hardware(refresh)?;
        let dir = studio_models::models_dir(&p, &settings);
        Ok(StudioOverview {
            tier: studio_engine::tier(&hw),
            variant: studio_engine::variant(&hw),
            engine: studio_engine::installed(&p),
            engine_license: studio_engine::ENGINE_LICENSE,
            models: studio_models::status(&dir, &hw),
            models_dir: dir.to_string_lossy().into_owned(),
            output_dir: studio::output_dir(&settings).to_string_lossy().into_owned(),
            styles: choices(&studio::STYLES),
            camera: choices(&studio::CAMERA),
            motion: choices(&studio::MOTION),
            montage: studio_video::ACTIONS.iter().map(|(id, label)| Choice { id, label }).collect(),
            hardware: hw,
        })
    })
    .await
}

/// De gebruiker drukt op "Motor installeren" of "Downloaden": pas dan begint er iets.
#[tauri::command]
pub fn creative_download(kind: String, model_id: String) -> Result<Job, String> {
    studio::request_download(&conn()?, &paths()?, &kind, &model_id)
}

#[tauri::command]
pub fn creative_model_remove(model_id: String) -> Result<u64, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    let m = studio_models::model(&model_id).ok_or("Onbekend model")?;
    let freed = studio_models::remove(&studio_models::models_dir(&p, &settings), m)?;
    store::append_log(&p, studio::USER, "Model verwijderd", &format!("{} ({})", m.name, studio::gb(freed)))?;
    Ok(freed)
}

#[tauri::command]
pub fn creative_create(kind: String, model_id: String, params: GenParams, project_id: Option<i64>, scene_id: Option<i64>) -> Result<Job, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    studio::create(&conn()?, &p, &settings, &kind, &model_id, &params, project_id, scene_id, studio::USER)
}

#[tauri::command]
pub fn creative_montage(params: MontageParams, project_id: Option<i64>) -> Result<Job, String> {
    studio_video::create(&conn()?, &paths()?, &params, project_id)
}

#[tauri::command]
pub fn creative_jobs(limit: usize) -> Result<Vec<Job>, String> {
    studio::list(&conn()?, limit.min(500))
}

#[tauri::command]
pub fn creative_cancel(id: i64) -> Result<Job, String> {
    studio::cancel(&conn()?, &paths()?, id)
}

#[tauri::command]
pub fn creative_assets(limit: usize) -> Result<Vec<Asset>, String> {
    studio::assets(&conn()?, limit.min(1000))
}

/// Voorbeeld als data-URL; alleen voor bestanden die de Studio zelf maakte.
#[tauri::command]
pub async fn creative_preview(path: String) -> Result<String, String> {
    blocking(move || {
        if !studio::is_own_output(&conn()?, &path)? {
            return Err("Alleen bestanden uit de Studio".into());
        }
        let mime = match path.rsplit('.').next().map(|e| e.to_ascii_lowercase()).as_deref() {
            Some("png") => "image/png",
            Some("webm") => "video/webm",
            Some("mp4") => "video/mp4",
            _ => return Err("Geen voorbeeld voor dit soort bestand".into()),
        };
        let size = std::fs::metadata(&path).map_err(|_| "Bestand niet (meer) gevonden".to_string())?.len();
        if size > 80 * 1024 * 1024 {
            return Err("Te groot voor een voorbeeld; open het bestand".into());
        }
        let data = std::fs::read(&path).map_err(|e| e.to_string())?;
        Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(data)))
    })
    .await
}

#[tauri::command]
pub fn creative_open(path: String) -> Result<(), String> {
    if !studio::is_own_output(&conn()?, &path)? {
        return Err("Alleen bestanden uit de Studio".into());
    }
    crate::openen::open(&path).map_err(|_| "Geen programma gevonden om dit te openen".to_string())
}

#[tauri::command]
pub fn creative_open_folder() -> Result<(), String> {
    let settings = store::load_settings(&paths()?)?;
    let dir = studio::output_dir(&settings);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::openen::open(&dir).map_err(|_| "Map kon niet geopend worden".to_string())
}

#[tauri::command]
pub fn creative_projects() -> Result<Vec<Project>, String> {
    studio::projects(&conn()?)
}

#[tauri::command]
pub fn creative_project_create(name: String, brief: String) -> Result<Project, String> {
    studio::project_create(&conn()?, &paths()?, &name, &brief, studio::USER)
}

#[tauri::command]
pub fn creative_project_delete(id: i64) -> Result<(), String> {
    studio::project_delete(&conn()?, &paths()?, id)
}

#[tauri::command]
pub fn creative_scenes(project_id: i64) -> Result<Vec<Scene>, String> {
    studio::scenes(&conn()?, project_id)
}

#[tauri::command]
pub fn creative_scenes_save(project_id: i64, scenes: Vec<Scene>) -> Result<Vec<Scene>, String> {
    studio::scenes_save(&conn()?, &paths()?, project_id, &scenes, studio::USER)
}

/// Creative Director (B65): storyboard voorstellen met de AI van de agent (er wordt niets gemaakt).
#[tauri::command]
pub async fn creative_storyboard(project_id: i64, script: String) -> Result<Vec<Scene>, String> {
    blocking(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        arnet_core::creative::storyboard(&db::open(&p)?, &p, &settings, &arnet_core::ai::Endpoints::default(), project_id, &script)
    })
    .await
}

#[tauri::command]
pub async fn creative_improve_prompt(text: String) -> Result<String, String> {
    blocking(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        arnet_core::creative::improve_prompt(&db::open(&p)?, &settings, &arnet_core::ai::Endpoints::default(), &text)
    })
    .await
}

#[tauri::command]
pub async fn creative_publication(about: String) -> Result<serde_json::Value, String> {
    blocking(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        arnet_core::creative::publication(&db::open(&p)?, &settings, &arnet_core::ai::Endpoints::default(), &about)
    })
    .await
}

/// Bestand kiezen: een afbeelding (invoer, masker) of eigen muziek.
#[tauri::command]
pub async fn creative_pick_file(app: tauri::AppHandle, kind: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    blocking(move || {
        let d = app.dialog().file();
        let d = if kind == "muziek" {
            d.set_title("Kies muziek").add_filter("Audio", &["mp3", "wav", "m4a", "aac", "ogg"])
        } else {
            d.set_title("Kies een afbeelding").add_filter("Afbeelding", &["png", "jpg", "jpeg", "webp"])
        };
        Ok(d.blocking_pick_file().and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
    })
    .await
}

/// Achtergronddraden voor de wachtrij; starten bij het openen van de app.
pub fn start_workers() {
    let Ok(p) = paths() else { return };
    if let Ok(c) = db::open(&p) {
        let _ = studio::recover(&c);
    }
    for downloads in [false, true] {
        let p = p.clone();
        std::thread::spawn(move || loop {
            let worked = (|| -> Result<bool, String> {
                let c = db::open(&p)?;
                let settings = store::load_settings(&p)?;
                Ok(studio::work_once(&c, &p, &settings, downloads)?.is_some())
            })()
            .unwrap_or(false);
            if !worked {
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }
}
