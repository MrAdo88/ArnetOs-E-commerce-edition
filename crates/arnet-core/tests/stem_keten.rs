//! Meting van de hele stemketen met echte onderdelen (B177): opname → whisper.cpp → ARIA (Ollama) →
//! Piper. Vergelijkt het oude gedrag (zwaarste model, 30 s-venster, heel antwoord afwachten, heel
//! antwoord in één keer omzetten) met het nieuwe (STT-plan "snel" via de blijvende whisper-server,
//! eerste gecontroleerde zin meteen naar de blijvende Piper). Alleen afspelen in de app ontbreekt.
//! Draait alleen met de hand:
//!
//!   ARNET_WHISPER_DIR=../../third_party/whisper/out ARNET_KETEN_MODELS=/pad/naar/ggml-modellen \
//!   ARNET_KETEN_VOICE_DIR=/pad/met/piper-en-stem ARNET_KETEN_WAVS=/pad/met/v1.wav..v10.wav \
//!   ARNET_EVAL_OLLAMA_URL=http://127.0.0.1:11434 ARNET_EVAL_MODEL=qwen2.5:1.5b \
//!   cargo test --test stem_keten -- --ignored --nocapture

// Handmatige meting met echte programma's; gebruikt een symlink naar de modellen (Linux/macOS).
#![cfg(unix)]

use arnet_core::ai::Endpoints;
use arnet_core::store::{Paths, Settings};
use arnet_core::{assistent, db, spraak, subtitles};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

fn pct(v: &[f64], p: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let k = (v.len() - 1) as f64 * p;
    let f = k.floor() as usize;
    let c = (f + 1).min(v.len() - 1);
    v[f] + (v[c] - v[f]) * (k - f as f64)
}

fn regel(naam: &str, v: &[f64]) {
    println!(
        "{naam:44} p50={:6.0} ms  p95={:6.0}  min={:6.0}  max={:6.0}",
        pct(v, 0.5),
        pct(v, 0.95),
        v.iter().cloned().fold(f64::MAX, f64::min),
        v.iter().cloned().fold(0.0, f64::max)
    );
}

fn eerste_zin(t: &str) -> Option<String> {
    let i = t.find(['.', '!', '?', '\n'])?;
    Some(t[..=i].trim().to_string()).filter(|s| !s.is_empty())
}

#[test]
#[ignore]
fn stemketen_oud_tegen_nieuw() {
    let models = PathBuf::from(std::env::var("ARNET_KETEN_MODELS").expect("ARNET_KETEN_MODELS"));
    let voice = PathBuf::from(std::env::var("ARNET_KETEN_VOICE_DIR").expect("ARNET_KETEN_VOICE_DIR"));
    let wavs = PathBuf::from(std::env::var("ARNET_KETEN_WAVS").expect("ARNET_KETEN_WAVS"));
    let url = std::env::var("ARNET_EVAL_OLLAMA_URL").expect("ARNET_EVAL_OLLAMA_URL");
    let model = std::env::var("ARNET_EVAL_MODEL").expect("ARNET_EVAL_MODEL");
    let rondes: usize = std::env::var("ARNET_KETEN_RONDES").ok().and_then(|s| s.parse().ok()).unwrap_or(10);

    let d = tempfile::tempdir().unwrap();
    // Piper en stem uit de echte installatie; de taalmodellen ernaast.
    let paths = Paths { config_dir: d.path().join("c"), data_dir: voice.clone() };
    let mdir = subtitles::models_dir(&paths);
    std::fs::create_dir_all(&mdir).unwrap();
    for m in subtitles::MODELS {
        let target = mdir.join(m.file);
        if !target.exists() {
            std::os::unix::fs::symlink(models.join(m.file), &target).unwrap();
        }
    }
    let conn = db::open(&paths).unwrap();
    let base = Settings { ai_provider: "ollama".into(), ai_model: model.clone(), ollama_url: url, ..Settings::default() };
    let oud = Settings { voice_stt_mode: "nauwkeurig".into(), ..base.clone() };
    let nieuw = Settings { voice_stt_mode: "snel".into(), ..base.clone() };
    let stem = "nl_NL-ronnie-medium";
    let cli = subtitles::whisper_bin(&subtitles::whisper_dir()).unwrap();

    // Opwarmen: Ollama laadt het model, servers starten (telt niet mee; in de app gebeurt dit één keer).
    let w0 = std::fs::read(wavs.join("v1.wav")).unwrap();
    let _ = spraak::transcribe_auto(&paths, &nieuw, &w0, "nl").unwrap();
    let _ = assistent::ask_agent_streaming(&conn, &paths, &base, &Endpoints::default(), assistent::ARIA, None, "Hallo", Box::new(|_: &str| {})).unwrap();
    let _ = spraak::speak(&paths, stem, "Hallo.", 1.0).unwrap();

    let (mut o_stt, mut o_ai, mut o_tts, mut o_tot) = (vec![], vec![], vec![], vec![]);
    let (mut n_stt, mut n_ai, mut n_tts, mut n_tot, mut n_ai_heel) = (vec![], vec![], vec![], vec![], vec![]);
    for i in 1..=rondes {
        let wav = std::fs::read(wavs.join(format!("v{}.wav", (i - 1) % 10 + 1))).unwrap();

        // OUD: whisper-cli + zwaarste model, heel antwoord afwachten, heel antwoord in één keer.
        let t0 = Instant::now();
        let plan = spraak::stt_plan(&paths, &oud, spraak::wav_seconds(&wav)).unwrap();
        let tekst = spraak::transcribe_with(&cli, &plan, &wav, "nl").unwrap();
        let stt = t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        // Zoals de app het deed: dezelfde streaming-route, maar wachten tot het hele antwoord binnen is.
        let v = assistent::ask_agent_streaming(&conn, &paths, &oud, &Endpoints::default(), assistent::ARIA, None, &tekst, Box::new(|_: &str| {})).unwrap();
        let ai = t1.elapsed().as_secs_f64() * 1000.0;
        let antwoord = v.messages.iter().rev().find(|m| m.role == "assistent").map(|m| m.content.clone()).unwrap_or_default();
        let t2 = Instant::now();
        // Oude weg: Piper los gestart voor het hele antwoord (raakt de blijvende Piper niet).
        let _ = spraak::speak_once(&paths, stem, &antwoord, 1.0);
        let tts = t2.elapsed().as_secs_f64() * 1000.0;
        o_stt.push(stt);
        o_ai.push(ai);
        o_tts.push(tts);
        o_tot.push(t0.elapsed().as_secs_f64() * 1000.0);

        // NIEUW: plan "snel" via blijvende server; eerste gecontroleerde zin meteen naar de blijvende Piper.
        let t0 = Instant::now();
        let tr = spraak::transcribe_auto(&paths, &nieuw, &wav, "nl").unwrap();
        let stt = t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        let eerste: Rc<RefCell<Option<(f64, String)>>> = Rc::new(RefCell::new(None));
        let e2 = eerste.clone();
        let v = assistent::ask_agent_streaming(&conn, &paths, &nieuw, &Endpoints::default(), assistent::ARIA, None, &tr.text, Box::new(move |zichtbaar: &str| {
            if e2.borrow().is_none() {
                if let Some(z) = eerste_zin(zichtbaar) {
                    *e2.borrow_mut() = Some((t1.elapsed().as_secs_f64() * 1000.0, z));
                }
            }
        }))
        .unwrap();
        let heel = t1.elapsed().as_secs_f64() * 1000.0;
        let antwoord = v.messages.iter().rev().find(|m| m.role == "assistent").map(|m| m.content.clone()).unwrap_or_default();
        // Kwam er geen zin tijdens het streamen (bijv. teamwerk), dan de eerste zin van het eindantwoord.
        let (ai, zin) = eerste.borrow().clone().unwrap_or((heel, eerste_zin(&antwoord).unwrap_or(antwoord.clone())));
        let t2 = Instant::now();
        let _ = spraak::speak(&paths, stem, &zin, 1.0).unwrap();
        let tts = t2.elapsed().as_secs_f64() * 1000.0;
        n_stt.push(stt);
        n_ai.push(ai);
        n_tts.push(tts);
        n_ai_heel.push(heel);
        n_tot.push(stt + ai + tts);
        println!("vraag {i:2}: oud {:6.0} ms · nieuw {:6.0} ms · {} · \"{}\"", o_tot.last().unwrap(), n_tot.last().unwrap(), tr.model, tr.text.trim());
    }
    println!("\nOUD  (zwaarste model, heel antwoord, Piper los gestart)");
    regel("  spraakherkenning", &o_stt);
    regel("  AI: heel antwoord", &o_ai);
    regel("  stem: heel antwoord", &o_tts);
    regel("  TOTAAL tot eerste geluid (zonder afspelen)", &o_tot);
    println!("NIEUW (snel + server, eerste zin, blijvende Piper)");
    regel("  spraakherkenning", &n_stt);
    regel("  AI: eerste gecontroleerde zin", &n_ai);
    regel("  (AI: heel antwoord, ter vergelijking)", &n_ai_heel);
    regel("  stem: eerste zin", &n_tts);
    regel("  TOTAAL tot eerste geluid (zonder afspelen)", &n_tot);
    arnet_core::spraak_server::stop();
    spraak::piper_worker::stop();
}
