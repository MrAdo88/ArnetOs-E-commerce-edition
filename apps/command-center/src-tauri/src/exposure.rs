//! Tauri-commando's voor ARNET Exposure (Fase 1 t/m 5).
//! Alle bedrijfslogica staat in `arnet_core::exposure*`; hier wordt alleen veilig doorgeschakeld.

use super::{blocking, conn, paths};
use arnet_core::ai::Endpoints;
use arnet_core::exposure::{
    self, AssetInput, CampaignInput, CampaignOverview, DealCalcInput, DealCalcResult, ExposureAsset, ExposureCampaign,
};
use arnet_core::exposure_discovery::{self, DiscoverReport, DiscoverRequest, ExposureProspect, NewProspectInput};
use arnet_core::exposure_outreach::{
    self, DraftBatchInput, DraftBatchResult, ExposureClipVerification, ExposureDeal, ExposureOutreach, NewDealInput,
    OutreachReplyInput, VerifyClipInput,
};
use arnet_core::exposure_plan::{
    self, ExposurePlan, ExposurePlanDetail, ExposurePlanStep, PlanTickResult, QuickLaunchInput, QuickLaunchResult,
};
use arnet_core::exposure_publish::{
    self, ClipBuildInput, ClipBuildResult, ExposurePublication, ManualExportPack, NewPublicationInput, OwnChannelStatus,
};
use arnet_core::exposure_tools::{self, ExposureToolsReport, MediaMetadata};
use arnet_core::store;

// --- Fase 1: Open-source tools & health-checks ---

#[tauri::command]
pub async fn exposure_tools_status(postiz_url: Option<String>) -> Result<ExposureToolsReport, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        Ok(exposure_tools::check_all_tools(&p, &s, postiz_url.as_deref()))
    })
    .await
}

#[tauri::command]
pub async fn exposure_install_tools(packages: Vec<String>) -> Result<ExposureToolsReport, String> {
    blocking(move || {
        let p = paths()?;
        let _installed = exposure_tools::install_venv_packages(&p, &packages)?;
        let s = store::load_settings(&p)?;
        Ok(exposure_tools::check_all_tools(&p, &s, None))
    })
    .await
}

#[tauri::command]
pub async fn exposure_fetch_media_metadata(url: String) -> Result<MediaMetadata, String> {
    blocking(move || exposure_tools::fetch_media_metadata(&paths()?, &url)).await
}

#[tauri::command]
pub async fn exposure_start_searxng() -> Result<String, String> {
    blocking(move || exposure_tools::start_searxng_docker(&paths()?)).await
}

// --- Fase 2: Campagnes, promo-assets, media-kit & deal-calculator ---

#[tauri::command]
pub fn exposure_list_campaigns() -> Result<Vec<ExposureCampaign>, String> {
    exposure::list_campaigns(&conn()?)
}

#[tauri::command]
pub fn exposure_save_campaign(id: Option<i64>, input: CampaignInput) -> Result<ExposureCampaign, String> {
    exposure::save_campaign(&conn()?, &paths()?, id, input)
}

#[tauri::command]
pub fn exposure_delete_campaign(id: i64) -> Result<(), String> {
    exposure::delete_campaign(&conn()?, &paths()?, id)
}

#[tauri::command]
pub fn exposure_campaign_overview(id: i64) -> Result<CampaignOverview, String> {
    exposure::campaign_overview(&conn()?, id)
}

#[tauri::command]
pub fn exposure_regenerate_media_kit(id: i64) -> Result<ExposureCampaign, String> {
    exposure::regenerate_media_kit(&conn()?, &paths()?, id)
}

#[tauri::command]
pub fn exposure_add_asset(campaign_id: i64, input: AssetInput) -> Result<ExposureAsset, String> {
    exposure::add_asset(&conn()?, &paths()?, campaign_id, input)
}

#[tauri::command]
pub fn exposure_delete_asset(asset_id: i64) -> Result<(), String> {
    exposure::delete_asset(&conn()?, &paths()?, asset_id)
}

#[tauri::command]
pub fn exposure_calculate_deal(input: DealCalcInput) -> Result<DealCalcResult, String> {
    exposure::calculate_deal_payout(&input)
}

#[tauri::command]
pub async fn exposure_pick_media_file(app: tauri::AppHandle, kind: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    blocking(move || {
        let d = app.dialog().file();
        let d = if kind == "video" {
            d.set_title("Kies promo-video").add_filter("Video", &["mp4", "mov", "mkv", "webm", "avi", "m4v"])
        } else {
            d.set_title("Kies promo-afbeelding").add_filter("Afbeelding", &["png", "jpg", "jpeg", "webp"])
        };
        Ok(d.blocking_pick_file().and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
    })
    .await
}

// --- Fase 3: Discovery (6 platforms), Outreach, Tarieven, Deals & Clip-Verificatie ---

#[tauri::command]
pub async fn exposure_discover_prospects(req: DiscoverRequest) -> Result<DiscoverReport, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_discovery::discover_prospects(&conn()?, &p, &s, &Endpoints::default(), req)
    })
    .await
}

#[tauri::command]
pub fn exposure_list_prospects(
    campaign_id: i64,
    platform: Option<String>,
    status: Option<String>,
) -> Result<Vec<ExposureProspect>, String> {
    exposure_discovery::list_prospects(&conn()?, campaign_id, platform.as_deref(), status.as_deref())
}

#[tauri::command]
pub fn exposure_add_prospect(campaign_id: i64, input: NewProspectInput) -> Result<ExposureProspect, String> {
    exposure_discovery::add_prospect(&conn()?, &paths()?, campaign_id, input)
}

#[tauri::command]
pub async fn exposure_enrich_prospect(prospect_id: i64) -> Result<ExposureProspect, String> {
    blocking(move || exposure_discovery::enrich_prospect_with_ytdlp(&conn()?, &paths()?, prospect_id)).await
}

#[tauri::command]
pub fn exposure_update_prospect_status(prospect_id: i64, status: String) -> Result<ExposureProspect, String> {
    exposure_discovery::update_prospect_status(&conn()?, &paths()?, prospect_id, &status)
}

#[tauri::command]
pub fn exposure_delete_prospect(prospect_id: i64) -> Result<(), String> {
    exposure_discovery::delete_prospect(&conn()?, &paths()?, prospect_id)
}

#[tauri::command]
pub fn exposure_sync_prospect_relation(prospect_id: i64) -> Result<ExposureProspect, String> {
    exposure_discovery::sync_prospect_to_relations(&conn()?, &paths()?, prospect_id)
}

#[tauri::command]
pub fn exposure_export_prospects_csv(campaign_id: i64) -> Result<String, String> {
    exposure_discovery::export_prospects_csv(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_list_outreach(campaign_id: i64) -> Result<Vec<ExposureOutreach>, String> {
    exposure_outreach::list_outreach(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_outreach_today_count(campaign_id: i64) -> Result<i64, String> {
    exposure_outreach::outreach_today_count(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_draft_batch_outreach(input: DraftBatchInput) -> Result<DraftBatchResult, String> {
    exposure_outreach::draft_batch_outreach(&conn()?, &paths()?, input)
}

#[tauri::command]
pub fn exposure_update_outreach_draft(
    outreach_id: i64,
    subject: String,
    body: String,
) -> Result<ExposureOutreach, String> {
    exposure_outreach::update_outreach_draft(&conn()?, &paths()?, outreach_id, &subject, &body)
}

#[tauri::command]
pub fn exposure_propose_outreach_send(
    outreach_id: i64,
    daily_limit: Option<i64>,
) -> Result<ExposureOutreach, String> {
    exposure_outreach::propose_outreach_send(&conn()?, &paths()?, outreach_id, daily_limit)
}

#[tauri::command]
pub fn exposure_mark_outreach_sent(outreach_id: i64) -> Result<ExposureOutreach, String> {
    exposure_outreach::mark_outreach_sent(&conn()?, &paths()?, outreach_id)
}

#[tauri::command]
pub fn exposure_record_outreach_reply(
    outreach_id: i64,
    input: OutreachReplyInput,
) -> Result<ExposureOutreach, String> {
    exposure_outreach::record_outreach_reply(&conn()?, &paths()?, outreach_id, input)
}

#[tauri::command]
pub fn exposure_due_followups(campaign_id: i64) -> Result<Vec<ExposureOutreach>, String> {
    exposure_outreach::due_followups(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_create_followup_draft(outreach_id: i64) -> Result<ExposureOutreach, String> {
    exposure_outreach::create_followup_draft(&conn()?, &paths()?, outreach_id)
}

#[tauri::command]
pub fn exposure_list_deals(campaign_id: i64) -> Result<Vec<ExposureDeal>, String> {
    exposure_outreach::list_deals(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_create_deal(campaign_id: i64, input: NewDealInput) -> Result<ExposureDeal, String> {
    exposure_outreach::create_deal(&conn()?, &paths()?, campaign_id, input)
}

#[tauri::command]
pub fn exposure_propose_deal_approval(deal_id: i64) -> Result<ExposureDeal, String> {
    exposure_outreach::propose_deal_approval(&conn()?, &paths()?, deal_id)
}

#[tauri::command]
pub fn exposure_update_deal_status(deal_id: i64, status: String) -> Result<ExposureDeal, String> {
    exposure_outreach::update_deal_status(&conn()?, &paths()?, deal_id, &status)
}

#[tauri::command]
pub async fn exposure_verify_clip(deal_id: i64, input: VerifyClipInput) -> Result<ExposureClipVerification, String> {
    blocking(move || exposure_outreach::verify_clip(&conn()?, &paths()?, deal_id, input)).await
}

#[tauri::command]
pub fn exposure_list_verifications(deal_id: i64) -> Result<Vec<ExposureClipVerification>, String> {
    exposure_outreach::list_verifications(&conn()?, deal_id)
}

// --- Fase 4: Eigen Social Accounts & Zelfstandige Content-Fabriek ---

#[tauri::command]
pub async fn exposure_own_channels(postiz_url: Option<String>) -> Result<Vec<OwnChannelStatus>, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_publish::own_channel_statuses(&conn()?, &p, &s, postiz_url.as_deref())
    })
    .await
}

#[tauri::command]
pub fn exposure_list_publications(campaign_id: i64) -> Result<Vec<ExposurePublication>, String> {
    exposure_publish::list_publications(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_create_publication(campaign_id: i64, input: NewPublicationInput) -> Result<ExposurePublication, String> {
    exposure_publish::create_publication_draft(&conn()?, &paths()?, campaign_id, input)
}

#[tauri::command]
pub fn exposure_propose_publication(pub_id: i64) -> Result<ExposurePublication, String> {
    exposure_publish::propose_publication(&conn()?, &paths()?, pub_id)
}

#[tauri::command]
pub fn exposure_delete_publication(pub_id: i64) -> Result<(), String> {
    exposure_publish::delete_publication(&conn()?, &paths()?, pub_id)
}

#[tauri::command]
pub fn exposure_update_publication(
    pub_id: i64,
    title: String,
    description: String,
    hashtags: Vec<String>,
    scheduled_at: Option<String>,
) -> Result<ExposurePublication, String> {
    exposure_publish::update_publication_draft(
        &conn()?,
        &paths()?,
        pub_id,
        &title,
        &description,
        &hashtags,
        scheduled_at.as_deref(),
    )
}

#[tauri::command]
pub async fn exposure_generate_multi_hook_pack(
    campaign_id: i64,
    platform: String,
    extra_notes: String,
) -> Result<Vec<ExposurePublication>, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_publish::generate_multi_hook_pack(&conn()?, &p, &s, &Endpoints::default(), campaign_id, &platform, &extra_notes)
    })
    .await
}

#[tauri::command]
pub fn exposure_generate_content_pack(campaign_id: i64, extra_notes: String) -> Result<Vec<ExposurePublication>, String> {
    exposure_publish::generate_content_pack(&conn()?, &paths()?, campaign_id, &extra_notes)
}

#[tauri::command]
pub async fn exposure_build_vertical_clip(campaign_id: i64, input: ClipBuildInput) -> Result<ClipBuildResult, String> {
    blocking(move || exposure_publish::build_vertical_promo_clip(&conn()?, &paths()?, campaign_id, input)).await
}

#[tauri::command]
pub fn exposure_export_manual_pack(pub_id: i64) -> Result<ManualExportPack, String> {
    exposure_publish::export_manual_pack(&conn()?, &paths()?, pub_id)
}

// --- Fase 5: Groot Exposure-Plan & Autonome Uitvoering ---

#[tauri::command]
pub fn exposure_list_plans(campaign_id: i64) -> Result<Vec<ExposurePlan>, String> {
    exposure_plan::list_plans(&conn()?, campaign_id)
}

#[tauri::command]
pub fn exposure_get_plan(plan_id: i64) -> Result<ExposurePlanDetail, String> {
    exposure_plan::get_plan_detail(&conn()?, plan_id)
}

#[tauri::command]
pub async fn exposure_generate_plan(campaign_id: i64, horizon_days: i64) -> Result<ExposurePlanDetail, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_plan::generate_exposure_plan_with_ai(&conn()?, &p, Some(&s), Some(&Endpoints::default()), campaign_id, horizon_days)
    })
    .await
}

#[tauri::command]
pub async fn exposure_quick_launch(input: QuickLaunchInput) -> Result<QuickLaunchResult, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_plan::quick_launch_exposure(&conn()?, &p, &s, &Endpoints::default(), input)
    })
    .await
}

#[tauri::command]
pub fn exposure_approve_plan(plan_id: i64) -> Result<ExposurePlanDetail, String> {
    exposure_plan::approve_and_activate_plan(&conn()?, &paths()?, plan_id)
}

#[tauri::command]
pub fn exposure_set_plan_status(plan_id: i64, status: String) -> Result<ExposurePlanDetail, String> {
    exposure_plan::set_plan_status(&conn()?, &paths()?, plan_id, &status)
}

#[tauri::command]
pub async fn exposure_execute_plan_step(step_id: i64) -> Result<ExposurePlanStep, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_plan::execute_plan_step(&conn()?, &p, &s, &Endpoints::default(), step_id)
    })
    .await
}

#[tauri::command]
pub async fn exposure_run_plan_tick(plan_id: i64) -> Result<PlanTickResult, String> {
    blocking(move || {
        let p = paths()?;
        let s = store::load_settings(&p)?;
        exposure_plan::run_plan_tick(&conn()?, &p, &s, &Endpoints::default(), plan_id)
    })
    .await
}
