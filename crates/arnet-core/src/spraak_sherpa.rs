//! Lokale spraakmodellen via Sherpa-ONNX v2.0.3 (Apache 2.0):
//!
//! - **Spraakherkenning (STT):** NVIDIA Parakeet TDT 0.6B v3 (int8, CC-BY-4.0, 25 Europese talen
//!   waaronder Nederlands en Engels; zet zelf hoofdletters en leestekens).
//! - **Stem (TTS):** Supertone Supertonic 3 (int8, OpenRAIL-M, 31 talen waaronder Nederlands,
//!   Engels en Arabisch; meerdere mannen- en vrouwenstemmen in één model).
//!
//! Beide draaien volledig op de eigen computer op Windows, macOS (Apple-chip en Intel) en Linux
//! (x86_64 en aarch64), zonder Python. Downloads starten pas na een klik en worden gecontroleerd
//! met SHA-256.

use crate::assistent::{detect_lang, Lang};
use crate::spraak::VoiceInfo;
use crate::store::{append_log, Paths};
use crate::subtitles;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub const SHERPA_VERSION: &str = "v2.0.3";
const SHERPA_RELEASE_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.3";

pub const PARAKEET_ID: &str = "parakeet";
pub const PARAKEET_LABEL: &str = "Parakeet TDT v3 (487 MB, sterker Nederlands & Engels, lokaal)";
const PARAKEET_DIR: &str = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8";
const PARAKEET_FILE: &str = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2";
const PARAKEET_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2";
pub const PARAKEET_SIZE: u64 = 487_211_443;
pub const PARAKEET_SHA256: &str = "1495e91b59d7fc53ddca91f3431758ec99f8fa253fdb0e1e851be0f72b14b0f9";

const SUPERTONIC_DIR: &str = "sherpa-onnx-supertonic-3-tts-int8-2026-05-11";
const SUPERTONIC_FILE: &str = "sherpa-onnx-supertonic-3-tts-int8-2026-05-11.tar.bz2";
const SUPERTONIC_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/sherpa-onnx-supertonic-3-tts-int8-2026-05-11.tar.bz2";
pub const SUPERTONIC_SIZE: u64 = 128_774_318;
pub const SUPERTONIC_SHA256: &str = "82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427";
pub const SUPERTONIC_LICENSE: &str = "OpenRAIL-M";

pub struct SherpaBuild {
    pub platform: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

pub const SHERPA_BUILDS: [SherpaBuild; 5] = [
    SherpaBuild {
        platform: "windows-x64",
        file: "sherpa-onnx-v2.0.3-win-x64-shared-MT-Release.tar.bz2",
        size: 32_180_449,
        sha256: "1d2414ac8921f718ba3188782f80475f525a3d82eeb59cef75ceb9360fbf8182",
    },
    SherpaBuild {
        platform: "linux-x86_64",
        file: "sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2",
        size: 29_936_514,
        sha256: "615b1bf0140bf09051c15fde6579e48543696352ebd477217d2e69b49d9aec13",
    },
    SherpaBuild {
        platform: "linux-aarch64",
        file: "sherpa-onnx-v2.0.3-linux-aarch64-shared-cpu.tar.bz2",
        size: 29_516_176,
        sha256: "c42748225180235bdd4ba10f8c4575b54beb8d5b26a5303bb3051026a0fe4e53",
    },
    SherpaBuild {
        platform: "macos-aarch64",
        file: "sherpa-onnx-v2.0.3-osx-arm64-shared.tar.bz2",
        size: 21_914_267,
        sha256: "14afb4ed15dc4f376c69be5a795039824e47f5ffcfc2488556f796ecaf420d07",
    },
    SherpaBuild {
        platform: "macos-x86_64",
        file: "sherpa-onnx-v2.0.3-osx-x64-shared.tar.bz2",
        size: 24_628_586,
        sha256: "8fdd4f2c4dcda061437f68b292ebee9f3be1f3ab0f533cbbd20be9730dae68f0",
    },
];

pub struct SupertonicVoice {
    pub id: &'static str,
    pub label: &'static str,
    pub sid: u32,
    /// "man" of "vrouw".
    pub gender: &'static str,
}

/// Zes duidelijke stemstijlen uit het Supertonic 3-pakket (in `voice.bin` zijn sid 0..4 F1–F5 en
/// sid 5..9 M1–M5). Eén download (129 MB) maakt ze allemaal beschikbaar in NL, EN en AR.
pub const SUPERTONIC_VOICES: [SupertonicVoice; 6] = [
    SupertonicVoice { id: "supertonic-f1", label: "Supertonic 3 · F1 (NL/EN/AR, vrouw)", sid: 0, gender: "vrouw" },
    SupertonicVoice { id: "supertonic-f2", label: "Supertonic 3 · F2 (NL/EN/AR, vrouw)", sid: 1, gender: "vrouw" },
    SupertonicVoice { id: "supertonic-f3", label: "Supertonic 3 · F3 (NL/EN/AR, vrouw)", sid: 2, gender: "vrouw" },
    SupertonicVoice { id: "supertonic-m1", label: "Supertonic 3 · M1 (NL/EN/AR, man)", sid: 5, gender: "man" },
    SupertonicVoice { id: "supertonic-m2", label: "Supertonic 3 · M2 (NL/EN/AR, man)", sid: 6, gender: "man" },
    SupertonicVoice { id: "supertonic-m3", label: "Supertonic 3 · M3 (NL/EN/AR, man)", sid: 7, gender: "man" },
];

pub fn supertonic_voice(id: &str) -> Option<&'static SupertonicVoice> {
    SUPERTONIC_VOICES.iter().find(|v| v.id == id)
}

pub fn sherpa_build() -> Option<&'static SherpaBuild> {
    let platform = if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "windows-x64"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-aarch64"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "macos-aarch64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "macos-x86_64"
    } else {
        return None;
    };
    SHERPA_BUILDS.iter().find(|b| b.platform == platform)
}

pub fn sherpa_root(paths: &Paths) -> PathBuf {
    paths.data_dir.join("sherpa-onnx")
}

pub fn sherpa_bin_dir(paths: &Paths) -> PathBuf {
    sherpa_root(paths).join("bin")
}

pub fn sherpa_lib_dir(paths: &Paths) -> PathBuf {
    sherpa_root(paths).join("lib")
}

pub fn offline_asr_exe(paths: &Paths) -> PathBuf {
    sherpa_bin_dir(paths).join(format!("sherpa-onnx-offline{}", std::env::consts::EXE_SUFFIX))
}

pub fn offline_tts_exe(paths: &Paths) -> PathBuf {
    sherpa_bin_dir(paths).join(format!("sherpa-onnx-offline-tts{}", std::env::consts::EXE_SUFFIX))
}

pub fn models_root(paths: &Paths) -> PathBuf {
    paths.data_dir.join("sherpa-modellen")
}

pub fn parakeet_dir(paths: &Paths) -> PathBuf {
    models_root(paths).join(PARAKEET_DIR)
}

pub fn supertonic_dir(paths: &Paths) -> PathBuf {
    models_root(paths).join(SUPERTONIC_DIR)
}

fn non_empty(path: PathBuf) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
}

pub fn engine_installed(paths: &Paths) -> bool {
    offline_asr_exe(paths).is_file() && offline_tts_exe(paths).is_file()
}

pub fn parakeet_files_present(paths: &Paths) -> bool {
    let d = parakeet_dir(paths);
    non_empty(d.join("encoder.int8.onnx"))
        && non_empty(d.join("decoder.int8.onnx"))
        && non_empty(d.join("joiner.int8.onnx"))
        && non_empty(d.join("tokens.txt"))
}

pub fn parakeet_installed(paths: &Paths) -> bool {
    engine_installed(paths) && parakeet_files_present(paths)
}

pub fn supertonic_files_present(paths: &Paths) -> bool {
    let d = supertonic_dir(paths);
    non_empty(d.join("duration_predictor.int8.onnx"))
        && non_empty(d.join("text_encoder.int8.onnx"))
        && non_empty(d.join("vector_estimator.int8.onnx"))
        && non_empty(d.join("vocoder.int8.onnx"))
        && non_empty(d.join("tts.json"))
        && non_empty(d.join("unicode_indexer.bin"))
        && non_empty(d.join("voice.bin"))
}

pub fn supertonic_installed(paths: &Paths) -> bool {
    engine_installed(paths) && supertonic_files_present(paths)
}

pub fn parakeet_status(paths: &Paths) -> subtitles::ModelStatus {
    let part = paths.data_dir.join("sherpa-download").join(format!("{PARAKEET_FILE}.part"));
    subtitles::ModelStatus {
        id: PARAKEET_ID.into(),
        label: PARAKEET_LABEL.into(),
        size: PARAKEET_SIZE,
        installed: parakeet_installed(paths),
        downloading: std::fs::metadata(part).ok().map(|f| f.len()),
    }
}

pub fn supertonic_voice_infos(paths: &Paths) -> Vec<VoiceInfo> {
    if sherpa_build().is_none() {
        return Vec::new();
    }
    let installed = supertonic_installed(paths);
    SUPERTONIC_VOICES
        .iter()
        .map(|v| VoiceInfo {
            id: v.id.into(),
            label: v.label.into(),
            lang: "multi".into(),
            size: SUPERTONIC_SIZE,
            license: SUPERTONIC_LICENSE.into(),
            installed,
        })
        .collect()
}

fn safe_relative(p: &Path) -> bool {
    !p.as_os_str().is_empty() && p.components().all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir))
}

/// Pakt een `.tar.bz2`-archief volledig in Rust uit (Windows, macOS en Linux), zonder pad-ontsnapping.
pub fn unpack_tar_bz2(archive: &Path, into: &Path, strip_top: bool) -> Result<(), String> {
    std::fs::create_dir_all(into).map_err(|e| e.to_string())?;
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let decoder = bzip2_rs::DecoderReader::new(BufReader::new(file));
    let mut tar = tar::Archive::new(decoder);
    tar.set_preserve_permissions(true);
    for entry in tar.entries().map_err(|e| format!("Pakket onleesbaar: {e}"))? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let raw_rel = entry.path().map_err(|e| e.to_string())?.into_owned();
        if !safe_relative(&raw_rel) {
            return Err("Pakket bevat een onveilig pad".into());
        }
        let rel = if strip_top {
            let mut comps = raw_rel.components();
            comps.next();
            let stripped: PathBuf = comps.collect();
            if stripped.as_os_str().is_empty() {
                continue;
            }
            stripped
        } else {
            raw_rel
        };
        if !safe_relative(&rel) {
            return Err("Pakket bevat een onveilig pad".into());
        }
        let out = into.join(&rel);
        let kind = entry.header().entry_type();
        if kind.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else if kind.is_file() {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut f).map_err(|e| format!("Uitpakken mislukt: {e}"))?;
            #[cfg(unix)]
            if let Ok(mode) = entry.header().mode() {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode));
            }
        } else if kind.is_symlink() {
            // Alleen relatieve symlinks binnen dezelfde map (bijv. libonnxruntime.so -> libonnxruntime.so.1.x op Linux/Mac).
            #[cfg(unix)]
            if let Ok(Some(target)) = entry.link_name() {
                if safe_relative(&target) {
                    if let Some(parent) = out.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                    let _ = std::fs::remove_file(&out);
                    let _ = std::os::unix::fs::symlink(&target, &out);
                }
            }
        }
    }
    Ok(())
}

/// Sherpa-ONNX motor downloaden (eenmalig, na een klik), controleren met SHA-256 en uitpakken.
pub fn install_engine(paths: &Paths) -> Result<(), String> {
    if engine_installed(paths) {
        return Ok(());
    }
    let b = sherpa_build().ok_or("Sherpa-ONNX is op dit systeem niet beschikbaar")?;
    append_log(paths, "gebruiker", "Spraakmotor Sherpa-ONNX downloaden", &format!("{} ({} MB)", b.file, b.size / 1_000_000))?;
    let work = paths.data_dir.join("sherpa-download").join("engine");
    let _ = std::fs::remove_dir_all(&work);
    let archive = work.join(b.file);
    subtitles::download_checked(&format!("{SHERPA_RELEASE_URL}/{}", b.file), &archive, b.size, b.sha256)?;
    let fresh = work.join("uitgepakt");
    unpack_tar_bz2(&archive, &fresh, true)?;
    let asr = fresh.join("bin").join(format!("sherpa-onnx-offline{}", std::env::consts::EXE_SUFFIX));
    let tts = fresh.join("bin").join(format!("sherpa-onnx-offline-tts{}", std::env::consts::EXE_SUFFIX));
    if !asr.is_file() || !tts.is_file() {
        let _ = std::fs::remove_dir_all(&work);
        return Err("Het Sherpa-ONNX-pakket is niet compleet".into());
    }
    let root = sherpa_root(paths);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::rename(&fresh, &root).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Spraakmotor Sherpa-ONNX geïnstalleerd", &format!("versie {SHERPA_VERSION}, controlesom klopt"))
}

/// NVIDIA Parakeet TDT 0.6B v3 installeren (installeert zo nodig eerst Sherpa-ONNX).
pub fn install_parakeet(paths: &Paths) -> Result<(), String> {
    install_engine(paths)?;
    if parakeet_files_present(paths) {
        return Ok(());
    }
    append_log(paths, "gebruiker", "Spraakmodel Parakeet TDT v3 downloaden", &format!("{PARAKEET_FILE} ({} MB, CC-BY-4.0)", PARAKEET_SIZE / 1_000_000))?;
    let work = paths.data_dir.join("sherpa-download").join("parakeet");
    let _ = std::fs::remove_dir_all(&work);
    let archive = work.join(PARAKEET_FILE);
    subtitles::download_checked(PARAKEET_URL, &archive, PARAKEET_SIZE, PARAKEET_SHA256)?;
    let fresh = work.join("uitgepakt");
    unpack_tar_bz2(&archive, &fresh, false)?;
    let src = fresh.join(PARAKEET_DIR);
    if !non_empty(src.join("encoder.int8.onnx")) || !non_empty(src.join("tokens.txt")) {
        let _ = std::fs::remove_dir_all(&work);
        return Err("Het Parakeet-modelpakket is niet compleet".into());
    }
    std::fs::create_dir_all(models_root(paths)).map_err(|e| e.to_string())?;
    let dest = parakeet_dir(paths);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&src, &dest).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Spraakmodel Parakeet TDT v3 geïnstalleerd", "controlesom klopt (CC-BY-4.0)")
}

/// Supertone Supertonic 3 (NL/EN/AR, 6 stemstijlen) installeren (installeert zo nodig eerst Sherpa-ONNX).
pub fn install_supertonic(paths: &Paths) -> Result<(), String> {
    install_engine(paths)?;
    if supertonic_files_present(paths) {
        return Ok(());
    }
    append_log(paths, "gebruiker", "Stemmodel Supertonic 3 downloaden", &format!("{SUPERTONIC_FILE} ({} MB, {SUPERTONIC_LICENSE})", SUPERTONIC_SIZE / 1_000_000))?;
    let work = paths.data_dir.join("sherpa-download").join("supertonic");
    let _ = std::fs::remove_dir_all(&work);
    let archive = work.join(SUPERTONIC_FILE);
    subtitles::download_checked(SUPERTONIC_URL, &archive, SUPERTONIC_SIZE, SUPERTONIC_SHA256)?;
    let fresh = work.join("uitgepakt");
    unpack_tar_bz2(&archive, &fresh, false)?;
    let src = fresh.join(SUPERTONIC_DIR);
    if !non_empty(src.join("vocoder.int8.onnx")) || !non_empty(src.join("voice.bin")) {
        let _ = std::fs::remove_dir_all(&work);
        return Err("Het Supertonic 3-pakket is niet compleet".into());
    }
    std::fs::create_dir_all(models_root(paths)).map_err(|e| e.to_string())?;
    let dest = supertonic_dir(paths);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&src, &dest).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Stemmodel Supertonic 3 geïnstalleerd", &format!("controlesom klopt ({SUPERTONIC_LICENSE})"))
}

pub fn remove_supertonic(paths: &Paths) -> Result<(), String> {
    let dest = supertonic_dir(paths);
    if dest.exists() {
        std::fs::remove_dir_all(&dest).map_err(|e| format!("Verwijderen mislukt: {e}"))?;
    }
    append_log(paths, "gebruiker", "Stemmodel Supertonic 3 verwijderd", "alle Supertonic 3-stemmen")
}

fn configure_lib_env(cmd: &mut std::process::Command, paths: &Paths) {
    let lib = sherpa_lib_dir(paths);
    let bin = sherpa_bin_dir(paths);
    cmd.current_dir(&bin);
    #[cfg(target_os = "linux")]
    {
        let joined = format!("{}:{}", lib.display(), bin.display());
        cmd.env("LD_LIBRARY_PATH", joined);
    }
    #[cfg(target_os = "macos")]
    {
        let joined = format!("{}:{}", lib.display(), bin.display());
        cmd.env("DYLD_LIBRARY_PATH", joined);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = lib;
    }
}

/// Haalt de herkende tekst uit de uitvoer van `sherpa-onnx-offline` (laatste JSON-regel met `"text"`).
pub fn parse_offline_output(stdout: &str, stderr: &str) -> Result<String, String> {
    for stream in [stderr, stdout] {
        for line in stream.lines().rev() {
            let trimmed = line.trim();
            if trimmed.starts_with('{') && trimmed.ends_with('}') {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
                    if let Some(t) = v.get("text").and_then(|x| x.as_str()) {
                        return Ok(t.trim().to_string());
                    }
                }
            }
        }
    }
    Err("Parakeet gaf geen tekst terug".into())
}

/// Opname (al voorbereid: 16 kHz mono WAV) omzetten naar tekst met Parakeet TDT v3.
pub fn transcribe_parakeet(paths: &Paths, wav: &[u8], lang: &str) -> Result<String, String> {
    if lang == "ar" {
        return Err("Parakeet TDT v3 ondersteunt geen Arabisch; kies een Whisper-model voor Arabisch".into());
    }
    if !parakeet_installed(paths) {
        return Err("Download eerst het spraakmodel Parakeet TDT v3 in Voice Studio".into());
    }
    let exe = offline_asr_exe(paths);
    let dir = parakeet_dir(paths);
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let input = work.path().join("opname.wav");
    std::fs::write(&input, wav).map_err(|e| e.to_string())?;
    let threads = crate::spraak::stt_threads();
    let mut cmd = crate::proces::stil(&exe);
    configure_lib_env(&mut cmd, paths);
    cmd.args([
        "--model-type=nemo_transducer",
        &format!("--encoder={}", dir.join("encoder.int8.onnx").display()),
        &format!("--decoder={}", dir.join("decoder.int8.onnx").display()),
        &format!("--joiner={}", dir.join("joiner.int8.onnx").display()),
        &format!("--tokens={}", dir.join("tokens.txt").display()),
        &format!("--num-threads={threads}"),
    ])
    .arg(&input)
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    let out = cmd.output().map_err(|e| format!("Parakeet kon niet starten: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Parakeet gaf een fout: {}", err.lines().last().unwrap_or("onbekend").trim()));
    }
    parse_offline_output(&String::from_utf8_lossy(&out.stdout), &String::from_utf8_lossy(&out.stderr))
}

/// Tekst voorlezen met Supertonic 3 (NL, EN of AR). Geeft WAV-bytes terug.
pub fn speak_supertonic(paths: &Paths, voice_id: &str, text: &str, speed: f32) -> Result<Vec<u8>, String> {
    let voice = supertonic_voice(voice_id).ok_or("Onbekende Supertonic-stem")?;
    if !supertonic_installed(paths) {
        return Err("Download eerst het stemmodel Supertonic 3 in Voice Studio".into());
    }
    let exe = offline_tts_exe(paths);
    let dir = supertonic_dir(paths);
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wav = work.path().join("stem.wav");
    let lang = match detect_lang(text, None) {
        Lang::En => "en",
        Lang::Ar => "ar",
        Lang::Nl => "nl",
    };
    let speed = if speed.is_finite() { speed.clamp(0.5, 2.0) } else { 1.0 };
    let threads = crate::spraak::stt_threads();
    let mut cmd = crate::proces::stil(&exe);
    configure_lib_env(&mut cmd, paths);
    cmd.args([
        &format!("--supertonic-duration-predictor={}", dir.join("duration_predictor.int8.onnx").display()),
        &format!("--supertonic-text-encoder={}", dir.join("text_encoder.int8.onnx").display()),
        &format!("--supertonic-vector-estimator={}", dir.join("vector_estimator.int8.onnx").display()),
        &format!("--supertonic-vocoder={}", dir.join("vocoder.int8.onnx").display()),
        &format!("--supertonic-tts-json={}", dir.join("tts.json").display()),
        &format!("--supertonic-unicode-indexer={}", dir.join("unicode_indexer.bin").display()),
        &format!("--supertonic-voice-style={}", dir.join("voice.bin").display()),
        &format!("--num-threads={threads}"),
        &format!("--lang={lang}"),
        &format!("--sid={}", voice.sid),
        "--num-steps=5",
        &format!("--speed={speed:.2}"),
        &format!("--output-filename={}", wav.display()),
    ])
    .arg(text)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::piped());
    let out = cmd.output().map_err(|e| format!("Supertonic 3 kon niet starten: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Supertonic 3 gaf een fout: {}", err.lines().last().unwrap_or("onbekend").trim()));
    }
    let bytes = std::fs::read(&wav).map_err(|_| "Supertonic 3 maakte geen geluid".to_string())?;
    if bytes.len() < 100 {
        return Err("Supertonic 3 maakte geen geluid".into());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_en_stemmen_zijn_geldig_en_uniek() {
        assert_eq!(PARAKEET_SHA256.len(), 64);
        assert_eq!(SUPERTONIC_SHA256.len(), 64);
        for b in SHERPA_BUILDS.iter() {
            assert_eq!(b.sha256.len(), 64, "{}", b.platform);
            assert!(b.size > 1_000_000, "{}", b.platform);
        }
        let ids: std::collections::BTreeSet<_> = SUPERTONIC_VOICES.iter().map(|v| v.id).collect();
        assert_eq!(ids.len(), SUPERTONIC_VOICES.len());
        assert!(SUPERTONIC_VOICES.iter().all(|v| crate::spraak::is_valid_voice_id(v.id)));
    }

    #[test]
    fn parse_offline_output_leest_tekst_uit_json() {
        let log = "Creating recognizer ...\nDone!\n{\"lang\": \"\", \"text\": \"Hallo, ik ben Aria. Waar kan ik je vandaag mee helpen?\", \"words\": []}\n";
        assert_eq!(parse_offline_output("", log).unwrap(), "Hallo, ik ben Aria. Waar kan ik je vandaag mee helpen?");
        assert!(parse_offline_output("geen json", "").is_err());
    }

    #[test]
    fn parakeet_weigert_arabisch_eerlijk() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        assert!(transcribe_parakeet(&p, b"wav", "ar").unwrap_err().contains("Arabisch"));
    }

    #[test]
    fn veilige_paden_bij_uitpakken() {
        assert!(safe_relative(Path::new("bin/sherpa-onnx-offline")));
        assert!(!safe_relative(Path::new("../buiten")));
        assert!(!safe_relative(Path::new("/etc/passwd")));
    }

    /// Echte round-trip test via de ARNET-kern: Supertonic 3 spreekt Nederlands → Parakeet TDT v3 verstaat het.
    /// Draait alleen als `ARNET_SHERPA_DATA` is gezet (bijv. `%APPDATA%\arnet-os`).
    #[test]
    #[ignore]
    fn real_round_trip_supertonic_and_parakeet() {
        let data = std::env::var("ARNET_SHERPA_DATA").expect("ARNET_SHERPA_DATA");
        let p = Paths { config_dir: PathBuf::from(&data), data_dir: PathBuf::from(&data) };
        let st = crate::spraak::status(&p);
        assert!(st.stt_ready, "stt_ready moet waar zijn");
        assert!(st.tts_ready, "tts_ready moet waar zijn");
        assert!(st.stt_models.iter().any(|m| m.id == PARAKEET_ID && m.installed));
        assert!(st.voices.iter().any(|v| v.id == "supertonic-f1" && v.installed));
        let spoken = crate::spraak::speak(&p, "supertonic-f1", "Hoe ging de verkoop deze week?", 1.0).unwrap();
        assert_eq!(&spoken[0..4], b"RIFF");
        // Resample naar 16 kHz mono zoals de app opneemt.
        let rate = u32::from_le_bytes([spoken[24], spoken[25], spoken[26], spoken[27]]) as f64;
        let start = spoken.windows(4).position(|w| w == b"data").unwrap() + 8;
        let samples: Vec<i16> = spoken[start..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
        let n = (samples.len() as f64 * 16_000.0 / rate) as usize;
        let mut wav16 = Vec::with_capacity(44 + n * 2);
        let data_bytes = (n * 2) as u32;
        wav16.extend_from_slice(b"RIFF");
        wav16.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        wav16.extend_from_slice(b"WAVEfmt ");
        wav16.extend_from_slice(&16u32.to_le_bytes());
        wav16.extend_from_slice(&1u16.to_le_bytes());
        wav16.extend_from_slice(&1u16.to_le_bytes());
        wav16.extend_from_slice(&16_000u32.to_le_bytes());
        wav16.extend_from_slice(&32_000u32.to_le_bytes());
        wav16.extend_from_slice(&2u16.to_le_bytes());
        wav16.extend_from_slice(&16u16.to_le_bytes());
        wav16.extend_from_slice(b"data");
        wav16.extend_from_slice(&data_bytes.to_le_bytes());
        for i in 0..n {
            let x = i as f64 * rate / 16_000.0;
            let j = x as usize;
            let f = x - j as f64;
            let a = samples[j.min(samples.len() - 1)] as f64;
            let b = samples[(j + 1).min(samples.len() - 1)] as f64;
            wav16.extend_from_slice(&((a + (b - a) * f) as i16).to_le_bytes());
        }
        let s = crate::store::Settings { voice_stt_model: PARAKEET_ID.into(), ..crate::store::Settings::default() };
        let tr = crate::spraak::transcribe_auto(&p, &s, &wav16, "nl").unwrap();
        println!("Parakeet hoorde ({} ms, {}): {}", tr.ms, tr.engine, tr.text);
        assert_eq!(tr.model, PARAKEET_ID);
        assert_eq!(tr.engine, "sherpa-parakeet");
        let lower = tr.text.to_lowercase();
        assert!(lower.contains("verkoop") && lower.contains("week"), "{}", tr.text);
    }
}
