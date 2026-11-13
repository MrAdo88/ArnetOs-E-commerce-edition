//! Creative Studio (B65): montage met FFmpeg (zoals in video.rs: altijd een lijst argumenten, nooit
//! een shell). Werkt alleen op bestanden die de Studio zelf maakte, plus eigen muziek.
//!
//! - samenvoegen: scènes achter elkaar in één MP4, alles op hetzelfde formaat;
//! - inkorten: een stuk uit een video;
//! - mp4: WebM (uit de motor) omzetten naar MP4 voor sociale media;
//! - groter: 2× vergroten met FFmpeg (Lanczos) — dit is géén AI-opschaling;
//! - vloeiender: tussenbeelden berekenen met FFmpeg (bewegingsinterpolatie) — ook géén AI;
//! - muziek: een eigen audiobestand eronder (de gebruiker zorgt voor de rechten).

use crate::store::{now, Paths, Settings};
use crate::studio::{self, Job, USER};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const ACTIONS: [(&str, &str); 6] = [
    ("samenvoegen", "Scènes samenvoegen tot één video"),
    ("inkorten", "Inkorten"),
    ("mp4", "Omzetten naar MP4"),
    ("groter", "2× groter (FFmpeg, geen AI)"),
    ("vloeiender", "Vloeiender: tussenbeelden (FFmpeg, geen AI)"),
    ("muziek", "Eigen muziek eronder"),
];
const AUDIO_EXT: [&str; 5] = ["mp3", "wav", "m4a", "aac", "ogg"];
const MAX_MONTAGE_INPUTS: usize = 32;
const MAX_MONTAGE_DIMENSION: u32 = 8192;
const MAX_MONTAGE_FPS: u32 = 120;
const MAX_MONTAGE_PIXELS: u64 = 7680 * 4320;

/// Fail closed on malformed or resource-exhausting FFmpeg output parameters.
fn validate_video_output(width: u32, height: u32, fps: u32) -> Result<(), String> {
    if !(16..=MAX_MONTAGE_DIMENSION).contains(&width)
        || !(16..=MAX_MONTAGE_DIMENSION).contains(&height)
        || width % 2 != 0
        || height % 2 != 0
        || u64::from(width) * u64::from(height) > MAX_MONTAGE_PIXELS
        || !(1..=MAX_MONTAGE_FPS).contains(&fps)
    {
        return Err("Montage: kies even afmetingen vanaf 16 pixels tot 8K en 1–120 beelden per seconde".into());
    }
    Ok(())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MontageParams {
    pub action: String,
    pub inputs: Vec<String>,
    /// Inkorten: begin en eind in seconden.
    pub start: f64,
    pub end: f64,
    /// Samenvoegen: eindformaat (standaard 1280×720).
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    /// Muziek: eigen audiobestand.
    pub audio: Option<String>,
    pub title: String,
}

/// FFmpeg-argumenten (zonder het programma zelf).
pub fn montage_args(p: &MontageParams, out: &Path) -> Result<Vec<String>, String> {
    let s = |x: &str| x.to_string();
    let mut a: Vec<String> = vec![s("-y"), s("-hide_banner"), s("-loglevel"), s("error")];
    let h264 = [s("-c:v"), s("libx264"), s("-pix_fmt"), s("yuv420p"), s("-crf"), s("20"), s("-movflags"), s("+faststart")];
    match p.action.as_str() {
        "samenvoegen" => {
            if p.inputs.len() < 2 {
                return Err("Kies minstens twee video's om samen te voegen".into());
            }
            if p.inputs.len() > MAX_MONTAGE_INPUTS {
                return Err("Kies maximaal 32 video's per montage".into());
            }
            let (w, h, fps) = (if p.width > 0 { p.width } else { 1280 }, if p.height > 0 { p.height } else { 720 }, if p.fps > 0 { p.fps } else { 24 });
            validate_video_output(w, h, fps)?;
            for i in &p.inputs {
                a.extend([s("-i"), i.clone()]);
            }
            let mut filter = String::new();
            for i in 0..p.inputs.len() {
                filter.push_str(&format!("[{i}:v]scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={fps}[v{i}];"));
            }
            for i in 0..p.inputs.len() {
                filter.push_str(&format!("[v{i}]"));
            }
            filter.push_str(&format!("concat=n={}:v=1:a=0[uit]", p.inputs.len()));
            a.extend([s("-filter_complex"), filter, s("-map"), s("[uit]"), s("-an")]);
        }
        "inkorten" => {
            if p.inputs.len() != 1 || !p.start.is_finite() || !p.end.is_finite() || p.start < 0.0 || p.end <= p.start {
                return Err("Kies één video en een eind dat na het begin ligt".into());
            }
            a.extend([s("-ss"), format!("{:.3}", p.start), s("-to"), format!("{:.3}", p.end), s("-i"), p.inputs[0].clone(), s("-an")]);
        }
        "mp4" => {
            one(p)?;
            a.extend([s("-i"), p.inputs[0].clone(), s("-an")]);
        }
        "groter" => {
            one(p)?;
            a.extend([s("-i"), p.inputs[0].clone(), s("-vf"), s("scale=iw*2:ih*2:flags=lanczos"), s("-an")]);
        }
        "vloeiender" => {
            one(p)?;
            let fps = if p.fps > 0 { p.fps } else { 48 };
            if fps > MAX_MONTAGE_FPS {
                return Err("Montage: kies maximaal 120 beelden per seconde".into());
            }
            a.extend([s("-i"), p.inputs[0].clone(), s("-vf"), format!("minterpolate=fps={fps}:mi_mode=mci:mc_mode=aobmc:vsbmc=1"), s("-an")]);
        }
        "muziek" => {
            one(p)?;
            let audio = p.audio.clone().ok_or("Kies een muziekbestand")?;
            a.extend([s("-i"), p.inputs[0].clone(), s("-i"), audio, s("-map"), s("0:v"), s("-map"), s("1:a"), s("-c:a"), s("aac"), s("-b:a"), s("192k"), s("-shortest")]);
        }
        _ => return Err("Onbekende montage".into()),
    }
    a.extend(h264);
    a.push(out.to_string_lossy().into_owned());
    Ok(a)
}

fn one(p: &MontageParams) -> Result<(), String> {
    if p.inputs.len() == 1 { Ok(()) } else { Err("Kies precies één video".into()) }
}

/// Een montage in de wachtrij: alleen met bestanden die de Studio zelf maakte.
pub fn create(conn: &Connection, paths: &Paths, p: &MontageParams, project: Option<i64>) -> Result<Job, String> {
    if !ACTIONS.iter().any(|(a, _)| *a == p.action) {
        return Err("Onbekende montage".into());
    }
    for i in &p.inputs {
        if !studio::is_own_output(conn, i)? {
            return Err("Alleen video's uit de Studio kunnen gemonteerd worden".into());
        }
        if !Path::new(i).is_file() {
            return Err(format!("{} bestaat niet meer", Path::new(i).file_name().and_then(|n| n.to_str()).unwrap_or(i)));
        }
    }
    if let Some(audio) = &p.audio {
        let ext = Path::new(audio).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !AUDIO_EXT.contains(&ext.as_str()) || !Path::new(audio).is_file() {
            return Err("Muziek: kies een bestaand MP3-, WAV-, M4A-, AAC- of OGG-bestand".into());
        }
    }
    montage_args(p, Path::new("controle.mp4"))?;
    conn.execute(
        "INSERT INTO studio_jobs (project_id, kind, model_id, params, state, created_by, created_at) VALUES (?1, 'montage', 'ffmpeg', ?2, 'wachtrij', ?3, ?4)",
        rusqlite::params![project, serde_json::to_string(p).map_err(|e| e.to_string())?, USER, now()],
    )
    .map_err(crate::db::err)?;
    let job = studio::get(conn, conn.last_insert_rowid())?;
    crate::store::append_log(paths, USER, "Studio-opdracht", &format!("#{} montage: {}", job.id, p.action))?;
    Ok(job)
}

pub fn run_montage(conn: &Connection, settings: &Settings, job: &Job) -> Result<Vec<String>, String> {
    let _ = conn;
    let p: MontageParams = serde_json::from_value(job.params.clone()).map_err(|e| format!("Opdracht onleesbaar: {e}"))?;
    let dir = studio::output_dir(settings);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let title = if p.title.trim().is_empty() { p.action.clone() } else { p.title.clone() };
    let out: PathBuf = crate::video::free_path(&dir, &format!("{}-{}-{}", chrono::Local::now().format("%Y%m%d-%H%M"), job.id, crate::video::slug(&title)), "mp4");
    let args = montage_args(&p, &out)?;
    crate::video::run(crate::video::FFMPEG, &args)?;
    if !out.is_file() {
        return Err("FFmpeg meldde geen fout, maar er is geen video gemaakt".into());
    }
    Ok(vec![out.to_string_lossy().into_owned()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::GenParams;

    fn p(action: &str, inputs: &[&str]) -> MontageParams {
        MontageParams { action: action.into(), inputs: inputs.iter().map(|s| s.to_string()).collect(), ..MontageParams::default() }
    }

    #[test]
    fn ffmpeg_argumenten() {
        let a = montage_args(&p("samenvoegen", &["/a.webm", "/b.webm"]), Path::new("/uit.mp4")).unwrap();
        let f = &a[a.iter().position(|x| x == "-filter_complex").unwrap() + 1];
        assert!(f.contains("[0:v]scale=1280:720") && f.contains("[v0][v1]concat=n=2:v=1:a=0[uit]"));
        assert_eq!(a.last().unwrap(), "/uit.mp4");
        assert!(montage_args(&p("samenvoegen", &["/a.webm"]), Path::new("/u.mp4")).is_err());
        let mut k = p("inkorten", &["/a.webm"]);
        k.start = 1.0;
        k.end = 3.5;
        let b = montage_args(&k, Path::new("/u.mp4")).unwrap();
        assert!(b.windows(2).any(|w| w[0] == "-ss" && w[1] == "1.000") && b.windows(2).any(|w| w[0] == "-to" && w[1] == "3.500"));
        k.end = 0.5;
        assert!(montage_args(&k, Path::new("/u.mp4")).is_err());
        assert!(montage_args(&p("vloeiender", &["/a.webm"]), Path::new("/u.mp4")).unwrap().iter().any(|x| x.starts_with("minterpolate=fps=48")));
        assert!(montage_args(&p("muziek", &["/a.webm"]), Path::new("/u.mp4")).unwrap_err().contains("muziek"));
        assert!(montage_args(&p("toveren", &["/a.webm"]), Path::new("/u.mp4")).is_err());
    }

    #[test]
    fn montage_rejects_non_finite_trim_times() {
        let out = Path::new("/uit.mp4");
        let mut trim = p("inkorten", &["/a.webm"]);
        trim.end = 10.0;
        for start in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            trim.start = start;
            assert!(montage_args(&trim, out).is_err(), "invalid start: {start}");
        }
        trim.start = 1.0;
        for end in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            trim.end = end;
            assert!(montage_args(&trim, out).is_err(), "invalid end: {end}");
        }
        trim.end = 2.0;
        assert!(montage_args(&trim, out).is_ok());
    }

    #[test]
    fn montage_bounds_ffmpeg_resource_parameters() {
        let out = Path::new("/uit.mp4");
        let mut merge = p("samenvoegen", &["/a.webm", "/b.webm"]);
        merge.width = 7680;
        merge.height = 4320;
        merge.fps = 120;
        assert!(montage_args(&merge, out).is_ok(), "valid 8K and 120 fps");

        merge.width = 8192;
        assert!(montage_args(&merge, out).is_err(), "oversized pixel count");
        merge.width = 7681;
        assert!(montage_args(&merge, out).is_err(), "odd output width");
        merge.width = 7680;
        merge.fps = 121;
        assert!(montage_args(&merge, out).is_err(), "excessive frame rate");

        let mut many = p("samenvoegen", &[]);
        many.inputs = (0..33).map(|i| format!("/clip{i}.webm")).collect();
        assert!(montage_args(&many, out).is_err(), "too many inputs");

        let mut interpolate = p("vloeiender", &["/a.webm"]);
        interpolate.fps = 120;
        assert!(montage_args(&interpolate, out).is_ok());
        interpolate.fps = 121;
        assert!(montage_args(&interpolate, out).is_err());
    }

    /// Echt: twee korte video's maken met FFmpeg, ze als Studio-resultaat registreren, samenvoegen
    /// en inkorten via de wachtrij.
    #[test]
    fn echte_montage_met_ffmpeg() {
        if std::process::Command::new(crate::video::FFMPEG).arg("-version").output().is_err() {
            eprintln!("FFmpeg ontbreekt; test overgeslagen");
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        let settings = Settings { studio_output_dir: d.path().join("uit").to_string_lossy().into(), ..Settings::default() };
        let mut clips = Vec::new();
        for (i, color) in ["red", "blue"].iter().enumerate() {
            let f = d.path().join(format!("clip{i}.webm"));
            let args: Vec<String> = ["-y", "-loglevel", "error", "-f", "lavfi", "-i", &format!("color=c={color}:s=320x240:d=1:r=16"), "-c:v", "libvpx", "-b:v", "200k", &f.to_string_lossy()].iter().map(|s| s.to_string()).collect();
            crate::video::run(crate::video::FFMPEG, &args).unwrap();
            // Als afgeronde Studio-opdracht registreren
            conn.execute(
                "INSERT INTO studio_jobs (kind, model_id, params, state, outputs, created_by, created_at) VALUES ('video', 'wan22_5b', ?1, 'klaar', ?2, 'gebruiker', 'x')",
                rusqlite::params![serde_json::to_string(&GenParams { prompt: format!("clip {i}"), ..GenParams::default() }).unwrap(), serde_json::to_string(&vec![f.to_string_lossy()]).unwrap()],
            )
            .unwrap();
            clips.push(f.to_string_lossy().into_owned());
        }
        // Vreemd bestand mag niet
        assert!(create(&conn, &paths, &p("mp4", &["/etc/hosts"]), None).unwrap_err().contains("Alleen video's uit de Studio"));
        let mut m = p("samenvoegen", &[&clips[0], &clips[1]]);
        m.width = 320;
        m.height = 240;
        m.title = "Zomer".into();
        create(&conn, &paths, &m, None).unwrap();
        let done = studio::work_once(&conn, &paths, &settings, false).unwrap().unwrap();
        assert_eq!(done.state, "klaar", "{}", done.message);
        let out = &done.outputs[0];
        assert!(out.ends_with(".mp4") && out.contains("zomer"));
        let probe = std::process::Command::new("ffprobe").args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", out]).output();
        if let Ok(o) = probe {
            let secs: f64 = String::from_utf8_lossy(&o.stdout).trim().parse().unwrap_or(0.0);
            assert!((1.8..2.3).contains(&secs), "twee clips van 1 s ≈ 2 s, kreeg {secs}");
        }
        // Inkorten van het resultaat (dat nu zelf een Studio-bestand is)
        let mut k = p("inkorten", &[out]);
        k.start = 0.5;
        k.end = 1.5;
        create(&conn, &paths, &k, None).unwrap();
        let cut = studio::work_once(&conn, &paths, &settings, false).unwrap().unwrap();
        assert_eq!(cut.state, "klaar", "{}", cut.message);
    }
}
