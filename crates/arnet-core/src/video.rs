//! Video-agent, stap 1: video's maken op de eigen pc met FFmpeg. Er wordt niets geplaatst of geüpload.
//!
//! - Productvideo (9:16) uit de productfoto's in Shopify, met naam, prijs en een slotbeeld.
//! - Stiltes wegknippen uit een eigen opname.
//! - Een lange video opdelen in staande stukken van hooguit 60 seconden (shorts/reels).
//!
//! FFmpeg wordt altijd aangeroepen met een lijst argumenten (nooit via een shell).

use crate::db::{err, money, Cents};
use crate::store::{append_log, Paths, Settings};
use crate::tasks;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const AGENT_ID: &str = "video";
pub const FFMPEG: &str = "ffmpeg";
/// Naam van het meegeleverde lettertype (DejaVu Sans Bold) in de werkmap van FFmpeg.
const FONT_FILE: &str = "lettertype.ttf";
/// Seconden per productfoto en voor het slotbeeld.
pub const SLIDE_SECS: f64 = 2.5;
pub const MAX_IMAGES: usize = 8;
const MAX_IMAGE_BYTES: u64 = 15 * 1024 * 1024;
pub const SHORT_SECS: u32 = 60;
pub const VIDEO_EXTENSIONS: [&str; 6] = ["mp4", "mov", "mkv", "webm", "avi", "m4v"];

/// Waar de video's komen: ~/Video's/ARNET (of ~/Videos/ARNET, afhankelijk van de taal).
pub fn default_output_dir() -> PathBuf {
    dirs::video_dir().or_else(|| dirs::home_dir().map(|h| h.join("Video's"))).unwrap_or_else(|| PathBuf::from(".")).join("ARNET")
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VideoResult {
    pub path: String,
    pub seconds: f64,
    /// Extra uitleg, bijv. hoeveel stilte er is weggeknipt.
    pub detail: String,
    /// Tekst om bij de video te plaatsen (titel, beschrijving en hashtags).
    pub caption: Option<String>,
}

/// Naam voor een bestand: "Bamboe telefoonhoes!" → "bamboe-telefoonhoes".
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').chars().take(50).collect::<String>();
    if out.is_empty() { "video".into() } else { out }
}

/// Voegt -2, -3 … toe als het bestand al bestaat, zodat er nooit iets overschreven wordt.
pub(crate) fn free_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut p = dir.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{stem}-{n}.{ext}"));
        n += 1;
    }
    p
}

/// Uitleg per besturingssysteem als FFmpeg ontbreekt (B52: nooit alleen een Linux-opdracht).
pub fn ffmpeg_missing() -> String {
    let how = if cfg!(target_os = "windows") {
        "op Windows: open PowerShell en typ  winget install Gyan.FFmpeg  en start ARNET daarna opnieuw"
    } else if cfg!(target_os = "macos") {
        "op de Mac: installeer Homebrew (brew.sh) en typ in Terminal  brew install ffmpeg"
    } else {
        "op Linux: sudo apt install ffmpeg"
    };
    format!("FFmpeg is niet gevonden. Installeer FFmpeg ({how}).")
}

pub(crate) fn run(ffmpeg: &str, args: &[String]) -> Result<String, String> {
    run_in(ffmpeg, args, None)
}

/// Zoals `run`, maar in de map `dir`: dan kunnen tekst- en lettertypebestanden in een filter
/// zonder pad worden genoemd. Een volledig pad (zeker `C:\…` op Windows) zou dubbel ontsnapt
/// moeten worden; zo is dat nergens nodig (B52).
pub(crate) fn run_in(ffmpeg: &str, args: &[String], dir: Option<&Path>) -> Result<String, String> {
    let mut cmd = crate::proces::stil(ffmpeg);
    cmd.args(args);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let out = cmd.output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ffmpeg_missing()
        } else {
            format!("FFmpeg kon niet starten: {e}")
        }
    })?;
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        // De echte oorzaak staat vaak eerder dan de laatste regels ("Conversion failed!").
        let lines: Vec<&str> = stderr.lines().collect();
        let mut shown: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|l| ["Error", "error", "Invalid", "Stray", "No such"].iter().any(|w| l.contains(w)))
            .take(2)
            .collect();
        for l in lines.iter().rev().take(3).rev() {
            if !shown.contains(l) {
                shown.push(l);
            }
        }
        return Err(format!("FFmpeg gaf een fout: {}", shown.join(" / ")));
    }
    Ok(stderr)
}

/// Lengte in seconden, gelezen uit "Duration: 00:01:02.50" van FFmpeg.
fn parse_duration(stderr: &str) -> Option<f64> {
    let d = stderr.split("Duration: ").nth(1)?.split(',').next()?.trim();
    let mut parts = d.split(':').map(|p| p.parse::<f64>().ok());
    let (h, m, s) = (parts.next()??, parts.next()??, parts.next()??);
    Some(h * 3600.0 + m * 60.0 + s)
}

/// Gegevens van een videobestand: (lengte, heeft geluid).
pub(crate) fn probe(ffmpeg: &str, input: &Path) -> Result<(f64, bool), String> {
    // "ffmpeg -i bestand" zonder uitvoer stopt altijd met een fout; de informatie staat in stderr.
    let out = crate::proces::stil(ffmpeg).arg("-hide_banner").arg("-i").arg(input).output().map_err(|e| format!("FFmpeg kon niet starten: {e}"))?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    let duration = parse_duration(&stderr).ok_or("Dit bestand kan niet als video gelezen worden")?;
    Ok((duration, stderr.contains("Audio:")))
}

pub(crate) fn check_input(input: &Path) -> Result<String, String> {
    let ext = input.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).unwrap_or_default();
    if !VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        return Err(format!("Kies een videobestand ({})", VIDEO_EXTENSIONS.join(", ")));
    }
    if !input.is_file() {
        return Err("Het videobestand is niet gevonden".into());
    }
    Ok(slug(input.file_stem().and_then(|s| s.to_str()).unwrap_or("video")))
}

fn record(conn: &Connection, paths: &Paths, title: &str, detail: &str) -> Result<(), String> {
    let task = tasks::create(conn, AGENT_ID, title, "Gemaakt op deze pc — er is niets geplaatst", false)?;
    tasks::set_status(conn, task.id, tasks::KLAAR, Some(detail))?;
    append_log(paths, &task.agent_name, title, detail)
}

// --- Productvideo uit foto's ---

/// Downloadt de productfoto's (alleen https). Geeft de paden in de tijdelijke map.
pub(crate) fn download_images(urls: &[String], dir: &Path) -> Result<Vec<PathBuf>, String> {
    let agent = crate::http::agent(Duration::from_secs(30));
    let mut out = Vec::new();
    for (i, url) in urls.iter().take(MAX_IMAGES).enumerate() {
        if !url.starts_with("https://") {
            continue;
        }
        let resp = agent.get(url).call().map_err(|e| format!("Productfoto downloaden mislukt: {}", short_err(&e)))?;
        let mut bytes = Vec::new();
        resp.into_reader().take(MAX_IMAGE_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_IMAGE_BYTES {
            return Err("Een productfoto is groter dan 15 MB".into());
        }
        let p = dir.join(format!("foto-{i}"));
        std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
        out.push(p);
    }
    Ok(out)
}

fn short_err(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("foutcode {code}"),
        ureq::Error::Transport(t) => t.kind().to_string(),
    }
}

/// Breekt een titel af op regels van ongeveer `width` tekens.
pub(crate) fn wrap(text: &str, width: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines.truncate(3);
    lines.join("\n")
}

pub struct Slides<'a> {
    pub images: &'a [PathBuf],
    pub title: &'a str,
    pub price: Option<String>,
    pub end_line: &'a str,
    pub company: &'a str,
}

/// Maakt de staande video (1080×1920, 30 fps) met FFmpeg. Teksten gaan via bestanden, zodat
/// productnamen nooit als FFmpeg-opdracht gelezen kunnen worden.
pub fn render_slides(ffmpeg: &str, s: &Slides, work: &Path, out: &Path) -> Result<f64, String> {
    if s.images.is_empty() {
        return Err("Dit product heeft geen foto's in Shopify — voeg er een toe en haal de winkelgegevens opnieuw op".into());
    }
    // Teksten en lettertype staan in de werkmap; FFmpeg draait daar en noemt ze alleen bij naam.
    let text = |name: &str, content: &str| -> Result<String, String> {
        std::fs::write(work.join(name), content).map_err(|e| e.to_string())?;
        Ok(name.to_string())
    };
    std::fs::write(work.join(FONT_FILE), crate::facturatie::FONT_BOLD).map_err(|e| e.to_string())?;
    let font = FONT_FILE;
    // Invoer en uitvoer met een volledig pad, omdat FFmpeg in de werkmap start.
    let images: Vec<PathBuf> = s.images.iter().map(|i| std::path::absolute(i).unwrap_or_else(|_| i.clone())).collect();
    let out = std::path::absolute(out).unwrap_or_else(|_| out.to_path_buf());
    let title_file = text("titel.txt", &wrap(s.title, 22))?;
    let price_file = s.price.as_deref().map(|p| text("prijs.txt", p)).transpose()?;
    let end_file = text("slot.txt", s.end_line)?;
    let company_file = text("bedrijf.txt", s.company)?;

    let mut args: Vec<String> = vec!["-hide_banner".into(), "-y".into()];
    for img in &images {
        args.extend(["-loop", "1", "-t", &SLIDE_SECS.to_string(), "-i"].map(String::from));
        args.push(img.to_string_lossy().into());
    }
    let n = s.images.len();
    args.extend(["-f", "lavfi", "-t", &SLIDE_SECS.to_string(), "-i", "color=c=0x14182b:s=1080x1920:r=30"].map(String::from));
    // De stille geluidsbron is van zichzelf oneindig. Alleen "-shortest" is niet genoeg: nieuwere
    // FFmpeg-versies (macOS, Homebrew) lieten dan tientallen seconden extra geluid door. Daarom
    // krijgt het geluid hier exact de lengte van de video, en de uitvoer ook.
    let total = (SLIDE_SECS * (n + 1) as f64).to_string();
    args.extend(["-f", "lavfi", "-t", &total, "-i", "anullsrc=r=44100:cl=stereo"].map(String::from));

    let fade = format!("fade=t=in:st=0:d=0.3,fade=t=out:st={}:d=0.3", SLIDE_SECS - 0.3);
    let draw = |file: &str, size: u32, y: &str| {
        // expansion=none: de tekst is letterlijk; anders leest FFmpeg 8 een '%' (bijv. "100% bamboe")
        // als variabele en maakt hij geen video.
        format!("drawtext=fontfile={font}:textfile={file}:expansion=none:fontsize={size}:fontcolor=white:line_spacing=12:box=1:boxcolor=black@0.55:boxborderw=24:x=(w-text_w)/2:y={y}")
    };
    let mut graph = Vec::new();
    for i in 0..n {
        let mut chain = format!(
            "[{i}:v]scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,boxblur=24:2[bg{i}];\
             [{i}:v]scale=1000:1500:force_original_aspect_ratio=decrease[fg{i}];\
             [bg{i}][fg{i}]overlay=(W-w)/2:(H-h)/2,setsar=1,fps=30,format=yuv420p"
        );
        if i == 0 {
            chain.push(',');
            chain.push_str(&draw(&title_file, 64, "180"));
        }
        if let Some(pf) = &price_file {
            chain.push(',');
            chain.push_str(&draw(pf, 84, "h-360"));
        }
        chain.push_str(&format!(",{fade}[v{i}]"));
        graph.push(chain);
    }
    graph.push(format!(
        "[{n}:v]setsar=1,format=yuv420p,{},{},{fade}[v{n}]",
        draw(&end_file, 80, "(h/2)-140"),
        draw(&company_file, 60, "(h/2)+40")
    ));
    let inputs: String = (0..=n).map(|i| format!("[v{i}]")).collect();
    graph.push(format!("{inputs}concat=n={}:v=1:a=0[out]", n + 1));

    args.extend(["-filter_complex".into(), graph.join(";")]);
    args.extend(["-map", "[out]", "-map", &format!("{}:a", n + 1), "-shortest", "-t", &total].map(String::from));
    args.extend(["-c:v", "libx264", "-preset", "veryfast", "-crf", "23", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart"].map(String::from));
    args.push(out.to_string_lossy().into());
    run_in(ffmpeg, &args, Some(work))?;
    Ok(SLIDE_SECS * (n + 1) as f64)
}

/// Productvideo voor TikTok, Reels en Shorts uit de foto's van een product.
pub fn product_video(conn: &Connection, paths: &Paths, settings: &Settings, ffmpeg: &str, product_id: &str, out_dir: &Path) -> Result<VideoResult, String> {
    let (title, price): (String, Option<Cents>) = conn
        .query_row("SELECT title, price_cents FROM shopify_products WHERE id = ?1", [product_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .ok_or("Onbekend product — haal eerst de winkelgegevens op")?;
    let currency: String = conn
        .query_row("SELECT currency FROM shopify_sync WHERE id = 1", [], |r| r.get::<_, Option<String>>(0))
        .optional()
        .map_err(err)?
        .flatten()
        .unwrap_or_else(|| "EUR".into());
    let mut stmt = conn.prepare("SELECT url FROM shopify_product_images WHERE product_id = ?1 ORDER BY position").map_err(err)?;
    let urls: Vec<String> = stmt.query_map([product_id], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    if urls.is_empty() {
        return Err("Dit product heeft geen foto's in Shopify — voeg er een toe en haal de winkelgegevens opnieuw op".into());
    }
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let images = download_images(&urls, work.path())?;
    let company = if settings.company_name.is_empty() { "Bestel nu online".to_string() } else { settings.company_name.clone() };
    let slides = Slides { images: &images, title: &title, price: price.map(|p| money(p, &currency)), end_line: "Nu in onze webshop", company: &company };
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Map voor video's kan niet gemaakt worden: {e}"))?;
    let out = free_path(out_dir, &format!("{}-{}", slug(&title), chrono::Local::now().format("%Y%m%d")), "mp4");
    let seconds = render_slides(ffmpeg, &slides, work.path(), &out)?;

    // Tekst bij de video: dezelfde concepttekst als bij Marketing (vaste tekst of AI als die aanstaat).
    let caption = crate::marketing::concept(conn, paths, settings, &crate::ai::Endpoints::default(), product_id, "social").map(|c| c.text).ok();
    if let Some(c) = &caption {
        let _ = std::fs::write(out.with_extension("txt"), c);
    }
    let detail = format!("{title}: {} foto's, {seconds:.0} seconden → {}", images.len(), out.display());
    record(conn, paths, "Productvideo gemaakt", &detail)?;
    Ok(VideoResult { path: out.to_string_lossy().into(), seconds, detail: format!("{} foto's", images.len()), caption })
}

// --- Stiltes wegknippen ---

/// Stiltes uit de uitvoer van FFmpeg's silencedetect: [(begin, eind)].
pub fn parse_silences(stderr: &str, duration: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut start = None;
    for line in stderr.lines() {
        if let Some(v) = line.split("silence_start: ").nth(1) {
            start = v.split_whitespace().next().and_then(|s| s.parse::<f64>().ok());
        } else if let Some(v) = line.split("silence_end: ").nth(1) {
            if let (Some(s), Some(e)) = (start.take(), v.split_whitespace().next().and_then(|s| s.parse::<f64>().ok())) {
                out.push((s.max(0.0), e));
            }
        }
    }
    if let Some(s) = start {
        out.push((s, duration)); // stilte tot het einde
    }
    out
}

/// Stukken die blijven, met een klein randje rond elke stilte zodat woorden niet afgekapt worden.
pub fn keep_segments(silences: &[(f64, f64)], duration: f64, pad: f64) -> Vec<(f64, f64)> {
    let mut keep = Vec::new();
    let mut pos = 0.0;
    for &(s, e) in silences {
        let (cut_from, cut_to) = (s + pad, e - pad);
        if cut_to - cut_from < 0.1 {
            continue;
        }
        if cut_from > pos {
            keep.push((pos, cut_from));
        }
        pos = cut_to;
    }
    if duration > pos {
        keep.push((pos, duration));
    }
    keep.retain(|(a, b)| b - a >= 0.05);
    keep
}

pub fn remove_silences(conn: &Connection, paths: &Paths, ffmpeg: &str, input: &Path, out_dir: &Path) -> Result<VideoResult, String> {
    let stem = check_input(input)?;
    let (duration, audio) = probe(ffmpeg, input)?;
    if !audio {
        return Err("Deze video heeft geen geluid, dus er zijn geen stiltes te vinden".into());
    }
    let detect = run(
        ffmpeg,
        &["-hide_banner".into(), "-i".into(), input.to_string_lossy().into(), "-af".into(), "silencedetect=noise=-30dB:d=0.6".into(), "-vn".into(), "-f".into(), "null".into(), "-".into()],
    )?;
    let keep = keep_segments(&parse_silences(&detect, duration), duration, 0.15);
    let kept: f64 = keep.iter().map(|(a, b)| b - a).sum();
    if keep.is_empty() || duration - kept < 0.5 {
        return Err("Geen stiltes gevonden om weg te knippen".into());
    }
    let expr = keep.iter().map(|(a, b)| format!("between(t,{a:.3},{b:.3})")).collect::<Vec<_>>().join("+");
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Map voor video's kan niet gemaakt worden: {e}"))?;
    let out = free_path(out_dir, &format!("{stem}-zonder-stiltes"), "mp4");
    let args: Vec<String> = vec![
        "-hide_banner".into(),
        "-y".into(),
        "-i".into(),
        input.to_string_lossy().into(),
        "-vf".into(),
        format!("select='{expr}',setpts=N/FRAME_RATE/TB"),
        "-af".into(),
        format!("aselect='{expr}',asetpts=N/SR/TB"),
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "veryfast".into(),
        "-crf".into(),
        "21".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-c:a".into(),
        "aac".into(),
        "-movflags".into(),
        "+faststart".into(),
        out.to_string_lossy().into(),
    ];
    run(ffmpeg, &args)?;
    let removed = duration - kept;
    let detail = format!("{} seconden stilte weggeknipt uit een video van {:.0} seconden → {}", nl(removed), duration, out.display());
    record(conn, paths, "Stiltes weggeknipt", &detail)?;
    Ok(VideoResult { path: out.to_string_lossy().into(), seconds: kept, detail: format!("{} seconden stilte weggeknipt", nl(removed)), caption: None })
}

/// 6.4 → "6,4"
fn nl(secs: f64) -> String {
    format!("{secs:.1}").replace('.', ",")
}

// --- Lange video → staande shorts ---

pub fn make_shorts(conn: &Connection, paths: &Paths, ffmpeg: &str, input: &Path, out_dir: &Path) -> Result<Vec<VideoResult>, String> {
    let stem = check_input(input)?;
    let (duration, _) = probe(ffmpeg, input)?;
    let parts = (duration / SHORT_SECS as f64).ceil().max(1.0) as usize;
    if parts > 60 {
        return Err("De video is langer dan een uur — knip hem eerst in stukken".into());
    }
    let dir = free_path(out_dir, &format!("{stem}-shorts"), "d").with_extension("");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Map voor video's kan niet gemaakt worden: {e}"))?;
    let pattern = dir.join(format!("{stem}-%02d.mp4"));
    let args: Vec<String> = vec![
        "-hide_banner".into(),
        "-y".into(),
        "-i".into(),
        input.to_string_lossy().into(),
        "-vf".into(),
        // Midden uitsnijden tot 9:16 (een staande video blijft zoals hij is) en naar 1080×1920.
        "crop='min(iw,ih*9/16)':ih,scale=1080:1920,setsar=1".into(),
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "veryfast".into(),
        "-crf".into(),
        "21".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-c:a".into(),
        "aac".into(),
        "-force_key_frames".into(),
        format!("expr:gte(t,n_forced*{SHORT_SECS})"),
        "-f".into(),
        "segment".into(),
        "-segment_time".into(),
        SHORT_SECS.to_string(),
        "-reset_timestamps".into(),
        "1".into(),
        "-segment_start_number".into(),
        "1".into(),
        pattern.to_string_lossy().into(),
    ];
    run(ffmpeg, &args)?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    files.sort();
    let results: Vec<VideoResult> = files
        .iter()
        .map(|f| {
            let secs = probe(ffmpeg, f).map(|(d, _)| d).unwrap_or(0.0);
            VideoResult { path: f.to_string_lossy().into(), seconds: secs, detail: String::new(), caption: None }
        })
        .collect();
    record(conn, paths, "Shorts gemaakt", &format!("{} staande stukken van hooguit {SHORT_SECS} seconden → {}", results.len(), dir.display()))?;
    Ok(results)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VideoFile {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub modified: String,
}

/// De laatst gemaakte video's in de ARNET-map (ook in submappen voor shorts).
pub fn list(out_dir: &Path, limit: usize) -> Vec<VideoFile> {
    let mut files = Vec::new();
    let mut dirs = vec![out_dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let Ok(meta) = e.metadata() else { continue };
            if meta.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "mp4") {
                let modified: chrono::DateTime<chrono::Local> = meta.modified().map(Into::into).unwrap_or_else(|_| chrono::Local::now());
                files.push(VideoFile {
                    name: p.file_name().map(|n| n.to_string_lossy().into()).unwrap_or_default(),
                    path: p.to_string_lossy().into(),
                    size_bytes: meta.len(),
                    modified: modified.to_rfc3339(),
                });
            }
        }
    }
    files.sort_by(|a, b| b.modified.cmp(&a.modified));
    files.truncate(limit);
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::read_log;

    fn have_ffmpeg() -> bool {
        crate::proces::stil(FFMPEG).arg("-version").output().is_ok_and(|o| o.status.success())
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn ffmpeg(args: &[&str]) {
        let ok = crate::proces::stil(FFMPEG).args(["-hide_banner", "-loglevel", "error", "-y"]).args(args).status().unwrap().success();
        assert!(ok, "ffmpeg {args:?}");
    }

    #[test]
    fn names_and_text_helpers() {
        assert_eq!(slug("Bamboe telefoonhoes!"), "bamboe-telefoonhoes");
        assert_eq!(slug("../../etc/passwd"), "etc-passwd");
        assert_eq!(slug("???"), "video");
        assert_eq!(wrap("Bamboe telefoonhoes met extra stevige rand voor iPhone", 22), "Bamboe telefoonhoes\nmet extra stevige rand\nvoor iPhone");
        assert_eq!(parse_duration("  Duration: 00:01:02.50, start: 0"), Some(62.5));
    }

    #[test]
    fn silences_become_cuts_with_padding() {
        let log = "[silencedetect] silence_start: 1.0\n[silencedetect] silence_end: 2.5 | silence_duration: 1.5\n[silencedetect] silence_start: 5.8\n";
        let s = parse_silences(log, 6.0);
        assert_eq!(s, vec![(1.0, 2.5), (5.8, 6.0)]);
        // Laatste stilte (0,2 s) is na het randje te kort om te knippen.
        assert_eq!(keep_segments(&s, 6.0, 0.15), vec![(0.0, 1.15), (2.35, 6.0)]);
    }

    #[test]
    fn wrong_files_are_refused() {
        let (_d, p, conn) = setup();
        let dir = tempfile::tempdir().unwrap();
        assert!(remove_silences(&conn, &p, FFMPEG, Path::new("/etc/passwd"), dir.path()).unwrap_err().starts_with("Kies een videobestand"));
        assert_eq!(remove_silences(&conn, &p, FFMPEG, &dir.path().join("weg.mp4"), dir.path()).unwrap_err(), "Het videobestand is niet gevonden");
        // De installatietip hoort bij het systeem waarop de app draait (ook op Windows en Mac getest).
        assert_eq!(run("bestaat-niet-ffmpeg", &[]).unwrap_err(), ffmpeg_missing());
        assert!(ffmpeg_missing().starts_with("FFmpeg is niet gevonden. Installeer FFmpeg (op "));
    }

    #[test]
    fn product_without_photos_gives_clear_message() {
        let (_d, p, conn) = setup();
        conn.execute("INSERT INTO shopify_products (id, title, status, tracks_inventory) VALUES ('x', 'Hoes', 'ACTIVE', 0)", []).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let e = product_video(&conn, &p, &Settings::default(), FFMPEG, "x", dir.path()).unwrap_err();
        assert!(e.starts_with("Dit product heeft geen foto's"), "{e}");
        assert!(product_video(&conn, &p, &Settings::default(), FFMPEG, "onbekend", dir.path()).is_err());
    }

    #[test]
    fn shop_sync_stores_https_image_addresses() {
        let (_d, _p, conn) = setup();
        let (url, h) = crate::ai::tests::serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        crate::shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM shopify_product_images WHERE product_id = 'gid://shopify/Product/1'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 2);
    }

    #[test]
    fn renders_vertical_product_video() {
        assert!(have_ffmpeg(), "FFmpeg is nodig voor deze test (sudo apt install ffmpeg)");
        let work = tempfile::tempdir().unwrap();
        let a = work.path().join("a.png");
        let b = work.path().join("b.jpg");
        ffmpeg(&["-f", "lavfi", "-i", "testsrc=size=800x600", "-frames:v", "1", a.to_str().unwrap()]);
        ffmpeg(&["-f", "lavfi", "-i", "smptebars=size=600x900", "-frames:v", "1", b.to_str().unwrap()]);
        let images = vec![a, b];
        let out = work.path().join("uit.mp4");
        // Een productnaam met tekens die in FFmpeg-filters iets betekenen, mag niets breken.
        let title = "Hoes 'Pro': 100% bamboe, [nieuw]; a=b";
        let slides = Slides { images: &images, title, price: Some("€24,95".into()), end_line: "Nu in onze webshop", company: "Arnet Test BV" };
        let secs = render_slides(FFMPEG, &slides, work.path(), &out).unwrap();
        assert_eq!(secs, 7.5);
        let info = String::from_utf8_lossy(&crate::proces::stil(FFMPEG).arg("-hide_banner").arg("-i").arg(&out).output().unwrap().stderr).to_string();
        assert!(info.contains("1080x1920"), "{info}");
        assert!(info.contains("Audio: aac"), "{info}");
        let d = parse_duration(&info).unwrap();
        assert!((7.0..=8.0).contains(&d), "{d}");
    }

    #[test]
    fn cuts_silences_and_makes_shorts() {
        assert!(have_ffmpeg(), "FFmpeg is nodig voor deze test (sudo apt install ffmpeg)");
        let (_d, p, conn) = setup();
        let work = tempfile::tempdir().unwrap();
        let input = work.path().join("Mijn opname.mp4");
        // 6 seconden: toon, 2 seconden stilte (1,5–3,5 s), toon.
        ffmpeg(&[
            "-f", "lavfi", "-i", "testsrc=size=640x360:rate=25:duration=6",
            "-f", "lavfi", "-i", "aevalsrc='if(between(t,1.5,3.5),0,0.5*sin(440*2*PI*t))':s=44100:d=6",
            "-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac", "-shortest", input.to_str().unwrap(),
        ]);
        let out_dir = work.path().join("ARNET");
        let r = remove_silences(&conn, &p, FFMPEG, &input, &out_dir).unwrap();
        assert!(r.path.ends_with("mijn-opname-zonder-stiltes.mp4"), "{}", r.path);
        let (d, audio) = probe(FFMPEG, Path::new(&r.path)).unwrap();
        assert!(audio && (3.9..=4.6).contains(&d), "lengte {d}");
        assert!(read_log(&p, 1).unwrap()[0].action == "Stiltes weggeknipt");
        // Nog een keer: nieuwe naam, het eerste bestand wordt niet overschreven.
        let r2 = remove_silences(&conn, &p, FFMPEG, &input, &out_dir).unwrap();
        assert!(r2.path.ends_with("mijn-opname-zonder-stiltes-2.mp4"));

        let shorts = make_shorts(&conn, &p, FFMPEG, &input, &out_dir).unwrap();
        assert_eq!(shorts.len(), 1);
        assert!(shorts[0].path.ends_with("mijn-opname-01.mp4"), "{}", shorts[0].path);
        let info = String::from_utf8_lossy(&crate::proces::stil(FFMPEG).arg("-hide_banner").arg("-i").arg(&shorts[0].path).output().unwrap().stderr).to_string();
        assert!(info.contains("1080x1920"), "{info}");
        assert_eq!(list(&out_dir, 10).len(), 3);
        let t = tasks::list(&conn, 1).unwrap().remove(0);
        assert_eq!((t.agent_id.as_str(), t.demo), (AGENT_ID, false));
    }
}
