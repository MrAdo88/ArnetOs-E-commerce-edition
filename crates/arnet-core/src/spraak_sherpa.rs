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

/// Silero VAD (spraakdetectie, B366): herkent waar in een opname echt gesproken wordt, zodat de
/// motor geen tekst verzint bij stilte, tikken of ruis. MIT-licentie, 0,6 MB, na een klik of samen met
/// Parakeet gedownload en met SHA-256 gecontroleerd.
pub const VAD_ID: &str = "vad";
pub const VAD_LABEL: &str = "Spraakdetectie Silero VAD (1 MB, lokaal)";
const VAD_FILE: &str = "silero_vad.onnx";
const VAD_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/silero_vad.onnx";
pub const VAD_SIZE: u64 = 643_854;
pub const VAD_SHA256: &str = "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6";
/// Instellingen voor sherpa-onnx-vad (zelfde als de meting in tools/spraaktest/meet.py): een stuk spraak
/// telt vanaf 0,1 s (een kort "ja"), en pas na 0,5 s stilte begint een nieuw stuk.
pub const VAD_ARGS: [&str; 3] = ["--silero-vad-threshold=0.5", "--silero-vad-min-silence-duration=0.5", "--silero-vad-min-speech-duration=0.1"];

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

pub fn vad_exe(paths: &Paths) -> PathBuf {
    sherpa_bin_dir(paths).join(format!("sherpa-onnx-vad{}", std::env::consts::EXE_SUFFIX))
}

pub fn vad_model(paths: &Paths) -> PathBuf {
    models_root(paths).join(VAD_FILE)
}

/// Tokenbestand van Parakeet TDT v3 (B371), nodig om eigen woorden als hotwords mee te geven. CC-BY-4.0
/// (NVIDIA), 1,2 MB, vaste versie van nvidia/parakeet-tdt-0.6b-v3 op Hugging Face.
pub const PARAKEET_WORDS_ID: &str = "parakeet-woorden";
const TOKENIZER_FILE: &str = "tokenizer.json";
const TOKENIZER_URL: &str = "https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/resolve/541d1f99c6b0c3cd0b11a95167540bb8edefd82b/tokenizer.json";
pub const TOKENIZER_SIZE: u64 = 1_159_960;
pub const TOKENIZER_SHA256: &str = "bd321b096832a3f270bd3b2a88823957920f1a5c5ada71114a26ea729d0cbe91";
/// Zelfde instellingen als de meting (tools/spraaktest/meet.py).
pub const HOTWORD_ARGS: [&str; 3] = ["--decoding-method=modified_beam_search", "--max-active-paths=4", "--hotwords-score=1.5"];

pub fn tokenizer_path(paths: &Paths) -> PathBuf {
    parakeet_dir(paths).join(TOKENIZER_FILE)
}

/// Eigen woorden voor Parakeet kunnen: model én tokenbestand (juiste grootte en SHA-256; de controle wordt
/// onthouden zolang het bestand niet verandert).
pub fn parakeet_words_ready(paths: &Paths) -> bool {
    parakeet_installed(paths) && file_matches(&tokenizer_path(paths), TOKENIZER_SIZE, TOKENIZER_SHA256)
}

type CheckKey = (PathBuf, u64, Option<std::time::SystemTime>);
static CHECKED: std::sync::Mutex<Vec<(CheckKey, bool)>> = std::sync::Mutex::new(Vec::new());

/// Heeft dit bestand precies deze grootte en SHA-256? Uitkomst per (pad, grootte, wijzigingstijd) onthouden.
pub fn file_matches(path: &Path, size: u64, sha256: &str) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    if meta.len() != size {
        return false;
    }
    let key: CheckKey = (path.to_path_buf(), meta.len(), meta.modified().ok());
    if let Some(ok) = CHECKED.lock().ok().and_then(|c| c.iter().find(|(k, _)| *k == key).map(|(_, ok)| *ok)) {
        return ok;
    }
    use sha2::{Digest, Sha256};
    let ok = std::fs::read(path).map(|b| format!("{:x}", Sha256::digest(&b)) == sha256).unwrap_or(false);
    if let Ok(mut c) = CHECKED.lock() {
        c.retain(|(k, _)| k.0 != key.0);
        c.push((key, ok));
    }
    ok
}

/// Tokenbestand downloaden (na een klik, of samen met Parakeet), met SHA-256-controle.
pub fn install_parakeet_words(paths: &Paths) -> Result<(), String> {
    if !parakeet_installed(paths) {
        return Err("Download eerst Parakeet TDT v3".into());
    }
    if parakeet_words_ready(paths) {
        return Ok(());
    }
    let work = paths.data_dir.join("sherpa-download").join("woorden");
    if part_file(&work, TOKENIZER_FILE).exists() {
        return Err("Het tokenbestand wordt al gedownload".into());
    }
    append_log(paths, "gebruiker", "Tokenbestand Parakeet (eigen woorden) downloaden", &format!("{TOKENIZER_FILE} ({} MB, CC-BY-4.0)", TOKENIZER_SIZE / 1_000_000))?;
    let _ = std::fs::remove_dir_all(&work);
    let file = work.join(TOKENIZER_FILE);
    subtitles::download_checked(TOKENIZER_URL, &file, TOKENIZER_SIZE, TOKENIZER_SHA256)?;
    std::fs::rename(&file, tokenizer_path(paths)).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Tokenbestand Parakeet geïnstalleerd", "controlesom klopt (CC-BY-4.0)")
}

/// De eigen woorden als regels voor het hotwords-bestand; `None` als het niet kan (geen tokenbestand,
/// geen woorden of geen enkel woord om te zetten).
pub fn hotword_lines(paths: &Paths, words: &[String]) -> Option<Vec<String>> {
    if words.is_empty() || !parakeet_words_ready(paths) {
        return None;
    }
    let bpe = crate::spraakwoorden::Bpe::cached(&tokenizer_path(paths), &parakeet_dir(paths).join("tokens.txt")).ok()?;
    let lines: Vec<String> = words.iter().filter_map(|w| bpe.phrase(w)).collect();
    // Zelfde filter als het blijvend geladen hulpprogramma (geen "/", tab of regeleinde).
    let lines = crate::spraak_parakeet::usable_hotwords(&lines);
    (!lines.is_empty()).then_some(lines)
}

/// Spraakdetectie kan: het programma (zit in het Sherpa-ONNX-pakket) en het volledige model.
pub fn vad_installed(paths: &Paths) -> bool {
    vad_exe(paths).is_file() && std::fs::metadata(vad_model(paths)).is_ok_and(|m| m.len() == VAD_SIZE)
}

/// Het tijdelijke bestand dat `subtitles::download_checked` tijdens het downloaden schrijft.
fn part_file(work: &Path, file: &str) -> PathBuf {
    work.join(file).with_extension("bin.part")
}

/// Status van de spraakdetectie; `size` = wat er nog gedownload moet worden (model, plus Sherpa-ONNX als
/// dat er nog niet is).
pub fn vad_status(paths: &Paths) -> subtitles::ModelStatus {
    let part = part_file(&paths.data_dir.join("sherpa-download").join("vad"), VAD_FILE);
    let engine = if engine_installed(paths) { 0 } else { sherpa_build().map_or(0, |b| b.size) };
    subtitles::ModelStatus {
        id: VAD_ID.into(),
        label: VAD_LABEL.into(),
        size: VAD_SIZE + engine,
        installed: vad_installed(paths),
        downloading: std::fs::metadata(part).ok().map(|f| f.len()),
    }
}

/// Silero VAD installeren (installeert zo nodig eerst Sherpa-ONNX).
pub fn install_vad(paths: &Paths) -> Result<(), String> {
    install_engine(paths)?;
    if !vad_exe(paths).is_file() {
        return Err("Het Sherpa-ONNX-pakket op deze computer heeft geen spraakdetectie (sherpa-onnx-vad)".into());
    }
    if vad_installed(paths) {
        return Ok(());
    }
    let work = paths.data_dir.join("sherpa-download").join("vad");
    if part_file(&work, VAD_FILE).exists() {
        return Err("De spraakdetectie wordt al gedownload".into());
    }
    append_log(paths, "gebruiker", "Spraakdetectie Silero VAD downloaden", &format!("{VAD_FILE} ({} kB, MIT)", VAD_SIZE / 1000))?;
    let _ = std::fs::remove_dir_all(&work);
    let file = work.join(VAD_FILE);
    subtitles::download_checked(VAD_URL, &file, VAD_SIZE, VAD_SHA256)?;
    std::fs::create_dir_all(models_root(paths)).map_err(|e| e.to_string())?;
    std::fs::rename(&file, vad_model(paths)).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Spraakdetectie Silero VAD geïnstalleerd", "controlesom klopt (MIT)")
}

/// Uitkomst van de spraakdetectie.
#[derive(Debug, PartialEq)]
pub enum Vad {
    /// Geen spraak gevonden: niet naar een motor sturen.
    NoSpeech,
    /// Alleen de spraakstukken, achter elkaar (16 kHz mono WAV).
    Speech(Vec<u8>),
}

/// Spraakdetectie op een (voorbereide) 16 kHz-opname met sherpa-onnx-vad. `Err` = het programma werkte
/// niet; de kern valt dan terug op de eigen controle (`has_clear_speech`).
pub fn detect_speech(paths: &Paths, wav: &[u8]) -> Result<Vad, String> {
    if !vad_installed(paths) {
        return Err("Spraakdetectie is niet geïnstalleerd".into());
    }
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let input = work.path().join("opname.wav");
    let output = work.path().join("spraak.wav");
    // 0,5 s stilte erachter: zo sluit de detectie ook een woord vlak voor het loslaten netjes af.
    let mut padded = wav_samples_16k(wav)?;
    padded.extend(std::iter::repeat_n(0i16, 8_000));
    std::fs::write(&input, wav_16k(&padded)).map_err(|e| e.to_string())?;
    let mut cmd = crate::proces::stil(vad_exe(paths));
    configure_lib_env(&mut cmd, paths);
    cmd.arg(format!("--silero-vad-model={}", vad_model(paths).display())).args(VAD_ARGS).arg(&input).arg(&output);
    let out = crate::proces::output_binnen(&mut cmd, std::time::Duration::from_secs(15)).map_err(|e| format!("Spraakdetectie: {e}"))?;
    let log = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(format!("Spraakdetectie gaf een fout: {}", log.lines().last().unwrap_or("onbekend").trim()));
    }
    vad_outcome(std::fs::read(&output).ok().as_deref(), &log)
}

/// Uitvoer van sherpa-onnx-vad beoordelen. Volgens de bron (sherpa-onnx v2.0.3, `sherpa-onnx-vad.cc`) schrijft
/// het programma altijd een WAV met alleen de spraakstukken, meldt het elk stuk als "start -- eind" en sluit
/// het af met "Saved to …". "Geen spraak" alleen als dat allemaal klopt en er geen stuk is; een ontbrekend
/// of onverwacht bestand is een fout (de kern valt dan terug op de eigen controle, B362).
pub fn vad_outcome(output: Option<&[u8]>, log: &str) -> Result<Vad, String> {
    let bytes = output.ok_or("Spraakdetectie schreef geen uitvoer")?;
    let samples = wav_samples_16k(bytes)?;
    if !log.lines().any(|l| l.trim_start().starts_with("Saved to")) {
        return Err("Spraakdetectie meldde niet dat ze klaar was".into());
    }
    let pieces = log.lines().filter(|l| l.split(" -- ").count() == 2 && l.split(" -- ").all(|x| x.trim().parse::<f64>().is_ok())).count();
    if samples.is_empty() && pieces > 0 {
        return Err("Spraakdetectie meldde spraak maar schreef geen geluid".into());
    }
    // Geen stuk, of minder dan 0,1 s spraak: niets gezegd.
    if samples.len() < 1_600 {
        return Ok(Vad::NoSpeech);
    }
    // 0,25 s stilte ervoor en erna: de motoren verstaan een woord slechter als het precies op de rand begint.
    let pad = vec![0i16; 4_000];
    Ok(Vad::Speech(wav_16k(&[pad.as_slice(), &samples, &pad].concat())))
}

/// Samples uit een 16 kHz mono WAV (16-bit PCM of 32-bit float), met een eerlijke fout bij iets anders.
pub fn wav_samples_16k(bytes: &[u8]) -> Result<Vec<i16>, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Spraakdetectie gaf geen geldig geluidsbestand".into());
    }
    let (mut pos, mut fmt) = (12usize, None);
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let len = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        let body = &bytes[pos + 8..(pos + 8 + len).min(bytes.len())];
        if id == b"fmt " && body.len() >= 16 {
            let u16_at = |i: usize| u16::from_le_bytes([body[i], body[i + 1]]);
            let rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            fmt = Some((u16_at(0), u16_at(2), rate, u16_at(14)));
        } else if id == b"data" {
            return match fmt {
                Some((1, 1, 16_000, 16)) => Ok(body.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()),
                Some((3, 1, 16_000, 32)) => Ok(body
                    .chunks_exact(4)
                    .map(|c| (f32::from_le_bytes([c[0], c[1], c[2], c[3]]).clamp(-1.0, 1.0) * 32767.0).round() as i16)
                    .collect()),
                _ => Err("Spraakdetectie gaf een onverwacht geluidsformaat".into()),
            };
        }
        pos += 8 + len + (len & 1);
    }
    Err("Spraakdetectie gaf geen geluid terug".into())
}

/// 16 kHz mono 16-bit WAV van samples.
pub fn wav_16k(samples: &[i16]) -> Vec<u8> {
    let data = samples.len() * 2;
    let mut v = Vec::with_capacity(44 + data);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&16_000u32.to_le_bytes());
    v.extend_from_slice(&32_000u32.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data as u32).to_le_bytes());
    for s in samples {
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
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
    let part = part_file(&paths.data_dir.join("sherpa-download").join("parakeet"), PARAKEET_FILE);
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
    if part_file(&work, b.file).exists() {
        return Err("Sherpa-ONNX wordt al gedownload".into());
    }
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
    // Spraakdetectie (0,6 MB) gaat mee met Parakeet (B366); lukt dat niet, dan werkt Parakeet gewoon zonder.
    if let Err(e) = install_vad(paths) {
        append_log(paths, "gebruiker", "Spraakdetectie Silero VAD niet geïnstalleerd", &e)?;
    }
    if parakeet_files_present(paths) {
        return Ok(());
    }
    let result = install_parakeet_model(paths);
    // Tokenbestand voor eigen woorden (1,2 MB, B371) gaat mee; lukt dat niet, dan werkt Parakeet zonder.
    if result.is_ok() {
        if let Err(e) = install_parakeet_words(paths) {
            append_log(paths, "gebruiker", "Tokenbestand Parakeet niet geïnstalleerd", &e)?;
        }
    }
    result
}

fn install_parakeet_model(paths: &Paths) -> Result<(), String> {
    let work = paths.data_dir.join("sherpa-download").join("parakeet");
    if part_file(&work, PARAKEET_FILE).exists() {
        return Err("Parakeet TDT v3 wordt al gedownload".into());
    }
    append_log(paths, "gebruiker", "Spraakmodel Parakeet TDT v3 downloaden", &format!("{PARAKEET_FILE} ({} MB, CC-BY-4.0)", PARAKEET_SIZE / 1_000_000))?;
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

pub(crate) fn configure_lib_env(cmd: &mut std::process::Command, paths: &Paths) {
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
/// `words`: eigen woorden (B371); als het tokenbestand er is, gaan ze als "hotwords" mee.
pub fn transcribe_parakeet(paths: &Paths, wav: &[u8], lang: &str, words: &[String]) -> Result<String, String> {
    transcribe_parakeet_info(paths, wav, lang, words).map(|p| p.text)
}

/// Uitkomst van Parakeet, met welke weg gebruikt is (B373).
#[derive(Debug, PartialEq)]
pub struct ParakeetOut {
    pub text: String,
    /// "sherpa-parakeet-blijvend" (hulpprogramma, model blijft geladen) of "sherpa-parakeet" (los programma).
    pub engine: &'static str,
    /// Leeg, of waarom het blijvend geladen hulpprogramma niet werkte (dan het losse programma).
    pub note: String,
}

/// Zoals `transcribe_parakeet`: eerst het blijvend geladen hulpprogramma (als het meegeleverd is), bij elke fout
/// het losse `sherpa-onnx-offline`.
pub fn transcribe_parakeet_info(paths: &Paths, wav: &[u8], lang: &str, words: &[String]) -> Result<ParakeetOut, String> {
    if lang == "ar" {
        return Err("Parakeet TDT v3 ondersteunt geen Arabisch; kies een Whisper-model voor Arabisch".into());
    }
    if !parakeet_installed(paths) {
        return Err("Download eerst het spraakmodel Parakeet TDT v3 in Voice Studio".into());
    }
    let hotwords = hotword_lines(paths, words).unwrap_or_default();
    let note = match crate::spraak_parakeet::transcribe(paths, wav, &hotwords) {
        None => String::new(),
        Some(Ok(text)) => return Ok(ParakeetOut { text, engine: "sherpa-parakeet-blijvend", note: String::new() }),
        Some(Err(e)) => {
            eprintln!("arnet-parakeet: {e}; terug naar het losse programma");
            format!("blijvend geladen Parakeet mislukte ({e}); los programma gebruikt")
        }
    };
    // Mislukken beide, dan blijft ook de fout van het hulpprogramma in de melding staan.
    let text = transcribe_parakeet_once(paths, wav, &hotwords).map_err(|e| if note.is_empty() { e } else { format!("{e} (eerder: {note})") })?;
    Ok(ParakeetOut { text, engine: "sherpa-parakeet", note })
}

/// Het losse `sherpa-onnx-offline`: laadt het model voor deze ene vraag.
fn transcribe_parakeet_once(paths: &Paths, wav: &[u8], hotwords: &[String]) -> Result<String, String> {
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
    ]);
    // B371: eigen woorden als hotwords (contextgewicht in "modified beam search"); alleen woorden die
    // volledig uit tokens van het model bestaan.
    if !hotwords.is_empty() {
        let file = work.path().join("hotwords.txt");
        std::fs::write(&file, hotwords.join("\n") + "\n").map_err(|e| e.to_string())?;
        cmd.args(HOTWORD_ARGS).arg(format!("--hotwords-file={}", file.display()));
    }
    cmd.arg(&input);
    // Tijdgrens: een vastgelopen Parakeet mag ARIA niet eeuwig laten wachten (2 minuten opname ≈ ruim binnen 2 min).
    let out = crate::proces::output_binnen(&mut cmd, std::time::Duration::from_secs(120)).map_err(|e| format!("Parakeet: {e}"))?;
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
        assert!(transcribe_parakeet(&p, b"wav", "ar", &[]).unwrap_err().contains("Arabisch"));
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

    /// Nagebootste Sherpa-ONNX (B366). `sherpa-onnx-vad` gedraagt zich zoals de echte (bron v2.0.3): "stil" =
    /// lege WAV + "Saved to"; "spraak" = een stuk + "Saved to"; "geen-bestand" = klaar zonder uitvoer;
    /// "zonder-melding" = lege WAV zonder "Saved to"; "kapot" = fout. `sherpa-onnx-offline` (Parakeet)
    /// antwoordt met `motor`, of met de grootte van wat hij kreeg.
    #[cfg(unix)]
    fn fake_sherpa(vad: &str, with_model: bool, motor: Option<&str>) -> (tempfile::TempDir, Paths) {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let bin = sherpa_bin_dir(&p);
        std::fs::create_dir_all(&bin).unwrap();
        let script = |name: &str, body: &str| {
            let f = bin.join(name);
            std::fs::write(&f, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        // Een halve seconde "spraak", en een lege WAV, als uitvoer van de spraakdetectie.
        let bron = d.path().join("spraak-bron.wav");
        std::fs::write(&bron, wav_16k(&vec![3_000i16; 8_000])).unwrap();
        let leeg = d.path().join("leeg.wav");
        std::fs::write(&leeg, wav_16k(&[])).unwrap();
        let marker = d.path().join("motor-gestart");
        let out = "for a; do out=$a; done";
        let vad_body = match vad {
            "stil" => format!("{out}; cp '{}' \"$out\"; echo \"Saved to $out\" >&2", leeg.display()),
            "spraak" => format!("{out}; cp '{}' \"$out\"; echo '0.500 -- 1.000' >&2; echo \"Saved to $out\" >&2", bron.display()),
            "geen-bestand" => "exit 0".to_string(),
            "zonder-melding" => format!("{out}; cp '{}' \"$out\"", leeg.display()),
            _ => "echo 'kapot model' >&2; exit 1".to_string(),
        };
        script("sherpa-onnx-vad", &vad_body);
        let answer = match motor {
            Some("!kapot") => "echo 'kapot programma' >&2; exit 1".to_string(),
            Some(t) => format!("echo '{{\"text\": \"{t}\"}}'"),
            None => "for a; do f=$a; done; n=$(wc -c < \"$f\" | tr -d ' '); echo \"{\\\"text\\\": \\\"grootte $n\\\"}\"".to_string(),
        };
        let args = d.path().join("motor-args.txt");
        script("sherpa-onnx-offline", &format!("touch '{}'; echo \"$@\" > '{}'; for a; do case $a in --hotwords-file=*) cp \"${{a#--hotwords-file=}}\" '{}';; esac; done; {answer}", marker.display(), args.display(), d.path().join("hotwords-kopie.txt").display()));
        script("sherpa-onnx-offline-tts", "exit 0");
        let dir = parakeet_dir(&p);
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        if with_model {
            std::fs::write(vad_model(&p), vec![0u8; VAD_SIZE as usize]).unwrap();
        }
        (d, p)
    }

    /// Twee seconden luide toon: komt door de eigen stiltecontrole.
    #[cfg(unix)]
    fn loud_recording() -> Vec<u8> {
        wav_16k(&(0..32_000).map(|i| ((i as f32 / 16_000.0 * 220.0 * std::f32::consts::TAU).sin() * 12_000.0) as i16).collect::<Vec<_>>())
    }

    #[cfg(unix)]
    #[test]
    fn spraakdetectie_zonder_spraak_roept_geen_motor_aan() {
        let (d, p) = fake_sherpa("stil", true, None);
        assert!(vad_installed(&p));
        let s = crate::store::Settings::default();
        let err = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap_err();
        assert!(err.contains("niets verstaan"), "{err}");
        assert!(!d.path().join("motor-gestart").exists(), "de motor mag niet starten zonder spraak");
    }

    #[cfg(unix)]
    #[test]
    fn spraakdetectie_met_spraak_start_de_motor() {
        let (_d, p) = fake_sherpa("spraak", true, None);
        let s = crate::store::Settings::default();
        let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert_eq!(tr.vad, "silero");
        if crate::spraak::VAD_SEND_PIECES {
            // 0,5 s spraak + 2 × 0,25 s stilte = 1 s = 32 000 bytes + 44 bytes kop.
            assert_eq!(tr.text, "grootte 32044");
        } else {
            // Gemeten beter: de hele opname (2 s) gaat naar de motor; de detectie is alleen de poort.
            assert_eq!(tr.text, "grootte 64044");
        }
    }

    #[cfg(unix)]
    #[test]
    fn spraakstukken_krijgen_een_rand_van_stilte() {
        let (_d, p) = fake_sherpa("spraak", true, None);
        let crate::spraak_sherpa::Vad::Speech(only) = detect_speech(&p, &loud_recording()).unwrap() else { panic!("spraak verwacht") };
        assert_eq!(only.len(), 32_044);
        let samples = wav_samples_16k(&only).unwrap();
        assert!(samples[..4_000].iter().all(|&s| s == 0) && samples[12_000..].iter().all(|&s| s == 0));
        assert!(samples[4_000..12_000].iter().all(|&s| s == 3_000));
    }

    #[cfg(unix)]
    #[test]
    fn zonder_model_of_bij_twijfel_de_hele_opname_en_eerlijk_gemeld() {
        let s = crate::store::Settings::default();
        let (_d, p) = fake_sherpa("spraak", false, None);
        assert!(!vad_installed(&p));
        let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert_eq!((tr.vad.as_str(), tr.text.as_str()), ("", "grootte 64044"));
        // Fout, klaar zonder bestand, of een lege WAV zonder "Saved to": nooit "geen spraak", maar terugval.
        for (mode, why) in [("kapot", "kapot model"), ("geen-bestand", "geen uitvoer"), ("zonder-melding", "niet dat ze klaar was")] {
            let (_d, p) = fake_sherpa(mode, true, None);
            let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
            assert!(tr.vad.starts_with("mislukt: ") && tr.vad.contains(why), "{mode}: {}", tr.vad);
            assert_eq!(tr.text, "grootte 64044", "{mode}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn kort_opvulwoord_bij_gelijkmatige_ruis_blijft_weg_ook_met_spraakdetectie() {
        // De detectie zegt "spraak" (bijv. achtergrondgepraat), de motor zegt "Ja.", maar de opname is gelijkmatige
        // ruis: de eigen controle (B362) houdt het tegen.
        let (_d, p) = fake_sherpa("spraak", true, Some("Ja."));
        let mut seed: u32 = 366;
        let hum: Vec<i16> = (0..32_000)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                ((seed >> 16) as i32 - 32_768).clamp(-3_000, 3_000) as i16
            })
            .collect();
        let s = crate::store::Settings::default();
        let err = crate::spraak::transcribe_auto(&p, &s, &wav_16k(&hum), "nl").unwrap_err();
        assert!(err.contains("niets verstaan"), "{err}");
        // Met echte spraak (een duidelijk luider stuk) komt hetzelfde "Ja." wel door.
        let mut spoken = vec![50i16; 32_000];
        for (i, x) in spoken.iter_mut().enumerate().skip(12_000).take(4_000) {
            *x = ((i as f32 / 16_000.0 * 150.0 * std::f32::consts::TAU).sin() * 9_000.0) as i16;
        }
        assert_eq!(crate::spraak::transcribe_auto(&p, &s, &wav_16k(&spoken), "nl").unwrap().text, "Ja.");
    }

    /// Klein nep-tokenbestand met precies de grootte van het echte (de controle kijkt naar de grootte).
    #[cfg(unix)]
    fn fake_tokenizer(p: &Paths) {
        let json = r#"{"model": {"type": "BPE", "merges": [["▁", "L"], ["u", "m"], ["o", "r"], ["or", "a"], ["▁L", "um"], ["▁", "l"], ["a", "m"], ["am", "p"], ["▁l", "amp"]]}}"#;
        let mut bytes = json.as_bytes().to_vec();
        bytes.resize(TOKENIZER_SIZE as usize, b' ');
        std::fs::write(tokenizer_path(p), bytes).unwrap();
        std::fs::write(parakeet_dir(p).join("tokens.txt"), "<unk> 0\n▁Lum 1\nora 2\n▁lamp 3\n▁L 4\n").unwrap();
        // Het nepbestand heeft niet de echte SHA-256: als gecontroleerd onthouden (alleen in deze test).
        let path = tokenizer_path(p);
        assert!(!file_matches(&path, TOKENIZER_SIZE, TOKENIZER_SHA256), "verkeerde inhoud telt niet");
        let meta = std::fs::metadata(&path).unwrap();
        let mut c = CHECKED.lock().unwrap();
        c.retain(|(k, _)| k.0 != path);
        c.push(((path, meta.len(), meta.modified().ok()), true));
    }

    #[cfg(unix)]
    #[test]
    fn eigen_woorden_gaan_als_hotwords_naar_parakeet() {
        let (d, p) = fake_sherpa("spraak", true, Some("Hoeveel Lumora lampen?"));
        let s = crate::store::Settings::default();
        crate::spraakwoorden::add(&p, "Lumora lamp").unwrap();
        crate::spraakwoorden::add(&p, "Qxz woord").unwrap(); // niet in tokens om te zetten: overgeslagen
        // Zonder tokenbestand: gewone herkenning, geen hotwords.
        crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert!(!std::fs::read_to_string(d.path().join("motor-args.txt")).unwrap().contains("--hotwords-file"));
        fake_tokenizer(&p);
        assert!(parakeet_words_ready(&p));
        let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert_eq!(tr.text, "Hoeveel Lumora lampen?");
        let args = std::fs::read_to_string(d.path().join("motor-args.txt")).unwrap();
        assert!(args.contains("--decoding-method=modified_beam_search") && args.contains("--hotwords-score=1.5"), "{args}");
        assert_eq!(std::fs::read_to_string(d.path().join("hotwords-kopie.txt")).unwrap(), "▁Lum ora ▁lamp\n");
    }

    /// Nagebootst hulpprogramma arnet-parakeet (B373) naast de nagebootste Sherpa-ONNX.
    #[cfg(unix)]
    fn fake_helper(p: &Paths, works: bool) {
        use std::os::unix::fs::PermissionsExt;
        let lib = sherpa_lib_dir(p);
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join(crate::spraak_parakeet::c_api_name()), "x").unwrap();
        let bin = sherpa_bin_dir(p).join("arnet-parakeet");
        let body = if works {
            "echo KLAAR\nwhile IFS= read -r l; do p=$(printf '%s' \"$l\" | cut -f2); printf 'TEKST\\tblijvend %s\\n' $(wc -c < \"$p\" | tr -d ' '); done"
        } else {
            "echo KLAAR\nwhile IFS= read -r l; do printf 'FOUT\\tgeheugen vol\\n'; done"
        };
        std::fs::write(&bin, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn parakeet_blijvend_geladen_en_terugval_op_het_losse_programma() {
        let s = crate::store::Settings::default();
        // Hulpprogramma werkt: de opname gaat als rauwe samples (2 s = 64 000 bytes) naar het blijvende programma.
        let (_d, p) = fake_sherpa("spraak", true, None);
        fake_helper(&p, true);
        let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert_eq!((tr.text.as_str(), tr.engine.as_str(), tr.fallback.as_str()), ("blijvend 64000", "sherpa-parakeet-blijvend", ""));
        // Hulpprogramma faalt: het losse programma neemt het over, en dat staat eerlijk in de diagnose.
        let (_d2, p2) = fake_sherpa("spraak", true, None);
        fake_helper(&p2, false);
        let tr = crate::spraak::transcribe_auto(&p2, &s, &loud_recording(), "nl").unwrap();
        assert_eq!((tr.text.as_str(), tr.engine.as_str()), ("grootte 64044", "sherpa-parakeet"));
        assert!(tr.fallback.contains("blijvend geladen Parakeet mislukte (geheugen vol)"), "{}", tr.fallback);
        // Mislukken beide: de fout van het hulpprogramma staat nog in de melding.
        let (_d4, p4) = fake_sherpa("spraak", true, Some("!kapot"));
        fake_helper(&p4, false);
        let err = crate::spraak::transcribe_auto(&p4, &s, &loud_recording(), "nl").unwrap_err();
        assert!(err.contains("kapot programma") && err.contains("geheugen vol"), "{err}");
        // Zonder hulpprogramma: gewoon het losse programma, zonder melding.
        let (_d3, p3) = fake_sherpa("spraak", true, None);
        let tr = crate::spraak::transcribe_auto(&p3, &s, &loud_recording(), "nl").unwrap();
        assert_eq!((tr.engine.as_str(), tr.fallback.as_str()), ("sherpa-parakeet", ""));
        crate::spraak_parakeet::HELPER.stop();
    }

    /// B388: online herkenning (OpenAI, nagebootste server) eind-tot-eind: gebruikt als het lukt, en bij elke
    /// fout eerlijk terug naar de lokale motor (hier de nagebootste Parakeet), met melding en logboekregel.
    #[cfg(unix)]
    #[test]
    fn online_herkenning_met_eerlijke_terugval_naar_lokaal() {
        use crate::youtube::tests::server;
        let nep = || Ok(Some("sk-test-nep-sleutel".to_string()));
        let aan = crate::store::Settings { voice_stt_online: true, ..crate::store::Settings::default() };
        let log = |p: &Paths| crate::store::read_log(p, 10).unwrap().into_iter().filter(|e| e.action == "Spraakherkenning online (OpenAI)").collect::<Vec<_>>();

        // Lukt: tekst van OpenAI, de lokale motor start niet, één logboekregel zonder de tekst. Opname van 4 s:
        // dan krijgt ook Whisper de hint met eigen woorden (B371), en online dus ook.
        let (d, p) = fake_sherpa("spraak", true, None);
        crate::spraakwoorden::add(&p, "Lumora lamp").unwrap();
        let (url, seen) = server(vec![("200 OK", vec![], r#"{"text":"Hoeveel Lumora lampen?"}"#.into())]);
        let tr = crate::spraak::transcribe_auto_at(&p, &aan, &url, &nep, &long_recording(), "nl", false).unwrap();
        assert_eq!((tr.text.as_str(), tr.engine.as_str(), tr.model.as_str(), tr.online.as_str(), tr.fallback.as_str()), ("Hoeveel Lumora lampen?", "openai", "gpt-4o-mini-transcribe", "openai", ""));
        assert!(!d.path().join("motor-gestart").exists(), "lokaal niet nodig");
        let body = seen.lock().unwrap()[0].2.clone();
        assert!(body.contains("name=\"language\"\r\n\r\nnl") && body.contains("name=\"prompt\"\r\n\r\nWoorden: Lumora lamp."), "taal en eigen woorden als hint");
        let l = log(&p);
        assert_eq!(l.len(), 1);
        assert!(l[0].detail.starts_with("gelukt") && !l[0].detail.contains("Hoeveel"), "{}", l[0].detail);
        assert!(crate::spraak_online::usage(&p).seconds > 3.9, "4 s opname geteld");

        // Hint uit (Voice Studio → Eigen woorden) of een korte opname: geen prompt, net als bij Whisper.
        crate::spraakwoorden::set_options(&p, false, true).unwrap();
        let (url, seen) = server(vec![("200 OK", vec![], r#"{"text":"Hoeveel lampen?"}"#.into())]);
        crate::spraak::transcribe_auto_at(&p, &aan, &url, &nep, &long_recording(), "nl", false).unwrap();
        assert!(!seen.lock().unwrap()[0].2.contains("name=\"prompt\""), "hint uit = geen prompt");
        crate::spraakwoorden::set_options(&p, true, true).unwrap();
        let (url, seen) = server(vec![("200 OK", vec![], r#"{"text":"Hoeveel lampen nog?"}"#.into())]);
        crate::spraak::transcribe_auto_at(&p, &aan, &url, &nep, &loud_recording(), "nl", false).unwrap();
        assert!(!seen.lock().unwrap()[0].2.contains("name=\"prompt\""), "korte opname = geen prompt");

        // Alleen lokaal (Hey ARIA, meeschrijfstukken): niets naar de server, sleutel niet gelezen, geen regel.
        let before = log(&p).len();
        let (url, seen) = server(vec![]);
        let tr = crate::spraak::transcribe_auto_at(&p, &aan, &url, &|| panic!("sleutel gelezen bij alleen lokaal"), &loud_recording(), "nl", true).unwrap();
        assert_eq!((tr.engine.as_str(), tr.online.as_str()), ("sherpa-parakeet", ""));
        assert!(seen.lock().unwrap().is_empty());
        assert_eq!(log(&p).len(), before);

        // Sleutel geweigerd (401) of geen tegoed (429): lokaal, eerlijk gemeld; daarna 10 min pauze zonder aanvragen.
        for (code, why) in [("401 Unauthorized", "weigert de sleutel"), ("429 Too Many Requests", "geen tegoed")] {
            let (d, p) = fake_sherpa("spraak", true, None);
            let (url, seen) = server(vec![(code, vec![], "{}".into())]);
            let tr = crate::spraak::transcribe_auto_at(&p, &aan, &url, &nep, &loud_recording(), "nl", false).unwrap();
            assert_eq!((tr.text.as_str(), tr.engine.as_str()), ("grootte 64044", "sherpa-parakeet"), "{code}");
            assert!(tr.online.starts_with("mislukt: ") && tr.online.contains(why) && tr.online.contains("10 minuten"), "{code}: {}", tr.online);
            assert!(tr.fallback.contains("online herkenning (OpenAI) mislukte") && tr.fallback.contains("Parakeet TDT v3 gebruikt"), "{}", tr.fallback);
            assert!(d.path().join("motor-gestart").exists());
            assert!(log(&p)[0].detail.starts_with("mislukt") && log(&p)[0].detail.contains(why));
            let tr = crate::spraak::transcribe_auto_at(&p, &aan, &url, &nep, &loud_recording(), "nl", false).unwrap();
            assert!(tr.online.contains("gepauzeerd") && tr.engine == "sherpa-parakeet", "{}", tr.online);
            assert_eq!((seen.lock().unwrap().len(), log(&p).len()), (1, 1), "één aanvraag en één regel per pauze");
        }

        // Geen internet: ook lokaal. Geen sleutel: er wordt niets verstuurd.
        let (_d, p) = fake_sherpa("spraak", true, None);
        let tr = crate::spraak::transcribe_auto_at(&p, &aan, "http://127.0.0.1:9", &nep, &loud_recording(), "nl", false).unwrap();
        assert!(tr.online.contains("niet bereikbaar") && tr.engine == "sherpa-parakeet", "{}", tr.online);
        let (url, seen) = server(vec![]);
        let tr = crate::spraak::transcribe_auto_at(&p, &aan, &url, &|| Ok(None), &loud_recording(), "nl", false).unwrap();
        assert!(tr.online.contains("geen OpenAI-sleutel") && tr.engine == "sherpa-parakeet", "{}", tr.online);
        assert!(seen.lock().unwrap().is_empty(), "zonder sleutel geen aanvraag");

        // "Alleen gratis AI op deze computer": lokaal, sleutel niet gelezen, geen aanvraag en geen "mislukt"-regel.
        let (_d, p) = fake_sherpa("spraak", true, None);
        let (url, seen) = server(vec![]);
        let gratis = crate::store::Settings { ai_local_only: true, ..aan.clone() };
        let tr = crate::spraak::transcribe_auto_at(&p, &gratis, &url, &|| panic!("sleutel gelezen bij alleen gratis AI"), &loud_recording(), "nl", false).unwrap();
        assert!(tr.online.contains("alleen gratis AI") && tr.engine == "sherpa-parakeet" && tr.fallback.contains("alleen gratis AI"), "{}", tr.online);
        assert!(seen.lock().unwrap().is_empty() && log(&p).is_empty());

        // Maandgrens bereikt: lokaal, eerlijk gemeld, niets verstuurd.
        let (_d, p) = fake_sherpa("spraak", true, None);
        let (url, seen) = server(vec![]);
        let nul = crate::store::Settings { voice_stt_online_max_min: 0, ..aan.clone() };
        let tr = crate::spraak::transcribe_auto_at(&p, &nul, &url, &nep, &loud_recording(), "nl", false).unwrap();
        assert!(tr.online.contains("maandgrens online herkenning bereikt") && tr.engine == "sherpa-parakeet", "{}", tr.online);
        assert!(seen.lock().unwrap().is_empty());

        // Stilte: de spraakdetectie houdt het tegen, er gaat niets naar OpenAI (kost niets).
        let (_d, p) = fake_sherpa("stil", true, None);
        let asked = std::cell::Cell::new(false);
        let err = crate::spraak::transcribe_auto_at(&p, &aan, "http://127.0.0.1:9", &|| { asked.set(true); Ok(None) }, &loud_recording(), "nl", false).unwrap_err();
        assert!(err.contains("niets verstaan") && !asked.get(), "{err}");

        // Uit (standaard): de sleutel wordt niet eens gelezen.
        let (_d, p) = fake_sherpa("spraak", true, None);
        let tr = crate::spraak::transcribe_auto_at(&p, &crate::store::Settings::default(), "http://127.0.0.1:9", &|| panic!("sleutel gelezen terwijl online uit staat"), &loud_recording(), "nl", false).unwrap();
        assert_eq!((tr.online.as_str(), tr.engine.as_str()), ("", "sherpa-parakeet"));
        assert!(log(&p).is_empty());
    }

    /// Vier seconden luide toon (lang genoeg voor de hint met eigen woorden).
    #[cfg(unix)]
    fn long_recording() -> Vec<u8> {
        wav_16k(&(0..64_000).map(|i| ((i as f32 / 16_000.0 * 220.0 * std::f32::consts::TAU).sin() * 12_000.0) as i16).collect::<Vec<_>>())
    }

    #[cfg(unix)]
    #[test]
    fn verkeerd_verstane_naam_wordt_eind_tot_eind_verbeterd() {
        // Parakeet (nagebootst) hoort "loe mora lampen"; met "Lumora lamp" in de lijst wordt het "Lumora lampen",
        // en de oorspronkelijke tekst staat erbij voor de stemdiagnose.
        let (_d, p) = fake_sherpa("spraak", true, Some("Hoeveel loe mora lampen hebben we?"));
        let s = crate::store::Settings::default();
        let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert_eq!((tr.text.as_str(), tr.corrected_from.as_str()), ("Hoeveel loe mora lampen hebben we?", ""), "zonder lijst niets veranderd");
        crate::spraakwoorden::add(&p, "Lumora lamp").unwrap();
        let tr = crate::spraak::transcribe_auto(&p, &s, &loud_recording(), "nl").unwrap();
        assert_eq!(tr.text, "Hoeveel Lumora lampen hebben we?");
        assert_eq!(tr.corrected_from, "Hoeveel loe mora lampen hebben we?");
    }

    #[test]
    fn uitvoer_van_de_detectie_wordt_streng_beoordeeld() {
        let leeg = wav_16k(&[]);
        assert_eq!(vad_outcome(Some(&leeg), "Saved to x.wav").unwrap(), Vad::NoSpeech);
        assert!(vad_outcome(None, "Saved to x.wav").is_err());
        assert!(vad_outcome(Some(&leeg), "").is_err());
        assert!(vad_outcome(Some(&leeg), "0.100 -- 0.900\nSaved to x.wav").is_err());
        assert!(vad_outcome(Some(b"rommel"), "Saved to x.wav").is_err());
        let kort = wav_16k(&[100; 800]);
        assert_eq!(vad_outcome(Some(&kort), "0.1 -- 0.15\nSaved to x.wav").unwrap(), Vad::NoSpeech);
        let echt = wav_16k(&[100; 8_000]);
        assert!(matches!(vad_outcome(Some(&echt), "0.000 -- 0.500\nSaved to x.wav").unwrap(), Vad::Speech(_)));
    }

    #[test]
    fn deelbestand_heet_zoals_bij_het_downloaden() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(part_file(d.path(), VAD_FILE), d.path().join("silero_vad.bin.part"));
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        // Sherpa-ONNX nog niet geïnstalleerd: de grootte telt het pakket mee (waar het bestaat).
        assert_eq!(vad_status(&p).size, VAD_SIZE + sherpa_build().map_or(0, |b| b.size));
    }

    #[test]
    fn wav_van_de_spraakdetectie_wordt_gelezen_of_eerlijk_geweigerd() {
        let w = wav_16k(&[1, -2, 3]);
        assert_eq!(wav_samples_16k(&w).unwrap(), vec![1, -2, 3]);
        // 32-bit float (zoals sommige versies schrijven) wordt omgezet.
        let mut f = w[..44].to_vec();
        f[20] = 3;
        f[34] = 32;
        f[40..44].copy_from_slice(&8u32.to_le_bytes());
        f.extend_from_slice(&0.5f32.to_le_bytes());
        f.extend_from_slice(&(-1.0f32).to_le_bytes());
        assert_eq!(wav_samples_16k(&f).unwrap(), vec![16_384, -32_767]);
        // 8 kHz: onverwacht formaat, geen stille aanname.
        let mut slow = w.clone();
        slow[24..28].copy_from_slice(&8_000u32.to_le_bytes());
        assert!(wav_samples_16k(&slow).unwrap_err().contains("onverwacht"));
        assert!(wav_samples_16k(b"geen wav").is_err());
        assert_eq!(VAD_SHA256.len(), 64);
        assert!(VAD_ARGS.iter().any(|a| a.starts_with("--silero-vad-min-speech-duration=")));
    }
}
