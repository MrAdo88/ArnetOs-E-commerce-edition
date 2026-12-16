//! Spraak (B83, fase C): praten met ARIA of een agent, volledig op de eigen computer.
//!
//! - **Spraak naar tekst:** whisper.cpp (MIT). ARNET Desktop levert het programma mee; het
//!   taalmodel (148 MB) komt pas na een klik van de gebruiker, gecontroleerd met SHA-256
//!   (zelfde modellen en map als de ondertitels).
//! - **Tekst naar spraak:** Piper (MIT, officiële uitgave 2023.11.14-2) op Windows en Linux, na een
//!   klik gedownload en gecontroleerd. Stemmen met een vrije licentie (CC0 of publiek domein).
//!   Het officiële Mac-pakket van Piper is onvolledig (bibliotheken ontbreken, verkeerde processor),
//!   daarom gebruikt ARNET op de Mac de ingebouwde Mac-stemmen (`say`), ook lokaal en gratis.
//! - Opnames en stemgeluid bestaan alleen tijdelijk in het geheugen en een tijdelijke map; ze
//!   worden niet bewaard en gaan nergens heen. Het logboek noemt installaties, niet wat je zei.

use crate::assistent::{detect_lang, Lang};
use crate::store::{append_log, Paths, Settings};
use crate::subtitles;
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const PIPER_RELEASE: &str = "2023.11.14-2";
const PIPER_URL: &str = "https://github.com/rhasspy/piper/releases/download/2023.11.14-2";
/// Vaste versie van de officiële Piper-stemmen (B177, 2 november 2026). Op "main" zijn stemmen
/// opnieuw getraind; de controlesommen hieronder horen bij deze revisie.
const VOICE_REVISION: &str = "e7229f7d33a10e145e109b886d661984201ac3c4";
const VOICE_BASE: &str = "https://huggingface.co/rhasspy/piper-voices/resolve";
/// Vaste versie van de community Jarvis-stem (jgkawell/jarvis, ook op piperhub.org, MIT-licentie).
const JARVIS_REVISION: &str = "37f8763122312665f091d1fc760abaf1f79b02cc";
const JARVIS_BASE: &str = "https://huggingface.co/jgkawell/jarvis/resolve";
/// Maximale bestandsgroottes voor eigen Piper-stemmen (bijv. van piperhub.org of Hugging Face).
const MAX_CUSTOM_ONNX_BYTES: u64 = 250 * 1024 * 1024;
const MAX_CUSTOM_JSON_BYTES: u64 = 2 * 1024 * 1024;
/// Langste opname die ARNET omzet: 2 minuten, 16 kHz, mono, 16 bit (+ kop).
pub const MAX_RECORDING_BYTES: usize = 16_000 * 2 * 120 + 1024;
/// Langste tekst die in één keer wordt voorgelezen.
pub const MAX_SPOKEN_CHARS: usize = 1500;
/// Langste tekst voor een voice-over in de Voice Studio.
pub const MAX_VOICEOVER_CHARS: usize = 5000;

pub struct PiperBuild {
    pub platform: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

pub const PIPER_BUILDS: [PiperBuild; 3] = [
    PiperBuild { platform: "linux-x86_64", file: "piper_linux_x86_64.tar.gz", size: 26_460_462, sha256: "a50cb45f355b7af1f6d758c1b360717877ba0a398cc8cbe6d2a7a3a26e225992" },
    PiperBuild { platform: "linux-aarch64", file: "piper_linux_aarch64.tar.gz", size: 26_004_717, sha256: "fea0fd2d87c54dbc7078d0f878289f404bd4d6eea6e7444a77835d1537ab88eb" },
    PiperBuild { platform: "windows-x64", file: "piper_windows_amd64.zip", size: 22_477_236, sha256: "f3c58906402b24f3a96d92145f58acba6d86c9b5db896d207f78dc80811efcea" },
];

pub struct Voice {
    pub id: &'static str,
    pub label: &'static str,
    pub lang: &'static str,
    /// Basis-URL waar het model staat (zonder revisie).
    pub base_url: &'static str,
    /// Vaste Git-revisie (40-teken SHA) op Hugging Face.
    pub revision: &'static str,
    /// Pad onder `base_url/revision` zonder extensie.
    pub path: &'static str,
    pub onnx_size: u64,
    pub onnx_sha256: &'static str,
    pub json_size: u64,
    pub json_sha256: &'static str,
    pub license: &'static str,
}

/// Gecontroleerde Piper-stemmen (vaste revisie + SHA-256 + vrije licentie), inclusief Jarvis van
/// piperhub.org / jgkawell/jarvis (MIT) en extra Nederlandse en Engelse Piper-stemmen.
/// Arabisch: de enige Piper-stem (ar_JO-kareem) heeft geen duidelijke licentie, dus nog niet.
pub const VOICES: [Voice; 11] = [
    Voice { id: "nl_NL-ronnie-medium", label: "Ronnie (Nederlands, man)", lang: "nl", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "nl/nl_NL/ronnie/medium/nl_NL-ronnie-medium", onnx_size: 62_950_044, onnx_sha256: "ac9aba346d2088ed1ddea646a843ef97dc8e1514cc75e969c90a0c843bb5cbf5", json_size: 5040, json_sha256: "4329a4deb198d119b7f7364173e388afb8efec9eca10e849f9394aa1a92bb7bc", license: "CC0" },
    Voice { id: "nl_NL-pim-medium", label: "Pim (Nederlands, man)", lang: "nl", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "nl/nl_NL/pim/medium/nl_NL-pim-medium", onnx_size: 63_516_050, onnx_sha256: "403e58c3675c394f505c2428117bf34cc56e9542dcf6eadbdd3a84706c12e048", json_size: 5037, json_sha256: "08b58456ca00cf77123826b1712758f99d5fd19ddfb7ec7da8e1a715b047f642", license: "CC0" },
    Voice { id: "nl_BE-nathalie-medium", label: "Nathalie (Vlaams, vrouw)", lang: "nl", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "nl/nl_BE/nathalie/medium/nl_BE-nathalie-medium", onnx_size: 63_201_294, onnx_sha256: "49cf48023861f9fd42e13a8632f068fee67d1ce244a6ee38f29595afbf0a6be4", json_size: 4879, json_sha256: "4704af2736022e910a3f32672480d5530dd39da5c2bcc079f315f604166ff0de", license: "CC0" },
    Voice { id: "nl_BE-rdh-medium", label: "RDH (Vlaams, man)", lang: "nl", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "nl/nl_BE/rdh/medium/nl_BE-rdh-medium", onnx_size: 63_221_984, onnx_sha256: "59fcf2d6037e1c12386e3d2cf6721c727f286cfeec9db5617407d3bfb4c32559", json_size: 5457, json_sha256: "83a5719c3cf138cc5fd4a9ad7d6752982a7fb5ccf94b6b6d4a9637bcee1b5d46", license: "CC0" },
    Voice { id: "en_GB-cori-medium", label: "Cori (Brits Engels, vrouw)", lang: "en", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "en/en_GB/cori/medium/en_GB-cori-medium", onnx_size: 63_531_379, onnx_sha256: "1899f98e5fb8310154f3c2973f4b8a929ba7245e722b3d3a85680b833d95f10d", json_size: 4966, json_sha256: "e262c16d7f192f69d4edd6b4ef8a5915379e67495fcc402f1ab15eeb33da3d36", license: "publiek domein" },
    Voice { id: "jarvis-medium", label: "Jarvis (Brits Engels, man — medium, PiperHub)", lang: "en", base_url: JARVIS_BASE, revision: JARVIS_REVISION, path: "en/en_GB/jarvis/medium/jarvis-medium", onnx_size: 63_511_038, onnx_sha256: "3f6534bd4050931b4c7d16ef777bafa2d90eb1e7baa8af9358623ffe609506da", json_size: 7266, json_sha256: "f2c2d77f64ed6e771fc7d2defa59cd47d6bd03c3e7602c732d63ea46954f2553", license: "MIT" },
    Voice { id: "jarvis-high", label: "Jarvis (Brits Engels, man — hoog, PiperHub)", lang: "en", base_url: JARVIS_BASE, revision: JARVIS_REVISION, path: "en/en_GB/jarvis/high/jarvis-high", onnx_size: 114_199_011, onnx_sha256: "9791877d9c099fabbf30be2825e011451c39b3431e21e81e866f5b6507e72993", json_size: 7262, json_sha256: "d0b8772d81c1da2fcdfd79e90bff027f46f040450e1deb89b43a9f6b1946c5a7", license: "MIT" },
    Voice { id: "en_US-joe-medium", label: "Joe (Amerikaans Engels, man)", lang: "en", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "en/en_US/joe/medium/en_US-joe-medium", onnx_size: 63_201_294, onnx_sha256: "58afce0321b8d9c46d7cdf9c16500cc55a793b4220212dba6b70fb788b3baf06", json_size: 4794, json_sha256: "3d6d5410b3795cb1950595247ef8f06190719e6fdbfa3a2356d8ec368e1aad33", license: "CC0" },
    Voice { id: "en_US-bryce-medium", label: "Bryce (Amerikaans Engels, man)", lang: "en", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "en/en_US/bryce/medium/en_US-bryce-medium", onnx_size: 63_531_379, onnx_sha256: "dc9caa6c313199ffb5ac698b6e542fa6cba388aeaf2731e25262e33b9810aef1", json_size: 4966, json_sha256: "7ceb1bc4af6d4e41b6d1edbb86c67e91e01eaa71f66db4cd0ae92ac704d415be", license: "publiek domein" },
    Voice { id: "en_US-kristin-medium", label: "Kristin (Amerikaans Engels, vrouw)", lang: "en", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "en/en_US/kristin/medium/en_US-kristin-medium", onnx_size: 63_531_379, onnx_sha256: "5849957f929cbf720c258f8458692d6103fff2f0e3d3b19c8259474bb06a18d4", json_size: 4968, json_sha256: "5681426d4aead22195de70531eeeeddb46493cfaffc5764b2ea3db73428b651c", license: "publiek domein" },
    Voice { id: "en_GB-alba-medium", label: "Alba (Schots Engels, vrouw)", lang: "en", base_url: VOICE_BASE, revision: VOICE_REVISION, path: "en/en_GB/alba/medium/en_GB-alba-medium", onnx_size: 63_201_294, onnx_sha256: "401369c4a81d09fdd86c32c5c864440811dbdcc66466cde2d64f7133a66ad03b", json_size: 4888, json_sha256: "aa965a2f02ecced632c2694e1fc72bbff6d65f265fab567ca945918c73dd89f4", license: "CC-BY-4.0" },
];

pub fn voice(id: &str) -> Result<&'static Voice, String> {
    VOICES.iter().find(|v| v.id == id).ok_or_else(|| "Onbekende stem".to_string())
}

/// Geldig spraakherkenningsmodel voor instellingen: Whisper-modellen én Parakeet TDT v3.
pub fn valid_stt_model(id: &str) -> bool {
    subtitles::model(id).is_ok() || id == crate::spraak_sherpa::PARAKEET_ID
}

/// Bekende lokale stem (ingebouwde Piper-stem, Supertonic 3-stem of VoXtream3-stem).
pub fn is_known_local_voice(id: &str) -> bool {
    voice(id).is_ok() || crate::spraak_sherpa::supertonic_voice(id).is_some() || crate::spraak_voxtream::voice(id).is_some()
}

/// Taalmodel voor spraakherkenning downloaden (Whisper of Parakeet TDT v3).
pub fn install_stt(paths: &Paths, model: &str) -> Result<(), String> {
    if model == crate::spraak_sherpa::PARAKEET_ID {
        return crate::spraak_sherpa::install_parakeet(paths);
    }
    if model == crate::spraak_sherpa::VAD_ID {
        return crate::spraak_sherpa::install_vad(paths);
    }
    if model == crate::spraak_kroko::KROKO_ID {
        return crate::spraak_kroko::install_kroko(paths);
    }
    if model == crate::spraak_sherpa::PARAKEET_WORDS_ID {
        return crate::spraak_sherpa::install_parakeet_words(paths);
    }
    subtitles::download_model(paths, model)
}

/// Veilige stem-ID (alleen letters, cijfers, `-`, `_`, `.`; geen paden of `..`).
pub fn is_valid_voice_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && !id.starts_with('.')
        && !id.contains("..")
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Taalcode (2 letters, bijv. "en" of "nl") uit een Piper `.onnx.json`-bestand.
fn lang_from_piper_json(raw: &str) -> String {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return "en".into();
    };
    let code = v["language"]["family"]
        .as_str()
        .or_else(|| v["language"]["code"].as_str())
        .or_else(|| v["espeak"]["voice"].as_str())
        .unwrap_or("en");
    let short: String = code.chars().take_while(|c| c.is_ascii_alphabetic()).take(2).collect();
    if short.is_empty() { "en".into() } else { short.to_ascii_lowercase() }
}

/// Eigen Piper-stemmen (`.onnx` + `.onnx.json`) die al in `piper-stemmen/` staan maar niet in `VOICES`.
pub fn custom_voices(paths: &Paths) -> Vec<VoiceInfo> {
    let dir = voices_dir(paths);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        let Some(id) = name.strip_suffix(".onnx") else { continue };
        if !is_valid_voice_id(id) || voice(id).is_ok() {
            continue;
        }
        let json_path = dir.join(format!("{id}.onnx.json"));
        let (Ok(om), Ok(jm)) = (std::fs::metadata(&path), std::fs::metadata(&json_path)) else {
            continue;
        };
        if om.len() == 0 || jm.len() == 0 {
            continue;
        }
        let lang = std::fs::read_to_string(&json_path).map(|s| lang_from_piper_json(&s)).unwrap_or_else(|_| "en".into());
        out.push(VoiceInfo {
            id: id.to_string(),
            label: format!("{id} (eigen Piper-stem, {lang})"),
            lang,
            size: om.len() + jm.len(),
            license: "eigen stem".into(),
            installed: true,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Modelpad van een ingebouwde of eigen geïnstalleerde Piper-stem.
fn voice_model_path(paths: &Paths, id: &str) -> Result<PathBuf, String> {
    if !is_valid_voice_id(id) {
        return Err("Ongeldige stem-ID".into());
    }
    let dir = voices_dir(paths);
    let onnx = dir.join(format!("{id}.onnx"));
    let json = dir.join(format!("{id}.onnx.json"));
    if let Ok(v) = voice(id) {
        return Ok(dir.join(format!("{}.onnx", v.id)));
    }
    if onnx.is_file() && json.is_file() {
        return Ok(onnx);
    }
    Err("Onbekende stem".into())
}

/// De Piper-uitgave voor dit systeem (None = geen Piper; op de Mac de ingebouwde stemmen).
pub fn piper_build() -> Option<&'static PiperBuild> {
    let platform = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-aarch64"
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "windows-x64"
    } else {
        return None;
    };
    PIPER_BUILDS.iter().find(|b| b.platform == platform)
}

fn piper_root(paths: &Paths) -> PathBuf {
    paths.data_dir.join("piper")
}
pub fn voices_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("piper-stemmen")
}
pub fn piper_exe(paths: &Paths) -> PathBuf {
    piper_root(paths).join("piper").join(format!("piper{}", std::env::consts::EXE_SUFFIX))
}
fn voice_installed(paths: &Paths, v: &Voice) -> bool {
    let d = voices_dir(paths);
    std::fs::metadata(d.join(format!("{}.onnx", v.id))).is_ok_and(|m| m.len() == v.onnx_size)
        && std::fs::metadata(d.join(format!("{}.onnx.json", v.id))).is_ok_and(|m| m.len() == v.json_size)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VoiceInfo {
    pub id: String,
    pub label: String,
    pub lang: String,
    /// Downloadgrootte in bytes (0 = ingebouwd).
    pub size: u64,
    pub license: String,
    pub installed: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SpeechStatus {
    /// whisper.cpp gevonden (meegeleverd met ARNET).
    pub stt_program: bool,
    pub stt_models: Vec<subtitles::ModelStatus>,
    /// Microfoon kan gebruikt worden: programma én minstens één taalmodel.
    pub stt_ready: bool,
    /// "piper", "macos" of "geen".
    pub tts_engine: String,
    pub tts_engine_installed: bool,
    pub tts_engine_size: u64,
    pub voices: Vec<VoiceInfo>,
    /// Voorlezen kan: stemmotor én minstens één stem.
    pub tts_ready: bool,
    /// Spraakdetectie Silero VAD (B366); `None` waar Sherpa-ONNX niet bestaat.
    pub vad: Option<subtitles::ModelStatus>,
    /// Meeschrijven met Kroko-ASR NL (B375, optioneel); `None` waar Sherpa-ONNX niet bestaat.
    pub kroko: Option<subtitles::ModelStatus>,
    /// Het meeschrijfprogramma arnet-kroko zit in deze versie van de app.
    pub kroko_program: bool,
    /// Onderbreken op spraakdetectie kan (B377): arnet-vad, spraakdetectie en Sherpa-ONNX zijn er.
    pub barge_vad: bool,
}

/// Mac-stemmen (`say -v ?`): naam, taalcode. Alleen Nederlands en Engels.
pub fn parse_mac_voices(out: &str) -> Vec<(String, String)> {
    out.lines()
        .filter_map(|l| {
            let (left, _) = l.split_once('#').unwrap_or((l, ""));
            let mut parts: Vec<&str> = left.split_whitespace().collect();
            let code = parts.pop()?;
            let name = parts.join(" ");
            (!name.is_empty() && (code.starts_with("nl_") || code.starts_with("en_"))).then(|| (name, code.to_string()))
        })
        .collect()
}

fn mac_voices() -> Vec<VoiceInfo> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let out = Command::new("say").args(["-v", "?"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    parse_mac_voices(&out)
        .into_iter()
        .map(|(name, code)| VoiceInfo {
            id: format!("mac:{name}"),
            label: format!("{name} ({})", if code.starts_with("nl_BE") { "Vlaams" } else if code.starts_with("nl") { "Nederlands" } else { "Engels" }),
            lang: code[..2].to_string(),
            size: 0,
            license: "ingebouwd in macOS".into(),
            installed: true,
        })
        .collect()
}

pub fn status(paths: &Paths) -> SpeechStatus {
    let stt_program = subtitles::whisper_bin(&subtitles::whisper_dir()).is_ok();
    let mut stt_models = subtitles::status(paths);
    let whisper_installed = stt_models.iter().any(|m| m.installed);
    if crate::spraak_sherpa::sherpa_build().is_some() {
        stt_models.push(crate::spraak_sherpa::parakeet_status(paths));
    }
    let stt_ready = (stt_program && whisper_installed) || crate::spraak_sherpa::parakeet_installed(paths);
    let (tts_engine, tts_engine_installed, tts_engine_size, mut voices) = if cfg!(target_os = "macos") {
        let v = mac_voices();
        ("macos", true, 0, v)
    } else if let Some(b) = piper_build() {
        let mut v: Vec<VoiceInfo> = VOICES
            .iter()
            .map(|v| VoiceInfo { id: v.id.into(), label: v.label.into(), lang: v.lang.into(), size: v.onnx_size + v.json_size, license: v.license.into(), installed: voice_installed(paths, v) })
            .collect();
        v.extend(custom_voices(paths));
        ("piper", piper_exe(paths).is_file(), b.size, v)
    } else {
        ("geen", false, 0, Vec::new())
    };
    let base_voice_installed = voices.iter().any(|v| v.installed);
    voices.extend(crate::spraak_sherpa::supertonic_voice_infos(paths));
    voices.extend(crate::spraak_voxtream::voice_infos(paths));
    let tts_ready = (tts_engine_installed && base_voice_installed) || crate::spraak_sherpa::supertonic_installed(paths) || crate::spraak_voxtream::installed(paths);
    let vad = crate::spraak_sherpa::sherpa_build().map(|_| crate::spraak_sherpa::vad_status(paths));
    let kroko = crate::spraak_sherpa::sherpa_build().map(|_| crate::spraak_kroko::kroko_status(paths));
    let kroko_program = crate::spraak_kroko::kroko_bin(paths).is_some();
    let barge_vad = crate::spraak_onderbreken::available(paths);
    SpeechStatus { stt_program, stt_models, stt_ready, tts_engine: tts_engine.into(), tts_engine_installed, tts_engine_size, voices, tts_ready, vad, kroko, kroko_program, barge_vad }
}

/// Een uitgepakt bestand mag nooit buiten de doelmap terechtkomen.
fn safe_relative(p: &Path) -> bool {
    !p.as_os_str().is_empty() && p.components().all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir))
}

fn unpack(archive: &Path, into: &Path) -> Result<(), String> {
    let name = archive.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    std::fs::create_dir_all(into).map_err(|e| e.to_string())?;
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    if name.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("Pakket onleesbaar: {e}"))?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let rel = entry.enclosed_name().filter(|p| safe_relative(p)).ok_or("Pakket bevat een onveilig pad")?;
            let out = into.join(rel);
            if entry.is_dir() {
                std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            } else {
                if let Some(parent) = out.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                let mut f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
            }
        }
    } else {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        tar.set_preserve_permissions(true);
        for entry in tar.entries().map_err(|e| format!("Pakket onleesbaar: {e}"))? {
            let mut entry = entry.map_err(|e| e.to_string())?;
            let rel = entry.path().map_err(|e| e.to_string())?.into_owned();
            if !safe_relative(&rel) {
                return Err("Pakket bevat een onveilig pad".into());
            }
            // unpack_in weigert zelf ook paden buiten de map en symbolische links naar buiten.
            entry.unpack_in(into).map_err(|e| format!("Uitpakken mislukt: {e}"))?;
        }
    }
    Ok(())
}

/// Piper downloaden (na een klik), controleren met SHA-256 en uitpakken.
pub fn install_engine(paths: &Paths) -> Result<(), String> {
    let b = piper_build().ok_or("Op dit systeem gebruikt ARNET de ingebouwde stemmen; er hoeft niets gedownload te worden")?;
    if piper_exe(paths).is_file() {
        return Ok(());
    }
    append_log(paths, "gebruiker", "Stemmotor Piper downloaden", &format!("{} ({} MB)", b.file, b.size / 1_000_000))?;
    let work = paths.data_dir.join("piper-download");
    let _ = std::fs::remove_dir_all(&work);
    let archive = work.join(b.file);
    subtitles::download_checked(&format!("{PIPER_URL}/{}", b.file), &archive, b.size, b.sha256)?;
    let fresh = work.join("uitgepakt");
    unpack(&archive, &fresh)?;
    if !fresh.join("piper").join(format!("piper{}", std::env::consts::EXE_SUFFIX)).is_file() {
        let _ = std::fs::remove_dir_all(&work);
        return Err("Het Piper-pakket is niet compleet".into());
    }
    let root = piper_root(paths);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::rename(&fresh, &root).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Stemmotor Piper geïnstalleerd", &format!("versie {PIPER_RELEASE}, controlesom klopt"))
}

/// Een stem downloaden (na een klik): Piper-stem of Supertonic 3 (NL/EN/AR), allemaal gecontroleerd.
pub fn install_voice(paths: &Paths, id: &str) -> Result<(), String> {
    if crate::spraak_sherpa::supertonic_voice(id).is_some() {
        return crate::spraak_sherpa::install_supertonic(paths);
    }
    if crate::spraak_voxtream::voice(id).is_some() {
        return crate::spraak_voxtream::install(paths);
    }
    let v = voice(id)?;
    if voice_installed(paths, v) {
        return Ok(());
    }
    append_log(paths, "gebruiker", "Stem downloaden", &format!("{} ({} MB, licentie {})", v.label, v.onnx_size / 1_000_000, v.license))?;
    let dir = voices_dir(paths);
    subtitles::download_checked(&format!("{}/{}/{}.onnx.json", v.base_url, v.revision, v.path), &dir.join(format!("{}.onnx.json", v.id)), v.json_size, v.json_sha256)?;
    subtitles::download_checked(&format!("{}/{}/{}.onnx", v.base_url, v.revision, v.path), &dir.join(format!("{}.onnx", v.id)), v.onnx_size, v.onnx_sha256)?;
    append_log(paths, "gebruiker", "Stem geïnstalleerd", &format!("{} (controlesom klopt)", v.label))
}

fn allowed_custom_voice_url(raw: &str, suffix: &str) -> Result<String, String> {
    let u = raw.trim();
    if u.is_empty() || u.len() > 1024 || u.contains(char::is_whitespace) || u.contains(['@', '#']) {
        return Err("Ongeldig stemadres".into());
    }
    #[cfg(test)]
    let local = u.starts_with("http://127.0.0.1:");
    #[cfg(not(test))]
    let local = false;
    let rest = if let Some(r) = u.strip_prefix("https://") {
        r
    } else if local {
        u.strip_prefix("http://").unwrap_or("")
    } else {
        return Err("Alleen veilige https://-adressen van Hugging Face, PiperHub of GitHub zijn toegestaan".into());
    };
    let (host_port, path_and_q) = rest.split_once('/').ok_or("Ongeldig stemadres")?;
    let host = host_port.split(':').next().unwrap_or("").to_ascii_lowercase();
    let host_ok = local
        || host == "huggingface.co"
        || host.ends_with(".huggingface.co")
        || host == "piperhub.org"
        || host.ends_with(".piperhub.org")
        || host == "github.com"
        || host.ends_with(".githubusercontent.com");
    if !host_ok {
        return Err("Alleen downloads van huggingface.co, piperhub.org of github.com zijn toegestaan".into());
    }
    let path_only = path_and_q.split('?').next().unwrap_or("");
    if !path_only.to_ascii_lowercase().ends_with(suffix) {
        return Err(format!("Het adres moet eindigen op {suffix}"));
    }
    Ok(u.to_string())
}

fn derive_json_url(onnx_url: &str) -> String {
    match onnx_url.split_once('?') {
        Some((base, q)) => format!("{base}.json?{q}"),
        None => format!("{onnx_url}.json"),
    }
}

fn derive_voice_id(onnx_url: &str) -> String {
    let path_only = onnx_url.split('?').next().unwrap_or(onnx_url);
    let file = path_only.rsplit('/').next().unwrap_or("");
    let stem = file.strip_suffix(".onnx").unwrap_or(file);
    stem.chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' })
        .take(80)
        .collect::<String>()
        .trim_start_matches('.')
        .to_string()
}

fn download_limited(url: &str, dest: &Path, max_bytes: u64) -> Result<u64, String> {
    use std::io::Read;
    std::fs::create_dir_all(dest.parent().ok_or("Ongeldige map")?).map_err(|e| e.to_string())?;
    let part = dest.with_extension("custom.part");
    let result = (|| {
        let resp = crate::http::agent_with(|b| b.timeout_connect(std::time::Duration::from_secs(20)).timeout_read(std::time::Duration::from_secs(60)))
            .get(url)
            .call()
            .map_err(|e| format!("Download mislukt ({e})"))?;
        let mut reader = resp.into_reader().take(max_bytes + 1);
        let mut f = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let n = std::io::copy(&mut reader, &mut f).map_err(|e| format!("Download onderbroken: {e}"))?;
        if n == 0 {
            return Err("Het gedownloade bestand is leeg".into());
        }
        if n > max_bytes {
            return Err(format!("Bestand is te groot (maximaal {} MB)", max_bytes / (1024 * 1024)));
        }
        Ok(n)
    })();
    match result {
        Ok(n) => {
            if dest.exists() {
                let _ = std::fs::remove_file(dest);
            }
            std::fs::rename(&part, dest).map_err(|e| e.to_string())?;
            Ok(n)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            Err(e)
        }
    }
}

/// Een eigen Piper-stem (`.onnx` + `.onnx.json`, bijv. van piperhub.org of Hugging Face) installeren.
pub fn install_custom_voice(paths: &Paths, id_input: &str, onnx_url: &str, json_url: Option<&str>) -> Result<VoiceInfo, String> {
    let onnx_u = allowed_custom_voice_url(onnx_url, ".onnx")?;
    let json_raw = json_url.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| derive_json_url(&onnx_u));
    let json_u = allowed_custom_voice_url(&json_raw, ".json")?;
    let id = if id_input.trim().is_empty() { derive_voice_id(&onnx_u) } else { id_input.trim().to_string() };
    if !is_valid_voice_id(&id) {
        return Err("Ongeldige stemnaam: gebruik alleen letters, cijfers, '-' en '_'".into());
    }
    if voice(&id).is_ok() {
        return Err(format!("'{id}' is al een ingebouwde stem; kies die direct uit de lijst of geef een andere naam"));
    }
    let dir = voices_dir(paths);
    let json_dest = dir.join(format!("{id}.onnx.json"));
    let onnx_dest = dir.join(format!("{id}.onnx"));
    append_log(paths, "gebruiker", "Eigen Piper-stem downloaden", &format!("{id} ({onnx_u})"))?;
    let json_size = download_limited(&json_u, &json_dest, MAX_CUSTOM_JSON_BYTES)?;
    let raw_json = std::fs::read_to_string(&json_dest).map_err(|e| e.to_string())?;
    let parsed: serde_json::Value = serde_json::from_str(&raw_json).map_err(|_| {
        let _ = std::fs::remove_file(&json_dest);
        "Het .onnx.json-bestand is geen geldige Piper-configuratie".to_string()
    })?;
    if parsed.get("audio").is_none() && parsed.get("espeak").is_none() && parsed.get("phoneme_type").is_none() {
        let _ = std::fs::remove_file(&json_dest);
        return Err("Het .onnx.json-bestand mist Piper-stemgegevens (audio/espeak)".into());
    }
    let onnx_size = match download_limited(&onnx_u, &onnx_dest, MAX_CUSTOM_ONNX_BYTES) {
        Ok(n) => n,
        Err(e) => {
            let _ = std::fs::remove_file(&json_dest);
            return Err(e);
        }
    };
    let lang = lang_from_piper_json(&raw_json);
    let info = VoiceInfo {
        id: id.clone(),
        label: format!("{id} (eigen Piper-stem, {lang})"),
        lang,
        size: onnx_size + json_size,
        license: "eigen stem".into(),
        installed: true,
    };
    append_log(paths, "gebruiker", "Eigen Piper-stem geïnstalleerd", &format!("{} ({} MB)", info.label, onnx_size / 1_000_000))?;
    Ok(info)
}

/// Een stem weer verwijderen (ruimte vrijmaken); werkt voor ingebouwde, Supertonic 3 en eigen stemmen.
pub fn remove_voice(paths: &Paths, id: &str) -> Result<(), String> {
    if crate::spraak_sherpa::supertonic_voice(id).is_some() {
        return crate::spraak_sherpa::remove_supertonic(paths);
    }
    if crate::spraak_voxtream::voice(id).is_some() {
        return crate::spraak_voxtream::remove(paths);
    }
    if !is_valid_voice_id(id) {
        return Err("Onbekende stem".into());
    }
    let label = match voice(id) {
        Ok(v) => v.label.to_string(),
        Err(_) => {
            let dir = voices_dir(paths);
            if !dir.join(format!("{id}.onnx")).is_file() && !dir.join(format!("{id}.onnx.json")).is_file() {
                return Err("Onbekende stem".into());
            }
            format!("{id} (eigen Piper-stem)")
        }
    };
    let dir = voices_dir(paths);
    let _ = std::fs::remove_file(dir.join(format!("{id}.onnx")));
    let _ = std::fs::remove_file(dir.join(format!("{id}.onnx.json")));
    append_log(paths, "gebruiker", "Stem verwijderd", &label)
}

/// Tekst geschikt maken om voor te lezen: geen **vet**, opsommingstekens of koppen; witruimte
/// samengevoegd; te lange tekst afgekapt na een hele zin.
pub fn spoken_text(text: &str) -> String {
    spoken_text_max(text, MAX_SPOKEN_CHARS)
}

pub fn spoken_text_max(text: &str, max: usize) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let l = line.trim().trim_start_matches('#').trim();
        let l = l.strip_prefix("- ").or_else(|| l.strip_prefix("• ")).or_else(|| l.strip_prefix("* ")).unwrap_or(l);
        let l = l.replace("**", "").replace('`', "");
        if l.is_empty() {
            continue;
        }
        if !out.is_empty() {
            let end = out.chars().last().unwrap_or('.');
            out.push_str(if matches!(end, '.' | '!' | '?' | ':' | ';') { " " } else { ". " });
        }
        out.push_str(&l);
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.chars().count() <= max {
        return out;
    }
    let cut: String = out.chars().take(max).collect();
    match cut.rfind(['.', '!', '?']) {
        Some(i) if i > max / 3 => cut[..=i].to_string(),
        _ => format!("{}…", cut.trim_end()),
    }
}

/// Welke stem: de gekozen stem als die er is, anders de eerste geïnstalleerde in de taal van de
/// tekst (inclusief meertalige Supertonic 3-stemmen), anders de eerste geïnstalleerde.
pub fn pick_voice(st: &SpeechStatus, chosen: &str, text: &str) -> Option<String> {
    let installed: Vec<&VoiceInfo> = st.voices.iter().filter(|v| v.installed).collect();
    if let Some(v) = installed.iter().find(|v| v.id == chosen) {
        return Some(v.id.clone());
    }
    let lang = match detect_lang(text, None) {
        Lang::En => "en",
        Lang::Ar => "ar",
        Lang::Nl => "nl",
    };
    installed
        .iter()
        .find(|v| v.lang == lang)
        .or_else(|| installed.iter().find(|v| v.lang == "multi"))
        .or(installed.first())
        .map(|v| v.id.clone())
}

/// Tekst voorlezen: geeft het geluid terug als WAV. `speed` 0,5–2 (1 = normaal).
pub fn speak(paths: &Paths, voice_id: &str, text: &str, speed: f32) -> Result<Vec<u8>, String> {
    // Eerst Supertonic 3 (als gekozen) of blijvende Piper (B177: 132 ms per zin in plaats van 402 ms).
    let clean = spoken_text_max(text, MAX_SPOKEN_CHARS);
    let st = status(paths);
    if st.tts_ready && !clean.is_empty() {
        if let Some(id) = pick_voice(&st, voice_id, &clean) {
            let speed = if speed.is_finite() { speed.clamp(0.5, 2.0) } else { 1.0 };
            if crate::spraak_sherpa::supertonic_voice(&id).is_some() {
                return crate::spraak_sherpa::speak_supertonic(paths, &id, &clean, speed);
            }
            if crate::spraak_voxtream::voice(&id).is_some() {
                return crate::spraak_voxtream::speak(paths, &id, &clean, speed);
            }
            if !id.starts_with("mac:") {
                match piper_worker::speak(paths, &id, &clean, speed) {
                    Ok(wav) => return Ok(wav),
                    Err(e) => eprintln!("blijvende Piper: {e}; terug naar los starten"),
                }
            }
        }
    }
    speak_max(paths, voice_id, text, speed, MAX_SPOKEN_CHARS)
}

/// De oude weg: Piper (of de Mac-stem) los gestart voor deze ene tekst. Voor metingen en als terugval.
pub fn speak_once(paths: &Paths, voice_id: &str, text: &str, speed: f32) -> Result<Vec<u8>, String> {
    speak_max(paths, voice_id, text, speed, MAX_SPOKEN_CHARS)
}

/// Piper als blijvend proces (B177): de stem wordt één keer geladen; elke regel op stdin wordt een
/// WAV-bestand in een eigen tijdelijke map (pad op stdout). Eén zin tegelijk; na 10 minuten zonder
/// gebruik stopt hij. Andere stem of snelheid = opnieuw starten.
pub mod piper_worker {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, ChildStdin};
    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    struct Worker {
        child: Child,
        stdin: ChildStdin,
        /// Regels die de stemmotor teruggeeft (pad van het geluidsbestand), gelezen door een eigen draad
        /// zodat wachten een tijdslimiet kan hebben.
        lines: Receiver<String>,
        dir: tempfile::TempDir,
        voice: String,
        speed_milli: i32,
        last_used: Instant,
    }

    static WORKER: Mutex<Option<Worker>> = Mutex::new(None);
    static REAPER: std::sync::Once = std::sync::Once::new();
    const IDLE: Duration = Duration::from_secs(10 * 60);

    /// Langste wachttijd op één zin. Zonder limiet bleef een stemmotor die niets teruggaf (vastgelopen, of
    /// een regel waar hij geen geluid van maakt) eeuwig wachten mét het slot erop: daarna kon ARIA geen
    /// enkele zin meer uitspreken tot ARNET opnieuw was gestart (founder, 22-11: "het blijft vastlopen na
    /// grote gesprekken"). Ruim genoeg voor een lange zin op een trage computer.
    pub fn answer_limit(chars: usize) -> Duration {
        Duration::from_millis(20_000 + 100 * chars.min(2_000) as u64)
    }

    /// Wacht op één regel van de stemmotor, hooguit `limit`.
    pub fn next_line(lines: &Receiver<String>, limit: Duration) -> Result<String, String> {
        match lines.recv_timeout(limit) {
            Ok(line) => Ok(line),
            Err(RecvTimeoutError::Timeout) => Err("de stemmotor antwoordt niet".to_string()),
            Err(RecvTimeoutError::Disconnected) => Err("de stemmotor stopte".to_string()),
        }
    }

    fn start(paths: &Paths, voice_id: &str, speed: f32) -> Result<Worker, String> {
        let model = voice_model_path(paths, voice_id)?;
        let exe = piper_exe(paths);
        let exe_dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let mut cmd = crate::proces::stil(&exe);
        cmd.arg("--model")
            .arg(model)
            .arg("--output_dir")
            .arg(dir.path())
            .args(["--length_scale", &format!("{:.2}", 1.0 / speed)])
            .current_dir(&exe_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if cfg!(target_os = "linux") {
            cmd.env("LD_LIBRARY_PATH", &exe_dir);
        }
        let mut child = cmd.spawn().map_err(|e| format!("De stemmotor kon niet starten: {e}"))?;
        let stdin = child.stdin.take().ok_or("Geen invoer")?;
        let mut stdout = BufReader::new(child.stdout.take().ok_or("Geen uitvoer")?);
        let (tx, lines) = std::sync::mpsc::channel();
        // Stopt vanzelf zodra de stemmotor stopt (einde van de uitvoer) of de ontvanger weg is.
        std::thread::spawn(move || loop {
            let mut line = String::new();
            match stdout.read_line(&mut line) {
                Ok(n) if n > 0 => {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
                _ => break,
            }
        });
        REAPER.call_once(|| {
            std::thread::spawn(|| loop {
                std::thread::sleep(Duration::from_secs(30));
                if let Ok(mut g) = WORKER.try_lock() {
                    if g.as_ref().is_some_and(|w| w.last_used.elapsed() >= IDLE) {
                        if let Some(mut w) = g.take() {
                            let _ = w.child.kill();
                            let _ = w.child.wait();
                        }
                    }
                }
            });
        });
        Ok(Worker { child, stdin, lines, dir, voice: voice_id.to_string(), speed_milli: (speed * 1000.0).round() as i32, last_used: Instant::now() })
    }

    /// Eén zin (of kort antwoord) uitspreken met de blijvende Piper. `text` is al opgeschoond.
    pub fn speak(paths: &Paths, voice_id: &str, text: &str, speed: f32) -> Result<Vec<u8>, String> {
        let line = text.replace(['\n', '\r'], " ");
        let mut guard = WORKER.lock().map_err(|_| "interne fout".to_string())?;
        let speed_milli = (speed * 1000.0).round() as i32;
        let reuse = guard.as_mut().is_some_and(|w| w.voice == voice_id && w.speed_milli == speed_milli && matches!(w.child.try_wait(), Ok(None)));
        if !reuse {
            if let Some(mut old) = guard.take() {
                let _ = old.child.kill();
                let _ = old.child.wait();
            }
            *guard = Some(start(paths, voice_id, speed)?);
        }
        let w = guard.as_mut().expect("net gestart");
        let result = (|| {
            writeln!(w.stdin, "{line}").map_err(|e| e.to_string())?;
            w.stdin.flush().map_err(|e| e.to_string())?;
            let path = next_line(&w.lines, answer_limit(line.chars().count()))?;
            let path = PathBuf::from(path.trim());
            // Alleen bestanden uit de eigen map lezen.
            if path.parent() != Some(w.dir.path()) {
                return Err("onverwachte uitvoer van de stemmotor".to_string());
            }
            let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&path);
            if bytes.len() < 100 {
                return Err("de stemmotor maakte geen geluid".to_string());
            }
            Ok(bytes)
        })();
        w.last_used = Instant::now();
        if result.is_err() {
            if let Some(mut old) = guard.take() {
                let _ = old.child.kill();
                let _ = old.child.wait();
            }
        }
        result
    }

    /// Stoppen (bij afsluiten van de app).
    pub fn stop() {
        if let Ok(mut g) = WORKER.lock() {
            if let Some(mut w) = g.take() {
                let _ = w.child.kill();
                let _ = w.child.wait();
            }
        }
    }
}

/// Voice-over (Voice Studio): tekst inspreken en als WAV bewaren in `out_dir`. Geeft het pad terug.
pub fn save_voiceover(paths: &Paths, out_dir: &Path, voice_id: &str, text: &str, speed: f32) -> Result<PathBuf, String> {
    if text.chars().count() > MAX_VOICEOVER_CHARS {
        return Err(format!("De tekst is te lang voor één voice-over (maximaal {MAX_VOICEOVER_CHARS} tekens)"));
    }
    let wav = speak_max(paths, voice_id, text, speed, MAX_VOICEOVER_CHARS)?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Map maken lukte niet: {e}"))?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let mut path = out_dir.join(format!("voice-over-{stamp}.wav"));
    let mut n = 2;
    while path.exists() {
        path = out_dir.join(format!("voice-over-{stamp}-{n}.wav"));
        n += 1;
    }
    std::fs::write(&path, wav).map_err(|e| format!("Opslaan mislukt (schijf vol?): {e}"))?;
    append_log(paths, "gebruiker", "Voice-over gemaakt", &format!("{} ({} tekens, op deze computer)", path.display(), text.chars().count()))?;
    Ok(path)
}

fn speak_max(paths: &Paths, voice_id: &str, text: &str, speed: f32, max: usize) -> Result<Vec<u8>, String> {
    let text = spoken_text_max(text, max);
    if text.is_empty() {
        return Err("Er is geen tekst om voor te lezen".into());
    }
    let st = status(paths);
    if !st.tts_ready {
        return Err("Voorlezen is nog niet ingesteld: download eerst de stemmotor en een stem".into());
    }
    let id = pick_voice(&st, voice_id, &text).ok_or("Er is nog geen stem geïnstalleerd")?;
    let speed = if speed.is_finite() { speed.clamp(0.5, 2.0) } else { 1.0 };
    if crate::spraak_sherpa::supertonic_voice(&id).is_some() {
        return crate::spraak_sherpa::speak_supertonic(paths, &id, &text, speed);
    }
    if crate::spraak_voxtream::voice(&id).is_some() {
        return crate::spraak_voxtream::speak(paths, &id, &text, speed);
    }
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wav = work.path().join("stem.wav");
    if let Some(name) = id.strip_prefix("mac:") {
        let txt = work.path().join("tekst.txt");
        std::fs::write(&txt, &text).map_err(|e| e.to_string())?;
        let rate = format!("{}", (175.0 * speed).round() as i32);
        let out = Command::new("say")
            .args(["-v", name, "-r", &rate, "-f"])
            .arg(&txt)
            .args(["-o"])
            .arg(&wav)
            .args(["--file-format=WAVE", "--data-format=LEI16@22050"])
            .output()
            .map_err(|e| format!("De Mac-stem kon niet starten: {e}"))?;
        if !out.status.success() {
            return Err("De Mac-stem kon de tekst niet uitspreken".into());
        }
    } else {
        let model = voice_model_path(paths, &id)?;
        let exe = piper_exe(paths);
        let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut cmd = crate::proces::stil(&exe);
        cmd.arg("--model")
            .arg(model)
            .arg("--output_file")
            .arg(&wav)
            .args(["--length_scale", &format!("{:.2}", 1.0 / speed)])
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        if cfg!(target_os = "linux") {
            cmd.env("LD_LIBRARY_PATH", &dir);
        }
        let mut child = cmd.spawn().map_err(|e| format!("De stemmotor kon niet starten: {e}"))?;
        child.stdin.take().ok_or("Geen invoer")?.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("De stemmotor gaf een fout: {}", err.lines().last().unwrap_or("onbekend").trim()));
        }
    }
    let bytes = std::fs::read(&wav).map_err(|_| "De stemmotor maakte geen geluid".to_string())?;
    if bytes.len() < 100 {
        return Err("De stemmotor maakte geen geluid".into());
    }
    Ok(bytes)
}

/// Is dit de opname die de app maakt: WAV, PCM 16 bit, mono, 16 kHz?
pub fn check_recording(wav: &[u8]) -> Result<(), String> {
    if wav.len() > MAX_RECORDING_BYTES {
        return Err("De opname is te lang (maximaal 2 minuten)".into());
    }
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" || &wav[12..16] != b"fmt " {
        return Err("De opname is geen geldig geluidsbestand".into());
    }
    let u16_at = |i: usize| u16::from_le_bytes([wav[i], wav[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([wav[i], wav[i + 1], wav[i + 2], wav[i + 3]]);
    if u16_at(20) != 1 || u16_at(22) != 1 || u32_at(24) != 16_000 || u16_at(34) != 16 {
        return Err("De opname heeft een onverwacht formaat (verwacht: 16 kHz mono)".into());
    }
    // Minder dan een kwart seconde geluid: dan is er niets gezegd.
    if wav.len() < 44 + 16_000 / 2 {
        return Err("De opname is te kort. Houd de knop ingedrukt terwijl je praat".into());
    }
    Ok(())
}

/// Hoe hard de opname is: (piek, gemiddelde sterkte), allebei 0–32767.
pub fn loudness(wav: &[u8]) -> (i32, f64) {
    let start = wav.windows(4).position(|w| w == b"data").map(|i| i + 8).unwrap_or(44).min(wav.len());
    let samples: Vec<i32> = wav[start..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as i32).collect();
    if samples.is_empty() {
        return (0, 0.0);
    }
    let peak = samples.iter().map(|s| s.abs()).max().unwrap_or(0);
    let rms = (samples.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / samples.len() as f64).sqrt();
    (peak, rms)
}

/// Onder deze sterkte is er geen spraak (ongeveer -55 dB): niet naar Whisper sturen, want die
/// verzint dan een zin (B85).
const SILENT_RMS: f64 = 60.0;
const SILENT_PEAK: i32 = 400;

/// Opname klaarmaken voor Whisper: stil = eerlijke melding; zacht = luider gemaakt (max. 8×) zodat
/// een zachte microfoon toch verstaan wordt.
pub fn prepare_recording(wav: &[u8]) -> Result<Vec<u8>, String> {
    check_recording(wav)?;
    let (peak, rms) = loudness(wav);
    if rms < SILENT_RMS || peak < SILENT_PEAK {
        return Err("Ik hoorde geen spraak. Kies en test je microfoon bij Voice Studio → Microfoon, controleer of hij niet gedempt is, en praat terwijl je de knop ingedrukt houdt".into());
    }
    let gain = (20_000.0 / peak as f64).clamp(1.0, 8.0);
    if gain <= 1.05 {
        return Ok(wav.to_vec());
    }
    let start = wav.windows(4).position(|w| w == b"data").map(|i| i + 8).unwrap_or(44);
    let mut out = wav[..start].to_vec();
    for c in wav[start..].chunks_exact(2) {
        let v = (i16::from_le_bytes([c[0], c[1]]) as f64 * gain).round().clamp(-32768.0, 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    Ok(out)
}

/// Bekende "spookzinnen": Whisper leerde van ondertitels en verzint die bij stilte of ruis.
/// Een tekst die alleen zo'n zin is, is nooit wat de gebruiker zei (B85).
const HALLUCINATIONS: [&str; 18] = [
    "tv gelderland", "ondertiteld door", "ondertitels ingediend", "ondertiteling door", "ondertiteling tv", "ondertiteling: ",
    "amara.org", "bedankt voor het kijken", "bedankt voor het luisteren", "abonneer je op", "thanks for watching",
    "thank you for watching", "subtitles by", "please subscribe", "like and subscribe", "transcribed by", "اشتركوا في القناة",
    "ترجمة نانسي",
];

/// Korte antwoorden die Whisper bij stilte of ruis ook vaak verzint ("Dank je.", "Ja."). Ze zijn alleen
/// echt als de opname duidelijk spraak bevat (`has_clear_speech`, B362); "you" is bij Nederlands altijd verzonnen.
const SHORT_FILLERS: [&str; 10] = ["dank je", "dank u", "bedankt", "thank you", "thanks", "ja", "oké", "oke", "ok", "okay"];

fn normalized(text: &str) -> String {
    let t = text.to_lowercase();
    t.trim().trim_matches(|c: char| !c.is_alphanumeric()).to_string()
}

/// Tekst die nooit is wat de gebruiker zei: leeg, een ondertitel-spookzin of een losse "you" (B85).
pub fn is_hallucination(text: &str) -> bool {
    let t = normalized(text);
    t.is_empty() || t == "you" || HALLUCINATIONS.iter().any(|h| t.contains(h))
}

/// Alleen een kort antwoord zonder inhoud ("Ja.", "Oké", "Dank je.").
pub fn is_short_filler(text: &str) -> bool {
    SHORT_FILLERS.contains(&normalized(text).as_str())
}

/// Bevat de opname (16 kHz mono WAV) duidelijk spraak? Kijkt naar stukjes van 20 ms die ruim boven de
/// ruisvloer van de opname uitkomen (4× de stilste 10 %, en minstens ~-36 dB). Spraak = samen minstens
/// 8 stukjes (0,16 s) én minstens 5 aaneengesloten (0,1 s): een echt "ja" duurt ±0,25 s, losse tikken
/// (toetsenbord, klik) tellen dan niet mee. Bij stilte of gelijkmatige ruis is er niets; ander geroezemoes
/// (mensen op de achtergrond) telt wél als spraak (B362).
pub fn has_clear_speech(wav: &[u8]) -> bool {
    const FRAME: usize = 320;
    let start = wav.windows(4).position(|w| w == b"data").map(|i| i + 8).unwrap_or(44).min(wav.len());
    let samples: Vec<f64> = wav[start..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f64).collect();
    let mut frames: Vec<f64> = samples.chunks_exact(FRAME).map(|f| (f.iter().map(|s| s * s).sum::<f64>() / FRAME as f64).sqrt()).collect();
    if frames.len() < 5 {
        return false;
    }
    let loud: Vec<f64> = frames.clone();
    frames.sort_by(|a, b| a.total_cmp(b));
    let floor = frames[frames.len() / 10].max(1.0);
    let level = (floor * 4.0).max(500.0);
    let (mut voiced, mut run, mut longest) = (0usize, 0usize, 0usize);
    for &r in &loud {
        if r >= level {
            voiced += 1;
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    voiced >= 8 && longest >= 5
}

/// Whisper-uitvoer opschonen: geen tijdcodes, geen "[BLANK_AUDIO]" of "(muziek)".
pub fn clean_transcript(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !((l.starts_with('[') && l.ends_with(']')) || (l.starts_with('(') && l.ends_with(')')) || (l.starts_with('*') && l.ends_with('*'))))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Hoe whisper.cpp een gesproken vraag verwerkt (B177). Gemeten op een pc met 4 kernen (10 Nederlandse
/// vragen): het zwaarste model (turbo) kostte 20 s per vraag, omdat whisper altijd een venster van 30 s
/// doorrekent en met 5 kandidaten zoekt. "Snel" kiest small (of base) en zoekt rechtdoor (greedy); bij
/// small rekent het alleen een venster ter lengte van de opname: 4,3 s → 1,2 s, mét minder fouten.
#[derive(Clone, Debug, PartialEq)]
pub struct SttPlan {
    pub model: PathBuf,
    pub model_id: &'static str,
    /// Rechtdoor zoeken (beam 1) in plaats van 5 kandidaten.
    pub greedy: bool,
    /// Encodervenster in whisper-frames (50 per seconde, max. 1500 = 30 s); 0 = volledig.
    pub audio_ctx: u32,
    pub threads: usize,
    /// Videokaart gebruiken als die er is (B183, instelling `voice_stt_gpu`); anders `-ng`.
    pub gpu: bool,
    /// Korte hint met eigen woorden (B371, `spraakwoorden::whisper_hint`); leeg = geen.
    pub prompt: String,
}

/// Volgorde per modus: snel = het eerste geïnstalleerde van small, base, turbo; nauwkeurig = turbo,
/// small, base (het gedrag van vóór B177).
fn order(mode: &str) -> [&'static str; 3] {
    if mode == "nauwkeurig" { ["turbo", "small", "base"] } else { ["small", "base", "turbo"] }
}

fn installed(paths: &Paths, id: &str) -> Option<(&'static subtitles::ModelInfo, PathBuf)> {
    let m = subtitles::model(id).ok()?;
    let p = subtitles::models_dir(paths).join(m.file);
    std::fs::metadata(&p).is_ok_and(|f| f.len() == m.size).then_some((m, p))
}

/// Encodervenster voor een opname van `secs` seconden: twee keer de lengte + marge (2,5 s), minimaal 256
/// frames. B366: met precies de lengte (B177) maakte small met de meegeleverde whisper.cpp 1.9.5 bij korte
/// antwoorden 20 % woordfouten (woorden dubbel, zinnen afgekapt); met twee keer de lengte 7 %, even snel
/// (docs/SPRAAK-METING.md).
pub fn audio_ctx_for(secs: f32) -> u32 {
    let frames = (secs.max(0.0) * 2.0 * 50.0).ceil() as u32 + 128;
    frames.clamp(256, 1500)
}

/// Rekenkernen voor whisper: alle beschikbare, met een plafond van 8 (daarboven nauwelijks winst).
pub fn stt_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8)
}

/// Lengte van een opname (16 kHz mono PCM, 44 bytes kop) in seconden.
pub fn wav_seconds(wav: &[u8]) -> f32 {
    wav.len().saturating_sub(44) as f32 / 32_000.0
}

/// Welk model en welke instellingen voor deze opname. Een vast gekozen model gaat voor, mits het
/// volledig gedownload is; anders kiest de modus.
pub fn stt_plan(paths: &Paths, settings: &Settings, secs: f32) -> Result<SttPlan, String> {
    let fast = settings.voice_stt_mode != "nauwkeurig";
    let fixed = (!settings.voice_stt_model.is_empty()).then(|| installed(paths, &settings.voice_stt_model)).flatten();
    let (info, model) = fixed
        .or_else(|| order(&settings.voice_stt_mode).iter().find_map(|id| installed(paths, id)))
        .ok_or_else(|| "Download eerst het taalmodel voor spraakherkenning".to_string())?;
    // Venster op maat alleen voor small (sinds B366 twee keer de opnameduur, zie audio_ctx_for). Bij base en turbo ging whisper
    // daarmee soms tekst verzinnen (herhalingen), dus die rekenen het volle venster.
    let window = fast && info.id == "small";
    Ok(SttPlan { prompt: String::new(), model, model_id: info.id, greedy: fast, audio_ctx: if window { audio_ctx_for(secs) } else { 0 }, threads: stt_threads(), gpu: settings.voice_stt_gpu })
}

/// Het taalmodel voor spraak (B86/B177): zie `stt_plan`.
pub fn stt_model(paths: &Paths, settings: &Settings) -> Result<PathBuf, String> {
    stt_plan(paths, settings, 0.0).map(|p| p.model)
}

/// De opties voor whisper-cli bij dit plan.
pub fn plan_args(plan: &SttPlan) -> Vec<String> {
    let mut a = vec!["-t".to_string(), plan.threads.to_string()];
    if plan.greedy {
        a.extend(["-bs", "1", "-bo", "1"].map(String::from));
    }
    if plan.audio_ctx > 0 {
        a.extend(["-ac".to_string(), plan.audio_ctx.to_string()]);
    }
    if !plan.gpu {
        a.push("-ng".into());
    }
    if !plan.prompt.is_empty() {
        a.extend(["--prompt".to_string(), plan.prompt.clone()]);
    }
    a
}

/// Opname omzetten naar tekst met whisper.cpp. `lang`: "nl", "en", "ar" of "auto".
pub fn transcribe(whisper: &Path, model: &Path, wav: &[u8], lang: &str) -> Result<String, String> {
    let plan = SttPlan { prompt: String::new(), model: model.to_path_buf(), model_id: "", greedy: false, audio_ctx: 0, threads: stt_threads(), gpu: false };
    transcribe_with(whisper, &plan, wav, lang)
}

/// Zoals `transcribe`, met een plan (B177).
pub fn transcribe_with(whisper: &Path, plan: &SttPlan, wav: &[u8], lang: &str) -> Result<String, String> {
    let wav = prepare_recording(wav)?;
    let raw = whisper_cli_raw(whisper, plan, &wav, lang)?;
    finish_transcript(&raw, &wav)
}

/// whisper-cli draaien op een voorbereide opname; ruwe tekst terug.
fn whisper_cli_raw(whisper: &Path, plan: &SttPlan, wav: &[u8], lang: &str) -> Result<String, String> {
    let lang = if ["nl", "en", "ar", "auto"].contains(&lang) { lang } else { "auto" };
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let input = work.path().join("opname.wav");
    std::fs::write(&input, wav).map_err(|e| e.to_string())?;
    let base = work.path().join("tekst");
    let out = crate::proces::stil(whisper)
        .args(["-m", &plan.model.to_string_lossy(), "-f", &input.to_string_lossy(), "-l", lang, "-nt", "-np", "-sns", "-otxt", "-of", &base.to_string_lossy()])
        .args(plan_args(plan))
        .output()
        .map_err(|e| format!("Spraakherkenning kon niet starten: {e}"))?;
    let txt = base.with_extension("txt");
    if !out.status.success() || !txt.is_file() {
        return Err("Spraakherkenning is mislukt".into());
    }
    // whisper.cpp kan een letter midden in een UTF-8-teken afknippen (bijv. "ë"): dan geen fout, maar een vervangteken.
    std::fs::read(&txt).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| e.to_string())
}

/// Uitkomst van een gesproken vraag, met wat er gebruikt is en hoe lang het duurde (B177).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Transcript {
    pub text: String,
    /// "base", "small" of "turbo".
    pub model: String,
    /// "whisper-server" (model blijft geladen) of "whisper-cli" (per vraag gestart).
    pub engine: String,
    /// Rekentijd van de spraakherkenning in milliseconden (gemeten in de kern).
    pub ms: u64,
    /// Leeg, of wat er eerst misging voordat deze motor het overnam (bijv. "Parakeet TDT v3 mislukte: …;
    /// Whisper gebruikt"). Zo ziet de gebruiker de terugval in de stemdiagnose (B362).
    #[serde(default)]
    pub fallback: String,
    /// Leeg, of de tekst zoals de motor hem gaf als de nacorrectie met eigen woorden iets veranderde (B371).
    #[serde(default)]
    pub corrected_from: String,
    /// Spraakdetectie (B366): "silero" (spraak gevonden; de opname ging naar de motor), "" (niet
    /// geïnstalleerd: de eigen controle) of "mislukt: …" (programma werkte niet; de eigen controle).
    #[serde(default)]
    pub vad: String,
    /// Online herkenning (B388): "" (uit), "openai" (de opname ging naar OpenAI en die tekst is gebruikt) of
    /// "mislukt: …" (online geprobeerd of geweigerd; de lokale motor nam het over). Altijd zichtbaar in de
    /// stemdiagnose, nooit stil.
    #[serde(default)]
    pub online: String,
}

/// Spraak naar tekst voor een gesprek: plan uit de instellingen, eerst de blijvende server (als die
/// meegeleverd is), anders whisper-cli.
pub fn transcribe_auto(paths: &Paths, settings: &Settings, wav: &[u8], lang: &str) -> Result<Transcript, String> {
    transcribe_auto_opts(paths, settings, wav, lang, false)
}

/// Zoals `transcribe_auto`; `only_local` = nooit online, ook als online herkenning aan staat (B388). Voor
/// "Hey ARIA" (elk luid stukje uit de kamer wordt gecontroleerd) en tussenstukken van het meeschrijven.
pub fn transcribe_auto_opts(paths: &Paths, settings: &Settings, wav: &[u8], lang: &str, only_local: bool) -> Result<Transcript, String> {
    let openai = crate::ai::Endpoints::default().openai;
    transcribe_auto_at(paths, settings, &openai, &|| crate::secrets::get(crate::spraak_online::SECRET), wav, lang, only_local)
}

/// Zoals `transcribe_auto_opts`, met het OpenAI-adres en de sleutelbron als argument (tests: een
/// nagebootste server en een nepsleutel). De sleutel wordt alleen gelezen als er echt online geprobeerd wordt.
pub fn transcribe_auto_at(paths: &Paths, settings: &Settings, openai: &str, key: &dyn Fn() -> Result<Option<String>, String>, wav: &[u8], lang: &str, only_local: bool) -> Result<Transcript, String> {
    // B239: "auto" wordt de taal van ARNET (anders Nederlands); Whisper liet per stukje de taal wisselen.
    let resolved;
    let lang = if lang == "auto" || lang.is_empty() {
        resolved = crate::weergave::load(paths).stt_lang().to_string();
        resolved.as_str()
    } else {
        lang
    };
    let full = prepare_recording(wav)?;
    // B366: eerst spraakdetectie. Geen spraak = eerlijk "niets verstaan", zonder motor; anders gaat
    // de opname naar de motor (zie VAD_SEND_PIECES). Zonder model (of als het programma faalt) de eigen controle.
    let (prepared, vad) = match crate::spraak_sherpa::detect_speech(paths, &full) {
        Ok(crate::spraak_sherpa::Vad::NoSpeech) => return Err(NOTHING_HEARD.into()),
        Ok(crate::spraak_sherpa::Vad::Speech(only)) => (if VAD_SEND_PIECES { only } else { full }, "silero".to_string()),
        Err(_) if !crate::spraak_sherpa::vad_installed(paths) => (full, String::new()),
        Err(e) => {
            eprintln!("Spraakdetectie: {e}; eigen controle gebruikt");
            (full, format!("mislukt: {e}"))
        }
    };
    // B371: eigen woorden (bedrijfsnaam, woordenlijst, producten, relaties) voor hint, hotwords en nacorrectie.
    let collected = crate::spraakwoorden::collect(paths, &settings.company_name);
    let words = collected.words.clone();
    let mut fallback = Vec::new();
    // B388: online herkenning (OpenAI) als de gebruiker die aanzette. Pas na de spraakdetectie: bij stilte gaat
    // er niets naar internet (en kost het niets). Mislukt het, dan de lokale motoren hieronder, eerlijk gemeld.
    let mut online = String::new();
    // Dezelfde hint als Whisper krijgt (B371): uit als de gebruiker hem uitzette, alleen bij eigen woorden of
    // producten (niet alleen relatienamen) en bij opnames van minstens 3 s.
    let hint = crate::spraakwoorden::whisper_prompt(paths, &collected, wav_seconds(&prepared));
    if settings.voice_stt_online && !only_local {
        let start = std::time::Instant::now();
        let model = crate::spraak_online::model(settings);
        // Controles, verbruik, pauze en logboek zitten in spraak_online::run.
        match crate::spraak_online::run(paths, settings, openai, key, &prepared, lang, &hint) {
            Ok(raw) => {
                // Ook online: niets gehoord of verzonnen tekst = eerlijk "niets verstaan" (geen lokale tweede poging).
                let (text, corrected_from) = own_words(finish_transcript(&raw, &prepared)?, &words, CORRECT_WHISPER);
                return Ok(Transcript { text, model: model.into(), engine: "openai".into(), ms: start.elapsed().as_millis() as u64, fallback: String::new(), vad, corrected_from, online: "openai".into() });
            }
            Err(e) => {
                eprintln!("Online spraakherkenning: {e}; lokale herkenning gebruikt");
                online = format!("mislukt: {e}");
                fallback.push(format!("online herkenning (OpenAI) mislukte ({e})"));
            }
        }
    }
    let parakeet_chosen = settings.voice_stt_model == crate::spraak_sherpa::PARAKEET_ID;
    let parakeet_ready = crate::spraak_sherpa::parakeet_installed(paths);
    // Parakeet TDT v3: als de gebruiker hem kiest, of automatisch wanneer hij geïnstalleerd is en de taal niet Arabisch is.
    if parakeet_chosen || (settings.voice_stt_model.is_empty() && parakeet_ready && lang != "ar") {
        let start = std::time::Instant::now();
        match crate::spraak_sherpa::transcribe_parakeet_info(paths, &prepared, lang, &words) {
            Ok(out) => {
                let (text, corrected_from) = own_words(finish_transcript(&out.text, &prepared).map_err(|e| with_earlier(e, &fallback))?, &words, CORRECT_PARAKEET);
                let note = match (fallback.is_empty(), out.note.is_empty()) {
                    (true, _) => out.note,
                    (false, true) => format!("{}; Parakeet TDT v3 gebruikt", fallback.join("; ")),
                    (false, false) => format!("{}; Parakeet TDT v3 gebruikt; {}", fallback.join("; "), out.note),
                };
                return Ok(Transcript { text, model: crate::spraak_sherpa::PARAKEET_ID.into(), engine: out.engine.into(), ms: start.elapsed().as_millis() as u64, fallback: note, vad, corrected_from, online });
            }
            Err(e) if parakeet_chosen => return Err(with_earlier(e, &fallback)),
            // B362: niet alleen in het terminalvenster, maar ook terug naar de app (stemdiagnose).
            Err(e) => {
                eprintln!("Parakeet TDT v3: {e}; terug naar whisper");
                fallback.push(format!("Parakeet TDT v3 mislukte ({e})"));
            }
        }
    }
    // B362: mislukt ook Whisper, dan staat de eerdere Parakeet-fout in de melding.
    let mut plan = stt_plan(paths, settings, wav_seconds(&prepared)).map_err(|e| with_earlier(e, &fallback))?;
    plan.prompt = hint;
    let dir = subtitles::whisper_dir();
    let start = std::time::Instant::now();
    if crate::spraak_server::server_bin(&dir, false).is_some() {
        match crate::spraak_server::transcribe_in(&dir, &plan, &prepared, lang) {
            Ok((raw, on_gpu)) => {
                let (text, corrected_from) = own_words(finish_transcript(&raw, &prepared).map_err(|e| with_earlier(e, &fallback))?, &words, CORRECT_WHISPER);
                let engine = if on_gpu { "whisper-server-gpu" } else { "whisper-server" };
                return Ok(Transcript { text, model: plan.model_id.into(), engine: engine.into(), ms: start.elapsed().as_millis() as u64, fallback: fallback_note(&fallback), vad, corrected_from, online });
            }
            // Server kapot of niet te starten: gewoon whisper-cli, en dat eerlijk melden in de diagnose.
            Err(e) => {
                eprintln!("whisper-server: {e}; terug naar whisper-cli");
                fallback.push(format!("blijvend geladen Whisper mislukte ({e})"));
            }
        }
    }
    let cli = subtitles::whisper_bin(&dir).map_err(|e| with_earlier(e, &fallback))?;
    let start = std::time::Instant::now();
    let raw = whisper_cli_raw(&cli, &plan, &prepared, lang).map_err(|e| with_earlier(e, &fallback))?;
    let (text, corrected_from) = own_words(finish_transcript(&raw, &prepared).map_err(|e| with_earlier(e, &fallback))?, &words, CORRECT_WHISPER);
    Ok(Transcript { text, model: plan.model_id.into(), engine: "whisper-cli".into(), ms: start.elapsed().as_millis() as u64, fallback: fallback_note(&fallback), vad, corrected_from, online })
}

/// Nacorrectie met eigen woorden na Parakeet en na Whisper (B371); gekozen op de meting in
/// docs/SPRAAK-METING.md (fase 3).
pub const CORRECT_PARAKEET: bool = true;
pub const CORRECT_WHISPER: bool = true;

/// (tekst, oorspronkelijke tekst als de nacorrectie iets veranderde; anders leeg).
fn own_words(text: String, words: &[String], on: bool) -> (String, String) {
    if !on || words.is_empty() {
        return (text, String::new());
    }
    let fixed = crate::spraakwoorden::correct(&text, words);
    if fixed == text { (text, String::new()) } else { (fixed, text) }
}

/// Foutmelding van Whisper, met wat er eerder misging (bijv. Parakeet), zodat geen van beide fouten verdwijnt (B362).
pub fn with_earlier(e: String, failures: &[String]) -> String {
    if failures.is_empty() {
        e
    } else {
        format!("{e} (eerder: {})", failures.join("; "))
    }
}

/// Eén zin voor de stemdiagnose: wat er misging, en dat Whisper het overnam (B362).
pub fn fallback_note(failures: &[String]) -> String {
    if failures.is_empty() {
        return String::new();
    }
    format!("{}; Whisper gebruikt", failures.join("; "))
}

/// Alleen de spraakstukken naar de motor (true), of de hele opname als de spraakdetectie spraak vond (false).
/// Gemeten (docs/SPRAAK-METING.md, fase 2): met alleen de stukken gingen korte antwoorden slechter (Parakeet
/// 13 % → 27 % woordfouten), omdat de detectie het begin of eind van een kort woord afknipt. De hele opname
/// doorsturen geeft dezelfde fouten als zonder detectie en houdt toch alle verzonnen tekst bij stilte, ruis,
/// muziek en tikken tegen. Daarom: false.
pub const VAD_SEND_PIECES: bool = false;

const NOTHING_HEARD: &str = "Ik heb niets verstaan. Houd de knop ingedrukt terwijl je praat, en praat iets dichter bij de microfoon";

/// Ruwe tekst → nette tekst, of een eerlijke melding als het verzonnen lijkt. `wav` is de (voorbereide)
/// opname: een kort "ja" of "oké" telt alleen als daarin duidelijk spraak zat (B362). Dat blijft zo, ook als
/// de spraakdetectie (B366) spraak vond: die ziet achtergrondgepraat ook als spraak.
fn finish_transcript(raw: &str, wav: &[u8]) -> Result<String, String> {
    let text = clean_transcript(raw);
    if text.is_empty() || is_hallucination(&text) || (is_short_filler(&text) && !has_clear_speech(wav)) {
        return Err(NOTHING_HEARD.into());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(seconds: f32, rate: u32, channels: u16) -> Vec<u8> {
        let samples = (seconds * rate as f32) as usize * channels as usize;
        let data = samples * 2;
        let mut v = Vec::new();
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data as u32).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&channels.to_le_bytes());
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&(rate * 2 * channels as u32).to_le_bytes());
        v.extend_from_slice(&(2 * channels).to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&(data as u32).to_le_bytes());
        v.resize(v.len() + data, 0);
        v
    }

    #[test]
    fn recording_must_be_16khz_mono_and_not_too_short_or_long() {
        assert!(check_recording(&wav(1.0, 16_000, 1)).is_ok());
        assert!(check_recording(&wav(1.0, 48_000, 1)).unwrap_err().contains("formaat"));
        assert!(check_recording(&wav(1.0, 16_000, 2)).unwrap_err().contains("formaat"));
        assert!(check_recording(&wav(0.1, 16_000, 1)).unwrap_err().contains("te kort"));
        assert!(check_recording(&wav(121.0, 16_000, 1)).unwrap_err().contains("te lang"));
        assert!(check_recording(b"geen geluid").unwrap_err().contains("geldig"));
    }

    fn tone(seconds: f32, amp: f32) -> Vec<u8> {
        let mut v = wav(seconds, 16_000, 1);
        let start = 44;
        for i in 0..(seconds * 16_000.0) as usize {
            let s = ((i as f32 / 16_000.0 * 220.0 * std::f32::consts::TAU).sin() * amp) as i16;
            v[start + i * 2..start + i * 2 + 2].copy_from_slice(&s.to_le_bytes());
        }
        v
    }

    #[test]
    fn silence_is_refused_and_quiet_speech_is_amplified() {
        // Stilte (alle nullen) en bijna-stilte: nooit naar Whisper (die verzint dan "TV Gelderland").
        assert!(prepare_recording(&wav(1.0, 16_000, 1)).unwrap_err().contains("geen spraak"));
        assert!(prepare_recording(&tone(1.0, 50.0)).unwrap_err().contains("geen spraak"));
        // Zacht geluid wordt luider (max 8×), hard geluid blijft gelijk.
        let quiet = prepare_recording(&tone(1.0, 1500.0)).unwrap();
        assert!((loudness(&quiet).0 - 12_000).abs() < 50, "{:?}", loudness(&quiet));
        let loud = tone(1.0, 25_000.0);
        assert_eq!(prepare_recording(&loud).unwrap(), loud);
    }

    #[test]
    fn snel_kiest_small_dan_base_en_rekent_een_venster_op_maat() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let dir = subtitles::models_dir(&p);
        std::fs::create_dir_all(&dir).unwrap();
        let put = |id: &str| {
            let m = subtitles::model(id).unwrap();
            std::fs::File::create(dir.join(m.file)).unwrap().set_len(m.size).unwrap();
        };
        let snel = Settings::default();
        assert_eq!(snel.voice_stt_mode, "snel");
        put("turbo");
        // Alleen turbo: dan toch turbo (nooit stilletjes zonder model), greedy maar met het volle venster:
        // een venster op maat liet turbo tekst verzinnen.
        let plan = stt_plan(&p, &snel, 3.0).unwrap();
        assert_eq!((plan.model_id, plan.greedy, plan.audio_ctx), ("turbo", true, 0));
        put("base");
        let plan = stt_plan(&p, &snel, 3.0).unwrap();
        assert_eq!((plan.model_id, plan.audio_ctx), ("base", 0));
        put("small");
        let plan = stt_plan(&p, &snel, 3.0).unwrap();
        assert_eq!((plan.model_id, plan.greedy, plan.audio_ctx), ("small", true, 428));
        // Nauwkeurig: zwaarste model, volledig venster, 5 kandidaten.
        let nauw = Settings { voice_stt_mode: "nauwkeurig".into(), ..Settings::default() };
        let plan = stt_plan(&p, &nauw, 3.0).unwrap();
        assert_eq!((plan.model_id, plan.greedy, plan.audio_ctx), ("turbo", false, 0));
        assert!(!plan_args(&plan).contains(&"-ac".to_string()));
        // Vast gekozen model gaat voor, maar alleen als het er helemaal is.
        let vast = Settings { voice_stt_model: "base".into(), ..Settings::default() };
        assert_eq!(stt_plan(&p, &vast, 3.0).unwrap().model_id, "base");
        std::fs::remove_file(dir.join(subtitles::model("base").unwrap().file)).unwrap();
        assert_eq!(stt_plan(&p, &vast, 3.0).unwrap().model_id, "small");
    }

    #[test]
    fn stemmen_komen_uit_een_vaste_versie() {
        assert_eq!(VOICE_REVISION.len(), 40);
        assert!(VOICE_REVISION.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn venster_en_opties_kloppen() {
        // B366: twee keer de opnameduur + 2,5 s marge (was: één keer).
        assert_eq!(audio_ctx_for(0.5), 256);
        assert_eq!(audio_ctx_for(3.0), 428);
        assert_eq!(audio_ctx_for(10.0), 1128);
        assert_eq!(audio_ctx_for(14.0), 1500);
        assert_eq!(audio_ctx_for(60.0), 1500);
        assert_eq!(wav_seconds(&vec![0u8; 44 + 32_000 * 2]), 2.0);
        let plan = SttPlan { prompt: String::new(), model: PathBuf::from("m"), model_id: "small", greedy: true, audio_ctx: 300, threads: 4, gpu: false };
        assert_eq!(plan_args(&plan), ["-t", "4", "-bs", "1", "-bo", "1", "-ac", "300", "-ng"]);
        assert!(!plan_args(&SttPlan { gpu: true, ..plan.clone() }).contains(&"-ng".to_string()));
        // B371: eigen woorden als hint achteraan, als één argument.
        let hinted = plan_args(&SttPlan { prompt: "Woorden: Lumora lamp, Kroonvelt.".into(), ..plan });
        assert_eq!(&hinted[hinted.len() - 2..], ["--prompt", "Woorden: Lumora lamp, Kroonvelt."]);
        assert!((1..=8).contains(&stt_threads()));
    }

    #[test]
    fn instellingen_voor_spraak_worden_gecontroleerd() {
        assert!(Settings { voice_stt_mode: "turbo".into(), ..Settings::default() }.validate().is_err());
        assert!(Settings { voice_stt_model: "groot".into(), ..Settings::default() }.validate().is_err());
        assert!(Settings { voice_stt_model: "small".into(), ..Settings::default() }.validate().is_ok());
        assert!(Settings { voice_stt_model: "parakeet".into(), ..Settings::default() }.validate().is_ok());
    }

    #[test]
    fn speech_uses_the_best_downloaded_model() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        // Nauwkeurig = het gedrag van vóór B177: het zwaarste model.
        let s = Settings { voice_stt_mode: "nauwkeurig".into(), ..Settings::default() };
        assert!(stt_model(&p, &s).is_err());
        let dir = subtitles::models_dir(&p);
        std::fs::create_dir_all(&dir).unwrap();
        let put = |id: &str| {
            let m = subtitles::model(id).unwrap();
            std::fs::File::create(dir.join(m.file)).unwrap().set_len(m.size).unwrap();
        };
        put("base");
        assert!(stt_model(&p, &s).unwrap().ends_with("ggml-base.bin"));
        put("turbo");
        assert!(stt_model(&p, &s).unwrap().ends_with("ggml-large-v3-turbo-q5_0.bin"));
        // Een half gedownload bestand telt niet.
        std::fs::File::create(dir.join("ggml-small.bin")).unwrap().set_len(10).unwrap();
        assert!(stt_model(&p, &s).unwrap().ends_with("ggml-large-v3-turbo-q5_0.bin"));
    }

    #[test]
    fn stemmotor_die_niet_antwoordt_houdt_aria_niet_eeuwig_vast() {
        use std::time::{Duration, Instant};
        // Een stemmotor die leeft maar niets teruggeeft: na de limiet een fout, niet eeuwig wachten.
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let t = Instant::now();
        assert_eq!(piper_worker::next_line(&rx, Duration::from_millis(80)).unwrap_err(), "de stemmotor antwoordt niet");
        assert!(t.elapsed() < Duration::from_secs(5));
        // Antwoord binnen de limiet komt gewoon door; een gestopte motor wordt als gestopt gemeld.
        tx.send("/tmp/x/1.wav\n".into()).unwrap();
        assert_eq!(piper_worker::next_line(&rx, Duration::from_secs(5)).unwrap(), "/tmp/x/1.wav\n");
        drop(tx);
        assert_eq!(piper_worker::next_line(&rx, Duration::from_secs(5)).unwrap_err(), "de stemmotor stopte");
        // De limiet groeit met de lengte, maar blijft begrensd.
        assert_eq!(piper_worker::answer_limit(0), Duration::from_secs(20));
        assert_eq!(piper_worker::answer_limit(100), Duration::from_secs(30));
        assert_eq!(piper_worker::answer_limit(1_000_000), Duration::from_secs(220));
    }

    #[test]
    fn known_whisper_hallucinations_are_not_passed_on() {
        for h in ["Ondertiteling TV Gelderland 2021", "TV GELDERLAND 2020", "Ondertiteling: Amara",  "Ondertiteld door de Amara.org gemeenschap", "Bedankt voor het kijken!", "Thanks for watching.", "You.", "  ", "اشتركوا في القناة"] {
            assert!(is_hallucination(h), "{h}");
        }
        // B362: een kort antwoord is geen spookzin op zich; alleen zonder duidelijke spraak (zie finish_transcript).
        for kort in ["Dank je.", "Ja.", "Oké", "OK!"] {
            assert!(!is_hallucination(kort) && is_short_filler(kort), "{kort}");
        }
        for ok in ["Nee.", "Klopt.", "Stop.", "Ja, graag.", "Dank je wel voor de factuur"] {
            assert!(!is_short_filler(ok), "{ok}");
        }
        for ok in ["Hoe ging de verkoop deze week?", "Maak een factuur voor Jansen", "Wat zijn de cijfers van Gelderse klanten?", "How were the sales?", "Maak ondertiteling voor mijn video", "Wat verkoopt bol.com in Gelderland?"] {
            assert!(!is_hallucination(ok), "{ok}");
        }
    }

    /// 16 kHz mono WAV: zachte ruis (vaste reeks) met op `burst` (van, tot in s) een luide toon.
    fn noisy(seconds: f32, noise: f32, burst: Option<(f32, f32)>, amp: f32) -> Vec<u8> {
        let mut v = wav(seconds, 16_000, 1);
        let mut seed: u32 = 356;
        for i in 0..(seconds * 16_000.0) as usize {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let r = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
            let t = i as f32 / 16_000.0;
            let mut s = r * noise;
            if burst.is_some_and(|(a, b)| t >= a && t < b) {
                s += (t * 180.0 * std::f32::consts::TAU).sin() * amp;
            }
            v[44 + i * 2..46 + i * 2].copy_from_slice(&(s.clamp(-32768.0, 32767.0) as i16).to_le_bytes());
        }
        v
    }

    /// Klinkerachtig "ja" van 0,25 s vanaf `at` s: 120 Hz met boventonen (formantachtig), sinus-envelop.
    fn ja(seconds: f32, at: f32) -> Vec<u8> {
        let mut v = noisy(seconds, 80.0, None, 0.0);
        for i in (at * 16_000.0) as usize..((at + 0.25) * 16_000.0) as usize {
            let t = i as f32 / 16_000.0;
            let env = ((t - at) / 0.25 * std::f32::consts::PI).sin();
            let s: f32 = [(1.0, 1.0f32), (0.6, 6.0), (0.4, 10.0), (0.2, 20.0)].iter().map(|(a, k)| a * (t * 120.0 * k * std::f32::consts::TAU).sin()).sum();
            let old = i16::from_le_bytes([v[44 + i * 2], v[45 + i * 2]]) as f32;
            v[44 + i * 2..46 + i * 2].copy_from_slice(&((old + s * env * 5_000.0).clamp(-32768.0, 32767.0) as i16).to_le_bytes());
        }
        v
    }

    #[test]
    fn clear_speech_is_told_apart_from_silence_and_steady_noise() {
        // Kort "ja" (0,3 s) in een rustige kamer: duidelijk spraak.
        assert!(has_clear_speech(&noisy(1.5, 100.0, Some((0.6, 0.9)), 8_000.0)));
        // Zachte kamer en luide gelijkmatige ruis (ventilator): geen spraak, hoe hard ook.
        assert!(!has_clear_speech(&noisy(1.5, 100.0, None, 0.0)));
        assert!(!has_clear_speech(&noisy(1.5, 6_000.0, None, 0.0)));
        // Drie losse tikken van 60 ms (samen 0,18 s) zijn geen woord: er moet ±0,1 s aaneengesloten spraak zijn.
        let mut ticks = noisy(1.5, 100.0, Some((0.3, 0.36)), 8_000.0);
        for (a, b) in [(0.6f32, 0.66f32), (0.9, 0.96)] {
            let extra = noisy(1.5, 0.0, Some((a, b)), 8_000.0);
            for i in (44..ticks.len()).step_by(2) {
                let v = i16::from_le_bytes([ticks[i], ticks[i + 1]]).saturating_add(i16::from_le_bytes([extra[i], extra[i + 1]]));
                ticks[i..i + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        assert!(!has_clear_speech(&ticks));
        // Een kort "ja" (±0,25 s): grondtoon 120 Hz met boventonen en een aan- en uitzwellende sterkte.
        assert!(has_clear_speech(&ja(1.5, 0.6)));
        // Een tik van 60 ms is geen woord; te kort om iets te zeggen ook niet.
        assert!(!has_clear_speech(&noisy(1.5, 100.0, Some((0.6, 0.66)), 8_000.0)));
        assert!(!has_clear_speech(&noisy(0.05, 100.0, Some((0.0, 0.05)), 8_000.0)));
    }

    #[test]
    fn short_real_answers_pass_but_invented_ones_at_silence_do_not() {
        let spoken = ja(1.5, 0.6);
        let hum = noisy(1.5, 3_000.0, None, 0.0);
        // B362: "ja", "oké", "dank je" komen door als er echt iets gezegd is (voorheen altijd weggegooid).
        for kort in ["Ja.", "Oké.", "Dank je."] {
            assert_eq!(finish_transcript(kort, &spoken).unwrap(), kort);
            assert!(finish_transcript(kort, &hum).unwrap_err().contains("niets verstaan"), "{kort}");
        }
        // "Nee"/"Klopt"/"Stop" waren nooit een spookzin; die blijven gewoon door komen.
        assert_eq!(finish_transcript("Nee.", &hum).unwrap(), "Nee.");
        // De echte spookzinnen blijven altijd weg, ook als er geluid was.
        assert!(finish_transcript("Ondertiteling TV Gelderland 2021", &spoken).is_err());
        assert!(finish_transcript("[BLANK_AUDIO]", &spoken).is_err());
    }

    #[test]
    fn fallback_is_reported_in_one_sentence() {
        assert_eq!(with_earlier("Whisper mislukt".into(), &[]), "Whisper mislukt");
        assert_eq!(with_earlier("Whisper mislukt".into(), &["Parakeet TDT v3 mislukte (kapot)".into()]), "Whisper mislukt (eerder: Parakeet TDT v3 mislukte (kapot))");
        assert_eq!(fallback_note(&[]), "");
        assert_eq!(fallback_note(&["Parakeet TDT v3 mislukte (kapot)".into()]), "Parakeet TDT v3 mislukte (kapot); Whisper gebruikt");
    }

    #[test]
    fn transcript_without_noise_markers() {
        assert_eq!(clean_transcript(" Hoe ging de verkoop\n deze week?\n[BLANK_AUDIO]\n"), "Hoe ging de verkoop deze week?");
        assert_eq!(clean_transcript("(muziek)\n[Music]\n*geruis*"), "");
    }

    #[test]
    fn spoken_text_drops_markup_and_is_capped_at_a_sentence() {
        assert_eq!(spoken_text("**Goed nieuws**\n\n- 3 bestellingen\n- € 120 omzet"), "Goed nieuws. 3 bestellingen. € 120 omzet");
        let long = "Dit is een zin. ".repeat(200);
        let s = spoken_text(&long);
        assert!(s.chars().count() <= MAX_SPOKEN_CHARS && s.ends_with('.'));
        assert_eq!(spoken_text("  \n "), "");
    }

    #[test]
    fn mac_voice_list_keeps_dutch_and_english() {
        let out = "Alex                en_US    # Most people recognize me by my voice.\nXander              nl_NL    # Hallo, mijn naam is Xander.\nEllen               nl_BE    # Hallo, mijn naam is Ellen.\nAmélie              fr_CA    # Bonjour\nEddy (Engels (VK))  en_GB    # Hello";
        let v = parse_mac_voices(out);
        assert_eq!(v, vec![("Alex".into(), "en_US".into()), ("Xander".into(), "nl_NL".into()), ("Ellen".into(), "nl_BE".into()), ("Eddy (Engels (VK))".into(), "en_GB".into())]);
    }

    #[test]
    fn voice_choice_follows_choice_then_language() {
        let mk = |id: &str, lang: &str, installed: bool| VoiceInfo { id: id.into(), label: id.into(), lang: lang.into(), size: 1, license: "CC0".into(), installed };
        let st = SpeechStatus { stt_program: true, stt_models: vec![], stt_ready: true, tts_engine: "piper".into(), tts_engine_installed: true, tts_engine_size: 1, voices: vec![mk("nl_NL-ronnie-medium", "nl", true), mk("en_GB-cori-medium", "en", true), mk("nl_NL-pim-medium", "nl", false), mk("supertonic-f1", "multi", true)], tts_ready: true, vad: None, kroko: None, kroko_program: false, barge_vad: false };
        assert_eq!(pick_voice(&st, "en_GB-cori-medium", "Hallo daar").as_deref(), Some("en_GB-cori-medium"));
        assert_eq!(pick_voice(&st, "supertonic-f1", "Hallo daar").as_deref(), Some("supertonic-f1"));
        assert_eq!(pick_voice(&st, "", "What are the sales this week?").as_deref(), Some("en_GB-cori-medium"));
        assert_eq!(pick_voice(&st, "", "مرحبا كيف حالك اليوم").as_deref(), Some("supertonic-f1"));
        assert_eq!(pick_voice(&st, "nl_NL-pim-medium", "Hoe gaat het met de verkoop?").as_deref(), Some("nl_NL-ronnie-medium"));
    }

    #[test]
    fn catalogue_is_complete_and_unique() {
        for v in VOICES.iter() {
            assert_eq!(v.onnx_sha256.len(), 64);
            assert_eq!(v.json_sha256.len(), 64);
            assert!(["CC0", "publiek domein", "MIT", "CC-BY-4.0"].contains(&v.license), "{}", v.id);
            assert!(v.base_url.starts_with("https://"), "{}", v.id);
            assert!(v.path.ends_with(v.id));
        }
        assert!(voice("jarvis-medium").is_ok() && voice("jarvis-high").is_ok());
        assert_eq!(VOICES.iter().map(|v| v.id).collect::<std::collections::BTreeSet<_>>().len(), VOICES.len());
        assert!(PIPER_BUILDS.iter().all(|b| b.sha256.len() == 64));
    }

    #[test]
    fn custom_piper_voice_can_be_installed_discovered_and_removed() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let cfg = r#"{"audio":{"sample_rate":22050},"espeak":{"voice":"en-gb"},"language":{"code":"en_GB","family":"en"}}"#;
        let onnx = b"FAKE_ONNX_MODEL_BYTES";
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            for body in [cfg.as_bytes(), onnx.as_slice()] {
                let (mut s, _) = l.accept().unwrap();
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = s.write_all(body);
            }
        });
        let url = format!("http://{addr}/en/en_GB/my-jarvis.onnx");
        let info = install_custom_voice(&p, "", &url, None).unwrap();
        handle.join().unwrap();
        assert_eq!((info.id.as_str(), info.lang.as_str(), info.installed), ("my-jarvis", "en", true));
        // In de lijst staat de eigen stem alleen waar Piper de stem is. Op macOS spreekt ARNET met de
        // stemmen van het systeem en toont `status` geen Piper-stemmen (release 0.24.25 strandde hierop:
        // deze controle faalde op de Mac, terwijl de app daar goed werkt).
        if status(&p).tts_engine == "piper" {
            assert!(status(&p).voices.iter().any(|v| v.id == "my-jarvis" && v.installed));
        }
        assert!(voice_model_path(&p, "my-jarvis").unwrap().is_file());
        // Onveilige URL of ingebouwde ID wordt geweigerd.
        assert!(install_custom_voice(&p, "x", "http://evil.example/a.onnx", None).is_err());
        assert!(install_custom_voice(&p, "x", "https://evil.example/a.onnx", None).is_err());
        assert!(install_custom_voice(&p, "jarvis-medium", "https://huggingface.co/a/b.onnx", None).is_err());
        assert!(install_custom_voice(&p, "../bad", "https://huggingface.co/a/b.onnx", None).is_err());
        // Verwijderen ruimt beide bestanden op.
        remove_voice(&p, "my-jarvis").unwrap();
        assert!(!status(&p).voices.iter().any(|v| v.id == "my-jarvis"));
    }

    #[test]
    fn unpacking_refuses_paths_outside_the_folder() {
        assert!(safe_relative(Path::new("piper/piper")));
        assert!(!safe_relative(Path::new("../buiten")));
        assert!(!safe_relative(Path::new("/etc/passwd")));
        assert!(!safe_relative(Path::new("")));
        // Een echt tar.gz-pakket met een geldig bestand.
        let d = tempfile::tempdir().unwrap();
        let archive = d.path().join("p.tar.gz");
        {
            let f = std::fs::File::create(&archive).unwrap();
            let mut b = tar::Builder::new(flate2::write::GzEncoder::new(f, flate2::Compression::fast()));
            let data = b"#!/bin/sh\n";
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o755);
            h.set_cksum();
            b.append_data(&mut h, "piper/piper", &data[..]).unwrap();
            b.into_inner().unwrap().finish().unwrap();
        }
        unpack(&archive, &d.path().join("uit")).unwrap();
        assert!(d.path().join("uit/piper/piper").is_file());
    }

    #[test]
    fn voiceover_refuses_too_long_text_and_needs_an_engine() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let out = d.path().join("uit");
        assert!(save_voiceover(&p, &out, "", &"a".repeat(MAX_VOICEOVER_CHARS + 1), 1.0).unwrap_err().contains("te lang"));
        if status(&p).tts_engine == "piper" {
            assert!(save_voiceover(&p, &out, "", "Welkom in onze winkel.", 1.0).unwrap_err().contains("nog niet ingesteld"));
            assert!(!out.exists(), "geen leeg bestand of map achtergelaten");
        }
    }

    #[test]
    fn without_engine_nothing_is_spoken_and_status_is_honest() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let st = status(&p);
        assert!(!st.stt_ready || st.stt_program);
        if st.tts_engine == "piper" {
            assert!(!st.tts_engine_installed && !st.tts_ready);
            assert!(st.voices.iter().all(|v| !v.installed));
            assert!(speak(&p, "", "Hallo", 1.0).unwrap_err().contains("nog niet ingesteld"));
        }
        assert!(install_voice(&p, "bestaat-niet").is_err());
    }

    /// Echte test met Piper en een stem. Draait alleen als ze klaarstaan (zie
    /// .github/workflows/spraak-test.yml): ARNET_PIPER_DATA = map met `piper/piper/piper` en
    /// `piper-stemmen/<stem>.onnx(.json)`.
    #[test]
    #[ignore]
    fn real_piper_speaks_dutch() {
        let data = std::env::var("ARNET_PIPER_DATA").expect("ARNET_PIPER_DATA");
        let p = Paths { config_dir: PathBuf::from(&data).join("config"), data_dir: PathBuf::from(&data) };
        let wav = speak(&p, "nl_NL-ronnie-medium", "Goedemiddag. Ik ben ARIA. De verkoop ging deze week goed.", 1.0).unwrap();
        assert_eq!(&wav[0..4], b"RIFF");
        assert!(wav.len() > 22_050, "minstens een halve seconde geluid");
        if let Ok(out) = std::env::var("ARNET_PIPER_OUT") {
            std::fs::write(out, &wav).unwrap();
        }
    }

    /// Echte test (B177): stemmotor en stem installeren zoals de app (vaste versie, controlesom),
    /// daarna drie zinnen via de blijvende Piper. ARNET_REAL_VOICE_DIR = lege map.
    #[test]
    #[ignore]
    fn real_install_then_worker_speaks_fast() {
        let data = std::env::var("ARNET_REAL_VOICE_DIR").expect("ARNET_REAL_VOICE_DIR");
        let p = Paths { config_dir: PathBuf::from(&data).join("config"), data_dir: PathBuf::from(&data) };
        install_engine(&p).unwrap();
        install_voice(&p, "nl_NL-ronnie-medium").unwrap();
        assert!(status(&p).tts_ready);
        let mut times = Vec::new();
        for z in ["De omzet steeg deze week.", "Er zijn zeven bestellingen binnen.", "Wil je de details zien?"] {
            let t = std::time::Instant::now();
            let wav = speak(&p, "nl_NL-ronnie-medium", z, 1.0).unwrap();
            times.push(t.elapsed().as_millis());
            assert_eq!(&wav[0..4], b"RIFF");
        }
        println!("blijvende Piper, ms per zin: {times:?}");
        assert!(times[2] < times[0], "na het laden is een zin sneller: {times:?}");
        piper_worker::stop();
    }

    /// Echte test: Piper spreekt, whisper.cpp verstaat het weer (ARNET_WHISPER_DIR en
    /// ARNET_WHISPER_MODEL moeten klaarstaan, naast ARNET_PIPER_DATA).
    #[test]
    #[ignore]
    fn real_round_trip_piper_then_whisper() {
        let data = std::env::var("ARNET_PIPER_DATA").expect("ARNET_PIPER_DATA");
        let model = std::env::var("ARNET_WHISPER_MODEL").expect("ARNET_WHISPER_MODEL");
        let p = Paths { config_dir: PathBuf::from(&data).join("config"), data_dir: PathBuf::from(&data) };
        let spoken = speak(&p, "nl_NL-ronnie-medium", "Hoe ging de verkoop deze week?", 1.0).unwrap();
        // Piper maakt 22 kHz; de app neemt op met 16 kHz. Omzetten zoals de app dat doet.
        let pcm16k = resample_to_16k(&spoken);
        let text = transcribe(&subtitles::whisper_bin(&subtitles::whisper_dir()).unwrap(), Path::new(&model), &pcm16k, "nl").unwrap();
        println!("Whisper hoorde: {text}");
        let lower = text.to_lowercase();
        assert!(lower.contains("verkoop") && lower.contains("week"), "{text}");
    }

    /// Echte test op een Mac: de ingebouwde stem spreekt Engels, whisper.cpp verstaat het weer.
    #[test]
    #[ignore]
    fn real_mac_voice_then_whisper() {
        if !cfg!(target_os = "macos") {
            return;
        }
        let model = std::env::var("ARNET_WHISPER_MODEL").expect("ARNET_WHISPER_MODEL");
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let st = status(&p);
        println!("Mac-stemmen: {:?}", st.voices.iter().map(|v| &v.id).collect::<Vec<_>>());
        let spoken = speak(&p, "", "How were the sales this week?", 1.0).unwrap();
        if let Ok(out) = std::env::var("ARNET_PIPER_OUT") {
            std::fs::write(out, &spoken).unwrap();
        }
        let text = transcribe(&subtitles::whisper_bin(&subtitles::whisper_dir()).unwrap(), Path::new(&model), &resample_to_16k(&spoken), "en").unwrap();
        println!("Whisper hoorde: {text}");
        assert!(text.to_lowercase().contains("sales"), "{text}");
    }

    /// Alleen voor de echte test: 16-bit mono WAV van elke frequentie naar 16 kHz (lineair).
    fn resample_to_16k(wav: &[u8]) -> Vec<u8> {
        let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]) as f64;
        let start = wav.windows(4).position(|w| w == b"data").unwrap() + 8;
        let samples: Vec<i16> = wav[start..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
        let n = (samples.len() as f64 * 16_000.0 / rate) as usize;
        let out: Vec<i16> = (0..n)
            .map(|i| {
                let x = i as f64 * rate / 16_000.0;
                let j = x as usize;
                let f = x - j as f64;
                let a = samples[j.min(samples.len() - 1)] as f64;
                let b = samples[(j + 1).min(samples.len() - 1)] as f64;
                (a + (b - a) * f) as i16
            })
            .collect();
        let mut v = wav_header(out.len());
        for s in out {
            v.extend_from_slice(&s.to_le_bytes());
        }
        v
    }

    fn wav_header(samples: usize) -> Vec<u8> {
        let mut v = wav(0.0, 16_000, 1);
        let data = (samples * 2) as u32;
        v[4..8].copy_from_slice(&(36 + data).to_le_bytes());
        v[40..44].copy_from_slice(&data.to_le_bytes());
        v
    }
}
