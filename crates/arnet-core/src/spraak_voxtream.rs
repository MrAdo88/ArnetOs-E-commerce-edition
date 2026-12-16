//! VoXtream3 (B530): een extra lokale stem, naast Piper en Supertonic 3.
//!
//! - **Wat:** VoXtream3 van Torgashov, Henter en Skantze (KTH), een meertalig stemmodel (80 talen) dat
//!   spreekt met de stem van een kort voorbeeld. Code MIT; **de modelgewichten zijn CC BY-NC 4.0: alleen
//!   niet-commercieel gebruik**. Dat staat bij de stem, in het logboek en bij het downloaden.
//! - **Hoe:** VoXtream3 bestaat alleen als Python-pakket. ARNET maakt na een klik van de gebruiker een
//!   eigen Python-omgeving in de eigen datamap (`voxtream/venv`) met vaste versies, haalt de twee
//!   Nederlandse stemvoorbeelden (FLEURS, CC BY 4.0) op met controlesom en spreekt één proefzin uit;
//!   pas als dat lukt geldt de stem als geïnstalleerd. Zonder Python 3.10–3.13 op de computer zegt
//!   ARNET dat eerlijk en installeert het niets.
//! - **Draaien:** zonder videokaart rekent VoXtream3 via llama.cpp op de processor. Een blijvend proces
//!   laadt het model één keer (zoals de blijvende Piper) en stopt na 10 minuten zonder gebruik.
//! - Uitspraak: VoXtream3 gebruikt de espeak-ng-bibliotheek die in het pakket `espeakng-loader` zit;
//!   er hoeft niets los op de computer geïnstalleerd te worden.
//! - Alles blijft op deze computer: de modelbestanden komen in `voxtream/hf` en `voxtream/torch`, het geluid in een
//!   tijdelijke map. Verwijderen haalt de hele map weg.

use crate::assistent::{detect_lang, Lang};
use crate::spraak::VoiceInfo;
use crate::store::{append_log, Paths};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::Receiver;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const VOXTREAM_VERSION: &str = "0.3.0";
pub const LICENSE: &str = "CC BY-NC 4.0 (alleen niet-commercieel)";
/// Ongeveer wat de installatie op schijf inneemt: Python-pakketten (PyTorch voor de processor e.a.) en
/// het model. Gemeten na een echte installatie op 16-12-2026: 5,6 GB (B540; eerst stond hier 3 GB).
pub const INSTALL_SIZE: u64 = 6_000_000_000;
/// Vaste versies, zodat een nieuwe uitgave niets onverwacht verandert.
const TORCH: [&str; 2] = ["torch==2.8.0", "torchaudio==2.8.0"];
const TORCH_INDEX: &str = "https://download.pytorch.org/whl/cpu";
/// De kant-en-klare versie 0.3.18 gebruikt op de processor alleen AVX2. 0.3.30 en 0.3.38 gebruiken ook
/// AVX-512 en stoppen op laptops zonder AVX-512 meteen (Windows-fout 0xc000001d, gemeten op een
/// Intel i7-10510U, 15-12-2026).
const LLAMA: &str = "llama-cpp-python==0.3.18";
const LLAMA_INDEX: &str = "https://abetlen.github.io/llama-cpp-python/whl/cpu";
/// Vaste versie van de stemvoorbeelden (herimor/voxtream3-prompts, CC BY 4.0, uit FLEURS).
const PROMPT_BASE: &str = "https://huggingface.co/datasets/herimor/voxtream3-prompts/resolve/4a5ec4e45db13c1f0c27c9b406fbe7f96dcc82e4";
const WORKER_SCRIPT: &str = include_str!("voxtream_worker.py");

pub struct VoxVoice {
    pub id: &'static str,
    pub label: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

pub const VOICES: [VoxVoice; 2] = [
    VoxVoice { id: "voxtream3-nl-vrouw", label: "VoXtream3 · Nederlands, vrouw (80 talen, niet-commercieel)", file: "nl/female.flac", size: 354_564, sha256: "906b9c6dde2624f153b27c3cd8326efeaf9131b46ea56e577847f4d0f7076f2e" },
    VoxVoice { id: "voxtream3-nl-man", label: "VoXtream3 · Nederlands, man (80 talen, niet-commercieel)", file: "nl/male.flac", size: 262_028, sha256: "4374f1a9e3932be5c8f488316542f4bd44e6e083938f67e345171f28c05d93d6" },
];

pub fn voice(id: &str) -> Option<&'static VoxVoice> {
    VOICES.iter().find(|v| v.id == id)
}

/// Alleen waar de Python-pakketten voor de processor bestaan en getest zijn (Windows en Linux, x86-64).
pub fn available() -> bool {
    cfg!(all(target_arch = "x86_64", any(target_os = "windows", target_os = "linux")))
}

pub fn root(paths: &Paths) -> PathBuf {
    paths.data_dir.join("voxtream")
}
fn venv_python(paths: &Paths) -> PathBuf {
    let venv = root(paths).join("venv");
    if cfg!(windows) {
        venv.join("Scripts").join("python.exe")
    } else {
        venv.join("bin").join("python")
    }
}
fn prompt_path(paths: &Paths, v: &VoxVoice) -> PathBuf {
    root(paths).join("stemmen").join(format!("{}.flac", v.id))
}
fn script_path(paths: &Paths) -> PathBuf {
    root(paths).join("arnet_voxtream.py")
}
fn marker(paths: &Paths) -> PathBuf {
    root(paths).join("geinstalleerd.json")
}

pub fn installed(paths: &Paths) -> bool {
    available()
        && venv_python(paths).is_file()
        && marker(paths).is_file()
        && script_path(paths).is_file()
        && VOICES.iter().all(|v| std::fs::metadata(prompt_path(paths, v)).is_ok_and(|m| m.len() == v.size))
}

pub fn voice_infos(paths: &Paths) -> Vec<VoiceInfo> {
    if !available() {
        return Vec::new();
    }
    let ok = installed(paths);
    VOICES
        .iter()
        .map(|v| VoiceInfo { id: v.id.into(), label: v.label.into(), lang: "multi".into(), size: INSTALL_SIZE, license: LICENSE.into(), installed: ok })
        .collect()
}

/// Python-versie als 310, 311, … uit de uitvoer van `print(major*100+minor)`.
pub fn parse_version(out: &str) -> Option<u32> {
    out.lines().rev().find_map(|l| l.trim().parse::<u32>().ok())
}

/// Bruikbare Python: 3.10 tot en met 3.13 (daar zijn alle pakketten voor).
pub fn usable_version(v: u32) -> bool {
    (310..=313).contains(&v)
}

/// Zoekt Python op deze computer: eerst de Windows-starter `py` met vaste versies, dan `python`.
fn find_python() -> Result<(PathBuf, Vec<String>), String> {
    let candidates: Vec<(&str, Vec<&str>)> = if cfg!(windows) {
        vec![("py", vec!["-3.12"]), ("py", vec!["-3.11"]), ("py", vec!["-3.13"]), ("py", vec!["-3.10"]), ("python", vec![])]
    } else {
        vec![("python3.12", vec![]), ("python3.11", vec![]), ("python3", vec![]), ("python", vec![])]
    };
    for (exe, args) in candidates {
        let mut cmd = crate::proces::stil(exe);
        cmd.args(&args).args(["-c", "import sys;print(sys.version_info[0]*100+sys.version_info[1])"]).stdin(Stdio::null());
        let Ok(out) = crate::proces::output_binnen(&mut cmd, Duration::from_secs(20)) else { continue };
        if !out.status.success() {
            continue;
        }
        if parse_version(&String::from_utf8_lossy(&out.stdout)).is_some_and(usable_version) {
            return Ok((PathBuf::from(exe), args.into_iter().map(String::from).collect()));
        }
    }
    Err("Voor VoXtream3 is Python 3.10 tot en met 3.13 nodig, en dat staat niet op deze computer. Installeer Python 3.12 (bijvoorbeeld via python.org of 'winget install Python.Python.3.12') en probeer het daarna opnieuw".into())
}

/// Voortgang zichtbaar in de downloadbalk: stap `n` van 6.
fn stage(n: u64, what: &str) {
    crate::subtitles::set_progress("VoXtream3", Some((n, 6)));
    eprintln!("VoXtream3 installeren: stap {n} van 6 ({what})");
}

fn run(cmd: &mut Command, limit: Duration, what: &str) -> Result<(), String> {
    cmd.stdin(Stdio::null());
    let out = crate::proces::output_binnen(cmd, limit).map_err(|e| format!("{what} lukte niet: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("onbekende fout").trim().to_string();
    Err(format!("{what} lukte niet: {}", last.chars().take(300).collect::<String>()))
}

fn pip(paths: &Paths, args: &[&str], limit: Duration, what: &str) -> Result<(), String> {
    let mut cmd = crate::proces::stil(venv_python(paths));
    cmd.args(["-m", "pip", "install", "--disable-pip-version-check", "--no-input"]).args(args).env("PIP_NO_CACHE_DIR", "0");
    run(&mut cmd, limit, what)
}

fn worker_env(cmd: &mut Command, paths: &Paths) {
    let r = root(paths);
    cmd.env("HF_HOME", r.join("hf"))
        .env("TORCH_HOME", r.join("torch"))
        .env("HF_HUB_DISABLE_TELEMETRY", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .env("ARNET_VOXTREAM_THREADS", crate::spraak::stt_threads().to_string())
        .current_dir(&r);
}

static INSTALLING: Mutex<()> = Mutex::new(());

/// Installeren (na een klik van de gebruiker). Lang werk: Python-pakketten en het model samen zo'n 6 GB.
pub fn install(paths: &Paths) -> Result<(), String> {
    if !available() {
        return Err("VoXtream3 kan op deze computer niet draaien (alleen Windows en Linux, 64-bit)".into());
    }
    let Ok(_guard) = INSTALLING.try_lock() else {
        return Err("VoXtream3 wordt al geïnstalleerd".into());
    };
    if installed(paths) {
        return Ok(());
    }
    let result = install_inner(paths);
    crate::subtitles::set_progress("VoXtream3", None);
    match &result {
        Ok(()) => append_log(paths, "gebruiker", "Stemmodel VoXtream3 geïnstalleerd", &format!("versie {VOXTREAM_VERSION}, proefzin gelukt; licentie {LICENSE}"))?,
        Err(e) => append_log(paths, "gebruiker", "Stemmodel VoXtream3 niet geïnstalleerd", e)?,
    }
    result
}

fn install_inner(paths: &Paths) -> Result<(), String> {
    append_log(paths, "gebruiker", "Stemmodel VoXtream3 installeren", &format!("Python-omgeving met voxtream {VOXTREAM_VERSION}, ongeveer {} GB; licentie {LICENSE}", INSTALL_SIZE / 1_000_000_000))?;
    let r = root(paths);
    std::fs::create_dir_all(&r).map_err(|e| format!("Map maken lukte niet: {e}"))?;
    let _ = std::fs::remove_file(marker(paths));
    std::fs::write(script_path(paths), WORKER_SCRIPT).map_err(|e| e.to_string())?;

    stage(1, "Python-omgeving");
    if !venv_python(paths).is_file() {
        let (exe, args) = find_python()?;
        let mut cmd = crate::proces::stil(exe);
        cmd.args(&args).args(["-m", "venv"]).arg(r.join("venv"));
        run(&mut cmd, Duration::from_secs(300), "De Python-omgeving maken")?;
    }
    pip(paths, &["--upgrade", "pip"], Duration::from_secs(600), "pip bijwerken")?;

    stage(2, "PyTorch voor de processor");
    let mut torch: Vec<&str> = TORCH.to_vec();
    torch.extend(["--index-url", TORCH_INDEX]);
    pip(paths, &torch, Duration::from_secs(60 * 60), "PyTorch installeren")?;

    stage(3, "llama.cpp");
    pip(paths, &[LLAMA, "--prefer-binary", "--only-binary=llama-cpp-python", "--extra-index-url", LLAMA_INDEX], Duration::from_secs(30 * 60), "llama.cpp installeren")?;

    stage(4, "VoXtream3-pakket");
    let vox = format!("voxtream=={VOXTREAM_VERSION}");
    pip(paths, &[&vox, "--prefer-binary"], Duration::from_secs(60 * 60), "Het VoXtream3-pakket installeren")?;

    stage(5, "stemvoorbeelden");
    for v in &VOICES {
        let dest = prompt_path(paths, v);
        if std::fs::metadata(&dest).is_ok_and(|m| m.len() == v.size) {
            continue;
        }
        crate::subtitles::download_checked(&format!("{PROMPT_BASE}/{}", v.file), &dest, v.size, v.sha256)?;
    }

    stage(6, "model ophalen en proefzin");
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wav = work.path().join("proef.wav");
    let mut cmd = crate::proces::stil(venv_python(paths));
    cmd.arg(script_path(paths)).arg("--proef").arg(prompt_path(paths, &VOICES[0])).arg(&wav);
    worker_env(&mut cmd, paths);
    run(&mut cmd, Duration::from_secs(60 * 60), "De proefzin uitspreken")?;
    if !std::fs::metadata(&wav).is_ok_and(|m| m.len() > 1000) {
        return Err("VoXtream3 maakte bij de proefzin geen geluid".into());
    }
    let info = serde_json::json!({ "voxtream": VOXTREAM_VERSION, "torch": TORCH[0], "llama": LLAMA, "geinstalleerd": chrono::Utc::now().to_rfc3339() });
    std::fs::write(marker(paths), info.to_string()).map_err(|e| e.to_string())
}

pub fn remove(paths: &Paths) -> Result<(), String> {
    worker::stop();
    let r = root(paths);
    if r.exists() {
        std::fs::remove_dir_all(&r).map_err(|e| format!("Verwijderen mislukt: {e}"))?;
    }
    append_log(paths, "gebruiker", "Stemmodel VoXtream3 verwijderd", "Python-omgeving, model en stemvoorbeelden")
}

/// Taal voor VoXtream3 uit de tekst (zelfde herkenning als de andere stemmen).
pub fn lang_of(text: &str) -> &'static str {
    match detect_lang(text, None) {
        Lang::En => "en",
        Lang::Ar => "ar",
        Lang::Nl => "nl",
    }
}

/// Tekst uitspreken; geeft WAV terug. `text` is al opgeschoond, `speed` 0,5–2.
pub fn speak(paths: &Paths, voice_id: &str, text: &str, speed: f32) -> Result<Vec<u8>, String> {
    let v = voice(voice_id).ok_or("Onbekende VoXtream3-stem")?;
    if !installed(paths) {
        return Err("Installeer eerst het stemmodel VoXtream3 in Voice Studio".into());
    }
    worker::speak(paths, &prompt_path(paths, v), lang_of(text), text, speed)
}

/// Blijvend VoXtream3-proces: model één keer laden, daarna één zin tegelijk.
pub mod worker {
    use super::*;

    struct Worker {
        child: Child,
        stdin: ChildStdin,
        lines: Receiver<String>,
        dir: tempfile::TempDir,
        last_used: Instant,
    }

    static WORKER: Mutex<Option<Worker>> = Mutex::new(None);
    static REAPER: std::sync::Once = std::sync::Once::new();
    const IDLE: Duration = Duration::from_secs(10 * 60);
    /// Het model laden duurt op een trage computer lang (bij de eerste keer ook warm draaien).
    const START_LIMIT: Duration = Duration::from_secs(5 * 60);

    /// Wachttijd voor één zin: ruim, want op de processor is VoXtream3 veel trager dan Piper (gemeten op een
    /// drukke i7-10510U, 16-12-2026: 56–76 s voor een zin van 2–5 seconden geluid, model laden 120 s).
    pub fn answer_limit(chars: usize) -> Duration {
        Duration::from_millis(120_000 + 1_000 * chars.min(1_500) as u64)
    }

    /// Eerste regel van het proces die met `OK`, `FOUT` of `KLAAR` begint; andere regels tellen niet.
    pub fn wait_reply(lines: &Receiver<String>, limit: Duration) -> Result<String, String> {
        let until = Instant::now() + limit;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let line = crate::spraak::piper_worker::next_line(lines, left).map_err(|e| e.replace("stemmotor", "VoXtream3-stem"))?;
            let line = line.trim();
            if line == "KLAAR" || line.starts_with("OK ") {
                return Ok(line.to_string());
            }
            if let Some(e) = line.strip_prefix("FOUT ") {
                return Err(format!("VoXtream3 gaf een fout: {e}"));
            }
        }
    }

    fn start(paths: &Paths) -> Result<Worker, String> {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let mut cmd = crate::proces::stil(venv_python(paths));
        cmd.arg(script_path(paths)).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        worker_env(&mut cmd, paths);
        let mut child = cmd.spawn().map_err(|e| format!("VoXtream3 kon niet starten: {e}"))?;
        let stdin = child.stdin.take().ok_or("Geen invoer")?;
        let mut stdout = BufReader::new(child.stdout.take().ok_or("Geen uitvoer")?);
        let (tx, lines) = std::sync::mpsc::channel();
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
        let mut w = Worker { child, stdin, lines, dir, last_used: Instant::now() };
        if let Err(e) = wait_reply(&w.lines, START_LIMIT) {
            let _ = w.child.kill();
            let _ = w.child.wait();
            return Err(e);
        }
        Ok(w)
    }

    pub fn speak(paths: &Paths, prompt: &Path, lang: &str, text: &str, speed: f32) -> Result<Vec<u8>, String> {
        let mut guard = WORKER.lock().map_err(|_| "interne fout".to_string())?;
        if !guard.as_mut().is_some_and(|w| matches!(w.child.try_wait(), Ok(None))) {
            if let Some(mut old) = guard.take() {
                let _ = old.child.kill();
                let _ = old.child.wait();
            }
            *guard = Some(start(paths)?);
        }
        let w = guard.as_mut().expect("net gestart");
        let result = (|| {
            let out = w.dir.path().join(format!("zin-{}.wav", chrono::Utc::now().timestamp_millis()));
            let speed = if speed.is_finite() { speed.clamp(0.5, 2.0) } else { 1.0 };
            let req = serde_json::json!({ "text": text.replace(['\n', '\r'], " "), "lang": lang, "prompt": prompt, "out": out, "speed": speed });
            writeln!(w.stdin, "{req}").map_err(|e| e.to_string())?;
            w.stdin.flush().map_err(|e| e.to_string())?;
            let reply = wait_reply(&w.lines, answer_limit(text.chars().count()))?;
            let path = PathBuf::from(reply.trim_start_matches("OK ").trim());
            // Alleen het bestand lezen dat ARNET zelf vroeg, in de eigen map.
            if path != out {
                return Err("onverwachte uitvoer van VoXtream3".to_string());
            }
            let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&path);
            if bytes.len() < 100 {
                return Err("VoXtream3 maakte geen geluid".to_string());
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

    pub fn stop() {
        if let Ok(mut g) = WORKER.lock() {
            if let Some(mut w) = g.take() {
                let _ = w.child.kill();
                let _ = w.child.wait();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b530_stemmen_zijn_uniek_en_dragen_de_licentie() {
        let mut ids: Vec<&str> = VOICES.iter().map(|v| v.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), VOICES.len());
        for v in &VOICES {
            assert!(v.id.starts_with("voxtream3-"));
            assert!(crate::spraak::is_valid_voice_id(v.id));
            assert_eq!(v.sha256.len(), 64);
            assert!(v.label.contains("niet-commercieel"));
            assert!(crate::spraak::voice(v.id).is_err(), "geen botsing met Piper-stemmen");
            assert!(crate::spraak_sherpa::supertonic_voice(v.id).is_none());
        }
        assert!(LICENSE.contains("NC") && LICENSE.contains("niet-commercieel"));
    }

    #[test]
    fn b540_de_genoemde_grootte_past_bij_de_gemeten_installatie() {
        // Gemeten op 16-12-2026: 5,6 GB op schijf. De knop mag niet minder beloven.
        assert!(INSTALL_SIZE >= 5_600_000_000, "{INSTALL_SIZE}");
    }

    #[test]
    fn b530_alleen_python_310_tot_en_met_313() {
        assert_eq!(parse_version("Python warning\n312\n"), Some(312));
        assert_eq!(parse_version("geen getal"), None);
        assert!(usable_version(310) && usable_version(312) && usable_version(313));
        assert!(!usable_version(309) && !usable_version(314) && !usable_version(27));
    }

    #[test]
    fn b530_zonder_installatie_is_er_geen_stem_en_een_eerlijke_melding() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: tmp.path().join("c"), data_dir: tmp.path().join("d") };
        assert!(!installed(&paths));
        let infos = voice_infos(&paths);
        assert!(infos.iter().all(|v| !v.installed && v.license == LICENSE && v.lang == "multi"));
        assert_eq!(infos.len(), if available() { 2 } else { 0 });
        let err = speak(&paths, "voxtream3-nl-vrouw", "Hallo", 1.0).unwrap_err();
        assert!(err.contains("Installeer eerst"), "{err}");
        assert!(speak(&paths, "onbekend", "Hallo", 1.0).is_err());
        // Zonder installatie telt VoXtream3 niet mee voor "voorlezen kan".
        assert!(!crate::spraak::status(&paths).tts_ready);
    }

    #[test]
    fn b530_een_regel_van_de_stem_wordt_alleen_bij_ok_fout_of_klaar_geteld() {
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send("Loading model...\n".to_string()).unwrap();
        tx.send("OK C:/tmp/zin.wav\n".to_string()).unwrap();
        assert_eq!(worker::wait_reply(&rx, Duration::from_secs(1)).unwrap(), "OK C:/tmp/zin.wav");
        tx.send("FOUT geen geluid gemaakt\n".to_string()).unwrap();
        assert!(worker::wait_reply(&rx, Duration::from_secs(1)).unwrap_err().contains("geen geluid"));
        drop(tx);
        assert!(worker::wait_reply(&rx, Duration::from_millis(50)).is_err());
    }

    #[test]
    fn b530_taal_volgt_de_tekst() {
        assert_eq!(lang_of("Goedemorgen, hoe gaat het met je vandaag?"), "nl");
        assert_eq!(lang_of("Good morning, how are you doing today?"), "en");
    }

    #[test]
    fn b530_het_proefprogramma_zit_in_de_app() {
        assert!(WORKER_SCRIPT.contains("KLAAR") && WORKER_SCRIPT.contains("--proef"));
        assert!(WORKER_SCRIPT.contains("sys.stdout = sys.stderr"), "bibliotheekuitvoer mag het protocol niet storen");
    }
}
