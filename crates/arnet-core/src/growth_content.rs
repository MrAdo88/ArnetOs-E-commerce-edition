//! Growth Commander, fase 10.2: van plan-idee naar video en (na goedkeuring) een plaatsing.
//!
//! - Een idee aanpassen: de [invulplekken] uit het plan vult de gebruiker zelf in. Een video met
//!   "[het probleem]" erin wordt geweigerd.
//! - Video maken: staande video (1080×1920) uit de productfoto's van Shopify, met de opening van het
//!   idee in beeld; daarbij een omslagafbeelding (voor Pinterest/Instagram). Alles op de eigen pc.
//! - Plaatsen op YouTube: ARNET vraagt eerst goedkeuring (pagina Goedkeuringen). Pas na "ja" plaatst
//!   de agent-runtime de video. Als geplaatst telt alleen een video met een ID van YouTube die daarna
//!   ook echt op te vragen is; anders "mislukt" of "onzeker", nooit "geplaatst".
//! - Dezelfde video gaat hooguit één keer naar hetzelfde platform (unieke index). Een upload die
//!   halverwege afbrak, wordt "onzeker" en nooit automatisch opnieuw geprobeerd (geen dubbele video).
//! - Cijfers (weergaven, likes, reacties) worden alleen gelezen.

use crate::approvals::{self, Approval};
use crate::db::{err, money, Cents};
use crate::growth::{self, AGENT_ID};
use crate::store::{append_log, load_emergency_stop, now, Paths, Settings};
use crate::tasks;
use crate::video::{self, Slides};
use crate::youtube::{self, VideoMeta, VideoStatus};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Langste opening die netjes in drie regels in beeld past.
pub const MAX_HOOK_CHARS: usize = 60;
/// Een upload die langer "bezig" staat, is (waarschijnlijk) afgebroken.
const STALE_UPLOAD_MINUTES: i64 = 30;

pub fn output_dir() -> PathBuf {
    video::default_output_dir().join("Groei")
}

// --- Idee aanpassen ---

pub fn update_plan_item(conn: &Connection, paths: &Paths, id: i64, hook: &str, caption: &str, cta: &str) -> Result<(), String> {
    let (hook, caption, cta) = (hook.trim(), caption.trim(), cta.trim());
    if hook.is_empty() || hook.chars().count() > 200 {
        return Err("De opening moet 1 tot 200 tekens zijn".into());
    }
    if caption.chars().count() > 2_000 || cta.chars().count() > 300 {
        return Err("De tekst is te lang".into());
    }
    let n = conn
        .execute(
            "UPDATE growth_plan_items SET hook = ?1, caption = ?2, cta = ?3, edited = 1 WHERE id = ?4 AND status = 'concept'",
            params![hook, caption, cta, id],
        )
        .map_err(err)?;
    if n == 0 {
        return Err("Alleen open ideeën kunnen aangepast worden".into());
    }
    append_log(paths, "gebruiker", "Groeiplan-idee aangepast", &format!("idee {id}"))
}

pub(crate) fn has_placeholder(text: &str) -> bool {
    text.contains('[') || text.contains(']')
}

// --- Video en omslag ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Asset {
    pub id: i64,
    pub product_id: i64,
    pub plan_item_id: Option<i64>,
    /// video | omslag
    pub kind: String,
    pub path: String,
    pub bytes: i64,
    pub seconds: Option<f64>,
    pub created_at: String,
}

fn asset_row(r: &rusqlite::Row) -> rusqlite::Result<Asset> {
    Ok(Asset {
        id: r.get(0)?,
        product_id: r.get(1)?,
        plan_item_id: r.get(2)?,
        kind: r.get(3)?,
        path: r.get(4)?,
        bytes: r.get(5)?,
        seconds: r.get(6)?,
        created_at: r.get(7)?,
    })
}

const ASSET_COLS: &str = "id, product_id, plan_item_id, kind, path, bytes, seconds, created_at";

pub fn assets(conn: &Connection, product_id: i64) -> Result<Vec<Asset>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {ASSET_COLS} FROM growth_assets WHERE product_id = ?1 ORDER BY id DESC")).map_err(err)?;
    let rows = stmt.query_map([product_id], asset_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub(crate) fn get_asset(conn: &Connection, id: i64) -> Result<Asset, String> {
    conn.query_row(&format!("SELECT {ASSET_COLS} FROM growth_assets WHERE id = ?1"), [id], asset_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Bestand niet gevonden".to_string())
}

pub(crate) fn add_asset(conn: &Connection, product_id: i64, item: Option<i64>, kind: &str, path: &Path, seconds: Option<f64>) -> Result<Asset, String> {
    let bytes = std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0);
    conn.execute(
        "INSERT INTO growth_assets (product_id, plan_item_id, kind, path, bytes, seconds, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![product_id, item, kind, path.to_string_lossy(), bytes, seconds, now()],
    )
    .map_err(err)?;
    get_asset(conn, conn.last_insert_rowid())
}

/// Rendert de video van een idee: eerste beeld met de opening, de productfoto's met de prijs en een
/// slotbeeld. Teksten gaan via bestanden (zie video::render_slides).
pub fn render_item_video(ffmpeg: &str, images: &[PathBuf], hook: &str, price: Option<String>, company: &str, work: &Path, out: &Path) -> Result<f64, String> {
    let slides = Slides { images, title: hook, price, end_line: "Link in de beschrijving", company };
    video::render_slides(ffmpeg, &slides, work, out)
}

/// Omslag: het beeld op 1 seconde (met de opening erin) als JPG.
pub fn render_cover(ffmpeg: &str, video_file: &Path, out: &Path) -> Result<(), String> {
    let args: Vec<String> = ["-hide_banner", "-loglevel", "error", "-y", "-ss", "1", "-i"]
        .iter()
        .map(|s| s.to_string())
        .chain([video_file.to_string_lossy().into_owned()])
        .chain(["-frames:v", "1", "-q:v", "3"].iter().map(|s| s.to_string()))
        .chain([out.to_string_lossy().into_owned()])
        .collect();
    video::run(ffmpeg, &args).map(|_| ())
}

/// Maakt de video en de omslag van een idee. Alleen met productfoto's uit Shopify.
pub fn make_video(conn: &Connection, paths: &Paths, settings: &Settings, ffmpeg: &str, item_id: i64, out_dir: &Path) -> Result<Vec<Asset>, String> {
    if load_emergency_stop(paths)?.active {
        return Err("Noodstop actief: de Growth Commander is gepauzeerd".into());
    }
    let (product_id, hook): (i64, String) = conn
        .query_row("SELECT product_id, hook FROM growth_plan_items WHERE id = ?1", [item_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .ok_or("Idee niet gevonden")?;
    if has_placeholder(&hook) {
        return Err("Vul eerst de woorden tussen [haken] in (knop Aanpassen): ARNET verzint dat niet voor je".into());
    }
    if hook.chars().count() > MAX_HOOK_CHARS {
        return Err(format!("Maak de opening korter (hooguit {MAX_HOOK_CHARS} tekens), zodat hij goed in beeld past"));
    }
    let product = growth::get_product(conn, product_id)?;
    let sid = product.shopify_id.clone().ok_or("Video maken kan (nog) alleen met productfoto's uit Shopify: voeg het product toe vanuit Shopify")?;
    let mut stmt = conn.prepare("SELECT url FROM shopify_product_images WHERE product_id = ?1 ORDER BY position").map_err(err)?;
    let urls: Vec<String> = stmt.query_map([&sid], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    if urls.is_empty() {
        return Err("Dit product heeft geen foto's in Shopify — voeg er een toe en haal de winkelgegevens opnieuw op".into());
    }
    let urls: Vec<String> = urls.into_iter().take(video::MAX_IMAGES).collect();
    let (price, currency): (Option<Cents>, Option<String>) = conn
        .query_row("SELECT p.price_cents, s.currency FROM shopify_products p LEFT JOIN shopify_sync s ON s.id = 1 WHERE p.id = ?1", [&sid], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None));
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let images = video::download_images(&urls, work.path())?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Map voor video's kan niet gemaakt worden: {e}"))?;
    let stem = format!("{}-idee-{item_id}", video::slug(&product.name));
    let out = video::free_path(out_dir, &stem, "mp4");
    let company = if settings.company_name.is_empty() { product.name.clone() } else { settings.company_name.clone() };
    let price_text = price.map(|p| money(p, currency.as_deref().unwrap_or("EUR")));
    let seconds = render_item_video(ffmpeg, &images, &hook, price_text, &company, work.path(), &out)?;
    let video_asset = add_asset(conn, product_id, Some(item_id), "video", &out, Some(seconds))?;
    let cover = out.with_extension("jpg");
    let mut made = vec![video_asset];
    if render_cover(ffmpeg, &out, &cover).is_ok() {
        made.push(add_asset(conn, product_id, Some(item_id), "omslag", &cover, None)?);
    }
    append_log(paths, AGENT_ID, "Groei: video gemaakt", &format!("{}: {seconds:.0} seconden → {} (niets geplaatst)", product.name, out.display()))?;
    Ok(made)
}

// --- Publicaties ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Publication {
    pub id: i64,
    pub product_id: i64,
    pub asset_id: i64,
    pub plan_item_id: Option<i64>,
    pub platform: String,
    pub title: String,
    pub description: String,
    pub privacy: String,
    /// wacht_op_goedkeuring | afgewezen | bezig | geplaatst | mislukt | onzeker
    pub status: String,
    pub approval_id: Option<i64>,
    pub external_id: Option<String>,
    pub url: Option<String>,
    /// Zoals YouTube het meldt, bijv. "processed / private"
    pub platform_status: Option<String>,
    pub views: Option<i64>,
    pub likes: Option<i64>,
    pub comments: Option<i64>,
    pub stats_at: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
    pub published_at: Option<String>,
    /// Door de autopilot aangevraagd en goedgekeurd (binnen de daglimiet).
    pub auto: bool,
    /// Pinterest: het bord (ID) waar de pin op komt.
    pub target: Option<String>,
    /// Pinterest: de link onder de pin (met UTM-codes).
    pub link: Option<String>,
}

pub(crate) const PUB_COLS: &str = "id, product_id, asset_id, plan_item_id, platform, title, description, privacy, status, approval_id, external_id, url, \
                        platform_status, views, likes, comments, stats_at, error, created_at, published_at, auto, target, link";

pub(crate) fn pub_row(r: &rusqlite::Row) -> rusqlite::Result<Publication> {
    Ok(Publication {
        id: r.get(0)?,
        product_id: r.get(1)?,
        asset_id: r.get(2)?,
        plan_item_id: r.get(3)?,
        platform: r.get(4)?,
        title: r.get(5)?,
        description: r.get(6)?,
        privacy: r.get(7)?,
        status: r.get(8)?,
        approval_id: r.get(9)?,
        external_id: r.get(10)?,
        url: r.get(11)?,
        platform_status: r.get(12)?,
        views: r.get(13)?,
        likes: r.get(14)?,
        comments: r.get(15)?,
        stats_at: r.get(16)?,
        error: r.get(17)?,
        created_at: r.get(18)?,
        published_at: r.get(19)?,
        auto: r.get(20)?,
        target: r.get(21)?,
        link: r.get(22)?,
    })
}

pub fn publications(conn: &Connection, product_id: Option<i64>) -> Result<Vec<Publication>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {PUB_COLS} FROM growth_publications WHERE ?1 IS NULL OR product_id = ?1 ORDER BY id DESC LIMIT 200"))
        .map_err(err)?;
    let rows = stmt.query_map([product_id], pub_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn get_publication(conn: &Connection, id: i64) -> Result<Publication, String> {
    conn.query_row(&format!("SELECT {PUB_COLS} FROM growth_publications WHERE id = ?1"), [id], pub_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Publicatie niet gevonden".to_string())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct YoutubeAccount {
    pub channel_id: String,
    pub channel_title: String,
    pub connected_at: String,
}

pub fn youtube_account(conn: &Connection) -> Result<Option<YoutubeAccount>, String> {
    conn.query_row("SELECT channel_id, channel_title, connected_at FROM youtube_account WHERE id = 1", [], |r| {
        Ok(YoutubeAccount { channel_id: r.get(0)?, channel_title: r.get(1)?, connected_at: r.get(2)? })
    })
    .optional()
    .map_err(err)
}

fn privacy_nl(p: &str) -> &'static str {
    match p {
        "public" => "openbaar",
        "unlisted" => "verborgen (alleen met de link)",
        _ => "privé",
    }
}

/// Bereidt een plaatsing op YouTube voor en vraagt goedkeuring. Er wordt nog niets geplaatst.
pub fn propose_youtube(conn: &Connection, paths: &Paths, asset_id: i64, title: &str, description: &str, privacy: &str) -> Result<Publication, String> {
    let asset = get_asset(conn, asset_id)?;
    if asset.kind != "video" {
        return Err("Alleen een video kan op YouTube geplaatst worden".into());
    }
    if !Path::new(&asset.path).is_file() {
        return Err("Het videobestand bestaat niet meer; maak de video opnieuw".into());
    }
    let account = youtube_account(conn)?.ok_or("Koppel eerst YouTube (Groei → Kanalen)")?;
    let title = title.trim();
    youtube::validate(&VideoMeta { title, description, privacy })?;
    if has_placeholder(title) || has_placeholder(description) {
        return Err("Vul eerst de woorden tussen [haken] in".into());
    }
    let busy: Option<String> = conn
        .query_row(
            "SELECT status FROM growth_publications WHERE asset_id = ?1 AND platform = 'youtube' AND status NOT IN ('afgewezen', 'mislukt')",
            [asset_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(s) = busy {
        return Err(format!("Deze video staat al op de lijst voor YouTube (status: {s}); dezelfde video gaat er niet twee keer op"));
    }
    let product = growth::get_product(conn, asset.product_id)?;
    let task = tasks::create(conn, AGENT_ID, "Video plaatsen op YouTube", &format!("{} · {title}", product.name), false)?;
    let file_name = Path::new(&asset.path).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let detail = format!(
        "Kanaal \"{}\" · bestand {file_name} · zichtbaarheid: {}. Let op: Google zet video's van een nog niet gecontroleerd (geaudit) API-project altijd op privé; openbaar zetten doe je dan zelf in YouTube Studio.",
        account.channel_title,
        privacy_nl(privacy)
    );
    let approval = approvals::request(
        conn,
        paths,
        approvals::Request { task_id: task.id, agent_id: AGENT_ID, kind: approvals::ACTIE, title: &format!("Video plaatsen op YouTube: \"{title}\""), detail: &detail, amount_cents: None, platform: None },
    )?;
    let t = now();
    conn.execute(
        "INSERT INTO growth_publications (product_id, asset_id, plan_item_id, platform, title, description, privacy, status, task_id, approval_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, 'youtube', ?4, ?5, ?6, 'wacht_op_goedkeuring', ?7, ?8, ?9, ?9)",
        params![asset.product_id, asset_id, asset.plan_item_id, title, description, privacy, task.id, approval.id, t],
    )
    .map_err(err)?;
    get_publication(conn, conn.last_insert_rowid())
}

/// Wat ARNET nodig heeft om te plaatsen en te controleren (in tests nagebootst).
pub trait Publisher {
    fn upload(&self, file: &Path, meta: &VideoMeta) -> Result<String, String>;
    fn status(&self, id: &str) -> Result<Option<VideoStatus>, String>;
}

pub struct YouTubeClient {
    api: String,
    token: String,
}

impl Publisher for YouTubeClient {
    fn upload(&self, file: &Path, meta: &VideoMeta) -> Result<String, String> {
        youtube::upload(&self.api, &self.token, file, meta)
    }
    fn status(&self, id: &str) -> Result<Option<VideoStatus>, String> {
        youtube::video_status(&self.api, &self.token, id)
    }
}

/// Maakt een YouTube-client met een verse toegangssleutel (sleutels uit de keyring).
pub fn youtube_client(settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<YouTubeClient, String> {
    if settings.youtube_client_id.is_empty() {
        return Err("Geen YouTube-client-ID ingesteld".into());
    }
    let secret = crate::secrets::get("youtube_client_secret")?.ok_or("Het YouTube client-secret ontbreekt in de keyring")?;
    let refresh = crate::secrets::get("youtube_refresh_token")?.ok_or("YouTube is niet (meer) gekoppeld")?;
    let token = youtube::access_token(&endpoints.google_token, &settings.youtube_client_id, &secret, &refresh)?;
    Ok(YouTubeClient { api: endpoints.youtube.clone(), token })
}

fn status_text(s: &VideoStatus) -> String {
    format!("{} / {}", s.upload_status, s.privacy_status)
}

/// Voert een goedgekeurde plaatsing uit (door de agent-runtime). Geeft false als de goedkeuring
/// niet bij een publicatie hoort.
pub fn execute(conn: &Connection, paths: &Paths, a: &Approval, client: &dyn Fn() -> Result<Box<dyn Publisher>, String>) -> Result<bool, String> {
    let Some(p) = conn
        .query_row(&format!("SELECT {PUB_COLS} FROM growth_publications WHERE approval_id = ?1 AND platform = 'youtube'"), [a.id], pub_row)
        .optional()
        .map_err(err)?
    else {
        return Ok(false);
    };
    // Eerst als uitgevoerd markeren: een herstart of tweede ronde voert dit nooit nog eens uit.
    approvals::mark_executed(conn, a.id)?;
    let claimed = conn
        .execute(
            "UPDATE growth_publications SET status = 'bezig', updated_at = ?1 WHERE id = ?2 AND status = 'wacht_op_goedkeuring' AND external_id IS NULL",
            params![now(), p.id],
        )
        .map_err(err)?;
    if claimed == 0 {
        append_log(paths, AGENT_ID, "Plaatsing overgeslagen", &format!("publicatie {} had status {}", p.id, p.status))?;
        return Ok(true);
    }
    let asset = get_asset(conn, p.asset_id)?;
    let meta = VideoMeta { title: &p.title, description: &p.description, privacy: &p.privacy };
    let result = client().and_then(|c| c.upload(Path::new(&asset.path), &meta).map(|id| (c, id)));
    match result {
        Ok((c, id)) => {
            let url = youtube::watch_url(&id);
            conn.execute("UPDATE growth_publications SET external_id = ?1, url = ?2, updated_at = ?3 WHERE id = ?4", params![id, url, now(), p.id]).map_err(err)?;
            // Controle: bestaat de video echt?
            let (status, platform_status, error) = match c.status(&id) {
                Ok(Some(s)) => ("geplaatst", Some(status_text(&s)), None),
                Ok(None) => ("onzeker", None, Some(format!("YouTube gaf video-ID {id}, maar de video is (nog) niet op te vragen; kijk in YouTube Studio"))),
                Err(e) => ("onzeker", None, Some(format!("Geplaatst met ID {id}, maar controleren lukte niet: {e}"))),
            };
            conn.execute(
                "UPDATE growth_publications SET status = ?1, platform_status = ?2, error = ?3, published_at = ?4, updated_at = ?4 WHERE id = ?5",
                params![status, platform_status, error, now(), p.id],
            )
            .map_err(err)?;
            let mut text = format!("\"{}\" op YouTube: {url}", p.title);
            if let Some(ps) = &platform_status {
                text.push_str(&format!(" ({ps})"));
            }
            if p.privacy != "private" && platform_status.as_deref().is_some_and(|s| s.ends_with("/ private")) {
                text.push_str(" — YouTube heeft de video op privé gezet (project nog niet geaudit); zet hem zelf openbaar in YouTube Studio");
            }
            tasks::set_status(conn, a.task_id, if status == "geplaatst" { tasks::KLAAR } else { tasks::MISLUKT }, Some(&text))?;
            append_log(paths, AGENT_ID, if status == "geplaatst" { "Video geplaatst op YouTube" } else { "Plaatsing onzeker" }, &error.unwrap_or(text))?;
        }
        Err(e) => {
            conn.execute("UPDATE growth_publications SET status = 'mislukt', error = ?1, updated_at = ?2 WHERE id = ?3", params![e, now(), p.id]).map_err(err)?;
            tasks::set_status(conn, a.task_id, tasks::MISLUKT, Some(&e))?;
            append_log(paths, AGENT_ID, "Plaatsen op YouTube mislukt", &e)?;
        }
    }
    Ok(true)
}

/// Elke ronde: afgewezen plaatsingen bijwerken en afgebroken uploads als "onzeker" markeren.
pub fn step(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE growth_publications SET status = 'afgewezen', updated_at = ?1
         WHERE status = 'wacht_op_goedkeuring' AND approval_id IN (SELECT id FROM approvals WHERE status = ?2)",
        params![now(), approvals::AFGEWEZEN],
    )
    .map_err(err)?;
    let limit = (chrono::Utc::now() - chrono::Duration::minutes(STALE_UPLOAD_MINUTES)).format("%Y-%m-%dT%H:%M:%S").to_string();
    conn.execute(
        "UPDATE growth_publications SET status = 'onzeker', updated_at = ?1,
         error = CASE platform
           WHEN 'tiktok' THEN 'De upload is afgebroken (bijv. door een herstart). Kijk in de TikTok-app of de video er staat voordat je opnieuw plaatst.'
           WHEN 'pinterest' THEN 'Het plaatsen is afgebroken (bijv. door een herstart). Kijk op Pinterest of de pin er staat voordat je opnieuw plaatst.'
           ELSE 'De upload is afgebroken (bijv. door een herstart). Kijk in YouTube Studio of de video er staat voordat je opnieuw plaatst.' END
         WHERE status = 'bezig' AND updated_at < ?2",
        params![now(), limit],
    )
    .map_err(err)?;
    Ok(())
}

/// Leest weergaven, likes en reacties van geplaatste video's (alleen lezen).
pub fn refresh_stats(conn: &Connection, paths: &Paths, client: &dyn Publisher) -> Result<usize, String> {
    let list: Vec<(i64, String)> = {
        let mut stmt = conn
            .prepare("SELECT id, external_id FROM growth_publications WHERE platform = 'youtube' AND external_id IS NOT NULL AND status IN ('geplaatst', 'onzeker')")
            .map_err(err)?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)?
    };
    let mut n = 0;
    for (id, ext) in list {
        match client.status(&ext)? {
            Some(s) => {
                conn.execute(
                    "UPDATE growth_publications SET status = 'geplaatst', error = NULL, platform_status = ?1, views = ?2, likes = ?3, comments = ?4, stats_at = ?5, updated_at = ?5 WHERE id = ?6",
                    params![status_text(&s), s.views, s.likes, s.comments, now(), id],
                )
                .map_err(err)?;
                n += 1;
            }
            None => {
                conn.execute(
                    "UPDATE growth_publications SET status = 'onzeker', error = 'Niet (meer) gevonden op YouTube — verwijderd of nog niet verwerkt?', updated_at = ?1 WHERE id = ?2",
                    params![now(), id],
                )
                .map_err(err)?;
            }
        }
    }
    append_log(paths, AGENT_ID, "YouTube-cijfers gelezen", &format!("{n} video('s)"))?;
    Ok(n)
}

// --- YouTube koppelen en ontkoppelen ---

/// Rondt het koppelen af na de terugkeer uit de browser: sleutel ophalen, bewaren, kanaal lezen.
#[allow(clippy::too_many_arguments)]
pub fn finish_connect(
    conn: &Connection,
    paths: &Paths,
    endpoints: &crate::ai::Endpoints,
    client_id: &str,
    secret: &str,
    code: &str,
    verifier: &str,
    redirect: &str,
    store_refresh: &dyn Fn(&str) -> Result<(), String>,
) -> Result<YoutubeAccount, String> {
    let refresh = youtube::exchange_code(&endpoints.google_token, client_id, secret, code, verifier, redirect)?;
    store_refresh(&refresh)?;
    let token = youtube::access_token(&endpoints.google_token, client_id, secret, &refresh)?;
    let (channel_id, channel_title) = youtube::channel(&endpoints.youtube, &token)?;
    conn.execute(
        "INSERT INTO youtube_account (id, channel_id, channel_title, connected_at) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET channel_id = ?1, channel_title = ?2, connected_at = ?3",
        params![channel_id, channel_title, now()],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "YouTube gekoppeld", &format!("kanaal {channel_title} (plaatsen alleen na goedkeuring)"))?;
    youtube_account(conn).map(|a| a.expect("net opgeslagen"))
}

/// Volledig koppelen: browser openen, wachten op Google, afronden. Vraagt de keyring.
pub fn connect(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, open_browser: &dyn Fn(&str) -> Result<(), String>) -> Result<YoutubeAccount, String> {
    if settings.youtube_client_id.is_empty() {
        return Err("Vul eerst je YouTube-client-ID in".into());
    }
    let secret = crate::secrets::get("youtube_client_secret")?.ok_or("Sla eerst het client-secret op")?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let (verifier, challenge) = youtube::pkce();
    let state = youtube::pkce().0;
    open_browser(&youtube::auth_url(&settings.youtube_client_id, &redirect, &challenge, &state))?;
    let code = youtube::wait_for_code(&listener, &state, youtube::LOGIN_TIMEOUT)?;
    finish_connect(conn, paths, endpoints, &settings.youtube_client_id, &secret, &code, &verifier, &redirect, &|r| crate::secrets::set("youtube_refresh_token", r))
}

/// Ontkoppelen: toegang intrekken bij Google (als dat lukt) en alles lokaal wissen.
pub fn disconnect(conn: &Connection, paths: &Paths, endpoints: &crate::ai::Endpoints) -> Result<(), String> {
    if let Ok(Some(refresh)) = crate::secrets::get("youtube_refresh_token") {
        let _ = youtube::revoke(&endpoints.google_token, &refresh);
    }
    let _ = crate::secrets::delete("youtube_refresh_token");
    conn.execute("DELETE FROM youtube_account", []).map_err(err)?;
    append_log(paths, "gebruiker", "YouTube ontkoppeld", "toegang ingetrokken")
}

// --- Kalender ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CalendarEntry {
    pub day: String,
    pub product_id: i64,
    pub product_name: String,
    /// idee | publicatie
    pub kind: String,
    pub title: String,
    pub channel: String,
    pub status: String,
    pub url: Option<String>,
}

/// Ideeën en publicaties van alle producten vanaf `from` (JJJJ-MM-DD), oudste eerst.
pub fn calendar(conn: &Connection, from: &str) -> Result<Vec<CalendarEntry>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT i.day, p.id, p.name, 'idee', i.hook, i.channel, i.status, NULL FROM growth_plan_items i JOIN growth_products p ON p.id = i.product_id WHERE i.day >= ?1
             UNION ALL
             SELECT substr(COALESCE(g.published_at, g.created_at), 1, 10), p.id, p.name, 'publicatie', g.title, CASE g.platform WHEN 'tiktok' THEN 'TikTok' WHEN 'pinterest' THEN 'Pinterest' ELSE 'YouTube' END, g.status, g.url
             FROM growth_publications g JOIN growth_products p ON p.id = g.product_id WHERE substr(COALESCE(g.published_at, g.created_at), 1, 10) >= ?1
             ORDER BY 1, 4 DESC",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([from], |r| {
            Ok(CalendarEntry { day: r.get(0)?, product_id: r.get(1)?, product_name: r.get(2)?, kind: r.get(3)?, title: r.get(4)?, channel: r.get(5)?, status: r.get(6)?, url: r.get(7)? })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::growth::{make_plan, save_product, ProductInput};
    use crate::store::{read_log, set_emergency_stop};
    use std::cell::RefCell;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn product_with_plan(conn: &Connection, p: &Paths) -> (i64, Vec<crate::growth::PlanItem>) {
        let id = save_product(conn, p, None, ProductInput { name: "Bamboe hoes".into(), ..Default::default() }).unwrap().id;
        let items = make_plan(conn, p, &Settings::default(), &crate::ai::Endpoints::default(), id, "2026-10-27").unwrap();
        (id, items)
    }

    /// Video-bestand + asset zonder FFmpeg, voor de plaatsingstests.
    fn fake_video(conn: &Connection, dir: &Path, product: i64) -> Asset {
        let f = dir.join("v.mp4");
        std::fs::write(&f, b"video").unwrap();
        add_asset(conn, product, None, "video", &f, Some(10.0)).unwrap()
    }

    fn connect_fake(conn: &Connection) {
        conn.execute("INSERT INTO youtube_account (id, channel_id, channel_title, connected_at) VALUES (1, 'UC1', 'Bamboe TV', '2026-10-25T10:00:00')", []).unwrap();
    }

    struct Fake {
        upload: Result<String, String>,
        status: Result<Option<VideoStatus>, String>,
        calls: RefCell<usize>,
    }

    impl Publisher for Fake {
        fn upload(&self, _: &Path, _: &VideoMeta) -> Result<String, String> {
            *self.calls.borrow_mut() += 1;
            self.upload.clone()
        }
        fn status(&self, _: &str) -> Result<Option<VideoStatus>, String> {
            self.status.clone()
        }
    }

    fn ok_status(privacy: &str) -> Option<VideoStatus> {
        Some(VideoStatus { upload_status: "uploaded".into(), privacy_status: privacy.into(), views: Some(0), likes: Some(0), comments: Some(0) })
    }

    fn approve(conn: &Connection, p: &Paths, pubn: &Publication) -> Approval {
        approvals::decide(conn, p, pubn.approval_id.unwrap(), true, "gebruiker").unwrap()
    }

    #[test]
    fn idee_aanpassen_en_haken_verplicht() {
        let (_d, p, conn) = setup();
        let (_, items) = product_with_plan(&conn, &p);
        let first = &items[0];
        assert!(first.hook.contains('['));
        let e = make_video(&conn, &p, &Settings::default(), "ffmpeg", first.id, Path::new("/tmp")).unwrap_err();
        assert!(e.contains("[haken]"), "{e}");
        update_plan_item(&conn, &p, first.id, "Telefoon vaak kapot gevallen?", first.caption.as_str(), first.cta.as_str()).unwrap();
        // Niet aan Shopify gekoppeld: eerlijk weigeren
        let e = make_video(&conn, &p, &Settings::default(), "ffmpeg", first.id, Path::new("/tmp")).unwrap_err();
        assert!(e.contains("Shopify"), "{e}");
        assert!(update_plan_item(&conn, &p, first.id, " ", "", "").is_err());
        crate::growth::set_plan_status(&conn, &p, items[1].id, "geplaatst").unwrap();
        assert!(update_plan_item(&conn, &p, items[1].id, "x", "", "").is_err(), "geplaatst idee blijft zoals het was");
        let long = "x".repeat(61);
        update_plan_item(&conn, &p, items[2].id, &long, "", "").unwrap();
        assert!(make_video(&conn, &p, &Settings::default(), "ffmpeg", items[2].id, Path::new("/tmp")).unwrap_err().contains("korter"));
    }

    #[test]
    fn video_en_omslag_renderen() {
        if std::process::Command::new("ffmpeg").arg("-version").output().is_err() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let img = d.path().join("foto.png");
        assert!(std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=c=green:s=800x800", "-frames:v", "1"])
            .arg(&img)
            .status()
            .unwrap()
            .success());
        let out = d.path().join("idee.mp4");
        let secs = render_item_video("ffmpeg", &[img], "Telefoon vaak kapot gevallen?", Some("€24,95".into()), "Bamboe & Co", d.path(), &out).unwrap();
        assert_eq!(secs, 5.0);
        assert!(std::fs::metadata(&out).unwrap().len() > 10_000);
        let cover = d.path().join("idee.jpg");
        render_cover("ffmpeg", &out, &cover).unwrap();
        assert!(std::fs::metadata(&cover).unwrap().len() > 1_000);
    }

    #[test]
    fn plaatsen_vraagt_eerst_goedkeuring_en_plaatst_na_ja() {
        let (d, p, conn) = setup();
        let (pid, _) = product_with_plan(&conn, &p);
        let asset = fake_video(&conn, d.path(), pid);
        // Zonder gekoppeld kanaal: niets
        assert!(propose_youtube(&conn, &p, asset.id, "Titel", "", "public").unwrap_err().contains("Koppel eerst YouTube"));
        connect_fake(&conn);
        assert!(propose_youtube(&conn, &p, asset.id, "Last van [het probleem]?", "", "public").unwrap_err().contains("[haken]"));
        let pubn = propose_youtube(&conn, &p, asset.id, "Bamboe hoes in 15 seconden", "Link: https://winkel.nl", "public").unwrap();
        assert_eq!(pubn.status, "wacht_op_goedkeuring");
        let ap = approvals::get(&conn, pubn.approval_id.unwrap()).unwrap();
        assert_eq!((ap.status.as_str(), ap.agent_id.as_str()), ("wacht", "growth"));
        assert!(ap.detail.contains("privé") && ap.detail.contains("Bamboe TV"));
        // Nog een keer dezelfde video: geweigerd
        assert!(propose_youtube(&conn, &p, asset.id, "Nog eens", "", "public").unwrap_err().contains("niet twee keer"));

        let a = approve(&conn, &p, &pubn);
        let fake = Fake { upload: Ok("abc123".into()), status: Ok(ok_status("private")), calls: RefCell::new(0) };
        let made = RefCell::new(0);
        assert!(execute(&conn, &p, &a, &|| {
            *made.borrow_mut() += 1;
            Ok(Box::new(Fake { upload: fake.upload.clone(), status: fake.status.clone(), calls: RefCell::new(0) }) as Box<dyn Publisher>)
        })
        .unwrap());
        let after = get_publication(&conn, pubn.id).unwrap();
        assert_eq!((after.status.as_str(), after.external_id.as_deref()), ("geplaatst", Some("abc123")));
        assert_eq!(after.url.as_deref(), Some("https://www.youtube.com/watch?v=abc123"));
        assert_eq!(after.platform_status.as_deref(), Some("uploaded / private"));
        let task = tasks::get(&conn, pubn_task(&conn, pubn.id)).unwrap();
        assert!(task.result.unwrap_or_default().contains("op privé gezet"));
        // Tweede keer uitvoeren (bijv. na herstart): niets meer
        assert!(execute(&conn, &p, &a, &|| panic!("mag niet opnieuw uploaden")).unwrap());
        assert_eq!(*made.borrow(), 1);
        assert!(read_log(&p, 100).unwrap().iter().any(|e| e.action == "Video geplaatst op YouTube"));
    }

    fn pubn_task(conn: &Connection, id: i64) -> i64 {
        conn.query_row("SELECT task_id FROM growth_publications WHERE id = ?1", [id], |r| r.get(0)).unwrap()
    }

    #[test]
    fn mislukt_en_onzeker_zijn_nooit_geplaatst() {
        let (d, p, conn) = setup();
        let (pid, _) = product_with_plan(&conn, &p);
        connect_fake(&conn);
        // Upload mislukt
        let a1 = fake_video(&conn, d.path(), pid);
        let p1 = propose_youtube(&conn, &p, a1.id, "Een", "", "private").unwrap();
        let ap1 = approve(&conn, &p, &p1);
        execute(&conn, &p, &ap1, &|| Ok(Box::new(Fake { upload: Err("Het dagquotum is op".into()), status: Ok(None), calls: RefCell::new(0) }) as Box<dyn Publisher>)).unwrap();
        let r1 = get_publication(&conn, p1.id).unwrap();
        assert_eq!((r1.status.as_str(), r1.external_id.as_deref(), r1.error.as_deref()), ("mislukt", None, Some("Het dagquotum is op")));
        // Na een mislukking mag dezelfde video opnieuw voorgesteld worden
        assert!(propose_youtube(&conn, &p, a1.id, "Een", "", "private").is_ok());
        // ID gekregen, maar niet op te vragen: onzeker
        let a2 = fake_video(&conn, d.path(), pid);
        let p2 = propose_youtube(&conn, &p, a2.id, "Twee", "", "private").unwrap();
        let ap2 = approve(&conn, &p, &p2);
        execute(&conn, &p, &ap2, &|| Ok(Box::new(Fake { upload: Ok("x9".into()), status: Ok(None), calls: RefCell::new(0) }) as Box<dyn Publisher>)).unwrap();
        assert_eq!(get_publication(&conn, p2.id).unwrap().status, "onzeker");
        // Geen sleutels: mislukt, met uitleg
        let a3 = fake_video(&conn, d.path(), pid);
        let p3 = propose_youtube(&conn, &p, a3.id, "Drie", "", "private").unwrap();
        let ap3 = approve(&conn, &p, &p3);
        execute(&conn, &p, &ap3, &|| Err("YouTube is niet (meer) gekoppeld".into())).unwrap();
        assert_eq!(get_publication(&conn, p3.id).unwrap().status, "mislukt");
    }

    #[test]
    fn afwijzen_afgebroken_upload_en_noodstop() {
        let (d, p, conn) = setup();
        let (pid, _) = product_with_plan(&conn, &p);
        connect_fake(&conn);
        let a1 = fake_video(&conn, d.path(), pid);
        let p1 = propose_youtube(&conn, &p, a1.id, "Een", "", "private").unwrap();
        approvals::decide(&conn, &p, p1.approval_id.unwrap(), false, "gebruiker").unwrap();
        step(&conn).unwrap();
        assert_eq!(get_publication(&conn, p1.id).unwrap().status, "afgewezen");
        // Afgebroken upload → onzeker, nooit automatisch opnieuw
        let a2 = fake_video(&conn, d.path(), pid);
        let p2 = propose_youtube(&conn, &p, a2.id, "Twee", "", "private").unwrap();
        conn.execute("UPDATE growth_publications SET status = 'bezig', updated_at = '2020-01-01T00:00:00' WHERE id = ?1", [p2.id]).unwrap();
        step(&conn).unwrap();
        let r2 = get_publication(&conn, p2.id).unwrap();
        assert_eq!(r2.status, "onzeker");
        assert!(r2.error.unwrap().contains("YouTube Studio"));
        assert!(propose_youtube(&conn, &p, a2.id, "Twee", "", "private").unwrap_err().contains("niet twee keer"));
        // Noodstop: geen goedkeuring aanvragen, geen video maken
        set_emergency_stop(&p, true, "test").unwrap();
        let a3 = fake_video(&conn, d.path(), pid);
        assert!(propose_youtube(&conn, &p, a3.id, "Drie", "", "private").unwrap_err().contains("Noodstop"));
        assert!(make_video(&conn, &p, &Settings::default(), "ffmpeg", 1, d.path()).unwrap_err().contains("Noodstop"));
    }

    #[test]
    fn cijfers_lezen_en_kalender() {
        let (d, p, conn) = setup();
        let (pid, _) = product_with_plan(&conn, &p);
        connect_fake(&conn);
        let a = fake_video(&conn, d.path(), pid);
        let pubn = propose_youtube(&conn, &p, a.id, "Een", "", "unlisted").unwrap();
        let ap = approve(&conn, &p, &pubn);
        execute(&conn, &p, &ap, &|| Ok(Box::new(Fake { upload: Ok("v1".into()), status: Ok(ok_status("unlisted")), calls: RefCell::new(0) }) as Box<dyn Publisher>)).unwrap();
        let stats = Fake { upload: Err("niet gebruiken".into()), status: Ok(Some(VideoStatus { upload_status: "processed".into(), privacy_status: "unlisted".into(), views: Some(321), likes: Some(9), comments: Some(2) })), calls: RefCell::new(0) };
        assert_eq!(refresh_stats(&conn, &p, &stats).unwrap(), 1);
        assert_eq!(*stats.calls.borrow(), 0, "cijfers lezen uploadt nooit");
        let r = get_publication(&conn, pubn.id).unwrap();
        assert_eq!((r.views, r.likes, r.comments), (Some(321), Some(9), Some(2)));
        let gone = Fake { upload: Err("x".into()), status: Ok(None), calls: RefCell::new(0) };
        refresh_stats(&conn, &p, &gone).unwrap();
        assert_eq!(get_publication(&conn, pubn.id).unwrap().status, "onzeker");
        let cal = calendar(&conn, "2026-01-01").unwrap();
        assert_eq!(cal.iter().filter(|c| c.kind == "idee").count(), 6);
        assert_eq!(cal.iter().filter(|c| c.kind == "publicatie").count(), 1);
        assert!(cal.windows(2).all(|w| w[0].day <= w[1].day));
    }

    #[test]
    fn koppelen_afronden_met_google() {
        let (_d, p, conn) = setup();
        let (url, seen) = crate::youtube::tests::server(vec![
            ("200 OK", vec![], r#"{"access_token":"a1","refresh_token":"r1"}"#.into()),
            ("200 OK", vec![], r#"{"access_token":"a2"}"#.into()),
            ("200 OK", vec![], r#"{"items":[{"id":"UC42","snippet":{"title":"Bamboe TV"}}]}"#.into()),
        ]);
        let endpoints = crate::ai::Endpoints { google_token: url.clone(), youtube: url, ..Default::default() };
        let stored = RefCell::new(String::new());
        let acc = finish_connect(&conn, &p, &endpoints, "cid.apps.googleusercontent.com", "sec", "code", "ver", "http://127.0.0.1:1", &|r| {
            *stored.borrow_mut() = r.to_string();
            Ok(())
        })
        .unwrap();
        assert_eq!((acc.channel_id.as_str(), acc.channel_title.as_str()), ("UC42", "Bamboe TV"));
        assert_eq!(*stored.borrow(), "r1", "vernieuwingssleutel gaat naar de keyring, niet naar de database");
        assert!(seen.lock().unwrap()[2].2.to_lowercase().contains("authorization: bearer a2"));
        let db_text: String = conn.query_row("SELECT channel_id || channel_title FROM youtube_account", [], |r| r.get(0)).unwrap();
        assert!(!db_text.contains("r1"));
        assert!(read_log(&p, 10).unwrap().iter().any(|e| e.action == "YouTube gekoppeld"));
    }
}
