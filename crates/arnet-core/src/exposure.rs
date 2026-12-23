//! ARNET Exposure — Kernmodule voor campagnes, promo-assets, media-kit en deal-/CPM-berekening (Fase 2).
//!
//! Sluit direct aan op het bestaande ARNET-fundament (B208 Eén Brein):
//! - Hergebruikt `utm.rs` voor traceerbare campagnelinks.
//! - Hergebruikt `store::emergency_active` en `store::append_log` voor noodstop en actielogboek.
//! - Alle bedragen in gehele centen (`Cents`), nooit zwevende-komma afrondingsfouten.
//! - Eerlijkheid (`CLAUDE.md §3`): ontbrekende gegevens worden nooit verzonnen; in de media-kit
//!   staan ontbrekende details duidelijk `[tussen haken]`.

use crate::db::{err, euro, Cents};
use crate::store::{append_log, emergency_active, now, Paths};
use crate::utm::{self, NewLink};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

pub const DEAL_MODELS: [&str; 5] = ["cpm", "flat_fee", "bundle", "affiliate", "hybrid"];
pub const AUTONOMY_MODES: [&str; 3] = ["handmatig", "batch", "limiet_auto"];
pub const CAMPAIGN_STATUSES: [&str; 4] = ["concept", "actief", "gepauzeerd", "afgerond"];
pub const ASSET_KINDS: [&str; 5] = ["video", "image", "link", "generated_clip", "generated_image"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureCampaign {
    pub id: i64,
    pub name: String,
    pub product_name: String,
    pub website_url: String,
    pub utm_base_url: String,
    pub niche: String,
    pub target_audience: String,
    pub language: String,
    pub country: String,
    pub goal: String,
    pub preferred_deal_model: String,
    pub max_budget_cents: Cents,
    pub spent_cents: Cents,
    pub autonomy_mode: String,
    pub status: String,
    pub media_kit_markdown: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CampaignInput {
    pub name: String,
    #[serde(default)]
    pub product_name: String,
    #[serde(default)]
    pub website_url: String,
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub target_audience: String,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default = "default_country")]
    pub country: String,
    #[serde(default = "default_goal")]
    pub goal: String,
    #[serde(default = "default_deal_model")]
    pub preferred_deal_model: String,
    #[serde(default)]
    pub max_budget_cents: Cents,
    #[serde(default = "default_autonomy")]
    pub autonomy_mode: String,
    #[serde(default)]
    pub status: Option<String>,
}

fn default_lang() -> String {
    "nl".into()
}
fn default_country() -> String {
    "NL".into()
}
fn default_goal() -> String {
    "bereik".into()
}
fn default_deal_model() -> String {
    "cpm".into()
}
fn default_autonomy() -> String {
    "handmatig".into()
}

impl Default for CampaignInput {
    fn default() -> Self {
        Self {
            name: String::new(),
            product_name: String::new(),
            website_url: String::new(),
            niche: String::new(),
            target_audience: String::new(),
            language: default_lang(),
            country: default_country(),
            goal: default_goal(),
            preferred_deal_model: default_deal_model(),
            max_budget_cents: 0,
            autonomy_mode: default_autonomy(),
            status: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureAsset {
    pub id: i64,
    pub campaign_id: i64,
    pub kind: String,
    pub source_path_or_url: String,
    pub title: String,
    pub caption: String,
    pub hashtags: Vec<String>,
    pub duration_secs: Option<f64>,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct AssetInput {
    pub kind: String,
    pub source_path_or_url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub hashtags: Vec<String>,
    #[serde(default)]
    pub duration_secs: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CampaignCounts {
    pub assets: i64,
    pub prospects: i64,
    pub outreach_sent: i64,
    pub deals_active: i64,
    pub publications_live: i64,
    pub plan_steps_done: i64,
    pub plan_steps_total: i64,
    #[serde(default)]
    pub outreach_total: i64,
    #[serde(default)]
    pub outreach_replied: i64,
    #[serde(default)]
    pub outreach_due_followups: i64,
    #[serde(default)]
    pub deals_total: i64,
    #[serde(default)]
    pub deals_committed_cents: Cents,
    #[serde(default)]
    pub verified_views_total: i64,
    #[serde(default)]
    pub verified_payout_cents: Cents,
    #[serde(default)]
    pub publications_total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CampaignOverview {
    pub campaign: ExposureCampaign,
    pub assets: Vec<ExposureAsset>,
    pub counts: CampaignCounts,
    pub remaining_budget_cents: Cents,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DealCalcInput {
    /// "cpm" | "flat_fee" | "bundle" | "affiliate" | "hybrid"
    pub deal_type: String,
    #[serde(default)]
    pub base_fee_cents: Cents,
    /// Vergoeding per 1.000 echte weergaven (in centen).
    #[serde(default)]
    pub cpm_rate_cents: Cents,
    /// Minimum aantal weergaven voordat CPM uitkeert.
    #[serde(default)]
    pub min_views_threshold: i64,
    /// Harde maximale uitbetaling (0 = geen cap ingesteld).
    #[serde(default)]
    pub max_payout_cents: Cents,
    #[serde(default = "default_clips")]
    pub bundle_clip_count: i64,
    #[serde(default)]
    pub commission_pct: f64,
    /// Gemeten echte weergaven (voor CPM / hybride / effectieve CPM).
    #[serde(default)]
    pub measured_views: i64,
    /// Gemeten omzet uit verkopen via UTM/code in centen (voor affiliate).
    #[serde(default)]
    pub attributed_revenue_cents: Cents,
}

fn default_clips() -> i64 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DealCalcResult {
    pub deal_type: String,
    pub payout_cents: Cents,
    pub capped: bool,
    pub threshold_met: bool,
    /// Werkelijke kosten per 1.000 weergaven (`None` als er nog geen weergaven zijn).
    pub effective_cpm_cents: Option<Cents>,
    pub summary: String,
}

const CAMPAIGN_COLS: &str = "id, name, product_name, website_url, utm_base_url, niche, target_audience, language, country, goal, preferred_deal_model, max_budget_cents, spent_cents, autonomy_mode, status, media_kit_markdown, created_at, updated_at";

fn campaign_row(r: &Row) -> rusqlite::Result<ExposureCampaign> {
    Ok(ExposureCampaign {
        id: r.get(0)?,
        name: r.get(1)?,
        product_name: r.get(2)?,
        website_url: r.get(3)?,
        utm_base_url: r.get(4)?,
        niche: r.get(5)?,
        target_audience: r.get(6)?,
        language: r.get(7)?,
        country: r.get(8)?,
        goal: r.get(9)?,
        preferred_deal_model: r.get(10)?,
        max_budget_cents: r.get(11)?,
        spent_cents: r.get(12)?,
        autonomy_mode: r.get(13)?,
        status: r.get(14)?,
        media_kit_markdown: r.get(15)?,
        created_at: r.get(16)?,
        updated_at: r.get(17)?,
    })
}

fn asset_row(r: &Row) -> rusqlite::Result<ExposureAsset> {
    let tags_raw: String = r.get(6)?;
    Ok(ExposureAsset {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        kind: r.get(2)?,
        source_path_or_url: r.get(3)?,
        title: r.get(4)?,
        caption: r.get(5)?,
        hashtags: serde_json::from_str(&tags_raw).unwrap_or_default(),
        duration_secs: r.get(7)?,
        created_at: r.get(8)?,
    })
}

fn clean_hashtags(tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in tags {
        let cleaned: String = raw
            .trim()
            .trim_start_matches('#')
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_')
            .take(40)
            .collect();
        if !cleaned.is_empty() {
            let formatted = format!("#{cleaned}");
            if !out.contains(&formatted) {
                out.push(formatted);
            }
        }
        if out.len() >= 15 {
            break;
        }
    }
    out
}

pub fn deal_model_label(model: &str) -> &'static str {
    match model {
        "cpm" => "Pay-per-view / CPM (per 1.000 echte weergaven)",
        "flat_fee" => "Vaste prijs per plaatsing (Flat fee)",
        "bundle" => "Pakketdeal / Bundel (meerdere clips)",
        "affiliate" => "Affiliate / Commissie per verkoop (CPA / RevShare)",
        "hybrid" => "Hybride (vaste basis + CPM-bonus bij viraal bereik)",
        _ => "Onbekend dealmodel",
    }
}

/// Stelt een duidelijke, eerlijke Clipper Media-Kit & Briefing samen (verzint nooit prijzen of claims).
pub fn build_media_kit(c: &ExposureCampaign, assets: &[ExposureAsset]) -> String {
    let product = if c.product_name.trim().is_empty() { &c.name } else { &c.product_name };
    let link = if !c.utm_base_url.trim().is_empty() {
        c.utm_base_url.as_str()
    } else if !c.website_url.trim().is_empty() {
        c.website_url.as_str()
    } else {
        "[vul website- of productlink in]"
    };
    let niche = if c.niche.trim().is_empty() { "[vul niche in]" } else { c.niche.as_str() };
    let audience = if c.target_audience.trim().is_empty() { "[vul doelgroep in]" } else { c.target_audience.as_str() };

    let mut asset_lines = String::new();
    if assets.is_empty() {
        asset_lines.push_str("- [voeg promo-video of promo-afbeelding toe aan deze campagne]\n");
    } else {
        for a in assets {
            let label = if a.title.trim().is_empty() { &a.source_path_or_url } else { &a.title };
            asset_lines.push_str(&format!("- **{}**: {} (`{}`)\n", a.kind, label, a.source_path_or_url));
        }
    }

    format!(
        "# Clipper & Creator Briefing — {product}\n\n\
         - **Campagne:** {}\n\
         - **Niche:** {niche}\n\
         - **Doelgroep:** {audience} ({} / {})\n\
         - **Doel:** {}\n\
         - **Promotielink (UTM):** {link}\n\
         - **Voorkeur dealmodel:** {}\n\
         - **Campagne-budgetplafond:** {}\n\n\
         ## Beschikbaar promo-materiaal\n\
         {asset_lines}\n\
         ## Spelregels voor plaatsing & verificatie\n\
         1. Gebruik uitsluitend echte, eigen weergaven (geen gekochte views of bots).\n\
         2. Vermeld de afgesproken link, tag of merknaam duidelijk in bio, beschrijving of vastgezette reactie.\n\
         3. Stuur na plaatsing direct de link naar de live clip/post voor verificatie.\n\
         4. Uitbetaling volgt pas na controle dat de clip live staat en aan de afgesproken voorwaarden voldoet.\n",
        c.name,
        c.language.to_uppercase(),
        c.country.to_uppercase(),
        c.goal,
        deal_model_label(&c.preferred_deal_model),
        if c.max_budget_cents > 0 { euro(c.max_budget_cents) } else { "In overleg ([vul tarief/budget in])".into() },
    )
}

// --- Campagnes CRUD ---

pub fn list_campaigns(conn: &Connection) -> Result<Vec<ExposureCampaign>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {CAMPAIGN_COLS} FROM exposure_campaigns ORDER BY updated_at DESC, id DESC"))
        .map_err(err)?;
    let rows = stmt.query_map([], campaign_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn get_campaign(conn: &Connection, id: i64) -> Result<ExposureCampaign, String> {
    conn.query_row(&format!("SELECT {CAMPAIGN_COLS} FROM exposure_campaigns WHERE id = ?1"), [id], campaign_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Exposure-campagne #{id} niet gevonden"))
}

pub fn save_campaign(
    conn: &Connection,
    paths: &Paths,
    id: Option<i64>,
    input: CampaignInput,
) -> Result<ExposureCampaign, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: Exposure-campagne aanpassen is geblokkeerd".into());
    }
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 140 {
        return Err("Geef de campagne een naam van 1 tot 140 tekens".into());
    }
    if !DEAL_MODELS.contains(&input.preferred_deal_model.as_str()) {
        return Err("Onbekend dealmodel gekozen".into());
    }
    if !AUTONOMY_MODES.contains(&input.autonomy_mode.as_str()) {
        return Err("Onbekende autonomie-stand gekozen".into());
    }
    if input.max_budget_cents < 0 {
        return Err("Het maximale budget kan niet negatief zijn".into());
    }
    let status = input.status.as_deref().unwrap_or("concept");
    if !CAMPAIGN_STATUSES.contains(&status) {
        return Err("Onbekende campagnestatus".into());
    }

    let website_url = input.website_url.trim().to_string();
    let utm_base_url = if website_url.is_empty() {
        String::new()
    } else {
        utm::build(&NewLink {
            base: website_url.clone(),
            source: "arnet-exposure".into(),
            medium: "clipper".into(),
            campaign: format!("exp-{}", utm::clean_value(name)),
            term: String::new(),
            content: String::new(),
        })?
    };

    let ts = now();
    let product_name = input.product_name.trim().to_string();
    let niche = input.niche.trim().to_string();
    let target_audience = input.target_audience.trim().to_string();
    let language = input.language.trim().to_ascii_lowercase();
    let language = if language.is_empty() { "nl".into() } else { language };
    let country = input.country.trim().to_ascii_uppercase();
    let country = if country.is_empty() { "NL".into() } else { country };
    let goal = if input.goal.trim().is_empty() { "bereik".into() } else { input.goal.trim().to_string() };

    let saved_id = if let Some(existing_id) = id {
        let existing = get_campaign(conn, existing_id)?;
        conn.execute(
            "UPDATE exposure_campaigns
             SET name = ?1, product_name = ?2, website_url = ?3, utm_base_url = ?4, niche = ?5,
                 target_audience = ?6, language = ?7, country = ?8, goal = ?9,
                 preferred_deal_model = ?10, max_budget_cents = ?11, autonomy_mode = ?12,
                 status = ?13, updated_at = ?14
             WHERE id = ?15",
            params![
                name,
                product_name,
                website_url,
                utm_base_url,
                niche,
                target_audience,
                language,
                country,
                goal,
                input.preferred_deal_model,
                input.max_budget_cents,
                input.autonomy_mode,
                status,
                ts,
                existing.id
            ],
        )
        .map_err(err)?;
        append_log(paths, "gebruiker", "Exposure-campagne bijgewerkt", &format!("#{}: {name}", existing.id))?;
        existing.id
    } else {
        conn.execute(
            "INSERT INTO exposure_campaigns
             (name, product_name, website_url, utm_base_url, niche, target_audience, language, country, goal,
              preferred_deal_model, max_budget_cents, spent_cents, autonomy_mode, status, media_kit_markdown, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 0, ?12, ?13, '', ?14, ?14)",
            params![
                name,
                product_name,
                website_url,
                utm_base_url,
                niche,
                target_audience,
                language,
                country,
                goal,
                input.preferred_deal_model,
                input.max_budget_cents,
                input.autonomy_mode,
                status,
                ts
            ],
        )
        .map_err(err)?;
        let new_id = conn.last_insert_rowid();
        append_log(
            paths,
            "gebruiker",
            "Exposure-campagne aangemaakt",
            &format!("#{new_id}: {name} (dealmodel: {}, max budget: {})", input.preferred_deal_model, euro(input.max_budget_cents)),
        )?;
        new_id
    };

    regenerate_media_kit(conn, paths, saved_id)
}

pub fn regenerate_media_kit(conn: &Connection, paths: &Paths, id: i64) -> Result<ExposureCampaign, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: media-kit bijwerken is geblokkeerd".into());
    }
    let c = get_campaign(conn, id)?;
    let assets = list_assets(conn, id)?;
    let kit = build_media_kit(&c, &assets);
    conn.execute(
        "UPDATE exposure_campaigns SET media_kit_markdown = ?1, updated_at = ?2 WHERE id = ?3",
        params![kit, now(), id],
    )
    .map_err(err)?;
    get_campaign(conn, id)
}

pub fn delete_campaign(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: Exposure-campagne verwijderen is geblokkeerd".into());
    }
    let c = get_campaign(conn, id)?;
    conn.execute("DELETE FROM exposure_campaigns WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Exposure-campagne verwijderd", &format!("#{id}: {}", c.name))?;
    Ok(())
}

// --- Promo-assets ---

pub fn list_assets(conn: &Connection, campaign_id: i64) -> Result<Vec<ExposureAsset>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, campaign_id, kind, source_path_or_url, title, caption, hashtags_json, duration_secs, created_at
             FROM exposure_assets WHERE campaign_id = ?1 ORDER BY id DESC",
        )
        .map_err(err)?;
    let rows = stmt.query_map([campaign_id], asset_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn add_asset(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    input: AssetInput,
) -> Result<ExposureAsset, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: promo-materiaal toevoegen is geblokkeerd".into());
    }
    let _c = get_campaign(conn, campaign_id)?;
    if !ASSET_KINDS.contains(&input.kind.as_str()) {
        return Err("Onbekend soort promo-materiaal (kies video, image of link)".into());
    }
    let src = input.source_path_or_url.trim();
    if src.is_empty() || src.len() > 2048 {
        return Err("Vul een bestandspad of link in".into());
    }
    if input.kind == "link" {
        let lower = src.to_ascii_lowercase();
        if !(lower.starts_with("https://") || lower.starts_with("http://")) {
            return Err("Een website- of productlink moet beginnen met https:// of http://".into());
        }
    }
    let tags = clean_hashtags(&input.hashtags);
    let tags_json = serde_json::to_string(&tags).unwrap_or_else(|_| "[]".into());
    let title = input.title.trim().chars().take(160).collect::<String>();
    let caption = input.caption.trim().chars().take(2200).collect::<String>();
    let ts = now();

    conn.execute(
        "INSERT INTO exposure_assets (campaign_id, kind, source_path_or_url, title, caption, hashtags_json, duration_secs, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![campaign_id, input.kind, src, title, caption, tags_json, input.duration_secs, ts],
    )
    .map_err(err)?;
    let asset_id = conn.last_insert_rowid();
    append_log(
        paths,
        "gebruiker",
        "Exposure promo-materiaal toegevoegd",
        &format!("campagne #{campaign_id}, soort: {}, bron: {src}", input.kind),
    )?;
    let _ = regenerate_media_kit(conn, paths, campaign_id);

    conn.query_row(
        "SELECT id, campaign_id, kind, source_path_or_url, title, caption, hashtags_json, duration_secs, created_at
         FROM exposure_assets WHERE id = ?1",
        [asset_id],
        asset_row,
    )
    .map_err(err)
}

pub fn delete_asset(conn: &Connection, paths: &Paths, asset_id: i64) -> Result<(), String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: promo-materiaal verwijderen is geblokkeerd".into());
    }
    let cid: i64 = conn
        .query_row("SELECT campaign_id FROM exposure_assets WHERE id = ?1", [asset_id], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Promo-materiaal #{asset_id} niet gevonden"))?;
    conn.execute("DELETE FROM exposure_assets WHERE id = ?1", [asset_id]).map_err(err)?;
    append_log(paths, "gebruiker", "Exposure promo-materiaal verwijderd", &format!("asset #{asset_id} (campagne #{cid})"))?;
    let _ = regenerate_media_kit(conn, paths, cid);
    Ok(())
}

// --- Overzicht ---

pub fn campaign_overview(conn: &Connection, id: i64) -> Result<CampaignOverview, String> {
    let campaign = get_campaign(conn, id)?;
    let assets = list_assets(conn, id)?;
    let count = |sql: &str| -> Result<i64, String> { conn.query_row(sql, [id], |r| r.get(0)).map_err(err) };

    let counts = CampaignCounts {
        assets: assets.len() as i64,
        prospects: count("SELECT COUNT(*) FROM exposure_prospects WHERE campaign_id = ?1")?,
        outreach_sent: count("SELECT COUNT(*) FROM exposure_outreach WHERE campaign_id = ?1 AND status IN ('verzonden', 'reactie')")?,
        deals_active: count("SELECT COUNT(*) FROM exposure_deals WHERE campaign_id = ?1 AND status IN ('actief', 'geverifieerd', 'uitbetaald')")?,
        publications_live: count("SELECT COUNT(*) FROM exposure_publications WHERE campaign_id = ?1 AND status IN ('geplaatst', 'prive_sandbox')")?,
        plan_steps_done: count(
            "SELECT COUNT(*) FROM exposure_plan_steps s JOIN exposure_plans p ON p.id = s.plan_id WHERE p.campaign_id = ?1 AND s.status = 'klaar'",
        )?,
        plan_steps_total: count(
            "SELECT COUNT(*) FROM exposure_plan_steps s JOIN exposure_plans p ON p.id = s.plan_id WHERE p.campaign_id = ?1",
        )?,
        outreach_total: count("SELECT COUNT(*) FROM exposure_outreach WHERE campaign_id = ?1")?,
        outreach_replied: count("SELECT COUNT(*) FROM exposure_outreach WHERE campaign_id = ?1 AND status = 'reactie'")?,
        outreach_due_followups: conn
            .query_row(
                "SELECT COUNT(*) FROM exposure_outreach WHERE campaign_id = ?1 AND status = 'verzonden' AND next_follow_up_at IS NOT NULL AND next_follow_up_at <= ?2",
                params![id, now()],
                |r| r.get(0),
            )
            .map_err(err)?,
        deals_total: count("SELECT COUNT(*) FROM exposure_deals WHERE campaign_id = ?1")?,
        deals_committed_cents: count(
            "SELECT COALESCE(SUM(CASE WHEN max_payout_cents > 0 THEN max_payout_cents ELSE base_fee_cents END), 0) FROM exposure_deals WHERE campaign_id = ?1 AND status IN ('wacht_goedkeuring', 'actief', 'geverifieerd', 'uitbetaald')",
        )?,
        verified_views_total: count(
            "SELECT COALESCE(SUM(COALESCE(v.measured_views, 0)), 0) FROM exposure_clip_verifications v JOIN exposure_deals d ON d.id = v.deal_id WHERE d.campaign_id = ?1",
        )?,
        verified_payout_cents: count(
            "SELECT COALESCE(SUM(v.calculated_payout_cents), 0) FROM exposure_clip_verifications v JOIN exposure_deals d ON d.id = v.deal_id WHERE d.campaign_id = ?1",
        )?,
        publications_total: count("SELECT COUNT(*) FROM exposure_publications WHERE campaign_id = ?1")?,
    };
    let remaining_budget_cents = (campaign.max_budget_cents - campaign.spent_cents).max(0);
    Ok(CampaignOverview { campaign, assets, counts, remaining_budget_cents })
}

/// Korte, eerlijke Nederlandse samenvatting van alle Exposure-campagnes (voor ARIA en de opdrachtbalk).
pub fn exposure_status_summary(conn: &Connection) -> Result<String, String> {
    let campaigns = list_campaigns(conn)?;
    if campaigns.is_empty() {
        return Ok("Je hebt nog geen Exposure-campagnes. Open Exposure in de zijbalk en gebruik het 1-klik Launchpad om met een product, promo-video, afbeelding of link te starten.".into());
    }
    let mut out = format!("Exposure-overzicht ({} campagne{}):\n", campaigns.len(), if campaigns.len() == 1 { "" } else { "s" });
    for c in campaigns.iter().take(5) {
        if let Ok(ov) = campaign_overview(conn, c.id) {
            let ct = &ov.counts;
            let views = if ct.verified_views_total > 0 {
                format!(" · {} geverifieerde views", ct.verified_views_total)
            } else {
                String::new()
            };
            out.push_str(&format!(
                "- {} [{}]: {} promo-assets · {} clippers/accounts · {} outreach verzonden ({} reacties) · {} deals · {}/{} planstappen klaar · budget resterend {}{}\n",
                c.name,
                c.status,
                ct.assets,
                ct.prospects,
                ct.outreach_sent,
                ct.outreach_replied,
                ct.deals_active,
                ct.plan_steps_done,
                ct.plan_steps_total,
                euro(ov.remaining_budget_cents),
                views,
            ));
        }
    }
    Ok(out.trim_end().to_string())
}

// --- Deal- & CPM-calculator (gehele centen, harde cap) ---

pub fn calculate_deal_payout(input: &DealCalcInput) -> Result<DealCalcResult, String> {
    if !DEAL_MODELS.contains(&input.deal_type.as_str()) {
        return Err("Onbekend dealmodel".into());
    }
    if input.base_fee_cents < 0
        || input.cpm_rate_cents < 0
        || input.max_payout_cents < 0
        || input.min_views_threshold < 0
        || input.measured_views < 0
        || input.attributed_revenue_cents < 0
    {
        return Err("Bedragen en weergaven kunnen niet negatief zijn".into());
    }
    if !(0.0..=100.0).contains(&input.commission_pct) {
        return Err("Commissiepercentage moet tussen 0% en 100% liggen".into());
    }

    let threshold_met = input.measured_views >= input.min_views_threshold;
    let cpm_payout = if threshold_met && input.measured_views > 0 && input.cpm_rate_cents > 0 {
        let raw = (input.measured_views as i128).saturating_mul(input.cpm_rate_cents as i128) / 1000;
        raw.min(i64::MAX as i128) as Cents
    } else {
        0
    };

    let raw_payout: Cents = match input.deal_type.as_str() {
        "cpm" => cpm_payout,
        "flat_fee" => input.base_fee_cents,
        "bundle" => input.base_fee_cents,
        "affiliate" => ((input.attributed_revenue_cents as f64) * (input.commission_pct / 100.0)).round() as Cents,
        "hybrid" => input.base_fee_cents.saturating_add(cpm_payout),
        _ => 0,
    };

    let (payout_cents, capped) = if input.max_payout_cents > 0 && raw_payout > input.max_payout_cents {
        (input.max_payout_cents, true)
    } else {
        (raw_payout, false)
    };

    let effective_cpm_cents = if input.measured_views > 0 {
        let eff = (payout_cents as i128).saturating_mul(1000) / (input.measured_views as i128);
        Some(eff.min(i64::MAX as i128) as Cents)
    } else {
        None
    };

    let summary = match input.deal_type.as_str() {
        "cpm" if !threshold_met => format!(
            "Nog onder de minimale drempel ({} / {} weergaven) → uitbetaling €0,00.",
            input.measured_views, input.min_views_threshold
        ),
        "cpm" => format!(
            "{} weergaven × {}/1.000 = {}{}.",
            input.measured_views,
            euro(input.cpm_rate_cents),
            euro(payout_cents),
            if capped { format!(" (afgetopt op max. {})", euro(input.max_payout_cents)) } else { String::new() }
        ),
        "flat_fee" => format!("Vaste prijs: {} voor 1 plaatsing.", euro(payout_cents)),
        "bundle" => {
            let clips = input.bundle_clip_count.max(1);
            let per_clip = payout_cents / clips;
            format!("Bundel van {clips} clips voor {} ({} per clip).", euro(payout_cents), euro(per_clip))
        }
        "affiliate" => format!(
            "{:.1}% commissie over {} omzet = {}{}.",
            input.commission_pct,
            euro(input.attributed_revenue_cents),
            euro(payout_cents),
            if capped { format!(" (afgetopt op max. {})", euro(input.max_payout_cents)) } else { String::new() }
        ),
        "hybrid" => format!(
            "Basis {} + CPM-bonus {} = {}{}.",
            euro(input.base_fee_cents),
            euro(cpm_payout),
            euro(payout_cents),
            if capped { format!(" (afgetopt op max. {})", euro(input.max_payout_cents)) } else { String::new() }
        ),
        _ => String::new(),
    };

    Ok(DealCalcResult { deal_type: input.deal_type.clone(), payout_cents, capped, threshold_met, effective_cpm_cents, summary })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::store::set_emergency_stop;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let conn = db::open(&paths).unwrap();
        (dir, paths, conn)
    }

    #[test]
    fn campagne_aanmaken_utm_mediakit_en_assets() {
        let (_dir, paths, conn) = setup();
        let c = save_campaign(
            &conn,
            &paths,
            None,
            CampaignInput {
                name: "Zomer Lancering 2026".into(),
                product_name: "Arnet Hoodie".into(),
                website_url: "https://mijnmerk.nl/hoodie".into(),
                niche: "streetwear".into(),
                target_audience: "jongeren 18-30".into(),
                language: "nl".into(),
                country: "NL".into(),
                goal: "verkoop".into(),
                preferred_deal_model: "cpm".into(),
                max_budget_cents: 50_000,
                autonomy_mode: "batch".into(),
                status: Some("actief".into()),
            },
        )
        .unwrap();

        assert!(c.utm_base_url.contains("utm_source=arnet-exposure"));
        assert!(c.utm_base_url.contains("utm_campaign=exp-zomer-lancering-2026"));
        assert!(c.media_kit_markdown.contains("Arnet Hoodie"));
        assert!(c.media_kit_markdown.contains("€500,00"));

        let asset = add_asset(
            &conn,
            &paths,
            c.id,
            AssetInput {
                kind: "video".into(),
                source_path_or_url: "C:/videos/promo.mp4".into(),
                title: "Hoofd promo 15s".into(),
                caption: "Check onze nieuwe hoodie!".into(),
                hashtags: vec!["streetwear".into(), "#hoodie".into(), "streetwear".into()],
                duration_secs: Some(15.0),
            },
        )
        .unwrap();
        assert_eq!(asset.hashtags, vec!["#streetwear", "#hoodie"]);

        let ov = campaign_overview(&conn, c.id).unwrap();
        assert_eq!(ov.counts.assets, 1);
        assert_eq!(ov.remaining_budget_cents, 50_000);
        assert!(ov.campaign.media_kit_markdown.contains("Hoofd promo 15s"));

        delete_asset(&conn, &paths, asset.id).unwrap();
        assert_eq!(list_assets(&conn, c.id).unwrap().len(), 0);

        delete_campaign(&conn, &paths, c.id).unwrap();
        assert!(list_campaigns(&conn).unwrap().is_empty());
    }

    #[test]
    fn deal_calculator_alle_vijf_modellen_en_harde_cap() {
        // 1. CPM onder drempel -> 0
        let r1 = calculate_deal_payout(&DealCalcInput {
            deal_type: "cpm".into(),
            base_fee_cents: 0,
            cpm_rate_cents: 250,
            min_views_threshold: 10_000,
            max_payout_cents: 20_000,
            bundle_clip_count: 1,
            commission_pct: 0.0,
            measured_views: 4_500,
            attributed_revenue_cents: 0,
        })
        .unwrap();
        assert_eq!(r1.payout_cents, 0);
        assert!(!r1.threshold_met);

        // 2. CPM boven plafond -> hard afgetopt op max_payout_cents
        let r2 = calculate_deal_payout(&DealCalcInput {
            deal_type: "cpm".into(),
            base_fee_cents: 0,
            cpm_rate_cents: 300,
            min_views_threshold: 5_000,
            max_payout_cents: 25_000,
            bundle_clip_count: 1,
            commission_pct: 0.0,
            measured_views: 150_000,
            attributed_revenue_cents: 0,
        })
        .unwrap();
        assert_eq!(r2.payout_cents, 25_000);
        assert!(r2.capped);
        assert_eq!(r2.effective_cpm_cents, Some(166));

        // 3. Flat fee zonder weergaven -> effective_cpm = None (nooit 0 of deling door 0)
        let r3 = calculate_deal_payout(&DealCalcInput {
            deal_type: "flat_fee".into(),
            base_fee_cents: 15_000,
            cpm_rate_cents: 0,
            min_views_threshold: 0,
            max_payout_cents: 0,
            bundle_clip_count: 1,
            commission_pct: 0.0,
            measured_views: 0,
            attributed_revenue_cents: 0,
        })
        .unwrap();
        assert_eq!(r3.payout_cents, 15_000);
        assert_eq!(r3.effective_cpm_cents, None);

        // 4. Affiliate 15% over €1.000,00 = €150,00
        let r4 = calculate_deal_payout(&DealCalcInput {
            deal_type: "affiliate".into(),
            base_fee_cents: 0,
            cpm_rate_cents: 0,
            min_views_threshold: 0,
            max_payout_cents: 0,
            bundle_clip_count: 1,
            commission_pct: 15.0,
            measured_views: 50_000,
            attributed_revenue_cents: 100_000,
        })
        .unwrap();
        assert_eq!(r4.payout_cents, 15_000);

        // 5. Hybride: €50 basis + 20.000 views @ €2/1k (€40) = €90
        let r5 = calculate_deal_payout(&DealCalcInput {
            deal_type: "hybrid".into(),
            base_fee_cents: 5_000,
            cpm_rate_cents: 200,
            min_views_threshold: 5_000,
            max_payout_cents: 30_000,
            bundle_clip_count: 1,
            commission_pct: 0.0,
            measured_views: 20_000,
            attributed_revenue_cents: 0,
        })
        .unwrap();
        assert_eq!(r5.payout_cents, 9_000);
        assert!(!r5.capped);
    }

    #[test]
    fn noodstop_blokkeert_schrijfacties() {
        let (_dir, paths, conn) = setup();
        set_emergency_stop(&paths, true, "test").unwrap();
        let err = save_campaign(&conn, &paths, None, CampaignInput { name: "Test".into(), ..Default::default() }).unwrap_err();
        assert!(err.contains("noodstop"));
    }
}
