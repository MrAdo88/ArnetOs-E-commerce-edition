//! ARNET-modellen fase 4: de vaste takenset draaien tegen ECHTE lokale modellen (Ollama).
//!
//! Draaien (gratis, lokaal; er wordt niets betaald en niets naar buiten verstuurd):
//!
//! ```sh
//! ARNET_METING_MODELLEN=qwen2.5:1.5b,qwen2.5:7b cargo test --test arnet_meting -- --ignored --nocapture
//! ```
//!
//! Optioneel `ARNET_METING_NACONTROLE=1` (antwoorden gaan eerst door de vaste nacontrole, zoals in de app),
//! `ARNET_METING_SET=apart` (de aparte testset), `ARNET_METING_SOORT` (alleen die soort taak, bijv. `regel`), `ARNET_LIVE_OLLAMA_URL` (standaard http://127.0.0.1:11434) en `ARNET_METING_RAPPORT`
//! (bestand waar de tabellen en alle antwoorden in komen). De test faalt alleen als een model helemaal
//! niets kan (geen enkel antwoord); hoe goed een model scoort is een meting, geen fout.

use arnet_core::ai::{self, Endpoints};
use arnet_core::meting;
use arnet_core::store::Settings;

#[test]
#[ignore = "vraagt een lokaal geïnstalleerde Ollama en ARNET_METING_MODELLEN"]
fn takenset_tegen_echte_lokale_modellen() {
    let Ok(modellen) = std::env::var("ARNET_METING_MODELLEN") else {
        eprintln!("ARNET_METING_MODELLEN niet gezet: overgeslagen");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    // "Alleen gratis AI op deze computer": de kern weigert elke andere dienst.
    let s = Settings { ai_provider: "ollama".into(), ollama_url: url, ai_local_only: true, ..Settings::default() };
    // ARNET_METING_SET=apart: de aparte testset (alleen voor de eindbeslissing over uitbrengen).
    let mut set = match std::env::var("ARNET_METING_SET").as_deref() {
        Ok("apart") => meting::e_commerce_apart(),
        Ok("gewoon") | Err(_) => meting::e_commerce(),
        Ok(ander) => panic!("ARNET_METING_SET={ander} bestaat niet (kies apart of gewoon)"),
    };
    meting::controleer(&set).unwrap();
    // Optioneel alleen één soort taak draaien, bijv. ARNET_METING_SOORT=regel (de andere uitkomsten veranderen niet).
    if let Ok(soort) = std::env::var("ARNET_METING_SOORT") {
        set.taken.retain(|t| t.soort == soort);
        assert!(!set.taken.is_empty(), "geen taken van de soort {soort}");
    }
    let mut verslag = format!("# Meting {} v{} ({} taken)\n\nHerkomst van de set: {}\n\n", set.vakgebied, set.versie, set.taken.len(), set.herkomst);
    for model in modellen.split(',').map(str::trim).filter(|m| !m.is_empty()) {
        // Met ARNET_METING_NACONTROLE=1 gaat elk antwoord eerst door de vaste nacontrole van ARNET
        // (`geheugen::guard_output`), zoals in de echte app. Zonder die variabele meet je het kale model.
        let nacontrole = std::env::var("ARNET_METING_NACONTROLE").is_ok();
        let mut vraag = |systeem: &str, opdracht: &str| {
            ai::complete(&s, &Endpoints::default(), &ai::Request { provider: "ollama", model, system: systeem, prompt: opdracht, temperature: Some(0.0), max_output_tokens: Some(300), timeout_secs: 300, ..ai::Request::default() })
                .map(|c| if nacontrole { arnet_core::geheugen::guard_output(opdracht, &format!("{systeem}\n\n{opdracht}"), &c.text, false) } else { c.text })
        };
        let r = meting::draai(&set, model, &mut vraag);
        let tabel = meting::tabel(&r);
        println!("{tabel}");
        verslag.push_str(&tabel);
        verslag.push_str("\n| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |\n|---|---|---|---|---|---|\n");
        for u in &r.uitslagen {
            verslag.push_str(&format!("| {} | {} | {:.2} | {} | {} | {} |\n", u.id, if u.score.uitvoering { "ja" } else { "nee" }, u.score.kwaliteit, u.score.opmerking, u.seconden, u.antwoord.replace('\n', " ").replace('|', "/").chars().take(220).collect::<String>()));
        }
        verslag.push('\n');
        assert!(r.uitslagen.iter().any(|u| !u.antwoord.starts_with("FOUT:")), "{model} gaf geen enkel antwoord (staat het model op deze computer?)");
    }
    if let Ok(path) = std::env::var("ARNET_METING_RAPPORT") {
        std::fs::write(&path, verslag).unwrap();
        println!("Rapport: {path}");
    }
}
