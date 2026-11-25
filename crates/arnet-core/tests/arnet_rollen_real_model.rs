//! ARNET-modellen fase 1 (B265): de rollen klein/midden/groot met ECHTE lokale modellen (Ollama).
//!
//! Draaien (gratis, lokaal; er wordt niets betaald en niets naar buiten verstuurd):
//!
//! ```sh
//! ollama pull smollm2:135m && ollama pull qwen2.5:0.5b
//! ARNET_LIVE_ROL_KLEIN=smollm2:135m ARNET_LIVE_ROL_GROOT=qwen2.5:0.5b \
//!   cargo test --test arnet_rollen_real_model -- --ignored --nocapture
//! ```
//!
//! Optioneel `ARNET_LIVE_OLLAMA_URL` (standaard http://127.0.0.1:11434). De test faalt alleen op wat
//! NOOIT mag: een ander model dan de rol voorschrijft, een leeg antwoord, of een andere dienst dan Ollama.
//! Of het antwoord van zo'n klein model goed is, is een meting, geen fout.

use arnet_core::ai::Endpoints;
use arnet_core::store::{Paths, Settings};
use arnet_core::{agentconfig, db, modelkeuze, modelregister};
use std::time::Instant;

const AGENT: &str = "klantenservice";

#[test]
#[ignore]
fn rollen_met_echte_lokale_modellen() {
    let (Ok(klein), Ok(groot)) = (std::env::var("ARNET_LIVE_ROL_KLEIN"), std::env::var("ARNET_LIVE_ROL_GROOT")) else {
        println!("Overgeslagen: zet ARNET_LIVE_ROL_KLEIN en ARNET_LIVE_ROL_GROOT");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let d = tempfile::tempdir().unwrap();
    let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
    let conn = db::open(&p).unwrap();
    let mut cfg = agentconfig::get(&conn, AGENT).unwrap().config;
    cfg.model.primary = agentconfig::ModelChoice { provider: "ollama".into(), model: "auto".into() };
    cfg.model.fallback = None;
    cfg.model.max_output_tokens = Some(80);
    agentconfig::save(&conn, &p, AGENT, &cfg, agentconfig::USER, "live test rollen").unwrap();
    // "Alleen gratis AI op deze computer" aan: elke andere dienst wordt in de kern geweigerd.
    let s = Settings { ai_provider: "ollama".into(), ollama_url: url, ai_local_only: true, ai_rol_klein: klein.clone(), ai_rol_midden: klein.clone(), ai_rol_groot: groot.clone(), ..Settings::default() };
    s.validate().unwrap();

    let ask = |prompt: &str, expect: &str| {
        let start = Instant::now();
        let answer = agentconfig::generate(&conn, &s, &Endpoints::default(), AGENT, "", prompt).unwrap();
        let secs = start.elapsed().as_secs_f64();
        let keuze = modelkeuze::laatste().into_iter().find(|l| l.agent == AGENT).unwrap();
        let note = modelregister::last_choice(&conn, AGENT).unwrap().unwrap();
        println!("--- verwacht {expect}: gekozen {} in {secs:.1} s\n    reden: {}\n    antwoord: {}", keuze.model, keuze.reden, answer.chars().take(200).collect::<String>().replace('\n', " "));
        assert_eq!(keuze.model, expect, "de rol bepaalt het model");
        assert_eq!((note.provider.as_str(), note.model.as_str()), ("ollama", expect), "het register legt het echte model vast");
        assert!(!answer.trim().is_empty(), "een echt antwoord");
    };
    ask("Hoi!", &klein);
    ask("Leg stap voor stap uit waarom de omzet daalt en bereken de marge per product bij een inkoopprijs van 4 euro en een verkoopprijs van 10 euro.", &groot);

    // ARNET-modellen fase 5: een korte vraag over regels die veranderen gaat toch naar het grootste model.
    ask("Wat zegt het beleid van bol?", &groot);

    // Een rol met een model dat niet op de computer staat: nooit dat model, wel een eerlijke reden.
    let fout = Settings { ai_rol_klein: "gpt-5".into(), ai_rol_midden: "gpt-5".into(), ai_rol_groot: "gpt-5".into(), ..s.clone() };
    let answer = agentconfig::generate(&conn, &fout, &Endpoints::default(), AGENT, "", "Hoi!").unwrap();
    let keuze = modelkeuze::laatste().into_iter().find(|l| l.agent == AGENT).unwrap();
    println!("--- rol wijst naar gpt-5 (staat er niet): gekozen {}\n    reden: {}", keuze.model, keuze.reden);
    assert!(keuze.model != "gpt-5" && keuze.reden.contains("staat niet op deze computer") && !answer.trim().is_empty());
}
