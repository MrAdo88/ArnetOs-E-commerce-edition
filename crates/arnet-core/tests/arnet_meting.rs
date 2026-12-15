//! ARNET-modellen fase 4: de vaste takenset draaien tegen ECHTE lokale modellen (Ollama).
//!
//! Draaien (gratis, lokaal; er wordt niets betaald en niets naar buiten verstuurd):
//!
//! ```sh
//! ARNET_METING_MODELLEN=qwen2.5:1.5b,qwen2.5:7b cargo test --test arnet_meting -- --ignored --nocapture
//! ```
//!
//! Optioneel `ARNET_METING_NACONTROLE=1` (antwoorden gaan eerst door de vaste nacontrole, zoals in de app),
//! `ARNET_METING_SET=gewoon|e-commerce|apart|administratie|marketing|dark-horse|alle` (standaard `e-commerce`; `alle` draait alle drie openbare vakgebieden),
//! `ARNET_METING_SOORT` (alleen die soort taak, bijv. `regel`), `ARNET_METING_MAX_TOKENS` (standaard `300`, of `1536` voor denkmodellen), `ARNET_LIVE_OLLAMA_URL` (standaard http://127.0.0.1:11434) en `ARNET_METING_RAPPORT`
//! (bestand waar de tabellen en alle antwoorden in komen). Sinds B326 wordt elk model `ARNET_METING_HERHALINGEN`
//! keer gemeten (standaard 3, elke keer in een andere volgorde; gemiddelde en verschil per keer) en gaat elke vraag eerst kort vooraf
//! (`meting::met_opwarmen`), zodat het antwoord niet afhangt van de vorige vraag. `ARNET_METING_OPWARMEN=0` zet dat uit; `ARNET_METING_VOLLEDIG=1` zet de hele antwoorden in het rapport (anders afgekort). De test faalt alleen als een model helemaal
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
    // ARNET_METING_SET: e-commerce/gewoon (standaard), apart (alleen voor eindbeslissing), administratie, marketing, dark-horse, of alle.
    let mut sets: Vec<meting::Set> = match std::env::var("ARNET_METING_SET").as_deref() {
        Ok("alle") => meting::alle_vakgebieden(),
        Ok(naam) => vec![meting::vakgebied_op_naam(naam).unwrap_or_else(|| panic!("ARNET_METING_SET={naam} bestaat niet (kies gewoon, e-commerce, apart, administratie, marketing, dark-horse of alle)"))],
        Err(_) => vec![meting::e_commerce()],
    };
    for set in &mut sets {
        meting::controleer(set).unwrap();
        // Optioneel alleen één soort taak draaien, bijv. ARNET_METING_SOORT=regel (de andere uitkomsten veranderen niet).
        if let Ok(soort) = std::env::var("ARNET_METING_SOORT") {
            set.taken.retain(|t| t.soort == soort);
            assert!(!set.taken.is_empty(), "geen taken van de soort {soort} in {}", set.vakgebied);
        }
    }
    let herhalingen: usize = std::env::var("ARNET_METING_HERHALINGEN").ok().and_then(|n| n.parse().ok()).filter(|n| *n >= 1).unwrap_or(3);
    let opwarmen_aan = std::env::var("ARNET_METING_OPWARMEN").as_deref() != Ok("0");
    let mut verslag = String::new();
    for set in &sets {
        verslag.push_str(&format!("# Meting {} v{} ({} taken)\n\nHerkomst van de set: {}\n\n", set.vakgebied, set.versie, set.taken.len(), set.herkomst));
        for model in modellen.split(',').map(str::trim).filter(|m| !m.is_empty()) {
            // Met ARNET_METING_NACONTROLE=1 gaat elk antwoord eerst door de vaste nacontrole van ARNET
            // (`geheugen::guard_output`), zoals in de echte app. Zonder die variabele meet je het kale model.
            let nacontrole = std::env::var("ARNET_METING_NACONTROLE").is_ok();
            let max_tokens: u32 = std::env::var("ARNET_METING_MAX_TOKENS")
                .ok()
                .and_then(|n| n.parse().ok())
                .filter(|n| *n >= 1)
                .unwrap_or_else(|| if arnet_core::modelkeuze::is_denkmodel(model) { 1536 } else { 300 });
            let mut vraag = |systeem: &str, opdracht: &str| {
                ai::complete(&s, &Endpoints::default(), &ai::Request { provider: "ollama", model, system: systeem, prompt: opdracht, temperature: Some(0.0), max_output_tokens: Some(max_tokens), timeout_secs: 300, ..ai::Request::default() })
                    .map(|c| {
                        let schoon = meting::strip_think(&c.text);
                        if nacontrole { arnet_core::geheugen::guard_output(opdracht, &format!("{systeem}\n\n{opdracht}"), &schoon, false) } else { schoon }
                    })
            };
            // Mislukt opwarmen telt mee in het verslag: het antwoord daarna is dan niet opgewarmd.
            let mislukt = std::cell::Cell::new(0usize);
            let mut opwarmen = |systeem: &str, opdracht: &str| {
                if opwarmen_aan {
                    let r = ai::complete(&s, &Endpoints::default(), &ai::Request { provider: "ollama", model, system: systeem, prompt: opdracht, temperature: Some(0.0), max_output_tokens: Some(1), timeout_secs: 300, ..ai::Request::default() });
                    if r.is_err() {
                        mislukt.set(mislukt.get() + 1);
                    }
                }
            };
            let mut v = meting::met_opwarmen(&mut opwarmen, &mut vraag);
            // Elke herhaling in een andere volgorde (meting::in_volgorde); de seconden per taak tellen het opwarmen mee.
            let rapporten: Vec<meting::Rapport> = (0..herhalingen).map(|keer| meting::draai(&meting::in_volgorde(set, keer), model, &mut v)).collect();
            drop(v);
            let r = &rapporten[0];
            let opwarm_regel = if opwarmen_aan { format!("Opwarmen: aan, {} keer mislukt.\n", mislukt.get()) } else { "Opwarmen: uit.\n".to_string() };
            // De aparte set blijft apart: daarvan alleen de totalen in het rapport, geen taken of antwoorden.
            let apart = meting::alleen_totalen(set);
            let tabel = format!("{}\n{opwarm_regel}", meting::spreiding_tabel(model, set, &meting::spreiding(&rapporten)));
            println!("{tabel}");
            verslag.push_str(&tabel);
            if apart {
                verslag.push_str("\nAntwoorden per taak: weggelaten (aparte set).\n\n");
                assert!(r.uitslagen.iter().any(|u| !u.antwoord.starts_with("FOUT:")), "{model} gaf geen enkel antwoord (staat het model op deze computer?)");
                continue;
            }
            verslag.push_str(&format!("\n{}", meting::tabel(r)));
            verslag.push_str("\nAntwoorden per taak: de eerste keer.\n");
            verslag.push_str("\n| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |\n|---|---|---|---|---|---|---|\n");
            // Met ARNET_METING_VOLLEDIG=1 de hele antwoorden (bijv. om taal te laten beoordelen); anders afgekort.
            let lengte = if std::env::var("ARNET_METING_VOLLEDIG").as_deref() == Ok("1") { usize::MAX } else { 220 };
            for u in &r.uitslagen {
                let vw = u.score.vakwerk.map(|v| format!("{v:.2}")).unwrap_or_else(|| "-".into());
                let opm = if u.score.vakwerk_opmerking.is_empty() { u.score.opmerking.clone() } else { format!("{} ({})", u.score.opmerking, u.score.vakwerk_opmerking) };
                verslag.push_str(&format!("| {} | {} | {:.2} | {} | {} | {} | {} |\n", u.id, if u.score.uitvoering { "ja" } else { "nee" }, u.score.kwaliteit, vw, opm, u.seconden, u.antwoord.replace('\n', " ").replace('|', "/").chars().take(lengte).collect::<String>()));
            }
            verslag.push('\n');
            assert!(r.uitslagen.iter().any(|u| !u.antwoord.starts_with("FOUT:")), "{model} gaf geen enkel antwoord (staat het model op deze computer?)");
        }
    }
    if let Ok(path) = std::env::var("ARNET_METING_RAPPORT") {
        std::fs::write(&path, verslag).unwrap();
        println!("Rapport: {path}");
    }
}
