//! Tauri-commando's van de Growth Commander (fase 10.1–10.5). Alleen doorgeven aan de kern;
//! de regels staan in arnet-core (growth*, measure, ad_actions).

use super::{blocking, conn, paths};
use arnet_core::ai::Endpoints;
use arnet_core::db;
use arnet_core::ad_actions::{self, AdAction, StopLossHit};
use arnet_core::measure::{self, Overview as MeasureOverview};
use arnet_core::growth_auto::{self, Experiment, NewExperiment, TrendRadar};
use arnet_core::growth_channels::{self, PinterestAccount, TiktokAccount};
use arnet_core::growth_memory::{self, Lesson, Memory};
use arnet_core::pinterest::Board;
use arnet_core::growth_content::{self, Asset as GrowthAsset, CalendarEntry, Publication, YoutubeAccount};
use arnet_core::growth::{self, Channel as GrowthChannel, GrowthProduct, PlanItem, ProductInput, ProductOverview, Run as GrowthRun};
use arnet_core::sociale_cijfers;
use arnet_core::store;
use arnet_core::{secrets, video};
use serde::Serialize;

// --- Growth Commander (fase 10.1: alleen advies, niets plaatsen, geen geld) ---

#[tauri::command]
pub fn growth_products() -> Result<Vec<GrowthProduct>, String> {
    growth::list_products(&conn()?)
}

#[tauri::command]
pub fn growth_save_product(id: Option<i64>, input: ProductInput) -> Result<GrowthProduct, String> {
    growth::save_product(&conn()?, &paths()?, id, input)
}

#[tauri::command]
pub fn growth_delete_product(id: i64) -> Result<(), String> {
    growth::delete_product(&conn()?, &paths()?, id)
}

#[tauri::command]
pub fn growth_import_shopify() -> Result<usize, String> {
    growth::import_shopify(&conn()?, &paths()?)
}

#[tauri::command]
pub fn growth_channels() -> Result<Vec<GrowthChannel>, String> {
    growth::channels(&conn()?, &store::load_settings(&paths()?)?)
}

#[tauri::command]
pub fn growth_overview(id: i64) -> Result<ProductOverview, String> {
    growth::product_overview(&conn()?, &store::load_settings(&paths()?)?, id)
}

#[tauri::command]
pub async fn growth_analyze(id: i64) -> Result<GrowthRun, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || growth::analyze_product(&db::open(&p)?, &p, &settings, id)).await
}

#[tauri::command]
pub async fn growth_make_plan(id: i64, start: String, playbook: Option<String>) -> Result<Vec<PlanItem>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || growth::make_plan_with(&db::open(&p)?, &p, &settings, &Endpoints::default(), id, &start, playbook.as_deref())).await
}

#[tauri::command]
pub fn growth_playbooks() -> Vec<growth::Playbook> {
    growth::PLAYBOOKS.to_vec()
}

#[tauri::command]
pub fn growth_plan_status(item_id: i64, status: String) -> Result<(), String> {
    growth::set_plan_status(&conn()?, &paths()?, item_id, &status)
}

#[tauri::command]
pub fn growth_update_plan_item(item_id: i64, hook: String, caption: String, cta: String) -> Result<(), String> {
    growth_content::update_plan_item(&conn()?, &paths()?, item_id, &hook, &caption, &cta)
}

/// Video en omslag van een idee (op de eigen pc; er wordt niets geplaatst).
#[tauri::command]
pub async fn growth_make_video(item_id: i64) -> Result<Vec<GrowthAsset>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || growth_content::make_video(&db::open(&p)?, &p, &settings, video::FFMPEG, item_id, &growth_content::output_dir())).await
}

/// Opent een gemaakte video of omslag; alleen bestanden uit de map van de Growth Commander.
#[tauri::command]
pub fn growth_open_asset(asset_id: i64) -> Result<(), String> {
    let c = conn()?;
    let path: String = c.query_row("SELECT path FROM growth_assets WHERE id = ?1", [asset_id], |r| r.get(0)).map_err(|_| "Bestand niet gevonden".to_string())?;
    let file = std::path::Path::new(&path);
    let base = growth_content::output_dir();
    if !file.starts_with(&base) || !file.is_file() {
        return Err("Bestand niet gevonden".into());
    }
    crate::openen::open(file).map_err(|_| "Geen programma gevonden om dit te openen".to_string())?;
    Ok(())
}

/// Vraagt goedkeuring om een video op YouTube te plaatsen (plaatsen gebeurt pas na "ja").
#[tauri::command]
pub fn growth_propose_youtube(asset_id: i64, title: String, description: String, privacy: String) -> Result<Publication, String> {
    growth_content::propose_youtube(&conn()?, &paths()?, asset_id, &title, &description, &privacy)
}

#[tauri::command]
pub fn growth_calendar(from: String) -> Result<Vec<CalendarEntry>, String> {
    growth_content::calendar(&conn()?, &from)
}

#[derive(Serialize)]
pub struct YoutubeState {
    client_id: String,
    secret_saved: bool,
    account: Option<YoutubeAccount>,
}

#[tauri::command]
pub fn growth_youtube_state() -> Result<YoutubeState, String> {
    let settings = store::load_settings(&paths()?)?;
    Ok(YoutubeState {
        client_id: settings.youtube_client_id,
        secret_saved: secrets::get("youtube_client_secret").ok().flatten().is_some(),
        account: growth_content::youtube_account(&conn()?)?,
    })
}

/// Koppelen: opent de browser bij Google en wacht (hooguit 5 minuten) op de terugkeer.
#[tauri::command]
pub async fn growth_youtube_connect() -> Result<YoutubeAccount, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let open = |url: &str| -> Result<(), String> {
            crate::openen::open(url).map_err(|_| "De browser kon niet geopend worden".to_string())?;
            Ok(())
        };
        growth_content::connect(&db::open(&p)?, &p, &settings, &Endpoints::default(), &open)
    })
    .await
}

#[tauri::command]
pub async fn growth_youtube_disconnect() -> Result<(), String> {
    let p = paths()?;
    blocking(move || growth_content::disconnect(&db::open(&p)?, &p, &Endpoints::default())).await
}

/// Weergaven, likes en reacties van geplaatste video's ophalen (alleen lezen).
#[tauri::command]
pub async fn growth_youtube_stats() -> Result<usize, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let client = growth_content::youtube_client(&settings, &Endpoints::default())?;
        growth_content::refresh_stats(&db::open(&p)?, &p, &client)
    })
    .await
}

// --- Growth Commander 10.3: meten (alleen lezen) en advertentie-acties (pauzeren na goedkeuring) ---

#[tauri::command]
pub fn growth_measure_overview() -> Result<MeasureOverview, String> {
    measure::overview(&conn()?)
}

#[tauri::command]
pub async fn growth_measure_connect() -> Result<(), String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let open = |url: &str| -> Result<(), String> {
            crate::openen::open(url).map_err(|_| "De browser kon niet geopend worden".to_string())?;
            Ok(())
        };
        measure::connect(&db::open(&p)?, &p, &settings, &Endpoints::default(), &open)
    })
    .await
}

#[tauri::command]
pub async fn growth_measure_disconnect() -> Result<(), String> {
    let p = paths()?;
    blocking(move || measure::disconnect(&db::open(&p)?, &p, &Endpoints::default())).await
}

#[tauri::command]
pub async fn growth_measure_sync() -> Result<String, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        measure::mark_attempt(&c)?;
        let endpoints = Endpoints::default();
        let token = measure::access_token(&settings, &endpoints)?;
        measure::sync(&c, &p, &settings, &endpoints, &token)
    })
    .await
}

#[tauri::command]
pub fn growth_ad_actions() -> Result<Vec<AdAction>, String> {
    ad_actions::list(&conn()?)
}

#[tauri::command]
pub fn growth_stop_loss_hits() -> Result<Vec<StopLossHit>, String> {
    ad_actions::stop_loss_hits(&conn()?, &store::load_settings(&paths()?)?)
}

/// Vraagt goedkeuring om een Meta-campagne te pauzeren (pauzeren gebeurt pas na "ja").
#[tauri::command]
pub fn growth_propose_pause(campaign_id: String, reason: String) -> Result<AdAction, String> {
    ad_actions::propose_pause(&conn()?, &paths()?, &campaign_id, &reason, "gebruiker")
}

// --- Growth Commander 10.4: experimenten en trendradar ---

#[tauri::command]
pub fn growth_experiments(product_id: Option<i64>) -> Result<Vec<Experiment>, String> {
    growth_auto::experiments(&conn()?, product_id)
}

#[tauri::command]
pub fn growth_experiment_create(input: NewExperiment) -> Result<Experiment, String> {
    growth_auto::create_experiment(&conn()?, &paths()?, input)
}

/// Cijfers zelf invullen; zonder bezoekers worden ze gewist (dan weer GA4).
#[tauri::command]
pub fn growth_experiment_manual(variant_id: i64, visitors: Option<i64>, conversions: Option<i64>) -> Result<Experiment, String> {
    growth_auto::set_manual(&conn()?, &paths()?, variant_id, visitors.map(|v| (v, conversions.unwrap_or(0))))
}

#[tauri::command]
pub fn growth_experiment_evaluate(id: i64) -> Result<Experiment, String> {
    growth_auto::evaluate(&conn()?, &paths()?, id, "gebruiker")
}

#[tauri::command]
pub fn growth_experiment_stop(id: i64) -> Result<Experiment, String> {
    growth_auto::stop_experiment(&conn()?, &paths()?, id)
}

#[tauri::command]
pub fn growth_trends() -> Result<TrendRadar, String> {
    growth_auto::trends(&conn()?)
}

// --- Growth Commander 10.5: TikTok, Pinterest en het groeigeheugen ---

fn open_browser(url: &str) -> Result<(), String> {
    crate::openen::open(url).map_err(|_| "De browser kon niet geopend worden".to_string())?;
    Ok(())
}

#[derive(Serialize)]
pub struct TiktokState {
    client_key: String,
    secret_saved: bool,
    account: Option<TiktokAccount>,
}

#[tauri::command]
pub fn growth_tiktok_state() -> Result<TiktokState, String> {
    let settings = store::load_settings(&paths()?)?;
    Ok(TiktokState {
        client_key: settings.tiktok_client_key,
        secret_saved: secrets::get("tiktok_client_secret").ok().flatten().is_some(),
        account: growth_channels::tiktok_account(&conn()?)?,
    })
}

#[tauri::command]
pub async fn growth_tiktok_connect(with_stats: Option<bool>) -> Result<TiktokAccount, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    // B350: alleen met `with_stats` ook de rechten om cijfers te lezen vragen.
    let met_cijfers = with_stats.unwrap_or(false);
    blocking(move || growth_channels::tiktok_connect(&db::open(&p)?, &p, &settings, &Endpoints::default(), met_cijfers, &open_browser)).await
}

#[tauri::command]
pub async fn growth_tiktok_disconnect() -> Result<(), String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || growth_channels::tiktok_disconnect(&db::open(&p)?, &p, &settings, &Endpoints::default())).await
}

/// B350: bewaarde cijfers van TikTok en Instagram (alleen lezen, geen netwerk).
#[tauri::command]
pub fn growth_social_stats() -> Result<sociale_cijfers::Overzicht, String> {
    Ok(sociale_cijfers::overzicht(&conn()?, &paths()?))
}

/// B350: knop "Cijfers ophalen": leest de gekoppelde kanalen (nooit iets plaatsen of wijzigen).
#[tauri::command]
pub async fn growth_social_stats_fetch() -> Result<sociale_cijfers::Overzicht, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let conn = db::open(&p)?;
        sociale_cijfers::ophalen(&conn, &p, &settings, &Endpoints::default())?;
        Ok(sociale_cijfers::overzicht(&conn, &p))
    })
    .await
}

#[tauri::command]
pub fn growth_propose_tiktok(asset_id: i64, caption: String, privacy: String) -> Result<Publication, String> {
    growth_channels::propose_tiktok(&conn()?, &paths()?, asset_id, &caption, &privacy)
}

#[derive(Serialize)]
pub struct PinterestState {
    app_id: String,
    secret_saved: bool,
    sandbox: bool,
    account: Option<PinterestAccount>,
}

#[tauri::command]
pub fn growth_pinterest_state() -> Result<PinterestState, String> {
    let settings = store::load_settings(&paths()?)?;
    Ok(PinterestState {
        app_id: settings.pinterest_app_id,
        secret_saved: secrets::get("pinterest_app_secret").ok().flatten().is_some(),
        sandbox: settings.pinterest_sandbox,
        account: growth_channels::pinterest_account(&conn()?)?,
    })
}

#[tauri::command]
pub async fn growth_pinterest_connect() -> Result<PinterestAccount, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || growth_channels::pinterest_connect(&db::open(&p)?, &p, &settings, &Endpoints::default(), &open_browser)).await
}

#[tauri::command]
pub fn growth_pinterest_disconnect() -> Result<(), String> {
    growth_channels::pinterest_disconnect(&conn()?, &paths()?)
}

#[tauri::command]
pub async fn growth_pinterest_boards() -> Result<Vec<Board>, String> {
    let settings = store::load_settings(&paths()?)?;
    let p = paths()?;
    blocking(move || growth_channels::pinterest_boards(&db::open(&p)?, &settings, &Endpoints::default())).await
}

#[tauri::command]
pub fn growth_pinterest_set_board(board: Board) -> Result<PinterestAccount, String> {
    growth_channels::pinterest_set_board(&conn()?, &paths()?, &board)
}

#[tauri::command]
pub fn growth_propose_pinterest(asset_id: i64, title: String, description: String) -> Result<Publication, String> {
    growth_channels::propose_pinterest(&conn()?, &paths()?, asset_id, &title, &description)
}

#[tauri::command]
pub fn growth_memory(product_id: Option<i64>) -> Result<Memory, String> {
    growth_memory::memory(&conn()?, product_id)
}

#[tauri::command]
pub fn growth_lesson_add(product_id: Option<i64>, title: String, detail: String) -> Result<Lesson, String> {
    growth_memory::add_note(&conn()?, &paths()?, product_id, &title, &detail)
}

#[tauri::command]
pub fn growth_lesson_delete(id: i64) -> Result<(), String> {
    growth_memory::delete_lesson(&conn()?, &paths()?, id)
}
