//! Ondertitels voor de Video-agent met whisper.cpp — volledig op de eigen pc.
//!
//! - whisper.cpp wordt met ARNET OS meegeleverd (zelf gebouwd, MIT-licentie; zie third_party/whisper).
//! - Het taalmodel wordt één keer gedownload van Hugging Face en gecontroleerd met een SHA-256-som.
//! - De video zelf gaat nergens heen: alleen het taalmodel wordt (eenmalig) opgehaald.

use crate::store::{append_log, Paths, Settings};
use crate::video::{self, VideoResult};
use rusqlite::Connection;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const AGENT_ID: &str = video::AGENT_ID;
/// Hier installeert het ARNET-pakket whisper.cpp.
pub const WHISPER_DIR: &str = "/usr/lib/arnet-os/whisper";
const MODEL_BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

pub struct ModelInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

pub const MODELS: [ModelInfo; 3] = [
    ModelInfo {
        id: "base",
        label: "Basis (148 MB, snel)",
        file: "ggml-base.bin",
        size: 147_951_465,
        sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
    },
    ModelInfo {
        id: "small",
        label: "Nauwkeurig (488 MB, beter Nederlands, ongeveer 3× zo traag)",
        file: "ggml-small.bin",
        size: 487_601_967,
        sha256: "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
    },
    // B86: het beste gratis model voor Nederlands (large-v3-turbo, q5_0); vooral voor spraak.
    ModelInfo {
        id: "turbo",
        label: "Beste (574 MB, veel beter Nederlands, trager op een gewone computer)",
        file: "ggml-large-v3-turbo-q5_0.bin",
        size: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    },
];

pub fn model(id: &str) -> Result<&'static ModelInfo, String> {
    MODELS.iter().find(|m| m.id == id).ok_or_else(|| "Onbekend taalmodel".to_string())
}

pub fn models_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("whisper")
}

static BUNDLED_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// ARNET Desktop levert whisper.cpp mee in de eigen programmamap (B83); de app meldt die map hier
/// één keer bij het starten. Op ARNET OS staat whisper.cpp in WHISPER_DIR.
pub fn set_bundled_dir(dir: PathBuf) {
    let _ = BUNDLED_DIR.set(dir);
}

/// Map met whisper.cpp: ARNET_WHISPER_DIR (voor ontwikkelaars), anders die van ARNET Desktop als
/// die bestaat, anders die van het ARNET OS-pakket.
pub fn whisper_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("ARNET_WHISPER_DIR") {
        return PathBuf::from(d);
    }
    match BUNDLED_DIR.get() {
        Some(d) if d.is_dir() => d.clone(),
        _ => PathBuf::from(WHISPER_DIR),
    }
}

pub(crate) fn has_avx2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// whisper.cpp: de snelle variant als de processor AVX2 heeft, anders de veilige basisvariant;
/// op de Mac één universeel programma (`whisper-cli`). Op Windows met `.exe`.
pub fn whisper_bin(dir: &Path) -> Result<PathBuf, String> {
    let exe = std::env::consts::EXE_SUFFIX;
    let mut names = Vec::new();
    if has_avx2() {
        names.push(format!("whisper-cli-avx2{exe}"));
    }
    names.push(format!("whisper-cli-basis{exe}"));
    names.push(format!("whisper-cli{exe}"));
    names
        .iter()
        .map(|n| dir.join(n))
        .find(|p| p.is_file())
        .ok_or_else(|| "Het spraakprogramma (whisper.cpp) ontbreekt — werk ARNET bij of installeer het opnieuw".into())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ModelStatus {
    pub id: String,
    pub label: String,
    pub size: u64,
    pub installed: bool,
    /// Bytes binnen tijdens het downloaden (None = niet bezig).
    pub downloading: Option<u64>,
}

pub fn status(paths: &Paths) -> Vec<ModelStatus> {
    let dir = models_dir(paths);
    MODELS
        .iter()
        .map(|m| ModelStatus {
            id: m.id.into(),
            label: m.label.into(),
            size: m.size,
            installed: std::fs::metadata(dir.join(m.file)).is_ok_and(|f| f.len() == m.size),
            downloading: std::fs::metadata(dir.join(format!("{}.part", m.file))).ok().map(|f| f.len()),
        })
        .collect()
}

/// Downloadt een bestand en controleert grootte en SHA-256. Pas na een geslaagde controle krijgt
/// het zijn echte naam; een half of fout bestand wordt nooit gebruikt.
/// B224: voortgang van lopende downloads (spraakmodellen, stemmen, stemmotor), per bestandsnaam: (gedaan, totaal).
/// Echt gemeten bytes, geen schatting; na afloop (gelukt of mislukt) verdwijnt de regel.
static PROGRESS: std::sync::Mutex<std::collections::BTreeMap<String, (u64, u64)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DownloadProgress {
    pub file: String,
    pub done: u64,
    pub total: u64,
}

pub fn download_progress() -> Vec<DownloadProgress> {
    PROGRESS.lock().map(|m| m.iter().map(|(f, (d, t))| DownloadProgress { file: f.clone(), done: *d, total: *t }).collect()).unwrap_or_default()
}

pub(crate) fn set_progress(file: &str, value: Option<(u64, u64)>) {
    if let Ok(mut m) = PROGRESS.lock() {
        match value {
            Some(v) => {
                m.insert(file.to_string(), v);
            }
            None => {
                m.remove(file);
            }
        }
    }
}

pub fn download_checked(url: &str, dest: &Path, size: u64, sha256: &str) -> Result<(), String> {
    let name = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    set_progress(&name, Some((0, size)));
    let result = download_checked_inner(url, dest, size, sha256, &name);
    set_progress(&name, None);
    result
}

fn download_checked_inner(url: &str, dest: &Path, size: u64, sha256: &str, name: &str) -> Result<(), String> {
    let part = dest.with_extension("bin.part");
    if part.exists() {
        return Err("Dit taalmodel wordt al gedownload".into());
    }
    std::fs::create_dir_all(dest.parent().ok_or("Ongeldige map")?).map_err(|e| e.to_string())?;
    let result = (|| {
        let resp = crate::http::agent_with(|b| b.timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(60)))
            .get(url)
            .call()
            .map_err(|e| match e {
                ureq::Error::Status(code, _) => format!("Downloaden mislukt (foutcode {code})"),
                ureq::Error::Transport(t) => format!("Downloaden mislukt — controleer je internet ({})", t.kind()),
            })?;
        let mut reader = resp.into_reader().take(size + 1);
        let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        let mut total = 0u64;
        loop {
            let n = reader.read(&mut buf).map_err(|e| format!("Downloaden onderbroken: {e}"))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| format!("Opslaan mislukt (schijf vol?): {e}"))?;
            total += n as u64;
            set_progress(name, Some((total.min(size), size)));
        }
        file.flush().map_err(|e| e.to_string())?;
        let got = format!("{:x}", hasher.finalize());
        if total != size || got != sha256 {
            return Err("Het gedownloade bestand klopt niet (controlesom wijkt af) — probeer het later opnieuw".to_string());
        }
        std::fs::rename(&part, dest).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

pub fn download_model(paths: &Paths, id: &str) -> Result<(), String> {
    let m = model(id)?;
    let dest = models_dir(paths).join(m.file);
    if dest.is_file() {
        return Ok(());
    }
    append_log(paths, "gebruiker", "Taalmodel ondertitels downloaden", m.label)?;
    download_checked(&format!("{MODEL_BASE_URL}/{}", m.file), &dest, m.size, m.sha256)?;
    append_log(paths, "Video-editing", "Taalmodel ondertitels geïnstalleerd", &format!("{} (controlesom klopt)", m.label))
}

/// "00:00:01,500" → 1,5 seconden.
fn srt_time(s: &str) -> Option<f64> {
    let (hms, ms) = s.trim().split_once(',')?;
    let mut p = hms.split(':').map(|x| x.parse::<f64>().ok());
    Some(p.next()?? * 3600.0 + p.next()?? * 60.0 + p.next()?? + ms.parse::<f64>().ok()? / 1000.0)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

pub fn parse_srt(srt: &str) -> Vec<Cue> {
    srt.replace('\r', "")
        .split("\n\n")
        .filter_map(|block| {
            let mut lines = block.lines().skip_while(|l| l.trim().is_empty());
            lines.next()?; // volgnummer
            let (a, b) = lines.next()?.split_once("-->")?;
            let text = lines.map(str::trim).collect::<Vec<_>>().join(" ");
            Some(Cue { start: srt_time(a)?, end: srt_time(b)?, text: text.trim().to_string() })
        })
        .filter(|c| !c.text.is_empty())
        .collect()
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SubtitleResult {
    /// Ondertitelbestand (.srt) naast de video's in Video's/ARNET.
    pub srt_path: String,
    /// Video met ondertitels in beeld (alleen als daarom gevraagd is).
    pub video: Option<VideoResult>,
    pub text: String,
    pub cues: usize,
}

/// Ondertitels maken: geluid eruit halen, whisper.cpp laten luisteren, .srt opslaan en desgewenst
/// de ondertitels in beeld zetten.
#[allow(clippy::too_many_arguments)]
pub fn make(conn: &Connection, paths: &Paths, ffmpeg: &str, whisper: &Path, model_path: &Path, language: &str, input: &Path, out_dir: &Path, burn: bool) -> Result<SubtitleResult, String> {
    let stem = video::check_input(input)?;
    if !model_path.is_file() {
        return Err("Download eerst het taalmodel voor ondertitels (eenmalig)".into());
    }
    let (_, audio) = video::probe(ffmpeg, input)?;
    let portrait = is_portrait(ffmpeg, input);
    if !audio {
        return Err("Deze video heeft geen geluid, dus er valt niets te ondertitelen".into());
    }
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wav = work.path().join("geluid.wav");
    video::run(
        ffmpeg,
        &["-hide_banner", "-y", "-i", &input.to_string_lossy(), "-vn", "-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le", &wav.to_string_lossy()].map(String::from),
    )?;
    let threads = std::thread::available_parallelism().map(|n| n.get().min(8)).unwrap_or(4).to_string();
    let base = work.path().join("ondertitels");
    let out = crate::proces::stil(whisper)
        // Korte stukjes (hooguit 42 tekens, afgebroken op hele woorden) lezen prettiger op een telefoon.
        .args(["-m", &model_path.to_string_lossy(), "-f", &wav.to_string_lossy(), "-l", language, "-t", &threads, "-ml", "42", "-sow", "-osrt", "-np", "-ng", "-of", &base.to_string_lossy()])
        .output()
        .map_err(|e| format!("Het ondertitelprogramma kon niet starten: {e}"))?;
    let srt_tmp = base.with_extension("srt");
    if !out.status.success() || !srt_tmp.is_file() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Ondertitels maken mislukt: {}", err.lines().last().unwrap_or("onbekende fout")));
    }
    let srt = std::fs::read_to_string(&srt_tmp).map_err(|e| e.to_string())?;
    let cues = parse_srt(&srt);
    if cues.is_empty() {
        return Err("Er is geen spraak gevonden in deze video".into());
    }
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Map voor video's kan niet gemaakt worden: {e}"))?;
    let srt_path = video::free_path(out_dir, &stem, "srt");
    std::fs::write(&srt_path, &srt).map_err(|e| e.to_string())?;

    let video_result = if burn {
        // Het .srt-bestand staat in de tijdelijke map met een eenvoudige naam; FFmpeg draait in die
        // map en noemt het alleen bij naam. Zo hoeft er niets ontsnapt te worden, ook niet `C:\…`
        // op Windows (B52).
        // libass rekent in een vlak van 288 punten hoog; staand beeld is smal, dus daar kleiner.
        let (size, margin) = if portrait { (10, 60) } else { (16, 18) };
        let style = format!("FontName=DejaVu Sans,Bold=1,FontSize={size},PrimaryColour=&H00FFFFFF,OutlineColour=&H00000000,BorderStyle=1,Outline=2,Shadow=0,MarginV={margin}");
        let srt_name = srt_tmp.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let filter = format!("subtitles=filename={srt_name}:force_style='{style}'");
        let path = video::free_path(out_dir, &format!("{stem}-ondertiteld"), "mp4");
        let path = std::path::absolute(&path).unwrap_or(path);
        let input_abs = std::path::absolute(input).unwrap_or_else(|_| input.to_path_buf());
        video::run_in(
            ffmpeg,
            &[
                "-hide_banner", "-y", "-i", &input_abs.to_string_lossy(), "-vf", &filter, "-c:v", "libx264", "-preset", "veryfast", "-crf", "21", "-pix_fmt", "yuv420p",
                "-c:a", "aac", "-movflags", "+faststart", &path.to_string_lossy(),
            ]
            .map(String::from),
            srt_tmp.parent(),
        )?;
        let (secs, _) = video::probe(ffmpeg, &path)?;
        Some(VideoResult { path: path.to_string_lossy().into(), seconds: secs, detail: format!("{} ondertitels in beeld", cues.len()), caption: None })
    } else {
        None
    };
    let text = cues.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(" ");
    let task = crate::tasks::create(conn, AGENT_ID, "Ondertitels gemaakt", "Op deze pc met whisper.cpp — de video is nergens heen gestuurd", false)?;
    let detail = format!("{} ondertitels → {}{}", cues.len(), srt_path.display(), video_result.as_ref().map(|v| format!(" en {}", v.path)).unwrap_or_default());
    crate::tasks::set_status(conn, task.id, crate::tasks::KLAAR, Some(&detail))?;
    append_log(paths, &task.agent_name, "Ondertitels gemaakt", &detail)?;
    Ok(SubtitleResult { srt_path: srt_path.to_string_lossy().into(), video: video_result, text, cues: cues.len() })
}

/// Staand beeld (hoger dan breed)? Gelezen uit de informatie die FFmpeg over de video geeft.
fn is_portrait(ffmpeg: &str, input: &Path) -> bool {
    let out = crate::proces::stil(ffmpeg).arg("-hide_banner").arg("-i").arg(input).output();
    let info = out.map(|o| String::from_utf8_lossy(&o.stderr).to_string()).unwrap_or_default();
    info.lines()
        .filter(|l| l.contains("Video:"))
        .find_map(|l| {
            l.split([',', ' ']).find_map(|w| {
                let (a, b) = w.split_once('x')?;
                Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?))
            })
        })
        .is_some_and(|(w, h)| h > w)
}

/// Pad van het gekozen taalmodel (of een uitleg als het nog niet gedownload is).
pub fn chosen_model(paths: &Paths, settings: &Settings) -> Result<PathBuf, String> {
    let m = model(&settings.subtitle_model)?;
    let p = models_dir(paths).join(m.file);
    if p.is_file() {
        Ok(p)
    } else {
        Err(format!("Download eerst het taalmodel \"{}\" (eenmalig, bij Video → Ondertitels)", m.label))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tests::serve;

    #[test]
    fn srt_is_parsed() {
        let srt = "1\n00:00:00,000 --> 00:00:02,500\n Welkom bij onze webshop.\n\n2\r\n00:00:02,500 --> 00:00:05,000\r\nBestel nu\r\nonline!\r\n\r\n3\n00:00:05,000 --> 00:00:06,000\n \n";
        let cues = parse_srt(srt);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0], Cue { start: 0.0, end: 2.5, text: "Welkom bij onze webshop.".into() });
        assert_eq!(cues[1].text, "Bestel nu online!");
    }

    #[test]
    fn download_is_verified_before_use() {
        let d = tempfile::tempdir().unwrap();
        let body = "nep-taalmodel".to_string();
        let sha = format!("{:x}", Sha256::digest(body.as_bytes()));
        let dest = d.path().join("ggml-test.bin");

        let (url, h) = serve(vec![("200 OK", body.clone())]);
        assert!(download_checked(&url, &dest, body.len() as u64, &"0".repeat(64)).unwrap_err().contains("controlesom"));
        h.join().unwrap();
        assert!(!dest.exists() && !dest.with_extension("bin.part").exists(), "fout bestand wordt weggegooid");

        let (url, h) = serve(vec![("200 OK", body.clone())]);
        download_checked(&url, &dest, body.len() as u64, &sha).unwrap();
        h.join().unwrap();
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), body);
        assert!(download_progress().iter().all(|p| p.file != "ggml-test.bin"), "klaar = geen voortgangsregel meer");

        let (url, h) = serve(vec![("404 Not Found", String::new())]);
        assert!(download_checked(&url, &d.path().join("x.bin"), 1, &sha).unwrap_err().contains("404"));
        h.join().unwrap();
    }

    #[test]
    fn progress_is_measured_in_real_bytes() {
        set_progress("voortgang-test.bin", Some((0, 1000)));
        set_progress("voortgang-test.bin", Some((250, 1000)));
        let p = download_progress().into_iter().find(|p| p.file == "voortgang-test.bin").unwrap();
        assert_eq!((p.done, p.total), (250, 1000));
        set_progress("voortgang-test.bin", None);
        assert!(download_progress().iter().all(|p| p.file != "voortgang-test.bin"));
    }

    #[test]
    fn status_and_missing_parts_are_explained() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let st = status(&p);
        assert_eq!(st.len(), 3);
        assert!(st.iter().all(|m| !m.installed && m.downloading.is_none()));
        assert!(chosen_model(&p, &Settings::default()).unwrap_err().contains("Download eerst"));
        assert!(whisper_bin(d.path()).unwrap_err().contains("ontbreekt"));
        assert!(model("groot").is_err());
    }

    /// Echte test met whisper.cpp en het basismodel. Draait alleen als ze klaarstaan:
    /// ARNET_WHISPER_DIR (map met whisper-cli-*) en ARNET_WHISPER_MODEL (pad naar ggml-base.bin).
    #[test]
    #[ignore]
    fn real_whisper_makes_subtitles() {
        let dir = std::env::var("ARNET_WHISPER_DIR").expect("ARNET_WHISPER_DIR");
        let model = std::env::var("ARNET_WHISPER_MODEL").expect("ARNET_WHISPER_MODEL");
        let speech = std::env::var("ARNET_WHISPER_SAMPLE").expect("ARNET_WHISPER_SAMPLE (wav met spraak)");
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        let input = d.path().join("Mijn praatje.mp4");
        let ok = crate::proces::stil("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=c=navy:s=640x360:r=25", "-i", &speech, "-shortest"])
            .args(["-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac"])
            .arg(&input)
            .status()
            .unwrap()
            .success();
        assert!(ok);
        let out = d.path().join("ARNET");
        let r = make(&conn, &p, "ffmpeg", &whisper_bin(Path::new(&dir)).unwrap(), Path::new(&model), "en", &input, &out, true).unwrap();
        assert!(r.srt_path.ends_with("mijn-praatje.srt"));
        assert!(r.text.to_lowercase().contains("country"), "{}", r.text);
        let v = r.video.unwrap();
        assert!(v.path.ends_with("mijn-praatje-ondertiteld.mp4") && v.seconds > 5.0);
    }
}
