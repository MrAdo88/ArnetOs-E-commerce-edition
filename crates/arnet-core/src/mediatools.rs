//! Media Edition: overzicht van je producties (Fase 8, B43). Welke audio- en videoprogramma's er
//! staan (met versie), je recente opnames en projecten in ~/Producties, en **Podcast klaar**: van een
//! opname (audio of video) een MP3 op de podcastnorm (−16 LUFS), zodat elke aflevering even hard
//! klinkt. Het origineel wordt nooit veranderd.

use crate::designtools::{extension, free_name, inside_folder};
use crate::devtools::{parse_version, run};
use crate::store::{append_log, Paths};
use crate::video;
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Map met producties (staat in de persoonlijke map van elke nieuwe gebruiker).
pub const MEDIA_DIR: &str = "Producties";
/// Submap waar "Podcast klaar" de MP3's neerzet.
pub const READY_DIR: &str = "Klaar";
const MAX_FILES: usize = 20;
/// Grootste opname voor "Podcast klaar" (een video van een paar uur past).
const MAX_INPUT_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// Podcastnorm: integrated loudness, true peak en loudness range (EBU R128 / de norm van Apple en Spotify).
pub const TARGET_LUFS: f64 = -16.0;
const TARGET_TP: f64 = -1.5;
const TARGET_LRA: f64 = 11.0;

/// (id, naam, Debian-pakket). De versie komt uit dpkg: zo start er geen programma met een venster.
const TOOLS: [(&str, &str, &str); 8] = [
    ("audacity", "Audacity", "audacity"),
    ("ardour", "Ardour", "ardour"),
    ("kdenlive", "Kdenlive", "kdenlive"),
    ("obs", "OBS Studio", "obs-studio"),
    ("handbrake", "HandBrake", "handbrake"),
    ("subtitleeditor", "Subtitle Editor", "subtitleeditor"),
    ("kid3", "Kid3 (tags)", "kid3-qt"),
    ("ffmpeg", "FFmpeg", "ffmpeg"),
];

/// Bestandstypen die als productie tellen: (extensie, soort)
const KINDS: [(&str, &str); 17] = [
    ("wav", "Audio"),
    ("flac", "Audio"),
    ("mp3", "Audio"),
    ("m4a", "Audio"),
    ("ogg", "Audio"),
    ("opus", "Audio"),
    ("aac", "Audio"),
    ("mp4", "Video"),
    ("mkv", "Video"),
    ("mov", "Video"),
    ("webm", "Video"),
    ("ardour", "Ardour-sessie"),
    ("aup3", "Audacity-project"),
    ("kdenlive", "Kdenlive-project"),
    ("srt", "Ondertitels"),
    ("vtt", "Ondertitels"),
    ("txt", "Tekst / script"),
];

/// Waar "Podcast klaar" mee werkt (bij video alleen het geluid).
const PODCAST_INPUT: [&str; 11] = ["wav", "flac", "mp3", "m4a", "ogg", "opus", "aac", "mp4", "mkv", "mov", "webm"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    /// None = niet geïnstalleerd
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MediaFile {
    pub name: String,
    pub path: String,
    /// Map binnen Producties, meestal de serie of klant (leeg = in Producties zelf)
    pub folder: String,
    pub kind: String,
    pub bytes: u64,
    pub modified: String,
    /// Kan "Podcast klaar" ervan maken?
    pub podcast_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MediaOverview {
    pub tools: Vec<Tool>,
    pub media_dir: String,
    pub files: Vec<MediaFile>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Podcast {
    pub path: String,
    pub bytes: u64,
    pub seconds: f64,
    /// Luidheid van het origineel in LUFS
    pub loudness_before: f64,
    /// Luidheid van de MP3 in LUFS
    pub loudness_after: f64,
}

/// Versie uit `dpkg-query` ("7:7.1.1-1" → "7.1.1"); None als het pakket niet is geïnstalleerd.
fn package_version(package: &str) -> Option<String> {
    let out = run("dpkg-query", &["-W", "-f=${db:Status-Status} ${Version}", package], None, Duration::from_secs(5))?;
    let version = out.trim().strip_prefix("installed ")?;
    let version = version.rsplit_once(':').map(|(_, v)| v).unwrap_or(version);
    parse_version(version)
}

pub fn tools() -> Vec<Tool> {
    TOOLS
        .iter()
        .map(|(id, name, package)| Tool { id: id.to_string(), name: name.to_string(), version: package_version(package) })
        .collect()
}

pub fn media_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(MEDIA_DIR))
}

fn kind_of(path: &Path) -> Option<&'static str> {
    let ext = extension(path);
    KINDS.iter().find(|(e, _)| *e == ext).map(|(_, k)| *k)
}

/// Recente producties in `dir` en één niveau submappen (series, klanten), nieuwste eerst. Verborgen
/// bestanden en de map Klaar tellen niet mee. Een Ardour-sessie is een map; het .ardour-bestand erin telt.
pub fn files(dir: &Path) -> Vec<MediaFile> {
    let mut found: Vec<(std::time::SystemTime, PathBuf, String, u64)> = Vec::new();
    let mut scan = |d: &Path, folder: &str| {
        let Ok(entries) = std::fs::read_dir(d) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(meta) = e.metadata() else { continue };
            if name.starts_with('.') || !meta.is_file() || kind_of(&e.path()).is_none() {
                continue;
            }
            found.push((meta.modified().unwrap_or(std::time::UNIX_EPOCH), e.path(), folder.to_string(), meta.len()));
        }
    };
    scan(dir, "");
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !name.starts_with('.') && name != READY_DIR {
                scan(&e.path(), &name);
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found
        .into_iter()
        .take(MAX_FILES)
        .map(|(time, path, folder, bytes)| MediaFile {
            name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            kind: kind_of(&path).unwrap_or("").to_string(),
            podcast_ready: PODCAST_INPUT.contains(&extension(&path).as_str()),
            path: path.to_string_lossy().into_owned(),
            folder,
            bytes,
            modified: DateTime::<Utc>::from(time).to_rfc3339(),
        })
        .collect()
}

pub fn overview() -> MediaOverview {
    let dir = media_dir().unwrap_or_else(|| PathBuf::from(MEDIA_DIR));
    MediaOverview { tools: tools(), media_dir: dir.to_string_lossy().into_owned(), files: files(&dir) }
}

/// Pad binnen `base` (na het oplossen van symbolische links); anders een foutmelding.
pub fn inside(base: &Path, path: &str) -> Result<PathBuf, String> {
    inside_folder(base, path, MEDIA_DIR)
}

/// Meetwaarden van het loudnorm-filter (het laatste JSON-blok in de uitvoer van FFmpeg).
#[derive(Debug, Clone, PartialEq)]
struct Loudness {
    input_i: f64,
    input_tp: f64,
    input_lra: f64,
    input_thresh: f64,
    target_offset: f64,
    output_i: f64,
}

fn parse_loudness(stderr: &str) -> Option<Loudness> {
    let start = stderr.rfind('{')?;
    let end = start + stderr[start..].find('}')?;
    let v: serde_json::Value = serde_json::from_str(&stderr[start..=end]).ok()?;
    // Waarden staan als tekst in de JSON; "-inf" (stilte) wordt geen getal en geeft dus None
    let num = |key: &str| v.get(key)?.as_str()?.trim().parse::<f64>().ok().filter(|n| n.is_finite());
    Some(Loudness {
        input_i: num("input_i")?,
        input_tp: num("input_tp")?,
        input_lra: num("input_lra")?,
        input_thresh: num("input_thresh")?,
        target_offset: num("target_offset")?,
        output_i: num("output_i")?,
    })
}

/// Luidheid (integrated, LUFS) uit de samenvatting van het ebur128-filter.
fn parse_ebur128(stderr: &str) -> Option<f64> {
    let summary = stderr.rsplit("Summary:").next()?;
    summary.split("I:").nth(1)?.split("LUFS").next()?.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Lengte in seconden uit "Duration: 00:31:05.20" (0 als FFmpeg het niet meldt).
fn duration(stderr: &str) -> f64 {
    let Some(d) = stderr.split("Duration: ").nth(1).and_then(|s| s.split(',').next()) else { return 0.0 };
    let parts: Vec<f64> = d.trim().split(':').filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [h, m, s] => h * 3600.0 + m * 60.0 + s,
        _ => 0.0,
    }
}

/// Maakt van een opname uit Producties een MP3 (128 kbit/s, 44,1 kHz) op −16 LUFS in Producties/Klaar.
/// Twee rondes met het loudnorm-filter van FFmpeg: eerst meten, dan precies bijstellen. Bij een video
/// alleen het geluid. Er wordt nooit iets overschreven.
pub fn podcast_ready(paths: &Paths, base: &Path, file: &str) -> Result<Podcast, String> {
    let source = inside(base, file)?;
    if !PODCAST_INPUT.contains(&extension(&source).as_str()) {
        return Err("Podcast klaar werkt met audio (WAV, FLAC, MP3, M4A, OGG, Opus, AAC) of video (MP4, MKV, MOV, WebM)".into());
    }
    let bytes = std::fs::metadata(&source).map_err(|e| e.to_string())?.len();
    if bytes > MAX_INPUT_BYTES {
        return Err("Dit bestand is te groot (max. 8 GB)".into());
    }
    let src = source.display().to_string();
    let target = format!("I={TARGET_LUFS}:TP={TARGET_TP}:LRA={TARGET_LRA}");

    // Ronde 1: meten
    let args: Vec<String> = ["-hide_banner", "-nostdin", "-i", &src, "-vn", "-af", &format!("loudnorm={target}:print_format=json"), "-f", "null", "-"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let measured = video::run(video::FFMPEG, &args).map_err(|_| "Dit bestand kan niet als geluid gelezen worden".to_string())?;
    let seconds = duration(&measured);
    let m = parse_loudness(&measured).ok_or("Geen geluid gevonden in dit bestand (alleen stilte?)")?;

    // Ronde 2: bijstellen met de gemeten waarden en als MP3 bewaren
    let out_dir = base.join(READY_DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", out_dir.display()))?;
    let stem: String = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "aflevering".into());
    let out = free_name(&out_dir, &stem, "mp3");
    let filter = format!(
        "loudnorm={target}:measured_I={}:measured_TP={}:measured_LRA={}:measured_thresh={}:offset={}:linear=true:print_format=json",
        m.input_i, m.input_tp, m.input_lra, m.input_thresh, m.target_offset
    );
    let out_arg = out.display().to_string();
    let args: Vec<String> = [
        "-hide_banner", "-nostdin", "-n", "-i", &src, "-vn", "-af", &filter, "-ar", "44100", "-c:a", "libmp3lame", "-b:a", "128k",
        "-id3v2_version", "3", "-metadata", &format!("title={stem}"), &out_arg,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let made = match video::run(video::FFMPEG, &args) {
        Ok(stderr) => stderr,
        Err(e) => {
            let _ = std::fs::remove_file(&out); // geen half bestand achterlaten
            return Err(e);
        }
    };
    // De MP3 zelf nameten (loudnorm geeft alleen een schatting); lukt dat niet, dan de schatting
    let check: Vec<String> = ["-hide_banner", "-nostdin", "-i", &out_arg, "-af", "ebur128", "-f", "null", "-"].iter().map(|s| s.to_string()).collect();
    let after = video::run(video::FFMPEG, &check)
        .ok()
        .and_then(|e| parse_ebur128(&e))
        .or_else(|| parse_loudness(&made).map(|l| l.output_i))
        .unwrap_or(m.output_i);
    let out_bytes = std::fs::metadata(&out).map(|m| m.len()).map_err(|_| "Omzetten is mislukt".to_string())?;
    append_log(paths, "gebruiker", "Podcast klaar", &format!("{} → {} ({:.1} → {:.1} LUFS)", source.display(), out.display(), m.input_i, after))?;
    Ok(Podcast { path: out_arg, bytes: out_bytes, seconds, loudness_before: m.input_i, loudness_after: after })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn setup() -> (tempfile::TempDir, PathBuf, Paths) {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join(MEDIA_DIR);
        std::fs::create_dir_all(&base).unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, base, p)
    }

    fn have_ffmpeg() -> bool {
        Command::new(video::FFMPEG).arg("-version").output().is_ok_and(|o| o.status.success())
    }

    fn ffmpeg(args: &[&str]) {
        let ok = Command::new(video::FFMPEG).args(["-hide_banner", "-loglevel", "error", "-y"]).args(args).status().unwrap().success();
        assert!(ok, "ffmpeg {args:?}");
    }

    /// Luidheid van een bestand volgens FFmpeg (ebur128-meting).
    fn measure(path: &Path) -> f64 {
        let out = Command::new(video::FFMPEG).args(["-hide_banner", "-nostdin", "-i"]).arg(path).args(["-af", "ebur128", "-f", "null", "-"]).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        let summary = err.rsplit("Summary:").next().unwrap();
        summary.split("I:").nth(1).unwrap().split("LUFS").next().unwrap().trim().parse().unwrap()
    }

    #[test]
    fn lists_productions_one_level_deep() {
        let (_d, base, _p) = setup();
        std::fs::write(base.join("intro.WAV"), "x").unwrap();
        std::fs::write(base.join(".verborgen.mp3"), "x").unwrap();
        std::fs::write(base.join("logo.png"), "x").unwrap();
        std::fs::create_dir_all(base.join("De Ondernemerspodcast/afl 12/interchange")).unwrap();
        std::fs::write(base.join("De Ondernemerspodcast/aflevering 12.mkv"), "x").unwrap();
        std::fs::write(base.join("De Ondernemerspodcast/script.txt"), "x").unwrap();
        std::fs::write(base.join("De Ondernemerspodcast/afl 12/afl 12.ardour"), "x").unwrap();
        std::fs::create_dir_all(base.join(READY_DIR)).unwrap();
        std::fs::write(base.join(READY_DIR).join("intro.mp3"), "x").unwrap();
        let mut list = files(&base);
        list.sort_by(|a, b| a.name.cmp(&b.name));
        let names: Vec<(&str, &str, &str, bool)> = list.iter().map(|f| (f.name.as_str(), f.folder.as_str(), f.kind.as_str(), f.podcast_ready)).collect();
        assert_eq!(
            names,
            vec![
                ("aflevering 12.mkv", "De Ondernemerspodcast", "Video", true),
                ("intro.WAV", "", "Audio", true),
                ("script.txt", "De Ondernemerspodcast", "Tekst / script", false),
            ]
        );
        assert!(files(Path::new("/bestaat/niet")).is_empty());
        assert_eq!(tools().len(), TOOLS.len());
        assert_eq!(package_version("arnet-bestaat-niet"), None);
    }

    #[test]
    fn reads_loudnorm_measurements() {
        let stderr = "size=N/A\n[Parsed_loudnorm_0 @ 0x1] \n{\n\t\"input_i\" : \"-23.50\",\n\t\"input_tp\" : \"-4.01\",\n\t\"input_lra\" : \"6.20\",\n\t\"input_thresh\" : \"-33.71\",\n\t\"output_i\" : \"-16.02\",\n\t\"output_tp\" : \"-1.50\",\n\t\"output_lra\" : \"5.10\",\n\t\"output_thresh\" : \"-26.20\",\n\t\"normalization_type\" : \"linear\",\n\t\"target_offset\" : \"0.02\"\n}\n";
        let l = parse_loudness(stderr).unwrap();
        assert_eq!((l.input_i, l.input_tp, l.target_offset, l.output_i), (-23.5, -4.01, 0.02, -16.02));
        assert!(parse_loudness(&stderr.replace("\"-23.50\"", "\"-inf\"")).is_none(), "stilte");
        assert!(parse_loudness("geen json").is_none());
        assert_eq!(duration("  Duration: 00:31:05.50, start: 0.0"), 1865.5);
        assert_eq!(duration("niets"), 0.0);
        let ebu = "[Parsed_ebur128_0 @ 0x1] Summary:\n\n  Integrated loudness:\n    I:         -16.4 LUFS\n    Threshold: -26.5 LUFS\n";
        assert_eq!(parse_ebur128(ebu), Some(-16.4));
        assert_eq!(parse_ebur128("niets"), None);
    }

    #[test]
    fn only_media_inside_the_productions_folder() {
        let (d, base, p) = setup();
        std::fs::write(d.path().join("geheim.wav"), "x").unwrap();
        let err = podcast_ready(&p, &base, d.path().join("geheim.wav").to_str().unwrap()).unwrap_err();
        assert!(err.contains("Alleen bestanden uit je map Producties"), "{err}");
        std::fs::write(base.join("script.txt"), "x").unwrap();
        assert!(podcast_ready(&p, &base, base.join("script.txt").to_str().unwrap()).unwrap_err().contains("werkt met audio"));
    }

    #[test]
    fn makes_a_podcast_mp3_at_minus_16_lufs_without_touching_the_original() {
        if !have_ffmpeg() {
            eprintln!("FFmpeg ontbreekt: test overgeslagen");
            return;
        }
        let (_d, base, p) = setup();
        let show = base.join("De Ondernemerspodcast");
        std::fs::create_dir_all(&show).unwrap();
        // Een zachte opname (ongeveer −30 LUFS) van 20 seconden: een toon met wat ruis
        let src = show.join("aflevering 12.wav");
        ffmpeg(&["-f", "lavfi", "-i", "sine=f=220:d=20", "-f", "lavfi", "-i", "anoisesrc=d=20:a=0.05", "-filter_complex", "amix=inputs=2,volume=-24dB", src.to_str().unwrap()]);
        let before = std::fs::read(&src).unwrap();
        let r = podcast_ready(&p, &base, src.to_str().unwrap()).unwrap();
        // Per mapdeel vergelijken: Windows gebruikt \ in plaats van /.
        assert!(Path::new(&r.path).ends_with(Path::new("Producties").join("Klaar").join("aflevering 12.mp3")), "{}", r.path);
        assert!(r.loudness_before < -25.0, "zacht origineel: {}", r.loudness_before);
        assert!((r.loudness_after - TARGET_LUFS).abs() < 1.0, "na: {}", r.loudness_after);
        assert!((r.seconds - 20.0).abs() < 0.5, "{}", r.seconds);
        // Zelf nameten: de MP3 zit echt op de podcastnorm
        let measured = measure(Path::new(&r.path));
        assert!((measured - TARGET_LUFS).abs() < 1.0, "gemeten {measured}");
        assert!((measured - r.loudness_after).abs() < 0.05, "gemeld {} = gemeten {measured}", r.loudness_after);
        assert_eq!(std::fs::read(&src).unwrap(), before, "origineel onveranderd");
        // Nog een keer: niets overschreven
        let again = podcast_ready(&p, &base, src.to_str().unwrap()).unwrap();
        assert!(again.path.ends_with("aflevering 12-2.mp3"));
        // Van een video alleen het geluid
        let vid = show.join("interview.mp4");
        ffmpeg(&["-f", "lavfi", "-i", "color=c=black:s=320x240:d=5", "-f", "lavfi", "-i", "sine=f=330:d=5", "-shortest", "-c:v", "libx264", "-c:a", "aac", vid.to_str().unwrap()]);
        let v = podcast_ready(&p, &base, vid.to_str().unwrap()).unwrap();
        let info = String::from_utf8_lossy(&Command::new(video::FFMPEG).args(["-hide_banner", "-i", &v.path]).output().unwrap().stderr).to_string();
        assert!(info.contains("Audio: mp3") && !info.contains("Video:"), "{info}");
        // Stilte geeft een duidelijke melding
        let silent = show.join("stil.wav");
        ffmpeg(&["-f", "lavfi", "-i", "anullsrc=d=3", "-t", "3", silent.to_str().unwrap()]);
        assert!(podcast_ready(&p, &base, silent.to_str().unwrap()).unwrap_err().contains("Geen geluid"));
        assert!(crate::store::read_log(&p, 5).unwrap().iter().any(|e| e.action == "Podcast klaar"));
    }
}
