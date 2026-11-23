//! Creative Studio (B65): afbeeldingen en video's maken op de eigen computer, gratis en zonder
//! abonnement. Alles loopt via één wachtrij met opdrachten (`studio_jobs`):
//!
//! - **maken**: afbeelding, video, opschalen (sd-cli van stable-diffusion.cpp, één proces per
//!   opdracht, zonder open netwerkpoort; annuleren = het proces stoppen);
//! - **downloaden**: de motor en modellen, alleen na een klik van de gebruiker (aparte rij, zodat
//!   een download van gigabytes het maken niet blokkeert);
//! - **montage**: scènes samenvoegen, inkorten en naar MP4 omzetten met FFmpeg (studio_video.rs).
//!
//! Eerlijk: een opdracht is pas "klaar" als het bestand echt bestaat. Camerabewegingen en
//! "beweging" bij video gaan via de beschrijving (prompt); de modellen hebben daar geen aparte
//! besturing voor, en dat staat zo in de app.

use crate::db::err;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::studio_engine;
use crate::studio_models::{self, Model};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const USER: &str = "gebruiker";
pub const KINDS: [&str; 6] = ["afbeelding", "video", "opschalen", "montage", "motor", "model"];
/// Downloads hebben hun eigen rij.
pub const DOWNLOAD_KINDS: [&str; 2] = ["motor", "model"];
const MAX_PROMPT: usize = 2_000;
const MAX_INPUT_BYTES: u64 = 50 * 1024 * 1024;
const IMAGE_EXT: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// Stijlen: een vaste aanvulling op de beschrijving (geen ander model).
pub const STYLES: [(&str, &str, &str); 7] = [
    ("geen", "Geen", ""),
    ("foto", "Fotorealistisch", "photorealistic, natural light, sharp focus, high detail, 35mm photo"),
    ("film", "Filmisch", "cinematic still, dramatic lighting, shallow depth of field, film grain, color graded"),
    ("illustratie", "Illustratie", "digital illustration, clean lines, vibrant colors, detailed"),
    ("anime", "Anime", "anime style, cel shading, expressive, detailed background"),
    ("product", "Productfoto", "professional product photography, studio lighting, clean white background, centered, high detail"),
    ("advertentie", "Advertentie", "advertising photo, eye-catching composition, bold colors, commercial look, copy space"),
];

/// Camerabewegingen voor video: gaan als beschrijving mee. Geen gegarandeerde besturing.
pub const CAMERA: [(&str, &str, &str); 9] = [
    ("geen", "Geen voorkeur", ""),
    ("dolly_in", "Dolly in (naar voren)", "slow dolly-in camera movement towards the subject"),
    ("dolly_out", "Dolly uit (naar achteren)", "slow dolly-out camera movement away from the subject"),
    ("orbit", "Rondcirkelen (orbit)", "camera orbits smoothly around the subject"),
    ("pan", "Pannen (links/rechts)", "smooth horizontal camera pan"),
    ("tilt", "Kantelen (op/neer)", "smooth vertical camera tilt"),
    ("zoom", "Inzoomen", "slow zoom in"),
    ("volgen", "Volgen (tracking)", "tracking shot following the subject"),
    ("kraan", "Kraan (crane)", "crane shot rising up above the scene"),
];

/// Hoeveel beweging: ook via de beschrijving.
pub const MOTION: [(&str, &str, &str); 3] = [
    ("rustig", "Rustig", "subtle gentle motion, mostly still"),
    ("normaal", "Normaal", ""),
    ("veel", "Veel beweging", "dynamic energetic motion, fast movement"),
];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GenParams {
    pub prompt: String,
    pub negative: String,
    /// laag, midden of hoog
    pub preset: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub steps: Option<u32>,
    pub cfg_scale: Option<f32>,
    /// None = willekeurig (het gekozen getal staat daarna bij de opdracht)
    pub seed: Option<i64>,
    /// Aantal varianten (1–4); alleen afbeeldingen.
    pub count: u32,
    pub style: String,
    /// Beeld-naar-beeld / beeld-naar-video / opschalen: het invoerbestand.
    pub init_image: Option<String>,
    /// 0.0–1.0: hoeveel er mag veranderen (beeld-naar-beeld).
    pub strength: Option<f32>,
    /// Inpainting: wit = vervangen.
    pub mask: Option<String>,
    pub frames: Option<u32>,
    pub camera: String,
    pub motion: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Job {
    pub id: i64,
    pub project_id: Option<i64>,
    pub scene_id: Option<i64>,
    pub kind: String,
    pub model_id: String,
    pub params: serde_json::Value,
    pub state: String,
    pub progress: f64,
    pub message: String,
    pub outputs: Vec<String>,
    pub created_by: String,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub seconds: Option<f64>,
}

const COLS: &str = "id, project_id, scene_id, kind, model_id, params, state, progress, message, outputs, created_by, created_at, started_at, finished_at, seconds";

fn row(r: &Row) -> rusqlite::Result<Job> {
    let params: String = r.get(5)?;
    let outputs: String = r.get(9)?;
    Ok(Job {
        id: r.get(0)?,
        project_id: r.get(1)?,
        scene_id: r.get(2)?,
        kind: r.get(3)?,
        model_id: r.get(4)?,
        params: serde_json::from_str(&params).unwrap_or(serde_json::Value::Null),
        state: r.get(6)?,
        progress: r.get(7)?,
        message: r.get(8)?,
        outputs: serde_json::from_str(&outputs).unwrap_or_default(),
        created_by: r.get(10)?,
        created_at: r.get(11)?,
        started_at: r.get(12)?,
        finished_at: r.get(13)?,
        seconds: r.get(14)?,
    })
}

pub fn get(conn: &Connection, id: i64) -> Result<Job, String> {
    conn.query_row(&format!("SELECT {COLS} FROM studio_jobs WHERE id = ?1"), [id], row).optional().map_err(err)?.ok_or_else(|| format!("Opdracht {id} bestaat niet"))
}

pub fn list(conn: &Connection, limit: usize) -> Result<Vec<Job>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM studio_jobs ORDER BY id DESC LIMIT ?1")).map_err(err)?;
    let rows = stmt.query_map([limit as i64], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Waar de gemaakte afbeeldingen en video's komen: de ingestelde map, anders ~/Afbeeldingen/ARNET Studio.
pub fn output_dir(settings: &Settings) -> PathBuf {
    let own = settings.studio_output_dir.trim();
    if !own.is_empty() {
        return PathBuf::from(own);
    }
    dirs::picture_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from(".")).join("ARNET Studio")
}

// ---------------------------------------------------------------- invoer controleren

fn check_input_file(path: &str, what: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(path.trim());
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !IMAGE_EXT.contains(&ext.as_str()) {
        return Err(format!("{what}: alleen PNG, JPG of WebP"));
    }
    let meta = std::fs::metadata(&p).map_err(|_| format!("{what}: bestand niet gevonden"))?;
    if !meta.is_file() || meta.len() == 0 {
        return Err(format!("{what}: geen geldig bestand"));
    }
    if meta.len() > MAX_INPUT_BYTES {
        return Err(format!("{what}: bestand is groter dan 50 MB"));
    }
    Ok(p)
}

/// Een foto die een agent mag gebruiken (bewerken, of meesturen naar een winkel): het bestand staat in een
/// map die de gebruiker heeft vrijgegeven (`computer.rs`) of in de Studio-map (eigen resultaten), en is een
/// PNG, JPG of WebP van hooguit 50 MB. Zo kan een agent nooit een willekeurig bestand van de computer pakken.
pub fn allowed_image(paths: &Paths, settings: &Settings, raw: &str) -> Result<PathBuf, String> {
    let real = match crate::computer::readable_file(&crate::computer::live(paths, settings).0, raw) {
        Ok(f) => f,
        Err(e) => {
            let own = output_dir(settings).canonicalize().ok();
            let real = std::path::Path::new(raw.trim()).canonicalize().ok().filter(|r| r.is_file() && !raw.contains(".."));
            match (own, real) {
                (Some(dir), Some(r)) if r.starts_with(&dir) => r,
                _ => return Err(format!("Foto: {e}")),
            }
        }
    };
    check_input_file(&real.to_string_lossy(), "Foto")
}

/// Controleert een opdracht voordat hij in de wachtrij komt.
pub fn validate(kind: &str, m: &Model, p: &GenParams) -> Result<(), String> {
    let needs_prompt = kind != "opschalen";
    if needs_prompt && p.prompt.trim().is_empty() {
        return Err("Beschrijf wat je wilt zien".into());
    }
    if p.prompt.chars().count() > MAX_PROMPT || p.negative.chars().count() > MAX_PROMPT {
        return Err("Beschrijving is te lang (max. 2.000 tekens)".into());
    }
    let expected = match kind {
        "afbeelding" => "afbeelding",
        "video" => "video",
        "opschalen" => "opschalen",
        _ => return Err("Onbekende soort opdracht".into()),
    };
    if m.kind != expected {
        return Err(format!("{} is geen model voor {kind}", m.name));
    }
    if !p.preset.is_empty() && !["laag", "midden", "hoog"].contains(&p.preset.as_str()) {
        return Err("Kwaliteit is laag, midden of hoog".into());
    }
    for (v, lo, hi, what) in [(p.width, 256, 2048, "Breedte"), (p.height, 256, 2048, "Hoogte")] {
        if let Some(v) = v {
            if v < lo || v > hi || v % 16 != 0 {
                return Err(format!("{what} moet tussen {lo} en {hi} liggen en deelbaar zijn door 16"));
            }
        }
    }
    if p.steps.is_some_and(|s| !(1..=100).contains(&s)) {
        return Err("Stappen: 1 tot 100".into());
    }
    if p.cfg_scale.is_some_and(|c| !(0.0..=30.0).contains(&c)) {
        return Err("Sturing (CFG): 0 tot 30".into());
    }
    if p.count > 4 {
        return Err("Hooguit 4 varianten per keer".into());
    }
    if p.strength.is_some_and(|s| !(0.0..=1.0).contains(&s)) {
        return Err("Sterkte: 0 tot 1".into());
    }
    if p.frames.is_some_and(|f| !(5..=121).contains(&f)) {
        return Err("Aantal beelden: 5 tot 121".into());
    }
    if !p.style.is_empty() && !STYLES.iter().any(|(id, _, _)| *id == p.style) {
        return Err("Onbekende stijl".into());
    }
    if !p.camera.is_empty() && !CAMERA.iter().any(|(id, _, _)| *id == p.camera) {
        return Err("Onbekende camerabeweging".into());
    }
    if !p.motion.is_empty() && !MOTION.iter().any(|(id, _, _)| *id == p.motion) {
        return Err("Onbekende hoeveelheid beweging".into());
    }
    if let Some(i) = &p.init_image {
        check_input_file(i, "Invoerbeeld")?;
        let cap = if kind == "video" { "beeld-video" } else if kind == "opschalen" { "opschalen" } else { "beeld" };
        if !m.caps.contains(&cap) {
            return Err(format!("{} kan niet met een invoerbeeld werken", m.name));
        }
    } else if kind == "opschalen" {
        return Err("Kies de afbeelding die groter moet".into());
    }
    if let Some(mask) = &p.mask {
        check_input_file(mask, "Masker")?;
        if !m.caps.contains(&"inpainting") {
            return Err(format!("{} kan geen gebied vervangen (inpainting); kies SDXL of SD 1.5", m.name));
        }
        if p.init_image.is_none() {
            return Err("Inpainting vraagt ook het originele beeld".into());
        }
    }
    if !p.negative.trim().is_empty() && !m.caps.contains(&"negatief") && kind == "afbeelding" {
        return Err(format!("{} gebruikt geen negatieve beschrijving; laat dat veld leeg", m.name));
    }
    Ok(())
}

// ---------------------------------------------------------------- opdracht → sd-cli

fn preset<'a>(m: &'a Model, p: &GenParams) -> &'a studio_models::Preset {
    match p.preset.as_str() {
        "laag" => &m.low,
        "hoog" => &m.high,
        _ => &m.medium,
    }
}

fn lookup(list: &[(&str, &str, &'static str)], id: &str) -> &'static str {
    list.iter().find(|(i, _, _)| *i == id).map(|(_, _, t)| *t).unwrap_or("")
}

/// De volledige beschrijving: tekst van de gebruiker + stijl (+ camera en beweging bij video).
pub fn full_prompt(kind: &str, p: &GenParams) -> String {
    let mut parts = vec![p.prompt.trim().to_string()];
    for extra in [lookup(&STYLES, &p.style), if kind == "video" { lookup(&CAMERA, &p.camera) } else { "" }, if kind == "video" { lookup(&MOTION, &p.motion) } else { "" }] {
        if !extra.is_empty() {
            parts.push(extra.to_string());
        }
    }
    parts.retain(|s| !s.is_empty());
    parts.join(", ")
}

/// Bouwt de argumenten voor sd-cli (nooit via een shell). `low_memory`: onderdelen tijdelijk in
/// het werkgeheugen en in tegels decoderen, voor kaarten met weinig videogeheugen.
pub fn build_args(kind: &str, m: &Model, files: &[(&str, PathBuf)], p: &GenParams, seed: i64, out: &Path, low_memory: bool) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut push = |k: &str, v: String| {
        a.push(k.to_string());
        a.push(v);
    };
    let file = |role: &str| files.iter().find(|(r, _)| *r == role).map(|(_, p)| p.to_string_lossy().into_owned());
    match kind {
        "opschalen" => {
            push("-M", "upscale".into());
            push("--upscale-model", file("upscale").unwrap_or_default());
            push("-i", p.init_image.clone().unwrap_or_default());
            push("-o", out.to_string_lossy().into_owned());
            return a;
        }
        "video" => push("-M", "vid_gen".into()),
        _ => {}
    }
    if let Some(f) = file("model") {
        push("-m", f);
    }
    for (role, flag) in [("diffusion", "--diffusion-model"), ("vae", "--vae"), ("llm", "--llm"), ("t5xxl", "--t5xxl"), ("clip_l", "--clip_l")] {
        if let Some(f) = file(role) {
            push(flag, f);
        }
    }
    let pr = preset(m, p);
    push("-p", full_prompt(kind, p));
    let negative = if p.negative.trim().is_empty() && kind == "video" { studio_models::WAN_NEGATIVE.to_string() } else { p.negative.trim().to_string() };
    if !negative.is_empty() && m.caps.contains(&"negatief") {
        push("-n", negative);
    }
    push("--cfg-scale", format!("{}", p.cfg_scale.unwrap_or(m.cfg_scale)));
    push("--steps", p.steps.unwrap_or(pr.steps).to_string());
    push("-W", p.width.unwrap_or(pr.width).to_string());
    push("-H", p.height.unwrap_or(pr.height).to_string());
    push("-s", seed.to_string());
    if let Some(s) = m.sampler {
        push("--sampling-method", s.into());
    }
    if let Some(f) = m.flow_shift {
        push("--flow-shift", format!("{f}"));
    }
    if kind == "video" {
        push("--video-frames", p.frames.unwrap_or(pr.frames).to_string());
        push("--fps", m.fps.to_string());
    } else if p.count > 1 {
        push("-b", p.count.to_string());
    }
    if let Some(i) = &p.init_image {
        push("-i", i.clone());
        if kind == "afbeelding" {
            push("--strength", format!("{}", p.strength.unwrap_or(0.75)));
        }
    }
    if let Some(mask) = &p.mask {
        push("--mask", mask.clone());
    }
    push("-o", out.to_string_lossy().into_owned());
    if low_memory || kind == "video" {
        a.push("--offload-to-cpu".into());
        a.push("--vae-tiling".into());
    }
    a
}

/// Voortgang uit de uitvoer van sd-cli: "|=====>   | 3/20 - 1.23s/it" → (3, 20).
pub fn parse_progress(chunk: &str) -> Option<(u32, u32)> {
    let seg = chunk.rsplit('\r').find(|s| s.contains("s/it") || s.contains("it/s"))?;
    let before = seg.split(" - ").next()?;
    let frac = before.split_whitespace().last()?;
    let (a, b) = frac.split_once('/')?;
    let (a, b) = (a.parse().ok()?, b.parse().ok()?);
    (b > 0 && a <= b).then_some((a, b))
}

/// Begrijpelijke uitleg bij een fout van de motor.
pub fn explain_failure(log: &str) -> String {
    let l = log.to_lowercase();
    if l.contains("out of memory") || l.contains("outofdevicememory") || l.contains("cudamalloc") || l.contains("failed to allocate") {
        return "Te weinig (video)geheugen. Kies kwaliteit Laag, een kleiner formaat of een lichter model, en sluit andere zware programma's.".into();
    }
    if l.contains("no such file") || l.contains("failed to open") || l.contains("load from file failed") {
        return "Een modelbestand kon niet geladen worden. Controleer bij Studio → Modellen of het model compleet is.".into();
    }
    if l.contains("vulkan") && (l.contains("error") || l.contains("failed")) {
        return "De videokaart (Vulkan) gaf een fout. Werk het stuurprogramma van je videokaart bij en probeer opnieuw.".into();
    }
    let last: Vec<&str> = log.lines().rev().filter(|x| !x.trim().is_empty()).take(3).collect();
    format!("De motor stopte met een fout: {}", last.into_iter().rev().collect::<Vec<_>>().join(" | ").chars().take(400).collect::<String>())
}

// ---------------------------------------------------------------- opdrachten aanmaken

#[allow(clippy::too_many_arguments)]
fn insert(conn: &Connection, paths: &Paths, kind: &str, model_id: &str, params: &serde_json::Value, project: Option<i64>, scene: Option<i64>, by: &str, what: &str) -> Result<Job, String> {
    conn.execute(
        "INSERT INTO studio_jobs (project_id, scene_id, kind, model_id, params, state, created_by, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 'wachtrij', ?6, ?7)",
        params![project, scene, kind, model_id, params.to_string(), by, now()],
    )
    .map_err(err)?;
    let job = get(conn, conn.last_insert_rowid())?;
    append_log(paths, by, "Studio-opdracht", &format!("#{} {what}", job.id))?;
    Ok(job)
}

/// Een afbeelding, video of opschaling in de wachtrij zetten. Het model moet er al zijn; ARNET
/// downloadt nooit zelf iets.
#[allow(clippy::too_many_arguments)]
pub fn create(conn: &Connection, paths: &Paths, settings: &Settings, kind: &str, model_id: &str, p: &GenParams, project: Option<i64>, scene: Option<i64>, by: &str) -> Result<Job, String> {
    let m = studio_models::model(model_id).ok_or("Onbekend model")?;
    validate(kind, m, p)?;
    if studio_engine::installed(paths).is_none() {
        return Err("De AI-motor is nog niet geïnstalleerd (Studio → Modellen → Motor installeren)".into());
    }
    studio_models::file_paths(&studio_models::models_dir(paths, settings), m)?;
    if let Some(pid) = project {
        project_get(conn, pid)?;
    }
    let what = format!("{kind} met {}: {}", m.name, p.prompt.chars().take(80).collect::<String>());
    insert(conn, paths, kind, model_id, &serde_json::to_value(p).map_err(|e| e.to_string())?, project, scene, by, &what)
}

/// Download van de motor of een model aanvragen (de gebruiker heeft op de knop gedrukt).
/// Koppel een opdracht aan het specialistenwerk dat hem maakte (B272): zo verschijnt het resultaat in het gesprek
/// waaruit de opdracht kwam. Alleen een verwijzing; de opdracht zelf verandert niet.
pub fn link_work(conn: &Connection, job_id: i64, work_id: i64) -> Result<(), String> {
    conn.execute("UPDATE studio_jobs SET work_id = ?1 WHERE id = ?2", params![work_id, job_id]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn request_download(conn: &Connection, paths: &Paths, kind: &str, model_id: &str) -> Result<Job, String> {
    if !DOWNLOAD_KINDS.contains(&kind) {
        return Err("Onbekende download".into());
    }
    if kind == "model" && studio_models::model(model_id).is_none() {
        return Err("Onbekend model".into());
    }
    let busy: i64 = conn
        .query_row("SELECT COUNT(*) FROM studio_jobs WHERE kind = ?1 AND model_id = ?2 AND state IN ('wachtrij', 'bezig')", params![kind, model_id], |r| r.get(0))
        .map_err(err)?;
    if busy > 0 {
        return Err("Deze download staat al in de wachtrij".into());
    }
    let what = if kind == "motor" { "AI-motor downloaden".to_string() } else { format!("model {model_id} downloaden") };
    insert(conn, paths, kind, model_id, &serde_json::json!({}), None, None, USER, &what)
}

pub fn cancel(conn: &Connection, paths: &Paths, id: i64) -> Result<Job, String> {
    let job = get(conn, id)?;
    match job.state.as_str() {
        "wachtrij" => {
            conn.execute("UPDATE studio_jobs SET state = 'geannuleerd', message = 'Geannuleerd', finished_at = ?1 WHERE id = ?2", params![now(), id]).map_err(err)?;
        }
        "bezig" => {
            conn.execute("UPDATE studio_jobs SET cancel = 1, message = 'Wordt gestopt…' WHERE id = ?1", [id]).map_err(err)?;
        }
        _ => return Err("Deze opdracht is al afgerond".into()),
    }
    append_log(paths, USER, "Studio-opdracht geannuleerd", &format!("#{id}"))?;
    get(conn, id)
}

/// Na een herstart: wat "bezig" was, is onderbroken.
pub fn recover(conn: &Connection) -> Result<usize, String> {
    conn.execute(
        "UPDATE studio_jobs SET state = 'mislukt', message = 'Onderbroken (ARNET werd gesloten); start opnieuw', finished_at = ?1 WHERE state = 'bezig'",
        [now()],
    )
    .map_err(err)
}

fn cancel_requested(conn: &Connection, id: i64) -> bool {
    conn.query_row("SELECT cancel FROM studio_jobs WHERE id = ?1", [id], |r| r.get::<_, i64>(0)).map(|c| c == 1).unwrap_or(false)
}

fn set_progress(conn: &Connection, id: i64, progress: f64, message: &str) {
    let _ = conn.execute("UPDATE studio_jobs SET progress = ?1, message = ?2 WHERE id = ?3", params![progress.clamp(0.0, 1.0), message, id]);
}

fn finish(conn: &Connection, paths: &Paths, job: &Job, result: Result<Vec<String>, String>, started: Instant) -> Result<Job, String> {
    let secs = started.elapsed().as_secs_f64();
    let (state, message, outputs) = match result {
        Ok(out) => ("klaar", format!("Klaar in {}", human_secs(secs)), out),
        Err(e) if e == "Geannuleerd" => ("geannuleerd", "Geannuleerd".to_string(), vec![]),
        Err(e) => ("mislukt", e, vec![]),
    };
    conn.execute(
        "UPDATE studio_jobs SET state = ?1, message = ?2, outputs = ?3, progress = ?4, finished_at = ?5, seconds = ?6 WHERE id = ?7",
        params![state, message, serde_json::to_string(&outputs).unwrap_or_default(), if state == "klaar" { 1.0 } else { 0.0 }, now(), secs, job.id],
    )
    .map_err(err)?;
    if state == "klaar" {
        attach_result(conn, &get(conn, job.id)?)?;
    }
    append_log(paths, &job.created_by, &format!("Studio-opdracht {state}"), &format!("#{} {}: {}", job.id, job.kind, message.chars().take(200).collect::<String>()))?;
    get(conn, job.id)
}

pub fn human_secs(s: f64) -> String {
    if s < 90.0 { format!("{s:.0} s") } else { format!("{:.0} min {:.0} s", (s / 60.0).floor(), s % 60.0) }
}

// ---------------------------------------------------------------- uitvoeren

/// Pakt de volgende opdracht uit één rij ("maken" of "downloaden") en voert die uit. Geeft de
/// afgeronde opdracht terug, of None als er niets te doen is. Wordt door de app in een eigen
/// achtergronddraad aangeroepen (één per rij).
pub fn work_once(conn: &Connection, paths: &Paths, settings: &Settings, downloads: bool) -> Result<Option<Job>, String> {
    let kinds = if downloads { "('motor', 'model')" } else { "('afbeelding', 'video', 'opschalen', 'montage')" };
    let busy: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM studio_jobs WHERE state = 'bezig' AND kind IN {kinds}"), [], |r| r.get(0)).map_err(err)?;
    if busy > 0 {
        return Ok(None);
    }
    let stopped = emergency_active(paths);
    // Bij de noodstop wachten opdrachten van agents; die van de gebruiker zelf gaan door.
    let filter = if stopped { format!("AND created_by = '{USER}'") } else { String::new() };
    let next: Option<i64> = conn
        .query_row(&format!("SELECT id FROM studio_jobs WHERE state = 'wachtrij' AND kind IN {kinds} {filter} ORDER BY id LIMIT 1"), [], |r| r.get(0))
        .optional()
        .map_err(err)?;
    let Some(id) = next else { return Ok(None) };
    // Pakken alleen als hij nog in de wachtrij staat (een tweede draad kan hem niet ook pakken).
    let took = conn.execute("UPDATE studio_jobs SET state = 'bezig', started_at = ?1, message = 'Bezig…' WHERE id = ?2 AND state = 'wachtrij'", params![now(), id]).map_err(err)?;
    if took == 0 {
        return Ok(None);
    }
    let job = get(conn, id)?;
    let started = Instant::now();
    let result = match job.kind.as_str() {
        "motor" => download_engine(conn, paths, &job),
        "model" => download_model(conn, paths, settings, &job),
        "montage" => crate::studio_video::run_montage(conn, settings, &job),
        _ => generate(conn, paths, settings, &job),
    };
    finish(conn, paths, &job, result, started).map(Some)
}

fn download_engine(conn: &Connection, paths: &Paths, job: &Job) -> Result<Vec<String>, String> {
    let hw = studio_engine::detect(&studio_engine::studio_dir(paths));
    let variant = studio_engine::variant(&hw);
    set_progress(conn, job.id, 0.0, "Motorversie opzoeken bij GitHub…");
    let release = studio_engine::pinned_release()?;
    let assets = studio_engine::pick_assets(&release, &hw.os, variant)?;
    if hw.os == "macos" {
        studio_engine::check_mac_package(&assets[0].name, &hw.arch, studio_engine::macos_version())?;
    }
    let tmp = studio_engine::engine_dir(paths).join("download");
    let total: u64 = assets.iter().map(|a| a.size).sum();
    let mut done = 0u64;
    let mut zips = Vec::new();
    let cancel = AtomicBool::new(false);
    for a in &assets {
        let sha = studio_engine::sha_of_digest(a.digest.as_deref()).ok_or("Controlegetal ontbreekt")?;
        let dest = tmp.join(&a.name);
        let mut last = Instant::now();
        studio_engine::download(&a.browser_download_url, &dest, &sha, a.size, &cancel, &mut |d, _| {
            if last.elapsed() > Duration::from_millis(700) {
                last = Instant::now();
                if cancel_requested(conn, job.id) {
                    cancel.store(true, Ordering::Relaxed);
                }
                set_progress(conn, job.id, (done + d) as f64 / total.max(1) as f64, &format!("{} downloaden ({} van {})", a.name, gb(done + d), gb(total)));
            }
        })?;
        done += a.size;
        zips.push(dest);
    }
    set_progress(conn, job.id, 1.0, "Installeren…");
    let info = studio_engine::install_from(paths, &release.tag_name, variant, &zips)?;
    let version = studio_engine::self_test(&info).map_err(|e| format!("Geïnstalleerd, maar: {e}"))?;
    append_log(paths, USER, "AI-motor geïnstalleerd", &format!("stable-diffusion.cpp {} ({variant}): {version}", release.tag_name))?;
    Ok(vec![info.cli])
}

fn download_model(conn: &Connection, paths: &Paths, settings: &Settings, job: &Job) -> Result<Vec<String>, String> {
    let m = studio_models::model(&job.model_id).ok_or("Onbekend model")?;
    let dir = studio_models::models_dir(paths, settings);
    let cancel = AtomicBool::new(false);
    let mut last = Instant::now();
    studio_models::download(&dir, m, &cancel, &mut |d, total| {
        if last.elapsed() > Duration::from_millis(700) {
            last = Instant::now();
            if cancel_requested(conn, job.id) {
                cancel.store(true, Ordering::Relaxed);
            }
            set_progress(conn, job.id, d as f64 / total.max(1) as f64, &format!("{} downloaden ({} van {})", m.name, gb(d), gb(total)));
        }
    })?;
    append_log(paths, USER, "Model gedownload", &format!("{} ({}; {})", m.name, m.license, gb(m.files.iter().map(|f| f.size).sum())))?;
    Ok(vec![dir.to_string_lossy().into_owned()])
}

pub fn gb(bytes: u64) -> String {
    if bytes >= 1_000_000_000 { format!("{:.1} GB", bytes as f64 / 1e9) } else { format!("{:.0} MB", bytes as f64 / 1e6) }
}

fn random_seed() -> i64 {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() as i64 ^ d.as_secs() as i64).unwrap_or(42);
    n.rem_euclid(2_147_483_647)
}

fn generate(conn: &Connection, paths: &Paths, settings: &Settings, job: &Job) -> Result<Vec<String>, String> {
    let engine = studio_engine::installed(paths).ok_or("De AI-motor is niet (meer) geïnstalleerd")?;
    let m = studio_models::model(&job.model_id).ok_or("Onbekend model")?;
    let p: GenParams = serde_json::from_value(job.params.clone()).map_err(|e| format!("Opdracht onleesbaar: {e}"))?;
    validate(&job.kind, m, &p)?;
    let files = studio_models::file_paths(&studio_models::models_dir(paths, settings), m)?;
    let seed = p.seed.unwrap_or_else(random_seed);
    let dir = output_dir(settings);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Map {} niet te maken: {e}", dir.display()))?;
    let stem = format!("{}-{}-{}", chrono::Local::now().format("%Y%m%d-%H%M"), job.id, crate::video::slug(if p.prompt.trim().is_empty() { "opgeschaald" } else { &p.prompt }));
    let ext = if job.kind == "video" { "webm" } else { "png" };
    let out = dir.join(format!("{stem}.{ext}"));
    let hw_low = settings.studio_low_memory;
    let args = build_args(&job.kind, m, &files, &p, seed, &out, hw_low);
    // Gekozen seed bewaren, zodat het resultaat te herhalen is.
    let mut stored = job.params.clone();
    stored["seed"] = serde_json::json!(seed);
    let _ = conn.execute("UPDATE studio_jobs SET params = ?1 WHERE id = ?2", params![stored.to_string(), job.id]);
    run_engine(conn, job.id, &engine.cli, &args)?;
    let outputs = collect_outputs(&dir, &stem, ext);
    if outputs.is_empty() {
        return Err("De motor meldde geen fout, maar er is geen bestand gemaakt".into());
    }
    Ok(outputs)
}

/// sd-cli maakt bij meerdere varianten naam_0.png, naam_1.png …
pub fn collect_outputs(dir: &Path, stem: &str, ext: &str) -> Vec<String> {
    let single = dir.join(format!("{stem}.{ext}"));
    if single.is_file() {
        return vec![single.to_string_lossy().into_owned()];
    }
    (0..16).map(|i| dir.join(format!("{stem}_{i}.{ext}"))).filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()).collect()
}

/// Draait sd-cli met voortgang en annuleren. Geen tijdslimiet (video kan lang duren).
pub fn run_engine(conn: &Connection, id: i64, cli: &str, args: &[String]) -> Result<(), String> {
    let mut cmd = studio_engine::engine_command(cli);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("De AI-motor start niet: {e}"))?;
    let log = Arc::new(Mutex::new(String::new()));
    let progress = Arc::new(Mutex::new(None::<(u32, u32)>));
    let mut readers = Vec::new();
    for pipe in [child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>), child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>)].into_iter().flatten() {
        let log = log.clone();
        let progress = progress.clone();
        readers.push(std::thread::spawn(move || {
            let mut pipe = pipe;
            let mut buf = [0u8; 4096];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let text = String::from_utf8_lossy(&buf[..n]).into_owned();
                if let Some(pg) = parse_progress(&text) {
                    *progress.lock().unwrap() = Some(pg);
                }
                let mut l = log.lock().unwrap();
                l.push_str(&text);
                if l.len() > 200_000 {
                    let cut = l.len() - 100_000;
                    let cut = (cut..l.len()).find(|i| l.is_char_boundary(*i)).unwrap_or(cut);
                    l.drain(..cut);
                }
            }
        }));
    }
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
        if cancel_requested(conn, id) {
            let _ = child.kill();
            let _ = child.wait();
            // Niet op de leesdraden wachten: een eventueel kindproces kan de uitvoer nog openhouden.
            drop(readers);
            return Err("Geannuleerd".into());
        }
        if let Some((a, b)) = *progress.lock().unwrap() {
            set_progress(conn, id, a as f64 / b as f64, &format!("Stap {a} van {b}"));
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    for r in readers {
        let _ = r.join();
    }
    let log = log.lock().unwrap().clone();
    if !status.success() {
        return Err(explain_failure(&log));
    }
    Ok(())
}

// ---------------------------------------------------------------- projecten en scènes

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub brief: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub project_id: i64,
    #[serde(default)]
    pub position: i64,
    pub title: String,
    pub prompt: String,
    #[serde(default)]
    pub camera: String,
    /// Gewenste lengte in seconden (richtlijn; het model bepaalt de echte lengte).
    #[serde(default)]
    pub seconds: f64,
    #[serde(default)]
    pub image_path: Option<String>,
    #[serde(default)]
    pub video_path: Option<String>,
    #[serde(default)]
    pub notes: String,
}

pub fn project_create(conn: &Connection, paths: &Paths, name: &str, brief: &str, by: &str) -> Result<Project, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return Err("Geef het project een naam (max. 120 tekens)".into());
    }
    let t = now();
    conn.execute("INSERT INTO studio_projects (name, brief, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)", params![name, brief.trim().chars().take(5_000).collect::<String>(), t]).map_err(err)?;
    let p = project_get(conn, conn.last_insert_rowid())?;
    append_log(paths, by, "Studio-project gemaakt", &p.name)?;
    Ok(p)
}

pub fn project_get(conn: &Connection, id: i64) -> Result<Project, String> {
    conn.query_row("SELECT id, name, brief, created_at, updated_at FROM studio_projects WHERE id = ?1", [id], |r| {
        Ok(Project { id: r.get(0)?, name: r.get(1)?, brief: r.get(2)?, created_at: r.get(3)?, updated_at: r.get(4)? })
    })
    .optional()
    .map_err(err)?
    .ok_or_else(|| format!("Project {id} bestaat niet"))
}

pub fn projects(conn: &Connection) -> Result<Vec<Project>, String> {
    let mut stmt = conn.prepare("SELECT id, name, brief, created_at, updated_at FROM studio_projects ORDER BY updated_at DESC").map_err(err)?;
    let rows = stmt.query_map([], |r| Ok(Project { id: r.get(0)?, name: r.get(1)?, brief: r.get(2)?, created_at: r.get(3)?, updated_at: r.get(4)? })).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn project_delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let p = project_get(conn, id)?;
    // De gemaakte bestanden blijven bestaan; alleen het project en de scènes verdwijnen.
    conn.execute("DELETE FROM studio_scenes WHERE project_id = ?1", [id]).map_err(err)?;
    conn.execute("UPDATE studio_jobs SET project_id = NULL, scene_id = NULL WHERE project_id = ?1", [id]).map_err(err)?;
    conn.execute("DELETE FROM studio_projects WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, USER, "Studio-project verwijderd", &format!("{} (bestanden blijven bewaard)", p.name))?;
    Ok(())
}

fn scene_row(r: &Row) -> rusqlite::Result<Scene> {
    Ok(Scene {
        id: r.get(0)?,
        project_id: r.get(1)?,
        position: r.get(2)?,
        title: r.get(3)?,
        prompt: r.get(4)?,
        camera: r.get(5)?,
        seconds: r.get(6)?,
        image_path: r.get(7)?,
        video_path: r.get(8)?,
        notes: r.get(9)?,
    })
}

const SCENE_COLS: &str = "id, project_id, position, title, prompt, camera, seconds, image_path, video_path, notes";

pub fn scenes(conn: &Connection, project_id: i64) -> Result<Vec<Scene>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {SCENE_COLS} FROM studio_scenes WHERE project_id = ?1 ORDER BY position, id")).map_err(err)?;
    let rows = stmt.query_map([project_id], scene_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn scene_get(conn: &Connection, id: i64) -> Result<Scene, String> {
    conn.query_row(&format!("SELECT {SCENE_COLS} FROM studio_scenes WHERE id = ?1"), [id], scene_row).optional().map_err(err)?.ok_or_else(|| format!("Scène {id} bestaat niet"))
}

fn check_scene(s: &Scene) -> Result<(), String> {
    if s.title.trim().is_empty() || s.title.chars().count() > 120 {
        return Err("Geef de scène een korte titel".into());
    }
    if s.prompt.trim().is_empty() || s.prompt.chars().count() > MAX_PROMPT {
        return Err("Beschrijf wat er in de scène gebeurt (max. 2.000 tekens)".into());
    }
    if !s.camera.is_empty() && !CAMERA.iter().any(|(id, _, _)| *id == s.camera) {
        return Err("Onbekende camerabeweging".into());
    }
    if !(0.0..=60.0).contains(&s.seconds) {
        return Err("Lengte: 0 tot 60 seconden".into());
    }
    Ok(())
}

/// Scènes van een project in één keer vastleggen (storyboard); de volgorde is de volgorde van de lijst.
pub fn scenes_save(conn: &Connection, paths: &Paths, project_id: i64, list: &[Scene], by: &str) -> Result<Vec<Scene>, String> {
    project_get(conn, project_id)?;
    if list.len() > 50 {
        return Err("Hooguit 50 scènes per project".into());
    }
    for s in list {
        check_scene(s)?;
    }
    let keep: Vec<i64> = list.iter().map(|s| s.id).filter(|id| *id > 0).collect();
    for old in scenes(conn, project_id)? {
        if !keep.contains(&old.id) {
            conn.execute("DELETE FROM studio_scenes WHERE id = ?1", [old.id]).map_err(err)?;
        }
    }
    let t = now();
    for (i, s) in list.iter().enumerate() {
        if s.id > 0 && scene_get(conn, s.id).map(|x| x.project_id == project_id).unwrap_or(false) {
            conn.execute(
                "UPDATE studio_scenes SET position = ?1, title = ?2, prompt = ?3, camera = ?4, seconds = ?5, notes = ?6, updated_at = ?7 WHERE id = ?8",
                params![i as i64, s.title.trim(), s.prompt.trim(), s.camera, s.seconds, s.notes.trim(), t, s.id],
            )
            .map_err(err)?;
        } else {
            conn.execute(
                "INSERT INTO studio_scenes (project_id, position, title, prompt, camera, seconds, notes, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
                params![project_id, i as i64, s.title.trim(), s.prompt.trim(), s.camera, s.seconds, s.notes.trim(), t],
            )
            .map_err(err)?;
        }
    }
    conn.execute("UPDATE studio_projects SET updated_at = ?1 WHERE id = ?2", params![t, project_id]).map_err(err)?;
    append_log(paths, by, "Storyboard opgeslagen", &format!("project #{project_id}: {} scène(s)", list.len()))?;
    scenes(conn, project_id)
}

/// Na een afgeronde opdracht voor een scène: het beeld of de video aan de scène koppelen.
pub fn attach_result(conn: &Connection, job: &Job) -> Result<(), String> {
    let (Some(scene), Some(first)) = (job.scene_id, job.outputs.first()) else { return Ok(()) };
    let col = match job.kind.as_str() {
        "afbeelding" | "opschalen" => "image_path",
        "video" => "video_path",
        _ => return Ok(()),
    };
    conn.execute(&format!("UPDATE studio_scenes SET {col} = ?1, updated_at = ?2 WHERE id = ?3"), params![first, now(), scene]).map_err(err)?;
    Ok(())
}

// ---------------------------------------------------------------- bibliotheek

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Asset {
    pub path: String,
    pub kind: String,
    pub job_id: i64,
    pub project_id: Option<i64>,
    pub prompt: String,
    pub model_id: String,
    pub created_at: String,
    /// False als het bestand intussen is verwijderd of verplaatst.
    pub exists: bool,
}

pub fn assets(conn: &Connection, limit: usize) -> Result<Vec<Asset>, String> {
    let mut out = Vec::new();
    for j in list(conn, 500)?.into_iter().filter(|j| j.state == "klaar" && !DOWNLOAD_KINDS.contains(&j.kind.as_str())) {
        for path in &j.outputs {
            out.push(Asset {
                path: path.clone(),
                kind: if path.ends_with(".webm") || path.ends_with(".mp4") { "video".into() } else { "afbeelding".into() },
                job_id: j.id,
                project_id: j.project_id,
                prompt: j.params["prompt"].as_str().unwrap_or("").to_string(),
                model_id: j.model_id.clone(),
                created_at: j.created_at.clone(),
                exists: Path::new(path).is_file(),
            });
            if out.len() >= limit {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

/// Alleen bestanden die de Studio zelf maakte, mogen getoond of geopend worden.
pub fn is_own_output(conn: &Connection, path: &str) -> Result<bool, String> {
    Ok(assets(conn, 10_000)?.iter().any(|a| a.path == path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn params(prompt: &str) -> GenParams {
        GenParams { prompt: prompt.into(), preset: "midden".into(), count: 1, ..GenParams::default() }
    }

    fn files(m: &Model) -> Vec<(&'static str, PathBuf)> {
        m.files.iter().map(|f| (f.role, PathBuf::from(format!("/m/{}", f.file)))).collect()
    }

    fn arg<'a>(a: &'a [String], flag: &str) -> Option<&'a str> {
        a.iter().position(|x| x == flag).map(|i| a[i + 1].as_str())
    }

    #[test]
    fn opdracht_naar_motoropties() {
        let z = studio_models::model("z_image_turbo").unwrap();
        let mut p = params("een rode fiets");
        p.style = "product".into();
        p.count = 3;
        let a = build_args("afbeelding", z, &files(z), &p, 42, Path::new("/uit/x.png"), false);
        assert_eq!(arg(&a, "--diffusion-model"), Some("/m/z_image_turbo-Q4_K.gguf"));
        assert_eq!(arg(&a, "--llm"), Some("/m/Qwen3-4B-Instruct-2507-Q4_K_M.gguf"));
        assert_eq!(arg(&a, "--vae"), Some("/m/flux-ae.safetensors"));
        assert_eq!(arg(&a, "--steps"), Some("8"));
        assert_eq!(arg(&a, "--cfg-scale"), Some("1"));
        assert_eq!((arg(&a, "-W"), arg(&a, "-H")), (Some("768"), Some("768")));
        assert_eq!(arg(&a, "-s"), Some("42"));
        assert_eq!(arg(&a, "-b"), Some("3"));
        assert!(arg(&a, "-p").unwrap().starts_with("een rode fiets, professional product photography"));
        assert!(!a.contains(&"-M".to_string()) && !a.contains(&"-n".to_string()));
        assert!(!a.contains(&"--offload-to-cpu".to_string()));

        let sdxl = studio_models::model("sdxl").unwrap();
        let mut q = params("kat");
        q.negative = "wazig".into();
        q.preset = "hoog".into();
        let b = build_args("afbeelding", sdxl, &files(sdxl), &q, 1, Path::new("/uit/y.png"), true);
        assert_eq!(arg(&b, "-m"), Some("/m/sd_xl_base_1.0.safetensors"));
        assert_eq!(arg(&b, "-n"), Some("wazig"));
        assert_eq!(arg(&b, "--steps"), Some("30"));
        assert!(b.contains(&"--offload-to-cpu".to_string()) && b.contains(&"--vae-tiling".to_string()), "weinig geheugen");

        let wan = studio_models::model("wan22_5b").unwrap();
        let mut v = params("een kat op een vensterbank");
        v.camera = "orbit".into();
        v.motion = "rustig".into();
        v.preset = "laag".into();
        v.init_image = Some("/in/kat.png".into());
        let c = build_args("video", wan, &files(wan), &v, 7, Path::new("/uit/z.webm"), false);
        assert_eq!(arg(&c, "-M"), Some("vid_gen"));
        assert_eq!(arg(&c, "--t5xxl"), Some("/m/umt5-xxl-encoder-Q4_K_M.gguf"));
        assert_eq!(arg(&c, "--video-frames"), Some("25"));
        assert_eq!(arg(&c, "--fps"), Some("24"));
        assert_eq!(arg(&c, "--flow-shift"), Some("3"));
        assert_eq!(arg(&c, "-i"), Some("/in/kat.png"));
        assert!(arg(&c, "--strength").is_none(), "geen sterkte bij video");
        assert!(arg(&c, "-p").unwrap().contains("orbits") && arg(&c, "-p").unwrap().contains("subtle"));
        assert_eq!(arg(&c, "-n"), Some(studio_models::WAN_NEGATIVE), "standaard negatieve prompt van Wan");

        let up = studio_models::model("realesrgan_x4").unwrap();
        let u = GenParams { init_image: Some("/in/klein.png".into()), ..GenParams::default() };
        let d = build_args("opschalen", up, &files(up), &u, 0, Path::new("/uit/groot.png"), false);
        assert_eq!(d, vec!["-M", "upscale", "--upscale-model", "/m/RealESRGAN_x4plus.pth", "-i", "/in/klein.png", "-o", "/uit/groot.png"]);
    }

    #[test]
    fn invoer_wordt_gecontroleerd() {
        let d = tempfile::tempdir().unwrap();
        let img = d.path().join("in.png");
        std::fs::write(&img, b"png").unwrap();
        let z = studio_models::model("z_image_turbo").unwrap();
        let wan1 = studio_models::model("wan21_1_3b").unwrap();
        let sd15 = studio_models::model("sd15").unwrap();
        assert!(validate("afbeelding", z, &params("")).unwrap_err().contains("Beschrijf"));
        assert!(validate("video", z, &params("x")).unwrap_err().contains("geen model voor video"));
        let mut p = params("x");
        p.width = Some(1000);
        assert!(validate("afbeelding", z, &p).unwrap_err().contains("deelbaar zijn door 16"));
        p.width = Some(1024);
        p.count = 9;
        assert!(validate("afbeelding", z, &p).is_err());
        let mut v = params("x");
        v.init_image = Some(img.to_string_lossy().into());
        assert!(validate("video", wan1, &v).unwrap_err().contains("invoerbeeld"), "1.3B kan geen beeld-naar-video");
        let mut i = params("x");
        i.init_image = Some(img.to_string_lossy().into());
        i.mask = Some(img.to_string_lossy().into());
        assert!(validate("afbeelding", z, &i).unwrap_err().contains("inpainting"));
        assert!(validate("afbeelding", sd15, &i).is_ok());
        let mut bad = params("x");
        bad.init_image = Some(d.path().join("virus.exe").to_string_lossy().into());
        assert!(validate("afbeelding", sd15, &bad).unwrap_err().contains("PNG"));
        bad.init_image = Some(d.path().join("weg.png").to_string_lossy().into());
        assert!(validate("afbeelding", sd15, &bad).unwrap_err().contains("niet gevonden"));
        let mut n = params("x");
        n.negative = "wazig".into();
        assert!(validate("afbeelding", z, &n).unwrap_err().contains("negatieve"));
        assert!(validate("opschalen", studio_models::model("realesrgan_x4").unwrap(), &GenParams::default()).unwrap_err().contains("Kies de afbeelding"));
    }

    #[test]
    fn voortgang_en_foutmeldingen() {
        assert_eq!(parse_progress("\r  |===>      | 3/20 - 1.23s/it - ETA 00:21\x1b[K"), Some((3, 20)));
        assert_eq!(parse_progress("\r|####| 1/4 - 120.00MB/s\r|==| 4/8 - 2.10it/s"), Some((4, 8)));
        assert_eq!(parse_progress("[INFO] loading model"), None);
        assert!(explain_failure("ggml_vulkan: ErrorOutOfDeviceMemory").contains("Te weinig"));
        assert!(explain_failure("CUDA error: out of memory").contains("Laag"));
        assert!(explain_failure("error: load from file failed").contains("modelbestand"));
        assert!(explain_failure("iets\nanders ging mis").contains("anders ging mis"));
        assert_eq!(human_secs(42.0), "42 s");
        assert_eq!(human_secs(125.0), "2 min 5 s");
    }

    /// Nep-motor: een script dat de uitvoer van sd-cli nadoet en een PNG schrijft.
    #[cfg(unix)]
    fn fake_engine(p: &Paths, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let dir = studio_engine::engine_dir(p).join("test");
        std::fs::create_dir_all(&dir).unwrap();
        let cli = dir.join(studio_engine::cli_name());
        std::fs::write(&cli, script).unwrap();
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
        let info = studio_engine::EngineInfo { version: "test".into(), variant: "cpu".into(), cli: cli.to_string_lossy().into(), installed_at: now() };
        std::fs::write(studio_engine::engine_dir(p).join("motor.json"), serde_json::to_string(&info).unwrap()).unwrap();
    }

    #[cfg(unix)]
    fn fake_models(dir: &Path, m: &Model) {
        std::fs::create_dir_all(dir).unwrap();
        for f in m.files {
            std::fs::File::create(dir.join(f.file)).unwrap().set_len(f.size).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn wachtrij_maken_voortgang_en_resultaat() {
        let (d, p, conn) = setup();
        let settings = Settings { studio_models_dir: d.path().join("modellen").to_string_lossy().into(), studio_output_dir: d.path().join("uit").to_string_lossy().into(), ..Settings::default() };
        let z = studio_models::model("z_image_turbo").unwrap();
        // Zonder motor en model: eerlijke melding
        assert!(create(&conn, &p, &settings, "afbeelding", "z_image_turbo", &params("fiets"), None, None, USER).unwrap_err().contains("motor"));
        fake_engine(&p, "#!/bin/sh\nout=''\nwhile [ $# -gt 0 ]; do [ \"$1\" = -o ] && out=\"$2\"; shift; done\nprintf '\\r|==>   | 1/8 - 1.0s/it'\nprintf '\\r|======| 8/8 - 1.0s/it\\n'\nprintf 'PNG' > \"$out\"\n");
        assert!(create(&conn, &p, &settings, "afbeelding", "z_image_turbo", &params("fiets"), None, None, USER).unwrap_err().contains("Modellen"));
        fake_models(Path::new(&settings.studio_models_dir), z);
        let job = create(&conn, &p, &settings, "afbeelding", "z_image_turbo", &params("Een rode fiets"), None, None, USER).unwrap();
        assert_eq!(job.state, "wachtrij");
        // De downloadrij pakt geen maak-opdracht
        assert!(work_once(&conn, &p, &settings, true).unwrap().is_none());
        let done = work_once(&conn, &p, &settings, false).unwrap().unwrap();
        assert_eq!(done.state, "klaar", "{}", done.message);
        assert_eq!(done.outputs.len(), 1);
        assert!(Path::new(&done.outputs[0]).is_file());
        assert!(done.outputs[0].starts_with(&settings.studio_output_dir));
        assert!(done.params["seed"].as_i64().is_some(), "gekozen seed bewaard");
        assert!(is_own_output(&conn, &done.outputs[0]).unwrap());
        assert!(!is_own_output(&conn, "/etc/passwd").unwrap());
        // Fout van de motor → eerlijk mislukt met uitleg
        fake_engine(&p, "#!/bin/sh\necho 'ggml_vulkan: ErrorOutOfDeviceMemory' >&2\nexit 1\n");
        create(&conn, &p, &settings, "afbeelding", "z_image_turbo", &params("x"), None, None, USER).unwrap();
        let failed = work_once(&conn, &p, &settings, false).unwrap().unwrap();
        assert_eq!(failed.state, "mislukt");
        assert!(failed.message.contains("Te weinig"));
        // Motor zegt "gelukt" maar maakt niets → niet "klaar"
        fake_engine(&p, "#!/bin/sh\nexit 0\n");
        create(&conn, &p, &settings, "afbeelding", "z_image_turbo", &params("x"), None, None, USER).unwrap();
        let empty = work_once(&conn, &p, &settings, false).unwrap().unwrap();
        assert_eq!(empty.state, "mislukt");
        assert!(empty.message.contains("geen bestand"));
    }

    #[cfg(unix)]
    #[test]
    fn annuleren_en_herstel() {
        let (d, p, conn) = setup();
        let settings = Settings { studio_models_dir: d.path().join("modellen").to_string_lossy().into(), studio_output_dir: d.path().join("uit").to_string_lossy().into(), ..Settings::default() };
        fake_engine(&p, "#!/bin/sh\nsleep 30\n");
        fake_models(Path::new(&settings.studio_models_dir), studio_models::model("sd15").unwrap());
        let a = create(&conn, &p, &settings, "afbeelding", "sd15", &params("x"), None, None, USER).unwrap();
        let b = create(&conn, &p, &settings, "afbeelding", "sd15", &params("y"), None, None, USER).unwrap();
        // Wachtende opdracht annuleren
        assert_eq!(cancel(&conn, &p, b.id).unwrap().state, "geannuleerd");
        // Lopende opdracht: vlag zetten vanuit een tweede verbinding terwijl hij draait
        let disk = crate::db::open(&p).unwrap();
        let job = create(&disk, &p, &settings, "afbeelding", "sd15", &params("z"), None, None, USER).unwrap();
        let p2 = p.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(800));
            let c = crate::db::open(&p2).unwrap();
            cancel(&c, &p2, job.id).unwrap();
        });
        let start = Instant::now();
        let res = work_once(&disk, &p, &settings, false).unwrap().unwrap();
        t.join().unwrap();
        assert_eq!(res.state, "geannuleerd");
        assert!(start.elapsed() < Duration::from_secs(10), "proces echt gestopt");
        let _ = a;
        // Herstel na herstart
        conn.execute("UPDATE studio_jobs SET state = 'bezig' WHERE id = ?1", [a.id]).unwrap();
        assert_eq!(recover(&conn).unwrap(), 1);
        assert_eq!(get(&conn, a.id).unwrap().state, "mislukt");
    }

    /// Breedte en hoogte uit de kop van een PNG.
    fn png_size(path: &str) -> (u32, u32) {
        let b = std::fs::read(path).unwrap();
        assert!(b.starts_with(b"\x89PNG\r\n\x1a\n"), "geen PNG: {path}");
        (u32::from_be_bytes(b[16..20].try_into().unwrap()), u32::from_be_bytes(b[20..24].try_into().unwrap()))
    }

    /// Echte test (workflow "Echt testen"): de motor van GitHub en SD 1.5 + Real-ESRGAN van Hugging
    /// Face downloaden (met sha256-controle), echt een afbeelding maken en die 4× vergroten — via
    /// dezelfde wachtrij als de app. Gebruikt ±4,5 GB en een paar minuten.
    #[test]
    #[ignore]
    fn echt_motor_model_afbeelding_en_opschalen() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open(&p).unwrap();
        let settings = Settings { studio_models_dir: d.path().join("modellen").to_string_lossy().into(), studio_output_dir: d.path().join("uit").to_string_lossy().into(), ..Settings::default() };
        let hw = studio_engine::detect(d.path());
        println!("Hardware: {hw:?} → klasse {:?}, motorversie {}", studio_engine::tier(&hw), studio_engine::variant(&hw));
        assert!(hw.ram_mb.is_some() && hw.free_disk_mb.is_some(), "werkgeheugen en vrije ruimte moeten bekend zijn: {hw:?}");
        let step = |downloads: bool| {
            let t = Instant::now();
            let j = work_once(&conn, &p, &settings, downloads).unwrap().expect("geen opdracht opgepakt");
            println!("#{} {} {}: {} — {} ({:.0} s)", j.id, j.kind, j.model_id, j.state, j.message, t.elapsed().as_secs_f64());
            assert_eq!(j.state, "klaar", "{}", j.message);
            j
        };
        request_download(&conn, &p, "motor", "").unwrap();
        step(true);
        let engine = studio_engine::installed(&p).unwrap();
        println!("Motor: {} ({}) — {}", engine.version, engine.variant, studio_engine::self_test(&engine).unwrap());
        for m in ["sd15", "realesrgan_x4"] {
            request_download(&conn, &p, "model", m).unwrap();
            step(true);
        }
        let gen = GenParams { prompt: "a red apple on a wooden table, photo".into(), preset: "laag".into(), width: Some(256), height: Some(256), steps: Some(4), seed: Some(42), count: 1, ..GenParams::default() };
        create(&conn, &p, &settings, "afbeelding", "sd15", &gen, None, None, USER).unwrap();
        let img = step(false);
        assert_eq!(png_size(&img.outputs[0]), (256, 256));
        let up = GenParams { init_image: Some(img.outputs[0].clone()), ..GenParams::default() };
        create(&conn, &p, &settings, "opschalen", "realesrgan_x4", &up, None, None, USER).unwrap();
        let big = step(false);
        assert_eq!(png_size(&big.outputs[0]), (1024, 1024));
        if let Ok(dir) = std::env::var("ARNET_TEST_RESULT_DIR") {
            for (i, f) in [&img.outputs[0], &big.outputs[0]].iter().enumerate() {
                let _ = std::fs::copy(f, Path::new(&dir).join(format!("studio-{i}.png")));
            }
        }
    }

    #[test]
    fn projecten_en_storyboard() {
        let (_d, p, conn) = setup();
        let pr = project_create(&conn, &p, "Zomercampagne", "Drie korte clips", USER).unwrap();
        let scene = |t: &str| Scene { id: 0, project_id: 0, position: 0, title: t.into(), prompt: format!("{t} op het strand"), camera: "pan".into(), seconds: 4.0, image_path: None, video_path: None, notes: String::new() };
        let saved = scenes_save(&conn, &p, pr.id, &[scene("Opening"), scene("Product"), scene("Slot")], USER).unwrap();
        assert_eq!(saved.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), vec!["Opening", "Product", "Slot"]);
        // Volgorde wijzigen en één verwijderen
        let reordered = vec![saved[2].clone(), saved[0].clone()];
        let again = scenes_save(&conn, &p, pr.id, &reordered, USER).unwrap();
        assert_eq!(again.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), vec!["Slot", "Opening"]);
        assert_eq!(again[0].id, saved[2].id, "zelfde scène behouden");
        let mut bad = scene("x");
        bad.camera = "salto".into();
        assert!(scenes_save(&conn, &p, pr.id, &[bad], USER).is_err());
        project_delete(&conn, &p, pr.id).unwrap();
        assert!(scenes(&conn, pr.id).unwrap().is_empty());
    }
}
