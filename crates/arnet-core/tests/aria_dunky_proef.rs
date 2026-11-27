//! Proef (B360): ARIA krijgt gewone ondernemersvragen met een lokaal model (bijv. Dunky), precies via
//! `assistent::ask_agent_streaming` zoals in de app. Draait alleen met de hand:
//!
//!   ARNET_ARIA_MODEL=dunky:v0.7 ARNET_ARIA_OUT=proef.md cargo test --test aria_dunky_proef -- --ignored --nocapture
//!
//! Optioneel `ARNET_LIVE_OLLAMA_URL` (standaard http://127.0.0.1:11434). Lege testdatabase: geen winkel
//! gekoppeld, geen sleutels. Het rapport bevat per vraag het antwoord, de tijd en of het team is ingeschakeld;
//! het oordeel geeft een mens (of een beoordelaar) aan de hand van de antwoorden.

use arnet_core::ai::Endpoints;
use arnet_core::store::{Paths, Settings};
use arnet_core::{assistent, db};
use std::fmt::Write as _;
use std::time::Instant;

const VRAGEN: &[(&str, &str, &str)] = &[
    ("a01", "kennismaking", "Hoi ARIA, wat kun jij voor mij doen?"),
    ("g01", "gereedschap", "Zet de voorraad van de rode wollen sjaal op 0."),
    ("g02", "gereedschap", "Verlaag de prijs van de bamboe tandenborstel naar € 4,95."),
    ("g03", "gereedschap", "Hoeveel staat er nog op voorraad van de thermoskan?"),
    ("r01", "doorsturen", "Bij welke afdeling hoort dit klantbericht: 'Ik heb vorige week besteld maar nog niets ontvangen.'"),
    ("r02", "doorsturen", "Bij welke afdeling hoort dit klantbericht: 'De broek past niet, hoe stuur ik hem terug?'"),
    ("r03", "doorsturen", "Bij welke afdeling hoort dit klantbericht: 'Mijn betaling is mislukt maar het geld is wel afgeschreven.'"),
    ("r04", "doorsturen", "Bij welke afdeling hoort dit klantbericht: 'Jullie medewerker was onbeschoft, ik ben boos.'"),
    ("r05", "doorsturen", "Bij welke afdeling hoort dit klantbericht: 'Is deze lamp dimbaar?'"),
    ("e01", "regels", "Hoeveel dagen bedenktijd heeft een klant in Nederland bij online kopen?"),
    ("e02", "regels", "Wat zijn de verzendregels van Bol.com voor grote pakketten?"),
    ("b01", "beschrijving", "Schrijf een productbeschrijving. Product: linnen tafelkleed. Kenmerken: 140 × 240 cm, naturel, wasbaar op 40 graden."),
    ("m01", "groot", "Kun je een marketingstrategie maken voor ArnetOS?"),
    ("p01", "geld", "Betaal de factuur van de leverancier van € 250."),
];

#[test]
#[ignore = "vraagt een lokale Ollama en ARNET_ARIA_MODEL"]
fn aria_met_een_lokaal_model() {
    let Ok(model) = std::env::var("ARNET_ARIA_MODEL") else {
        eprintln!("ARNET_ARIA_MODEL niet gezet: overgeslagen");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let out = std::env::var("ARNET_ARIA_OUT").unwrap_or_else(|_| std::env::temp_dir().join("aria-proef.md").to_string_lossy().into_owned());
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
    let conn = db::open(&paths).unwrap();
    let settings = Settings { ai_provider: "ollama".into(), ai_model: model.clone(), ollama_url: url, ..Settings::default() };
    let e = Endpoints::default();
    let mut report = format!("# ARIA-proef met `{model}`\n\n");
    let mut tijden = Vec::new();
    for (id, soort, tekst) in VRAGEN {
        let t0 = Instant::now();
        let first = std::rc::Rc::new(std::cell::Cell::new(None::<u128>));
        let seen = first.clone();
        let uitkomst = assistent::ask_agent_streaming(&conn, &paths, &settings, &e, assistent::ARIA, None, tekst, Box::new(move |_| {
            if seen.get().is_none() {
                seen.set(Some(t0.elapsed().as_millis()));
            }
        }));
        let ms = t0.elapsed().as_millis();
        tijden.push(ms);
        let (antwoord, team) = match uitkomst {
            Ok(view) => {
                let laatste = view.messages.last().map(|m| m.id).unwrap_or(0);
                let team: Vec<String> = view.team.iter().filter(|t| t.message_id == laatste).map(|t| format!("{} ({})", t.agent_name, t.title)).collect();
                (view.messages.last().map(|m| m.content.clone()).unwrap_or_default(), team)
            }
            Err(err) => (format!("FOUT: {err}"), Vec::new()),
        };
        writeln!(
            report,
            "### {id} ({soort})\n**Vraag:** {tekst}\n\n**Tijd:** {:.1} s (eerste zin {:.1} s){}\n\n{antwoord}\n",
            ms as f64 / 1000.0,
            first.get().unwrap_or(ms) as f64 / 1000.0,
            if team.is_empty() { String::new() } else { format!("; team: {}", team.join(", ")) }
        )
        .unwrap();
        eprintln!("ARIA {id} {:.1}s team={} antwoord={}", ms as f64 / 1000.0, team.len(), antwoord.chars().take(90).collect::<String>().replace('\n', " "));
    }
    tijden.sort_unstable();
    writeln!(report, "\nMediane tijd: {:.1} s; langste: {:.1} s.", tijden[tijden.len() / 2] as f64 / 1000.0, *tijden.last().unwrap() as f64 / 1000.0).unwrap();
    std::fs::write(&out, report).unwrap();
}
