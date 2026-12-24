//! ARNET Exposure — Clipper-, Creator-, Pagina- & Community-Discovery (Fase 3).
//!
//! Zoekt gericht over 6 platforms: **TikTok, YouTube, Instagram, X (Twitter), Snapchat en Reddit**.
//!
//! Principes (`CLAUDE.md §3` & B208):
//! - Hergebruikt `zoeken::zoek_met_bronnen` (eigen SearXNG → Brave → DuckDuckGo/Wikipedia),
//!   publieke Reddit subreddit-zoek-API en `exposure_tools::fetch_media_metadata` (`yt-dlp`).
//! - Verzint NOOIT volgers, weergaven of e-mailadressen: ontbrekende cijfers blijven `None`
//!   ("onbekend"), nooit `0`.
//! - Respecteert de noodstop (`emergency_active`) en logt elke discovery-run in het actielogboek.

use crate::ai::Endpoints;
use crate::db::err;
use crate::exposure;
use crate::exposure_tools;
use crate::relaties::{self, RelationInput};
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::zoeken;
use regex::Regex;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;

pub const PLATFORMS: [&str; 6] = ["tiktok", "youtube", "instagram", "x", "snapchat", "reddit"];
pub const CATEGORIES: [&str; 5] = ["clipper", "theme_page", "creator", "pagina", "community"];
pub const CONTACT_CHANNELS: [&str; 5] = ["email", "form", "dm", "modmail", "onbekend"];
pub const PROSPECT_STATUSES: [&str; 11] = [
    "gevonden",
    "geselecteerd",
    "bericht_klaar",
    "benaderd",
    "reactie_ontvangen",
    "tarief_bekend",
    "akkoord",
    "geplaatst",
    "geverifieerd",
    "afgewezen",
    "opt_out",
];

pub const REDDIT_API_BASE: &str = "https://www.reddit.com";

static EMAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b([a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,12})\b").unwrap());

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureProspect {
    pub id: i64,
    pub campaign_id: i64,
    pub relation_id: Option<i64>,
    pub platform: String,
    pub handle: String,
    pub display_name: String,
    pub profile_url: String,
    pub category: String,
    pub niche: String,
    pub language: String,
    /// `None` = niet gemeten (nooit verzonnen als 0).
    pub followers: Option<i64>,
    /// `None` = niet gemeten (nooit verzonnen als 0).
    pub avg_views: Option<i64>,
    pub contact_channel: String,
    pub contact_value: String,
    pub relevance_score: i64,
    pub reason: String,
    /// Voor Reddit: `Some(true)` = geen expliciet verbod gevonden, `Some(false)` = zelfpromotie verboden, `None` = n.v.t.
    pub subreddit_rules_ok: Option<bool>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct NewProspectInput {
    pub platform: String,
    pub handle: String,
    #[serde(default)]
    pub display_name: String,
    pub profile_url: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub followers: Option<i64>,
    #[serde(default)]
    pub avg_views: Option<i64>,
    #[serde(default = "default_contact")]
    pub contact_channel: String,
    #[serde(default)]
    pub contact_value: String,
    #[serde(default = "default_score")]
    pub relevance_score: i64,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub subreddit_rules_ok: Option<bool>,
}

fn default_category() -> String {
    "clipper".into()
}
fn default_contact() -> String {
    "onbekend".into()
}
fn default_score() -> i64 {
    60
}

#[derive(Clone, Debug, Deserialize)]
pub struct DiscoverRequest {
    pub campaign_id: i64,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub query: String,
    #[serde(default = "default_max_per_platform")]
    pub max_per_platform: usize,
}

fn default_max_per_platform() -> usize {
    8
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DiscoverReport {
    pub added: usize,
    pub skipped_duplicates: usize,
    pub providers_used: Vec<String>,
    pub warnings: Vec<String>,
    pub prospects: Vec<ExposureProspect>,
}

const PROSPECT_COLS: &str = "id, campaign_id, relation_id, platform, handle, display_name, profile_url, category, niche, language, followers, avg_views, contact_channel, contact_value, relevance_score, reason, subreddit_rules_ok, status, created_at, updated_at";

fn prospect_row(r: &Row) -> rusqlite::Result<ExposureProspect> {
    let rules_raw: Option<i64> = r.get(16)?;
    Ok(ExposureProspect {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        relation_id: r.get(2)?,
        platform: r.get(3)?,
        handle: r.get(4)?,
        display_name: r.get(5)?,
        profile_url: r.get(6)?,
        category: r.get(7)?,
        niche: r.get(8)?,
        language: r.get(9)?,
        followers: r.get(10)?,
        avg_views: r.get(11)?,
        contact_channel: r.get(12)?,
        contact_value: r.get(13)?,
        relevance_score: r.get(14)?,
        reason: r.get(15)?,
        subreddit_rules_ok: rules_raw.map(|v| v != 0),
        status: r.get(17)?,
        created_at: r.get(18)?,
        updated_at: r.get(19)?,
    })
}

/// Haalt een echt, publiek e-mailadres uit tekst (filtert voorbeeld-/noreply-adressen).
pub fn extract_email(text: &str) -> Option<String> {
    for cap in EMAIL_RE.captures_iter(text) {
        let email = cap.get(1)?.as_str().to_ascii_lowercase();
        if email.starts_with("noreply@")
            || email.starts_with("no-reply@")
            || email.ends_with("@example.com")
            || email.ends_with("@example.org")
            || email.ends_with(".png")
            || email.ends_with(".jpg")
        {
            continue;
        }
        return Some(email);
    }
    None
}

/// Controleert of een subreddit-omschrijving expliciet zelfpromotie verbiedt.
pub fn subreddit_self_promo_ok(description: &str) -> bool {
    let lower = description.to_ascii_lowercase();
    let banned = [
        "no self-promotion",
        "no self promotion",
        "no promo",
        "no advertising",
        "no ads",
        "no spam or self-promotion",
        "geen zelfpromotie",
        "geen reclame",
    ];
    !banned.iter().any(|p| lower.contains(p))
}

/// Haalt een schone handle of subredditnaam uit een profiel-URL.
pub fn parse_handle_from_url(platform: &str, url: &str) -> String {
    let clean = url.trim().trim_end_matches('/');
    let path = clean
        .split_once("://")
        .map(|(_, rest)| rest.split_once('/').map(|(_, p)| p).unwrap_or(""))
        .unwrap_or("");
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    let raw = match platform {
        "reddit" => {
            if segs.len() >= 2 && segs[0].eq_ignore_ascii_case("r") {
                format!("r/{}", segs[1].split(['?', '#']).next().unwrap_or(segs[1]))
            } else {
                segs.first().copied().unwrap_or("reddit").to_string()
            }
        }
        "snapchat" => {
            if segs.len() >= 2 && segs[0].eq_ignore_ascii_case("add") {
                format!("@{}", segs[1].split(['?', '#']).next().unwrap_or(segs[1]))
            } else {
                segs.last().copied().unwrap_or("snapchat").to_string()
            }
        }
        "youtube" => {
            if let Some(at) = segs.iter().find(|s| s.starts_with('@')) {
                at.split(['?', '#']).next().unwrap_or(at).to_string()
            } else if segs.len() >= 2 && ["c", "channel", "user"].contains(&segs[0]) {
                segs[1].split(['?', '#']).next().unwrap_or(segs[1]).to_string()
            } else {
                segs.first().copied().unwrap_or("youtube").to_string()
            }
        }
        _ => {
            let first = segs.first().copied().unwrap_or(platform);
            let stripped = first.split(['?', '#']).next().unwrap_or(first).trim_start_matches('@');
            format!("@{stripped}")
        }
    };
    raw.chars().take(80).collect()
}

fn infer_category(platform: &str, title: &str, snippet: &str) -> &'static str {
    if platform == "reddit" {
        return "community";
    }
    let hay = format!("{title} {snippet}").to_ascii_lowercase();
    if hay.contains("clip") || hay.contains("edit") || hay.contains("shorts") || hay.contains("highlights") {
        "clipper"
    } else if hay.contains("theme") || hay.contains("daily") || hay.contains("meme") || hay.contains("news") {
        "theme_page"
    } else if hay.contains("page") || hay.contains("pagina") {
        "pagina"
    } else {
        "creator"
    }
}

fn platform_site_query(platform: &str, keywords: &str) -> String {
    match platform {
        "tiktok" => format!("site:tiktok.com/@ {keywords} (clips OR clipper OR promo OR review)"),
        "youtube" => format!("site:youtube.com/@ {keywords} (shorts OR clips OR review OR channel)"),
        "instagram" => format!("site:instagram.com {keywords} (reels OR clips OR promo OR page)"),
        "x" => format!("(site:x.com OR site:twitter.com) {keywords} (promo OR community OR clips)"),
        "snapchat" => format!("site:snapchat.com/add {keywords}"),
        "reddit" => format!("site:reddit.com/r {keywords}"),
        _ => keywords.to_string(),
    }
}

fn url_matches_platform(platform: &str, url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    match platform {
        "tiktok" => lower.contains("tiktok.com/"),
        "youtube" => lower.contains("youtube.com/") || lower.contains("youtu.be/"),
        "instagram" => lower.contains("instagram.com/"),
        "x" => lower.contains("x.com/") || lower.contains("twitter.com/"),
        "snapchat" => lower.contains("snapchat.com/"),
        "reddit" => lower.contains("reddit.com/r/"),
        _ => false,
    }
}

/// Zoekt echte openbare subreddits via de Reddit JSON zoek-API (base_url injecteerbaar voor tests).
pub fn search_reddit_subreddits(base_url: &str, query: &str, limit: usize) -> Result<Vec<NewProspectInput>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let lim = limit.clamp(1, 20);
    let url = format!("{}/subreddits/search.json", base_url.trim_end_matches('/'));
    let v: Value = crate::http::agent(Duration::from_secs(15))
        .get(&url)
        .set("User-Agent", "ARNET-OS-Exposure/1.0 (discovery; +https://arnet.local)")
        .query("q", q)
        .query("limit", &lim.to_string())
        .call()
        .map_err(|e| format!("Reddit-discovery mislukt: {e}"))?
        .into_json()
        .map_err(|_| "Reddit gaf een onverwacht antwoord".to_string())?;

    let mut out = Vec::new();
    let Some(children) = v["data"]["children"].as_array() else {
        return Ok(out);
    };
    for child in children {
        let d = &child["data"];
        let Some(name) = d["display_name"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let over18 = d["over18"].as_bool().unwrap_or(false);
        if over18 {
            continue;
        }
        let subs = d["subscribers"].as_i64();
        let desc = d["public_description"].as_str().unwrap_or("");
        let title = d["title"].as_str().unwrap_or(name);
        let rules_ok = subreddit_self_promo_ok(desc);
        let email = extract_email(desc);
        let (contact_channel, contact_value) = match email {
            Some(e) => ("email".to_string(), e),
            None => ("modmail".to_string(), format!("https://www.reddit.com/message/compose?to=/r/{name}")),
        };
        let score = if rules_ok {
            if subs.unwrap_or(0) >= 50_000 { 85 } else if subs.unwrap_or(0) >= 5_000 { 75 } else { 62 }
        } else {
            35
        };
        out.push(NewProspectInput {
            platform: "reddit".into(),
            handle: format!("r/{name}"),
            display_name: title.chars().take(120).collect(),
            profile_url: format!("https://www.reddit.com/r/{name}"),
            category: "community".into(),
            niche: q.chars().take(80).collect(),
            language: String::new(),
            followers: subs,
            avg_views: None,
            contact_channel,
            contact_value,
            relevance_score: score,
            reason: if rules_ok {
                format!("Openbare community r/{name} gevonden voor '{q}' (controleer altijd de subreddit-regels vóór posten)")
            } else {
                format!("Community r/{name} gevonden, maar omschrijving meldt beperkingen op zelfpromotie")
            },
            subreddit_rules_ok: Some(rules_ok),
        });
    }
    Ok(out)
}

// --- CRUD & Opslag ---

pub fn get_prospect(conn: &Connection, id: i64) -> Result<ExposureProspect, String> {
    conn.query_row(&format!("SELECT {PROSPECT_COLS} FROM exposure_prospects WHERE id = ?1"), [id], prospect_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Account/clipper #{id} niet gevonden"))
}

pub fn list_prospects(
    conn: &Connection,
    campaign_id: i64,
    platform: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<ExposureProspect>, String> {
    let p = platform.map(str::trim).filter(|s| !s.is_empty());
    let st = status.map(str::trim).filter(|s| !s.is_empty());
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {PROSPECT_COLS} FROM exposure_prospects
             WHERE campaign_id = ?1
               AND (?2 IS NULL OR platform = ?2)
               AND (?3 IS NULL OR status = ?3)
             ORDER BY relevance_score DESC, COALESCE(followers, -1) DESC, id DESC"
        ))
        .map_err(err)?;
    let rows = stmt.query_map(params![campaign_id, p, st], prospect_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

fn insert_prospect_raw(
    conn: &Connection,
    campaign_id: i64,
    input: &NewProspectInput,
) -> Result<Option<ExposureProspect>, String> {
    let platform = input.platform.trim().to_ascii_lowercase();
    if !PLATFORMS.contains(&platform.as_str()) {
        return Err(format!("Onbekend platform '{}' (kies uit {})", input.platform, PLATFORMS.join(", ")));
    }
    let url = input.profile_url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Profiel-URL moet beginnen met https:// of http://".into());
    }
    let category = if CATEGORIES.contains(&input.category.as_str()) {
        input.category.as_str()
    } else {
        "clipper"
    };
    let contact_channel = if CONTACT_CHANNELS.contains(&input.contact_channel.as_str()) {
        input.contact_channel.as_str()
    } else {
        "onbekend"
    };
    let handle = if input.handle.trim().is_empty() {
        parse_handle_from_url(&platform, url)
    } else {
        input.handle.trim().chars().take(80).collect()
    };
    let display_name = if input.display_name.trim().is_empty() {
        handle.clone()
    } else {
        input.display_name.trim().chars().take(120).collect()
    };
    let score = input.relevance_score.clamp(0, 100);
    let rules_int: Option<i64> = input.subreddit_rules_ok.map(|b| if b { 1 } else { 0 });
    let ts = now();

    let changed = conn
        .execute(
            "INSERT OR IGNORE INTO exposure_prospects
             (campaign_id, platform, handle, display_name, profile_url, category, niche, language,
              followers, avg_views, contact_channel, contact_value, relevance_score, reason,
              subreddit_rules_ok, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 'gevonden', ?16, ?16)",
            params![
                campaign_id,
                platform,
                handle,
                display_name,
                url,
                category,
                input.niche.trim(),
                input.language.trim(),
                input.followers,
                input.avg_views,
                contact_channel,
                input.contact_value.trim(),
                score,
                input.reason.trim(),
                rules_int,
                ts,
            ],
        )
        .map_err(err)?;

    if changed == 0 {
        return Ok(None);
    }
    Ok(Some(get_prospect(conn, conn.last_insert_rowid())?))
}

pub fn add_prospect(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    input: NewProspectInput,
) -> Result<ExposureProspect, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: account toevoegen is geblokkeerd".into());
    }
    let _c = exposure::get_campaign(conn, campaign_id)?;
    let created = insert_prospect_raw(conn, campaign_id, &input)?
        .ok_or_else(|| "Dit profiel staat al in deze campagne".to_string())?;
    append_log(
        paths,
        "gebruiker",
        "Exposure clipper/account toegevoegd",
        &format!("campagne #{campaign_id}: {} ({})", created.handle, created.platform),
    )?;
    Ok(created)
}

/// Voert een echte multi-platform discovery-run uit via SearXNG/Brave/DuckDuckGo + publieke Reddit API.
pub fn discover_prospects(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    req: DiscoverRequest,
) -> Result<DiscoverReport, String> {
    discover_prospects_with_reddit(conn, paths, settings, endpoints, REDDIT_API_BASE, req)
}

pub fn discover_prospects_with_reddit(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    reddit_base: &str,
    req: DiscoverRequest,
) -> Result<DiscoverReport, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: zoeken naar clippers en accounts is geblokkeerd".into());
    }
    let campaign = exposure::get_campaign(conn, req.campaign_id)?;
    let keywords = if req.query.trim().is_empty() {
        let base = if !campaign.niche.trim().is_empty() {
            campaign.niche.clone()
        } else if !campaign.product_name.trim().is_empty() {
            campaign.product_name.clone()
        } else {
            campaign.name.clone()
        };
        base.trim().to_string()
    } else {
        req.query.trim().to_string()
    };
    if keywords.is_empty() {
        return Err("Vul een zoekterm of niche in voor discovery".into());
    }

    let platforms: Vec<String> = if req.platforms.is_empty() {
        PLATFORMS.iter().map(|s| (*s).to_string()).collect()
    } else {
        req.platforms
            .iter()
            .map(|p| p.trim().to_ascii_lowercase())
            .filter(|p| PLATFORMS.contains(&p.as_str()))
            .collect()
    };
    if platforms.is_empty() {
        return Err("Kies minstens één geldig platform".into());
    }

    let limit = req.max_per_platform.clamp(1, 20);
    let mut added = 0usize;
    let mut skipped_duplicates = 0usize;
    let mut providers_used: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut newly_added: Vec<ExposureProspect> = Vec::new();

    let _ = settings;
    let brave_key = crate::secrets::get("brave_search_api_key").ok().flatten();
    let searxng_url = std::env::var("ARNET_SEARXNG_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| exposure_tools::DEFAULT_SEARXNG_URL.to_string());
    let mut web_empty_platforms: Vec<String> = Vec::new();

    for plat in &platforms {
        if plat == "youtube" {
            match search_youtube_via_ytdlp(paths, &keywords, &campaign.language, limit) {
                Ok(found) if !found.is_empty() => {
                    if !providers_used.iter().any(|p| p == "yt-dlp YouTube") {
                        providers_used.push("yt-dlp YouTube".into());
                    }
                    for item in found {
                        match insert_prospect_raw(conn, campaign.id, &item)? {
                            Some(p) => {
                                added += 1;
                                newly_added.push(p);
                            }
                            None => skipped_duplicates += 1,
                        }
                    }
                    continue;
                }
                Ok(_) => {}
                Err(e) => warnings.push(format!("YouTube (yt-dlp): {e}")),
            }
        }

        if plat == "reddit" {
            match search_reddit_subreddits(reddit_base, &keywords, limit) {
                Ok(found) => {
                    if !providers_used.iter().any(|p| p == "Reddit API") {
                        providers_used.push("Reddit API".into());
                    }
                    for item in found {
                        match insert_prospect_raw(conn, campaign.id, &item)? {
                            Some(p) => {
                                added += 1;
                                newly_added.push(p);
                            }
                            None => skipped_duplicates += 1,
                        }
                    }
                }
                Err(e) => warnings.push(format!("Reddit: {e}")),
            }
            continue;
        }

        let query = platform_site_query(plat, &keywords);
        let search_res = match search_via_searxng(&searxng_url, &query) {
            Ok(r) if !r.treffers.is_empty() => Ok(r),
            _ => zoeken::zoek_met(endpoints, &query, brave_key.as_deref()),
        };
        match search_res {
            Ok(res) => {
                if !providers_used.iter().any(|p| p == &res.aanbieder) {
                    providers_used.push(res.aanbieder.clone());
                }
                let mut taken = 0usize;
                for hit in res.treffers {
                    if taken >= limit {
                        break;
                    }
                    if !url_matches_platform(plat, &hit.url) {
                        continue;
                    }
                    let combined = format!("{} {}", hit.titel, hit.fragment);
                    let email = extract_email(&combined);
                    let (contact_channel, contact_value) = match email {
                        Some(e) => ("email".to_string(), e),
                        None => ("dm".to_string(), hit.url.clone()),
                    };
                    let handle = parse_handle_from_url(plat, &hit.url);
                    let category = infer_category(plat, &hit.titel, &hit.fragment);
                    let score = if contact_channel == "email" { 80 } else if category == "clipper" { 74 } else { 65 };
                    let item = NewProspectInput {
                        platform: plat.clone(),
                        handle,
                        display_name: hit.titel.chars().take(120).collect(),
                        profile_url: hit.url,
                        category: category.into(),
                        niche: keywords.clone(),
                        language: campaign.language.clone(),
                        followers: None,
                        avg_views: None,
                        contact_channel,
                        contact_value,
                        relevance_score: score,
                        reason: format!("Gevonden via {} voor '{keywords}'", res.aanbieder),
                        subreddit_rules_ok: None,
                    };
                    match insert_prospect_raw(conn, campaign.id, &item)? {
                        Some(p) => {
                            added += 1;
                            taken += 1;
                            newly_added.push(p);
                        }
                        None => skipped_duplicates += 1,
                    }
                }
                if taken == 0 {
                    web_empty_platforms.push(plat.clone());
                }
            }
            Err(e) => warnings.push(format!("{plat}: {e}")),
        }
    }

    if !web_empty_platforms.is_empty() && brave_key.is_none() {
        warnings.push(format!(
            "Geen openbare webtreffers voor {} zonder eigen zoekmachine: start SearXNG (Software & Tools) of stel een gratis Brave Search API-sleutel in bij Instellingen.",
            web_empty_platforms.join(", ")
        ));
    }

    append_log(
        paths,
        "marketing",
        "Exposure discovery uitgevoerd",
        &format!(
            "campagne #{}, zoekterm '{}', platforms: {}, nieuw: {}, dubbel: {}",
            campaign.id,
            keywords,
            platforms.join(", "),
            added,
            skipped_duplicates
        ),
    )?;

    Ok(DiscoverReport { added, skipped_duplicates, providers_used, warnings, prospects: newly_added })
}

/// Verrijkt een gevonden account met echte publieke metadata via `yt-dlp` (weergaven, naam, publieke e-mail).
pub fn enrich_prospect_with_ytdlp(
    conn: &Connection,
    paths: &Paths,
    prospect_id: i64,
) -> Result<ExposureProspect, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: account verrijken is geblokkeerd".into());
    }
    let p = get_prospect(conn, prospect_id)?;
    let meta = exposure_tools::fetch_media_metadata(paths, &p.profile_url)?;
    let new_display = if !meta.uploader.trim().is_empty() { meta.uploader } else { p.display_name };
    let new_views = meta.view_count.map(|v| v as i64).or(p.avg_views);
    let found_email = extract_email(&meta.description);
    let (contact_channel, contact_value) = match found_email {
        Some(e) => ("email".to_string(), e),
        None => (p.contact_channel, p.contact_value),
    };
    conn.execute(
        "UPDATE exposure_prospects
         SET display_name = ?1, avg_views = ?2, contact_channel = ?3, contact_value = ?4, updated_at = ?5
         WHERE id = ?6",
        params![new_display, new_views, contact_channel, contact_value, now(), prospect_id],
    )
    .map_err(err)?;
    append_log(paths, "marketing", "Exposure account verrijkt via yt-dlp", &format!("prospect #{prospect_id}"))?;
    get_prospect(conn, prospect_id)
}

pub fn update_prospect_status(
    conn: &Connection,
    paths: &Paths,
    prospect_id: i64,
    status: &str,
) -> Result<ExposureProspect, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: status wijzigen is geblokkeerd".into());
    }
    if !PROSPECT_STATUSES.contains(&status) {
        return Err(format!("Onbekende status '{status}'"));
    }
    let p = get_prospect(conn, prospect_id)?;
    conn.execute(
        "UPDATE exposure_prospects SET status = ?1, updated_at = ?2 WHERE id = ?3",
        params![status, now(), prospect_id],
    )
    .map_err(err)?;
    append_log(
        paths,
        "gebruiker",
        "Exposure account-status gewijzigd",
        &format!("{} ({}): {} -> {}", p.handle, p.platform, p.status, status),
    )?;
    get_prospect(conn, prospect_id)
}

pub fn delete_prospect(conn: &Connection, paths: &Paths, prospect_id: i64) -> Result<(), String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: account verwijderen is geblokkeerd".into());
    }
    let p = get_prospect(conn, prospect_id)?;
    conn.execute("DELETE FROM exposure_prospects WHERE id = ?1", [prospect_id]).map_err(err)?;
    append_log(paths, "gebruiker", "Exposure account verwijderd", &format!("{} ({})", p.handle, p.platform))?;
    Ok(())
}

/// Zet een gevonden clipper/account met 1 klik in ARNET Relaties (CRM) zodat facturen/offertes werken.
pub fn sync_prospect_to_relations(
    conn: &Connection,
    paths: &Paths,
    prospect_id: i64,
) -> Result<ExposureProspect, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: synchroniseren naar Relaties is geblokkeerd".into());
    }
    let p = get_prospect(conn, prospect_id)?;
    if p.relation_id.is_some() {
        return Ok(p);
    }
    let rel_name = format!("{} ({})", p.display_name, p.platform);
    let email = if p.contact_channel == "email" { p.contact_value.clone() } else { String::new() };
    let rel = relaties::create(
        conn,
        paths,
        &RelationInput {
            kind: "leverancier".into(),
            name: rel_name,
            contact: p.handle.clone(),
            email,
            phone: String::new(),
            address: String::new(),
            kvk: String::new(),
            vat_id: String::new(),
            iban: String::new(),
            payment_days: 14,
            notes: format!("ARNET Exposure {} — {}", p.category, p.profile_url),
        },
    )?;
    conn.execute(
        "UPDATE exposure_prospects SET relation_id = ?1, updated_at = ?2 WHERE id = ?3",
        params![rel.id, now(), prospect_id],
    )
    .map_err(err)?;
    get_prospect(conn, prospect_id)
}

/// Zoekt echte openbare YouTube-clippers en kanalen via de lokale `yt-dlp` (`ytsearch`),
/// zonder Docker of betaalde API-sleutel. Haalt echte `@handle`, kanaal-URL en echte weergaven op.
pub fn search_youtube_via_ytdlp(
    paths: &Paths,
    query: &str,
    language: &str,
    limit: usize,
) -> Result<Vec<NewProspectInput>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let exe = exposure_tools::resolve_tool_exe(paths, "yt-dlp");
    let lim = limit.clamp(1, 12);
    let search_expr = format!("ytsearch{lim}:{q} shorts clips");
    let mut cmd = crate::proces::stil(&exe);
    cmd.args(["--flat-playlist", "--dump-json", "--no-warnings", &search_expr]);
    let out = crate::proces::output_binnen(&mut cmd, Duration::from_secs(25))
        .map_err(|e| format!("yt-dlp niet beschikbaar: {e}"))?;
    if !out.status.success() {
        return Ok(Vec::new());
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut seen_urls = std::collections::HashSet::new();
    let mut results = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('{') {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let channel_url = v["channel_url"]
            .as_str()
            .or_else(|| v["uploader_url"].as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if channel_url.is_empty() || !seen_urls.insert(channel_url.clone()) {
            continue;
        }
        let channel_name = v["channel"]
            .as_str()
            .or_else(|| v["uploader"].as_str())
            .unwrap_or("YouTube kanaal")
            .trim()
            .chars()
            .take(120)
            .collect::<String>();
        let handle = v["uploader_id"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| if s.starts_with('@') { s.to_string() } else { format!("@{s}") })
            .unwrap_or_else(|| parse_handle_from_url("youtube", &channel_url));
        let views = v["view_count"].as_i64().filter(|n| *n >= 0);
        let video_title = v["title"].as_str().unwrap_or("");
        let category = infer_category("youtube", &channel_name, video_title);
        let score = match views {
            Some(n) if n >= 100_000 => 90,
            Some(n) if n >= 25_000 => 82,
            Some(n) if n >= 5_000 => 74,
            _ => 66,
        };
        results.push(NewProspectInput {
            platform: "youtube".into(),
            handle,
            display_name: channel_name,
            profile_url: channel_url.clone(),
            category: category.into(),
            niche: q.to_string(),
            language: language.to_string(),
            followers: None,
            avg_views: views,
            contact_channel: "dm".into(),
            contact_value: channel_url,
            relevance_score: score,
            reason: match views {
                Some(n) => format!("Echt YouTube-kanaal gevonden via yt-dlp ({n} views op recente clip voor '{q}')"),
                None => format!("Echt YouTube-kanaal gevonden via yt-dlp voor '{q}'"),
            },
            subreddit_rules_ok: None,
        });
    }
    Ok(results)
}

fn search_via_searxng(base_url: &str, query: &str) -> Result<zoeken::Zoekresultaat, String> {
    let url = format!("{}/search", base_url.trim_end_matches('/'));
    let v: Value = crate::http::agent(Duration::from_secs(3))
        .get(&url)
        .query("q", query)
        .query("format", "json")
        .call()
        .map_err(|e| format!("SearXNG niet bereikbaar: {e}"))?
        .into_json()
        .map_err(|_| "SearXNG gaf geen JSON terug".to_string())?;
    let mut treffers = Vec::new();
    if let Some(arr) = v["results"].as_array() {
        for item in arr.iter().take(zoeken::MAX_TREFFERS) {
            let Some(u) = item["url"].as_str().filter(|s| s.starts_with("http")) else {
                continue;
            };
            treffers.push(zoeken::Treffer {
                titel: item["title"].as_str().unwrap_or("").to_string(),
                url: u.to_string(),
                fragment: item["content"].as_str().unwrap_or("").to_string(),
                tijd: None,
            });
        }
    }
    Ok(zoeken::Zoekresultaat {
        vraag: query.to_string(),
        aanbieder: "SearXNG".into(),
        treffers,
        opgehaald: now(),
    })
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn csv_row(fields: &[&str]) -> String {
    fields.iter().map(|f| csv_escape(f)).collect::<Vec<_>>().join(",")
}

/// Exporteert alle gevonden clippers/accounts van een campagne als nette CSV.
pub fn export_prospects_csv(conn: &Connection, campaign_id: i64) -> Result<String, String> {
    let list = list_prospects(conn, campaign_id, None, None)?;
    let mut lines = Vec::with_capacity(list.len() + 1);
    lines.push(csv_row(&[
        "platform",
        "handle",
        "naam",
        "url",
        "categorie",
        "niche",
        "volgers",
        "gem_weergaven",
        "contact_kanaal",
        "contact",
        "score",
        "status",
    ]));
    for p in list {
        let followers = p.followers.map(|v| v.to_string()).unwrap_or_else(|| "onbekend".into());
        let avg_views = p.avg_views.map(|v| v.to_string()).unwrap_or_else(|| "onbekend".into());
        let score = p.relevance_score.to_string();
        lines.push(csv_row(&[
            &p.platform,
            &p.handle,
            &p.display_name,
            &p.profile_url,
            &p.category,
            &p.niche,
            &followers,
            &avg_views,
            &p.contact_channel,
            &p.contact_value,
            &score,
            &p.status,
        ]));
    }
    Ok(format!("{}\n", lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::exposure::{save_campaign, CampaignInput};
    use crate::store::set_emergency_stop;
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
                name: "Test Campagne".into(),
                product_name: "Arnet Watch".into(),
                website_url: "https://arnet.nl/watch".into(),
                niche: "tech gadgets".into(),
                ..Default::default()
            },
        )
        .unwrap();
        (dir, paths, conn, c.id)
    }

    #[test]
    fn email_en_handle_extractie_en_reddit_regelcheck() {
        assert_eq!(extract_email("Promo: collab@clipzone.nl (geen spam)"), Some("collab@clipzone.nl".into()));
        assert_eq!(extract_email("noreply@tiktok.com of test@example.com"), None);
        assert_eq!(parse_handle_from_url("tiktok", "https://www.tiktok.com/@viralclipsnl"), "@viralclipsnl");
        assert_eq!(parse_handle_from_url("reddit", "https://www.reddit.com/r/gadgets/"), "r/gadgets");
        assert_eq!(parse_handle_from_url("snapchat", "https://www.snapchat.com/add/snapcreator"), "@snapcreator");
        assert_eq!(parse_handle_from_url("youtube", "https://www.youtube.com/@TechShortsNL/shorts"), "@TechShortsNL");
        assert!(subreddit_self_promo_ok("Discuss cool tech products and reviews."));
        assert!(!subreddit_self_promo_ok("Rule 3: Strictly no self-promotion or ads."));
    }

    #[test]
    fn reddit_discovery_tegen_lokale_mockserver_en_deduplicatie() {
        let (_dir, paths, conn, cid) = setup();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            let body = r#"{
                "data": {
                    "children": [
                        {"data": {"display_name": "TechFinds", "title": "Tech Finds", "subscribers": 42000, "public_description": "Share awesome gadgets! Business: mods@techfinds.io", "over18": false}},
                        {"data": {"display_name": "StrictTech", "title": "Strict Tech", "subscribers": 150000, "public_description": "No self-promotion allowed here.", "over18": false}}
                    ]
                }
            }"#;
            for _ in 0..2 {
                if let Ok((mut stream, _)) = listener.accept() {
                    let mut buf = [0u8; 1024];
                    let _ = stream.read(&mut buf);
                    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len());
                    let _ = stream.write_all(resp.as_bytes());
                }
            }
        });

        let base = format!("http://127.0.0.1:{port}");
        let r1 = discover_prospects_with_reddit(
            &conn,
            &paths,
            &Settings::default(),
            &Endpoints::default(),
            &base,
            DiscoverRequest { campaign_id: cid, platforms: vec!["reddit".into()], query: "gadgets".into(), max_per_platform: 5 },
        )
        .unwrap();
        assert_eq!(r1.added, 2);
        assert_eq!(r1.skipped_duplicates, 0);

        // Tweede run met dezelfde resultaten -> 0 nieuw, 2 dubbel
        let r2 = discover_prospects_with_reddit(
            &conn,
            &paths,
            &Settings::default(),
            &Endpoints::default(),
            &base,
            DiscoverRequest { campaign_id: cid, platforms: vec!["reddit".into()], query: "gadgets".into(), max_per_platform: 5 },
        )
        .unwrap();
        handle.join().unwrap();
        assert_eq!(r2.added, 0);
        assert_eq!(r2.skipped_duplicates, 2);

        let list = list_prospects(&conn, cid, Some("reddit"), None).unwrap();
        let finds = list.iter().find(|p| p.handle == "r/TechFinds").unwrap();
        assert_eq!(finds.followers, Some(42_000));
        assert_eq!(finds.contact_channel, "email");
        assert_eq!(finds.contact_value, "mods@techfinds.io");
        assert_eq!(finds.subreddit_rules_ok, Some(true));

        let strict = list.iter().find(|p| p.handle == "r/StrictTech").unwrap();
        assert_eq!(strict.subreddit_rules_ok, Some(false));

        let csv = export_prospects_csv(&conn, cid).unwrap();
        assert!(csv.contains("r/TechFinds") && csv.contains("42000"));
    }

    #[test]
    fn handmatig_toevoegen_relatie_sync_en_noodstop() {
        let (_dir, paths, conn, cid) = setup();
        let p = add_prospect(
            &conn,
            &paths,
            cid,
            NewProspectInput {
                platform: "tiktok".into(),
                handle: "@clipnl".into(),
                display_name: "Clip NL".into(),
                profile_url: "https://www.tiktok.com/@clipnl".into(),
                category: "clipper".into(),
                contact_channel: "email".into(),
                contact_value: "promo@clipnl.nl".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(p.followers, None); // nooit 0 verzonnen!
        let synced = sync_prospect_to_relations(&conn, &paths, p.id).unwrap();
        assert!(synced.relation_id.is_some());

        set_emergency_stop(&paths, true, "test").unwrap();
        assert!(update_prospect_status(&conn, &paths, p.id, "geselecteerd").unwrap_err().contains("noodstop"));
    }
}
