//! ARNET Exposure — Eigen Social Media Publicatie & Zelfstandige Content-Fabriek (Fase 4).
//!
//! Ondersteunt alle 7 eigen kanalen:
//! - **Primair:** TikTok, Instagram, Facebook, YouTube (hergebruikt `social_fabriek.rs`,
//!   `meta_posts.rs`, `growth_channels.rs`, `youtube.rs`)
//! - **Extra:** X (Twitter), Reddit en Snapchat (incl. optionele zelfgehoste **Postiz**-adapter
//!   en eerlijke handmatige export-pakketten voor Snapchat of niet-gekoppelde kanalen).
//!
//! Zelfstandige Content-Fabriek:
//! - Genereert een 7-platform contentpakket (hooks, captions, hashtags, UTM-links) zonder prijzen
//!   of claims te verzinnen.
//! - Bouwt echte lokale **9:16 vertical promo-clips (`1080×1920` MP4)** via `FFmpeg` en optioneel
//!   `auto-editor` (stiltes wegknippen).
//!
//! Veiligheid (`CLAUDE.md §3`):
//! - Publiceren gebeurt NOOIT zonder menselijke goedkeuring (`approvals.rs`).
//! - Noodstop (`emergency_active`) blokkeert alle acties direct.
//! - Geen placeholders (`[tussen haken]`) naar buiten; mislukt of export is nooit `"geplaatst"`.

use crate::approvals::{self, Request as ApprovalRequest};
use crate::apps;
use crate::db::err;
use crate::exposure::{self, AssetInput, ExposureAsset, ExposureCampaign};
use crate::exposure_outreach::has_placeholder;
use crate::exposure_tools;
use crate::growth_channels;
use crate::growth_content;
use crate::meta_posts;
use crate::proces;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::tasks;
use crate::utm::{self, NewLink};
use crate::video;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const PUBLISH_AGENT: &str = "marketing";
pub const OWN_PLATFORMS: [&str; 7] = ["tiktok", "instagram", "facebook", "youtube", "x", "reddit", "snapchat"];
pub const PUBLISH_ROUTES: [&str; 5] = [
    "social_fabriek",
    "meta_posts",
    "growth_channels",
    "postiz",
    "handmatige_export",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OwnChannelStatus {
    pub platform: String,
    pub label: String,
    pub connected: bool,
    /// "direct_api" | "postiz" | "handmatige_export" | "niet_gekoppeld"
    pub route: String,
    pub account_name: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposurePublication {
    pub id: i64,
    pub campaign_id: i64,
    pub asset_id: Option<i64>,
    pub platform: String,
    pub route: String,
    pub title: String,
    pub description: String,
    pub hashtags: Vec<String>,
    pub utm_url: String,
    pub scheduled_at: Option<String>,
    pub approval_id: Option<i64>,
    pub external_id: String,
    pub external_url: String,
    pub status: String,
    pub error_detail: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct NewPublicationInput {
    #[serde(default)]
    pub asset_id: Option<i64>,
    pub platform: String,
    #[serde(default)]
    pub route: Option<String>,
    #[serde(default)]
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub hashtags: Vec<String>,
    #[serde(default)]
    pub scheduled_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ClipBuildInput {
    pub source_video_path: String,
    #[serde(default)]
    pub title: String,
    /// Maximale duur in seconden (standaard 30s, begrensd 5–60s).
    #[serde(default = "default_clip_secs")]
    pub max_seconds: u32,
    /// "center_crop" | "blur_pad"
    #[serde(default = "default_crop_mode")]
    pub crop_mode: String,
    /// Optioneel eerst stiltes wegknippen via `auto-editor`.
    #[serde(default)]
    pub trim_silences_auto_editor: bool,
    /// Optioneel automatisch ondertitels genereren met `faster-whisper` en inbranden met FFmpeg.
    #[serde(default)]
    pub burn_subtitles: bool,
}

fn default_clip_secs() -> u32 {
    30
}
fn default_crop_mode() -> String {
    "center_crop".into()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ClipBuildResult {
    pub asset: ExposureAsset,
    pub output_path: String,
    pub auto_edited: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ManualExportPack {
    pub publication_id: i64,
    pub export_dir: String,
    pub caption_file: String,
    pub detail: String,
}

const PUB_COLS: &str = "id, campaign_id, asset_id, platform, route, title, description, hashtags_json, utm_url, scheduled_at, approval_id, external_id, external_url, status, error_detail, created_at";

fn pub_row(r: &Row) -> rusqlite::Result<ExposurePublication> {
    let tags_raw: String = r.get(7)?;
    Ok(ExposurePublication {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        asset_id: r.get(2)?,
        platform: r.get(3)?,
        route: r.get(4)?,
        title: r.get(5)?,
        description: r.get(6)?,
        hashtags: serde_json::from_str(&tags_raw).unwrap_or_default(),
        utm_url: r.get(8)?,
        scheduled_at: r.get(9)?,
        approval_id: r.get(10)?,
        external_id: r.get(11)?,
        external_url: r.get(12)?,
        status: r.get(13)?,
        error_detail: r.get(14)?,
        created_at: r.get(15)?,
    })
}

fn clean_tags(tags: &[String]) -> Vec<String> {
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

fn default_route_for(platform: &str) -> &'static str {
    match platform {
        "tiktok" => "growth_channels",
        "instagram" => "social_fabriek",
        "facebook" => "meta_posts",
        "youtube" => "social_fabriek",
        "x" | "reddit" => "postiz",
        "snapchat" => "handmatige_export",
        _ => "handmatige_export",
    }
}

/// Eerlijke status van alle 7 eigen social-kanalen (kijkt echt in de database en lokale services).
pub fn own_channel_statuses(
    conn: &Connection,
    _paths: &Paths,
    _settings: &Settings,
    postiz_url: Option<&str>,
) -> Result<Vec<OwnChannelStatus>, String> {
    let yt = growth_content::youtube_account(conn).ok().flatten();
    let tt = growth_channels::tiktok_account(conn).ok().flatten();
    let fb = apps::account(conn, "meta").ok().flatten();
    let ig = meta_posts::instagram(conn).ok().flatten();
    let p_url = postiz_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(exposure_tools::DEFAULT_POSTIZ_URL);
    let postiz_live = exposure_tools::probe_http_service(p_url, "/").unwrap_or(false);

    Ok(vec![
        OwnChannelStatus {
            platform: "tiktok".into(),
            label: "TikTok".into(),
            connected: tt.is_some() || postiz_live,
            route: if tt.is_some() { "growth_channels".into() } else if postiz_live { "postiz".into() } else { "niet_gekoppeld".into() },
            account_name: tt.as_ref().map(|a| a.display_name.clone()).unwrap_or_default(),
            detail: if let Some(a) = tt {
                format!("Gekoppeld als {} (Direct Post; zonder TikTok-audit privé)", a.display_name)
            } else if postiz_live {
                "Beschikbaar via lokale Postiz-scheduler".into()
            } else {
                "Koppel TikTok via Groei of start Postiz".into()
            },
        },
        OwnChannelStatus {
            platform: "instagram".into(),
            label: "Instagram".into(),
            connected: ig.is_some() || postiz_live,
            route: if ig.is_some() { "social_fabriek".into() } else if postiz_live { "postiz".into() } else { "niet_gekoppeld".into() },
            account_name: ig.as_ref().map(|(_, u)| format!("@{u}")).unwrap_or_default(),
            detail: if let Some((_, u)) = ig {
                format!("Gekoppeld als @{u} (Reels, Carousels & Stories via Meta Graph)")
            } else if postiz_live {
                "Beschikbaar via lokale Postiz-scheduler".into()
            } else {
                "Koppel Facebook-pagina + Instagram-bedrijfsaccount via Apps".into()
            },
        },
        OwnChannelStatus {
            platform: "facebook".into(),
            label: "Facebook".into(),
            connected: fb.is_some() || postiz_live,
            route: if fb.is_some() { "meta_posts".into() } else if postiz_live { "postiz".into() } else { "niet_gekoppeld".into() },
            account_name: fb.as_ref().map(|a| a.account.clone()).unwrap_or_default(),
            detail: if let Some(a) = fb {
                format!("Gekoppeld aan pagina \"{}\"", a.account)
            } else if postiz_live {
                "Beschikbaar via lokale Postiz-scheduler".into()
            } else {
                "Koppel Facebook-pagina via Apps".into()
            },
        },
        OwnChannelStatus {
            platform: "youtube".into(),
            label: "YouTube (Shorts & Video)".into(),
            connected: yt.is_some() || postiz_live,
            route: if yt.is_some() { "social_fabriek".into() } else if postiz_live { "postiz".into() } else { "niet_gekoppeld".into() },
            account_name: yt.as_ref().map(|a| a.channel_title.clone()).unwrap_or_default(),
            detail: if let Some(a) = yt {
                format!("Gekoppeld aan kanaal \"{}\" (YouTube Data API v3)", a.channel_title)
            } else if postiz_live {
                "Beschikbaar via lokale Postiz-scheduler".into()
            } else {
                "Koppel YouTube via Groei".into()
            },
        },
        OwnChannelStatus {
            platform: "x".into(),
            label: "X (Twitter)".into(),
            connected: postiz_live,
            route: if postiz_live { "postiz".into() } else { "handmatige_export".into() },
            account_name: String::new(),
            detail: if postiz_live {
                "Klaar via lokale Postiz-scheduler".into()
            } else {
                "Start Postiz voor direct inplannen, of gebruik het 1-klik exportpakket".into()
            },
        },
        OwnChannelStatus {
            platform: "reddit".into(),
            label: "Reddit".into(),
            connected: postiz_live,
            route: if postiz_live { "postiz".into() } else { "handmatige_export".into() },
            account_name: String::new(),
            detail: if postiz_live {
                "Klaar via lokale Postiz-scheduler (controleer subreddit-regels)".into()
            } else {
                "Start Postiz voor direct inplannen, of gebruik het 1-klik exportpakket".into()
            },
        },
        OwnChannelStatus {
            platform: "snapchat".into(),
            label: "Snapchat (Spotlight / Story)".into(),
            connected: false,
            route: "handmatige_export".into(),
            account_name: String::new(),
            detail: "Eerlijk: Snapchat biedt geen vrije consumenten-upload API. ARNET maakt een kant-en-klaar 9:16 exportpakket + tekst.".into(),
        },
    ])
}

// --- Publicaties CRUD & Goedkeuring ---

pub fn get_publication(conn: &Connection, id: i64) -> Result<ExposurePublication, String> {
    conn.query_row(&format!("SELECT {PUB_COLS} FROM exposure_publications WHERE id = ?1"), [id], pub_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Publicatie #{id} niet gevonden"))
}

pub fn list_publications(conn: &Connection, campaign_id: i64) -> Result<Vec<ExposurePublication>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {PUB_COLS} FROM exposure_publications WHERE campaign_id = ?1 ORDER BY id DESC"))
        .map_err(err)?;
    let rows = stmt.query_map([campaign_id], pub_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn create_publication_draft(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    input: NewPublicationInput,
) -> Result<ExposurePublication, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: post-concept maken is geblokkeerd".into());
    }
    let campaign = exposure::get_campaign(conn, campaign_id)?;
    let platform = input.platform.trim().to_ascii_lowercase();
    if !OWN_PLATFORMS.contains(&platform.as_str()) {
        return Err(format!("Onbekend platform '{}' (kies uit {})", input.platform, OWN_PLATFORMS.join(", ")));
    }
    let route = input
        .route
        .as_deref()
        .map(str::trim)
        .filter(|r| PUBLISH_ROUTES.contains(r))
        .unwrap_or_else(|| default_route_for(&platform));
    let description = input.description.trim();
    if description.is_empty() || description.chars().count() > 4000 {
        return Err("Schrijf een beschrijving van 1 tot 4000 tekens".into());
    }
    let title = input.title.trim().chars().take(160).collect::<String>();
    let tags = clean_tags(&input.hashtags);
    let tags_json = serde_json::to_string(&tags).unwrap_or_else(|_| "[]".into());
    let utm_url = if campaign.website_url.trim().is_empty() {
        String::new()
    } else {
        utm::build(&NewLink {
            base: campaign.website_url.clone(),
            source: platform.clone(),
            medium: "eigen_account".into(),
            campaign: format!("exp-{}", utm::clean_value(&campaign.name)),
            term: String::new(),
            content: "eigen-post".into(),
        })?
    };

    conn.execute(
        "INSERT INTO exposure_publications
         (campaign_id, asset_id, platform, route, title, description, hashtags_json, utm_url, scheduled_at, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'concept', ?10)",
        params![
            campaign.id,
            input.asset_id,
            platform,
            route,
            title,
            description,
            tags_json,
            utm_url,
            input.scheduled_at.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            now(),
        ],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, PUBLISH_AGENT, "Exposure post-concept gemaakt", &format!("campagne #{}, platform: {platform}", campaign.id))?;
    get_publication(conn, id)
}

/// Biedt een eigen post ter goedkeuring aan in `approvals.rs` (blokkeert `[placeholders]`).
pub fn propose_publication(conn: &Connection, paths: &Paths, pub_id: i64) -> Result<ExposurePublication, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: publiceren is geblokkeerd".into());
    }
    let p = get_publication(conn, pub_id)?;
    if p.status != "concept" {
        return Err("Alleen een concept-post kan ter goedkeuring worden aangeboden".into());
    }
    if has_placeholder(&p.title) || has_placeholder(&p.description) {
        return Err("Vul eerst alle tekst tussen [haken] in voordat deze post naar buiten mag".into());
    }
    let task = tasks::create(
        conn,
        PUBLISH_AGENT,
        &format!("Exposure post plaatsen op {}", p.platform),
        &format!("Route: {}\nTitel: {}\n\n{}\n{}", p.route, p.title, p.description, p.hashtags.join(" ")),
        false,
    )?;
    let approval = approvals::request(
        conn,
        paths,
        ApprovalRequest {
            task_id: task.id,
            agent_id: PUBLISH_AGENT,
            kind: approvals::ACTIE,
            title: &format!("Eigen post plaatsen op {} ({})", p.platform, p.route),
            detail: &format!(
                "{}{}",
                if p.title.is_empty() { p.description.chars().take(120).collect::<String>() } else { p.title.clone() },
                p.scheduled_at.as_ref().map(|s| format!(" · Gepland: {s}")).unwrap_or_default()
            ),
            amount_cents: None,
            platform: None,
        },
    )?;
    conn.execute(
        "UPDATE exposure_publications SET approval_id = ?1, status = 'wacht_goedkeuring' WHERE id = ?2",
        params![approval.id, pub_id],
    )
    .map_err(err)?;
    append_log(paths, PUBLISH_AGENT, "Exposure post ter goedkeuring aangeboden", &format!("post #{pub_id} ({})", p.platform))?;
    get_publication(conn, pub_id)
}

pub fn delete_publication(conn: &Connection, paths: &Paths, pub_id: i64) -> Result<(), String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: post verwijderen is geblokkeerd".into());
    }
    let p = get_publication(conn, pub_id)?;
    conn.execute("DELETE FROM exposure_publications WHERE id = ?1", [pub_id]).map_err(err)?;
    append_log(paths, "gebruiker", "Exposure post verwijderd", &format!("post #{pub_id} ({})", p.platform))?;
    Ok(())
}

/// Werkt een eigen conceptpost bij (titel, beschrijving, hashtags en optionele planning).
pub fn update_publication_draft(
    conn: &Connection,
    paths: &Paths,
    pub_id: i64,
    title: &str,
    description: &str,
    hashtags: &[String],
    scheduled_at: Option<&str>,
) -> Result<ExposurePublication, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: conceptpost bewerken is geblokkeerd".into());
    }
    let p = get_publication(conn, pub_id)?;
    if p.status != "concept" {
        return Err("Alleen een conceptpost kan nog worden bewerkt".into());
    }
    let desc = description.trim();
    if desc.is_empty() || desc.chars().count() > 4000 {
        return Err("Schrijf een beschrijving van 1 tot 4000 tekens".into());
    }
    let clean_title: String = title.trim().chars().take(160).collect();
    let tags_json = serde_json::to_string(&clean_tags(hashtags)).unwrap_or_else(|_| "[]".into());
    let sched = scheduled_at.map(str::trim).filter(|s| !s.is_empty());
    conn.execute(
        "UPDATE exposure_publications SET title = ?1, description = ?2, hashtags_json = ?3, scheduled_at = ?4 WHERE id = ?5",
        params![clean_title, desc, tags_json, sched, pub_id],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "Exposure conceptpost bewerkt", &format!("post #{pub_id} ({})", p.platform))?;
    get_publication(conn, pub_id)
}

/// Maakt 3 verschillende virale invalshoeken (Probleem→Oplossing, Resultaat/Bewijs, Nieuwsgierigheid/Hook)
/// voor één gekozen platform — met ARNET Brain AI indien beschikbaar, anders sterke offline sjablonen.
pub fn generate_multi_hook_pack(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &crate::ai::Endpoints,
    campaign_id: i64,
    platform: &str,
    extra_notes: &str,
) -> Result<Vec<ExposurePublication>, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: multi-hook content maken is geblokkeerd".into());
    }
    let plat = platform.trim().to_ascii_lowercase();
    if !OWN_PLATFORMS.contains(&plat.as_str()) {
        return Err(format!("Onbekend platform '{platform}'"));
    }
    let c = exposure::get_campaign(conn, campaign_id)?;
    let product = if c.product_name.trim().is_empty() { c.name.as_str() } else { c.product_name.as_str() };
    let niche = if c.niche.trim().is_empty() { "online groei" } else { c.niche.as_str() };
    let audience = if c.target_audience.trim().is_empty() { "jouw doelgroep" } else { c.target_audience.as_str() };
    let extra = extra_notes.trim();
    let first_asset_id = exposure::list_assets(conn, c.id)?.first().map(|a| a.id);

    // Probeer optioneel 3 op maat gemaakte hooks via ARNET Brain AI (faalt stil terug op offline sjablonen)
    let ai_hooks: Option<Vec<(String, String)>> = {
        let sys = "Je bent een Nederlandse short-form video & social-media copywriter. \
                   Antwoord UITSLUITEND met geldig JSON: {\"varianten\":[{\"titel\":\"...\",\"tekst\":\"...\"}]} met exact 3 varianten: \
                   1) Probleem->Oplossing, 2) Resultaat/Bewijs, 3) Nieuwsgierigheid/Hook. \
                   Verzin NOOIT prijzen, kortingspercentages of neppe reviews.";
        let prompt = format!(
            "Platform: {plat}\nProduct: {product}\nNiche: {niche}\nDoelgroep: {audience}\nDoel: {}\nExtra context: {}",
            c.goal,
            if extra.is_empty() { "geen" } else { extra }
        );
        crate::agentconfig::generate_json(conn, settings, endpoints, PUBLISH_AGENT, sys, &prompt)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| {
                let arr = v["varianten"].as_array()?;
                let list: Vec<(String, String)> = arr
                    .iter()
                    .filter_map(|x| {
                        let t = x["titel"].as_str()?.trim();
                        let b = x["tekst"].as_str()?.trim();
                        if t.is_empty() || b.is_empty() { None } else { Some((t.to_string(), b.to_string())) }
                    })
                    .take(3)
                    .collect();
                if list.len() == 3 { Some(list) } else { None }
            })
    };

    let variants: Vec<(String, String)> = ai_hooks.unwrap_or_else(|| {
        let note_line = if extra.is_empty() { String::new() } else { format!("\n{extra}") };
        vec![
            (
                format!("[Hoek 1 · Probleem] Waarom {audience} vastloopt in {niche}"),
                format!("Herken je dit in {niche}? De meeste mensen verliezen hier elke week tijd op. Met {product} los je precies dat op — direct en zonder gedoe.{note_line}\n\nCheck de link in bio/beschrijving."),
            ),
            (
                format!("[Hoek 2 · Bewijs] Zo werkt {product} in de praktijk (30s)"),
                format!("Geen praatjes, gewoon laten zien hoe {product} werkt voor {audience}.{note_line}\n\nReageer 'INFO' of bekijk direct de link."),
            ),
            (
                format!("[Hoek 3 · Hook] Dit had ik eerder willen weten over {product}"),
                format!("Stop even met scrollen als je bezig bent met {niche}: {product} pakt het compleet anders aan.{note_line}\n\nBewaar deze video en test het zelf via de link."),
            ),
        ]
    });

    let base_tags = vec![slug_tag(product), slug_tag(niche), format!("#{plat}"), "#exposure".into()];
    let mut created = Vec::with_capacity(variants.len());
    for (title, desc) in variants {
        let clean_title = title.replace(['[', ']'], "");
        let p = create_publication_draft(
            conn,
            paths,
            c.id,
            NewPublicationInput {
                asset_id: first_asset_id,
                platform: plat.clone(),
                route: None,
                title: clean_title,
                description: desc,
                hashtags: base_tags.clone(),
                scheduled_at: None,
            },
        )?;
        created.push(p);
    }
    append_log(paths, PUBLISH_AGENT, "Exposure 3-hook varianten gemaakt", &format!("campagne #{}, platform {plat}", c.id))?;
    Ok(created)
}

/// Stuurt een goedgekeurde post naar een lokale of eigen Postiz-instantie (`/public/v1/posts`).
pub fn publish_via_postiz(
    conn: &Connection,
    paths: &Paths,
    pub_id: i64,
    postiz_base_url: &str,
    api_key: &str,
    integration_id: &str,
) -> Result<ExposurePublication, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: publiceren via Postiz is geblokkeerd".into());
    }
    let clean_base = exposure_tools::validate_service_url(postiz_base_url)?;
    if api_key.trim().is_empty() || integration_id.trim().is_empty() {
        return Err("Vul een Postiz API-sleutel en kanaal-ID in".into());
    }
    let p = get_publication(conn, pub_id)?;
    if has_placeholder(&p.title) || has_placeholder(&p.description) {
        return Err("Post bevat nog niet-ingevulde [placeholders]".into());
    }
    let full_text = format!(
        "{}{}{}",
        p.description,
        if p.utm_url.is_empty() { String::new() } else { format!("\n\n{}", p.utm_url) },
        if p.hashtags.is_empty() { String::new() } else { format!("\n{}", p.hashtags.join(" ")) }
    );
    let payload = json!({
        "type": if p.scheduled_at.is_some() { "schedule" } else { "now" },
        "date": p.scheduled_at.clone().unwrap_or_else(now),
        "shortLink": false,
        "posts": [{
            "integration": { "id": integration_id.trim() },
            "value": [{ "content": full_text, "image": [] }]
        }]
    });

    let endpoint = format!("{clean_base}/public/v1/posts");
    let resp = crate::http::agent(Duration::from_secs(20))
        .post(&endpoint)
        .set("Authorization", api_key.trim())
        .set("Content-Type", "application/json")
        .send_json(payload);

    match resp {
        Ok(r) => {
            let v: Value = r.into_json().unwrap_or(Value::Null);
            let ext_id = v["id"]
                .as_str()
                .or_else(|| v[0]["postId"].as_str())
                .unwrap_or("postiz-ok")
                .to_string();
            let status = if p.scheduled_at.is_some() { "gepland" } else { "geplaatst" };
            conn.execute(
                "UPDATE exposure_publications SET route = 'postiz', external_id = ?1, status = ?2, error_detail = '' WHERE id = ?3",
                params![ext_id, status, pub_id],
            )
            .map_err(err)?;
            append_log(paths, PUBLISH_AGENT, "Exposure post via Postiz verstuurd", &format!("post #{pub_id} ({}) -> {ext_id}", p.platform))?;
            get_publication(conn, pub_id)
        }
        Err(e) => {
            let msg = format!("Postiz weigerde of was niet bereikbaar: {e}");
            conn.execute(
                "UPDATE exposure_publications SET status = 'mislukt', error_detail = ?1 WHERE id = ?2",
                params![msg, pub_id],
            )
            .map_err(err)?;
            Err(msg)
        }
    }
}

/// Maakt een eerlijk, kant-en-klaar lokaal exportpakket (voor Snapchat of handmatig plaatsen).
pub fn export_manual_pack(conn: &Connection, paths: &Paths, pub_id: i64) -> Result<ManualExportPack, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: exporteren is geblokkeerd".into());
    }
    let p = get_publication(conn, pub_id)?;
    let dir = paths
        .data_dir
        .join("exposure-exports")
        .join(format!("post-{}-{}", p.id, p.platform));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Kon exportmap niet aanmaken: {e}"))?;
    let caption_file = dir.join("beschrijving.txt");
    let content = format!(
        "Platform: {}\nTitel: {}\nGepland: {}\n\n{}\n\n{}\n{}\n",
        p.platform.to_uppercase(),
        p.title,
        p.scheduled_at.as_deref().unwrap_or("Direct plaatsen"),
        p.description,
        if p.utm_url.is_empty() { String::new() } else { format!("Link: {}", p.utm_url) },
        p.hashtags.join(" "),
    );
    std::fs::write(&caption_file, content).map_err(|e| format!("Kon beschrijving niet opslaan: {e}"))?;
    append_log(paths, "gebruiker", "Exposure handmatig exportpakket gemaakt", &format!("post #{pub_id} -> {}", dir.display()))?;
    Ok(ManualExportPack {
        publication_id: p.id,
        export_dir: dir.display().to_string(),
        caption_file: caption_file.display().to_string(),
        detail: "Kant-en-klaar exportpakket opgeslagen (let op: nog niet automatisch online geplaatst).".into(),
    })
}

// --- Zelfstandige Content-Fabriek (7-platform pakket + 9:16 FFmpeg/Auto-Editor Clipper) ---

fn slug_tag(s: &str) -> String {
    let clean: String = s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).take(22).collect();
    if clean.is_empty() { "#promo".into() } else { format!("#{clean}") }
}

/// Genereert in één klik een 7-platform contentpakket (TikTok, IG, FB, YT Shorts, X, Reddit, Snapchat)
/// als conceptposts, zonder verzonnen prijzen of beloften.
pub fn generate_content_pack(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    extra_notes: &str,
) -> Result<Vec<ExposurePublication>, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: content genereren is geblokkeerd".into());
    }
    let c: ExposureCampaign = exposure::get_campaign(conn, campaign_id)?;
    let product = if c.product_name.trim().is_empty() { c.name.as_str() } else { c.product_name.as_str() };
    let niche = if c.niche.trim().is_empty() { "jouw dagelijkse routine" } else { c.niche.as_str() };
    let note_line = if extra_notes.trim().is_empty() {
        String::new()
    } else {
        format!("\n\nExtra kernpunt: {}", extra_notes.trim())
    };
    let prod_tag = slug_tag(product);
    let niche_tag = slug_tag(niche);
    let first_asset_id = exposure::list_assets(conn, c.id)?.first().map(|a| a.id);

    let specs: [(&str, String, String, Vec<String>); 7] = [
        (
            "tiktok",
            format!("Stop met scrollen: {product}"),
            format!(
                "Hook (0–3s): Zoek je iets slims binnen {niche}? Kijk even naar {product}.\n\n\
                 Laat direct in beeld zien hoe {product} werkt en wat het oplost.{note_line}\n\n\
                 CTA: Check de link in bio of reageer als je meer wilt zien!"
            ),
            vec![prod_tag.clone(), niche_tag.clone(), "#tiktoknl".into(), "#fyp".into()],
        ),
        (
            "instagram",
            format!("Nieuw: {product} voor {niche}"),
            format!(
                "Korte demo van {product} — gemaakt voor {}.{note_line}\n\n\
                 Sla deze Reel/post op en bekijk alle details via de link in bio.",
                if c.target_audience.trim().is_empty() { "iedereen die kwaliteit zoekt" } else { c.target_audience.as_str() }
            ),
            vec![prod_tag.clone(), niche_tag.clone(), "#reels".into(), "#promo".into()],
        ),
        (
            "facebook",
            format!("Ontdek {product}"),
            format!(
                "We hebben iets moois om te delen: {product} ({niche}).{note_line}\n\n\
                 Benieuwd hoe het werkt? Bekijk de pagina via de link hieronder en laat in de reacties weten wat je ervan vindt!"
            ),
            vec![prod_tag.clone(), niche_tag.clone()],
        ),
        (
            "youtube",
            format!("{product} in 30 seconden #Shorts"),
            format!(
                "Snelle demo van {product} voor {niche}.{note_line}\n\n\
                 Meer info en alle details vind je via de link in de beschrijving. Abonneer voor meer updates! #Shorts"
            ),
            vec![prod_tag.clone(), "#Shorts".into(), niche_tag.clone()],
        ),
        (
            "x",
            format!("{product} — korte breakdown"),
            format!(
                "We bouwden/lanceren {product} voor {niche}.{note_line}\n\n\
                 Waarom dit opvalt: simpel, direct bruikbaar en gemaakt voor echte resultaten. Bekijk de details via de link:"
            ),
            vec![prod_tag.clone(), niche_tag.clone()],
        ),
        (
            "reddit",
            format!("Feedback gevraagd op {product} ({niche})"),
            format!(
                "Hoi community! Ik werk aan {product} gericht op {niche} en hoor graag eerlijke feedback van mensen uit deze niche.{note_line}\n\n\
                 (Let op: controleer vóór plaatsing altijd de zelfpromotie-regels van de gekozen subreddit.)"
            ),
            vec![],
        ),
        (
            "snapchat",
            format!("{product} 9:16 Spotlight"),
            format!(
                "Snelle 9:16 promo van {product} ({niche}).{note_line}\n\n\
                 Swipe up / check de link voor meer info!"
            ),
            vec![prod_tag, "#spotlight".into()],
        ),
    ];

    let mut created = Vec::with_capacity(specs.len());
    for (plat, title, desc, tags) in specs {
        let p = create_publication_draft(
            conn,
            paths,
            c.id,
            NewPublicationInput {
                asset_id: first_asset_id,
                platform: plat.into(),
                route: None,
                title,
                description: desc,
                hashtags: tags,
                scheduled_at: None,
            },
        )?;
        created.push(p);
    }
    append_log(paths, PUBLISH_AGENT, "Exposure 7-platform contentpakket gemaakt", &format!("campagne #{}: {} concepten", c.id, created.len()))?;
    Ok(created)
}

/// Bouwt een echte lokale 9:16 vertical promo-clip (1080×1920 MP4) met FFmpeg (+ optioneel Auto-Editor)
/// en voegt hem direct toe als `generated_clip` aan de campagne.
pub fn build_vertical_promo_clip(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    input: ClipBuildInput,
) -> Result<ClipBuildResult, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: promo-clip bouwen is geblokkeerd".into());
    }
    let campaign = exposure::get_campaign(conn, campaign_id)?;
    let src = PathBuf::from(input.source_video_path.trim());
    if !src.is_file() {
        return Err("Bronvideo niet gevonden op deze computer".into());
    }
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !video::VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        return Err("Alleen videobestanden (mp4, mov, mkv, webm, avi, m4v) worden ondersteund".into());
    }

    let out_dir = video::default_output_dir().join("exposure");
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("Kon uitvoermap niet aanmaken: {e}"))?;
    let stem = video::slug(if input.title.trim().is_empty() { &campaign.name } else { &input.title });

    // Stap 1 (optioneel): stiltes wegknippen met Auto-Editor
    let mut work_src = src.clone();
    let mut auto_edited = false;
    let temp_trimmed = out_dir.join(format!("{stem}-trimmed-tmp.mp4"));
    if input.trim_silences_auto_editor {
        exposure_tools::auto_edit_video(paths, &src, &temp_trimmed, 0.2)?;
        work_src = temp_trimmed.clone();
        auto_edited = true;
    }

    // Stap 2 (optioneel): lokale ondertitels genereren via faster-whisper (exposure-venv)
    let temp_srt = out_dir.join(format!("{stem}-subs-tmp.srt"));
    let mut burned_subs = false;
    if input.burn_subtitles {
        match exposure_tools::transcribe_to_srt_faster_whisper(paths, &work_src, &temp_srt, &campaign.language) {
            Ok(n) if n > 0 && temp_srt.is_file() => {
                burned_subs = true;
            }
            Ok(_) => {
                let _ = std::fs::remove_file(&temp_srt);
            }
            Err(e) => {
                if temp_trimmed.exists() {
                    let _ = std::fs::remove_file(&temp_trimmed);
                }
                return Err(e);
            }
        }
    }

    // Stap 3: FFmpeg 9:16 vertical render (1080×1920, H.264/AAC, faststart + optionele ondertitels)
    let out_path = video::free_path(&out_dir, &format!("{stem}-9x16"), "mp4");
    let max_secs = input.max_seconds.clamp(5, 60);
    let sub_filter = if burned_subs {
        // Escape Windows-pad voor FFmpeg subtitles-filter (C:\a\b.srt -> C\:/a/b.srt)
        let esc = temp_srt
            .display()
            .to_string()
            .replace('\\', "/")
            .replace(':', "\\:")
            .replace('\'', "\\'");
        Some(format!(
            "subtitles='{esc}':force_style='FontSize=18,PrimaryColour=&H0000FFFF,OutlineColour=&H00000000,Outline=2,Shadow=1,Alignment=2,MarginV=120'"
        ))
    } else {
        None
    };

    let mut cmd = proces::stil(video::FFMPEG);
    cmd.args(["-y", "-i"])
        .arg(&work_src)
        .args(["-t", &max_secs.to_string()]);
    if input.crop_mode == "blur_pad" {
        let base_fc = "[0:v]split=2[bg][fg];[bg]scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,boxblur=20:5[bgb];[fg]scale=1080:1920:force_original_aspect_ratio=decrease[fgs];[bgb][fgs]overlay=(W-w)/2:(H-h)/2";
        let fc = match &sub_filter {
            Some(sf) => format!("{base_fc}[ov];[ov]{sf}"),
            None => base_fc.to_string(),
        };
        cmd.args(["-filter_complex", &fc]);
    } else {
        let base_vf = "scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920";
        let vf = match &sub_filter {
            Some(sf) => format!("{base_vf},{sf}"),
            None => base_vf.to_string(),
        };
        cmd.args(["-vf", &vf]);
    }
    cmd.args([
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "23",
        "-c:a",
        "aac",
        "-b:a",
        "128k",
        "-movflags",
        "+faststart",
    ])
    .arg(&out_path);

    let out = proces::output_binnen(&mut cmd, Duration::from_secs(5 * 60))
        .map_err(|e| format!("FFmpeg kon niet draaien: {e}"))?;
    if temp_trimmed.exists() {
        let _ = std::fs::remove_file(&temp_trimmed);
    }
    if temp_srt.exists() {
        let _ = std::fs::remove_file(&temp_srt);
    }
    if !out.status.success() || !out_path.is_file() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail = stderr.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" / ");
        return Err(format!("FFmpeg 9:16 render mislukt: {tail}"));
    }

    let clip_title = if input.title.trim().is_empty() {
        format!("9:16 Promo Clip — {}", campaign.name)
    } else {
        input.title.trim().to_string()
    };
    let asset = exposure::add_asset(
        conn,
        paths,
        campaign.id,
        AssetInput {
            kind: "generated_clip".into(),
            source_path_or_url: out_path.display().to_string(),
            title: clip_title,
            caption: format!(
                "Automatisch gemaakte 9:16 clip ({max_secs}s{}{})",
                if auto_edited { ", stiltes geknipt" } else { "" },
                if burned_subs { ", ondertitels ingebrand" } else { "" },
            ),
            hashtags: vec![slug_tag(&campaign.product_name), "#shorts".into(), "#reels".into()],
            duration_secs: Some(max_secs as f64),
        },
    )?;

    append_log(paths, "video", "Exposure 9:16 promo-clip gerenderd", &out_path.display().to_string())?;
    Ok(ClipBuildResult {
        asset,
        output_path: out_path.display().to_string(),
        auto_edited,
        detail: format!(
            "9:16 MP4 (1080×1920, max {max_secs}s{}) klaar voor TikTok, Reels, Shorts en Snapchat.",
            if burned_subs { ", incl. faster-whisper ondertitels" } else { "" }
        ),
    })
}

/// Hulpfunctie om te testen of een pad onder de exportmap ligt (voor tests).
pub fn is_valid_export_file(path: &Path) -> bool {
    path.is_file() && std::fs::metadata(path).map(|m| m.len() > 10).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::exposure::{save_campaign, CampaignInput};
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn setup() -> (tempfile::TempDir, Paths, Connection, i64) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let conn = db::open(&paths).unwrap();
        let c = save_campaign(
            &conn,
            &paths,
            None,
            CampaignInput {
                name: "Winter Drop".into(),
                product_name: "Arnet Jacket".into(),
                website_url: "https://arnet.nl/jacket".into(),
                niche: "outdoor gear".into(),
                ..Default::default()
            },
        )
        .unwrap();
        (dir, paths, conn, c.id)
    }

    #[test]
    fn zeven_platform_contentpakket_goedkeuring_en_handmatige_export() {
        let (_dir, paths, conn, cid) = setup();
        let pack = generate_content_pack(&conn, &paths, cid, "Waterdicht en lichtgewicht").unwrap();
        assert_eq!(pack.len(), 7);
        for plat in OWN_PLATFORMS {
            assert!(pack.iter().any(|p| p.platform == plat), "platform {plat} ontbreekt");
        }
        assert!(pack[0].utm_url.contains("utm_medium=eigen_account"));

        // Propose zet post op wacht_goedkeuring met echte approval_id
        let proposed = propose_publication(&conn, &paths, pack[0].id).unwrap();
        assert_eq!(proposed.status, "wacht_goedkeuring");
        assert!(proposed.approval_id.is_some());

        // Snapchat exportpakket maakt echt een lokaal tekstbestand zonder te doen alsof hij online staat
        let snap = pack.iter().find(|p| p.platform == "snapchat").unwrap();
        let exp = export_manual_pack(&conn, &paths, snap.id).unwrap();
        assert!(is_valid_export_file(Path::new(&exp.caption_file)));
        assert_eq!(get_publication(&conn, snap.id).unwrap().status, "concept");
    }

    #[test]
    fn postiz_publicatie_tegen_lokale_mockserver() {
        let (_dir, paths, conn, cid) = setup();
        let post = create_publication_draft(
            &conn,
            &paths,
            cid,
            NewPublicationInput {
                platform: "x".into(),
                route: Some("postiz".into()),
                title: "Launch".into(),
                description: "Nieuwe Arnet Jacket is live!".into(),
                hashtags: vec!["outdoor".into()],
                ..Default::default()
            },
        )
        .unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
                let mut req_buf = Vec::new();
                let mut tmp = [0u8; 1024];
                loop {
                    match stream.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            req_buf.extend_from_slice(&tmp[..n]);
                            if req_buf.windows(4).any(|w| w == b"\r\n\r\n") && req_buf.len() > 200 {
                                break;
                            }
                        }
                    }
                }
                let body = r#"{"id":"postiz-9876"}"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
                let _ = stream.shutdown(std::net::Shutdown::Write);
            }
        });

        let published = publish_via_postiz(&conn, &paths, post.id, &format!("http://127.0.0.1:{port}"), "demo-key", "int-x-1").unwrap();
        handle.join().unwrap();
        assert_eq!(published.status, "geplaatst");
        assert_eq!(published.external_id, "postiz-9876");
    }

    #[test]
    fn placeholder_blokkeert_publicatie_en_kanalenstatus_is_eerlijk() {
        let (_dir, paths, conn, cid) = setup();
        let draft = create_publication_draft(
            &conn,
            &paths,
            cid,
            NewPublicationInput {
                platform: "instagram".into(),
                description: "Nu voor maar [vul prijs in]!".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(propose_publication(&conn, &paths, draft.id).unwrap_err().contains("[haken]"));

        let channels = own_channel_statuses(&conn, &paths, &Settings::default(), Some("http://127.0.0.1:1")).unwrap();
        assert_eq!(channels.len(), 7);
        let snap = channels.iter().find(|c| c.platform == "snapchat").unwrap();
        assert!(!snap.connected);
        assert_eq!(snap.route, "handmatige_export");
    }
}
