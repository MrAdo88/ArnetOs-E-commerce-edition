//! Neural FastPath meten zoals de app het gebruikt (fase 6): steeds dezelfde vragen, met FastPath uit en aan.
//! Draait alleen met de hand, op een rustige computer, met een tijdelijke database:
//!
//!   ARNET_FASTPATH_MODEL=dunky:premium ARNET_FASTPATH_OUT=meting.md \
//!   cargo test --test fastpath_meting -- --ignored --nocapture
//!
//! Optioneel `ARNET_FASTPATH_RONDES` (standaard 3) en `ARNET_LIVE_OLLAMA_URL`. Geen winkel gekoppeld. De vragen zijn door
//! Claude opgesteld. Per soort vraag een eigen regel: één gemiddelde zou vaste vragen en echte AI-antwoorden mengen.

use arnet_core::ai::Endpoints;
use arnet_core::store::{self, Paths};
use arnet_core::{assistent, db, ollama_beheer, resourcemonitor};
use serde_json::json;
use std::fmt::Write as _;
use std::time::Instant;

/// (soort, hoort bij het vorige gesprek, vraag)
const VRAGEN: [(&str, bool, &str); 9] = [
    ("vaste vraag", false, "Hoeveel omzet heb ik vandaag?"),
    ("uitleg, eerste keer", false, "Wat is SEO?"),
    ("open vraag", false, "Geef me drie ideeën om meer te verkopen in mijn webshop."),
    ("vervolgvraag", true, "Leg de eerste in twee zinnen uit."),
    ("open vraag met bekend woord", false, "Waarom daalt mijn omzet?"),
    ("lange opdracht", false, "Welke koppelingen heeft ARNET?"),
    ("korte vraag na lange opdracht", false, "Schrijf één zin om een klant te bedanken."),
    ("vaste vraag", false, "Welke taken lopen nog?"),
    ("uitleg, herhaald", false, "Wat is SEO?"),
];

const STANDEN: [&str; 3] = ["uit", "alleen videokaartbeveiliging", "alles aan"];

struct Uitslag {
    stand: usize,
    vraag: usize,
    ms: u128,
    gelukt: bool,
    zonder_ai: bool,
    laden_ms: Option<u64>,
}

fn midden(mut t: Vec<u128>) -> Option<u128> {
    t.sort_unstable();
    (!t.is_empty()).then(|| t[t.len() / 2])
}

fn s(ms: Option<u128>) -> String {
    ms.map_or("–".into(), |m| format!("{:.1} s", m as f64 / 1000.0).replace('.', ","))
}

#[test]
#[ignore = "vraagt een lokale Ollama en ARNET_FASTPATH_MODEL"]
fn fastpath_uit_en_aan_met_echt_model() {
    let Ok(model) = std::env::var("ARNET_FASTPATH_MODEL") else {
        eprintln!("ARNET_FASTPATH_MODEL niet gezet: overgeslagen");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let out = std::env::var("ARNET_FASTPATH_OUT").unwrap_or_else(|_| std::env::temp_dir().join("fastpath-meting.md").to_string_lossy().into_owned());
    let rondes: usize = std::env::var("ARNET_FASTPATH_RONDES").ok().and_then(|n| n.parse().ok()).filter(|n| *n >= 1).unwrap_or(3);
    let mut alles: Vec<Uitslag> = Vec::new();
    let mut antwoorden = String::new();
    let mut geheugen = Vec::new();
    for ronde in 0..rondes {
        for i in 0..STANDEN.len() {
            // Elke ronde een andere volgorde, zodat opwarmen of drukte niet steeds dezelfde stand treft.
            let stand = (i + ronde) % STANDEN.len();
            let dir = tempfile::tempdir().unwrap();
            let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
            let conn = db::open(&paths).unwrap();
            let zet = |v: serde_json::Value| store::patch_settings(&paths, v.as_object().unwrap()).unwrap();
            zet(json!({ "ai_provider": "ollama", "ollama_url": url }));
            zet(json!({ "ai_model": model }));
            if stand > 0 {
                zet(json!({ "gpu_beveiliging": true }));
            }
            if stand == 2 {
                for k in ["geheugen_bescherming", "fastpath_sessie", "fastpath_cache", "fastpath_router", "fastpath_context", "fastpath_wachtrij", "fastpath_voorspelling"] {
                    zet(json!({ k: true }));
                }
            }
            // Opnieuw gelezen, zoals de app bij elke vraag doet.
            let settings = store::load_settings(&paths).unwrap();
            assert_eq!((settings.ai_model.as_str(), settings.gpu_beveiliging, settings.fastpath_router), (model.as_str(), stand > 0, stand == 2));
            let _ = ollama_beheer::unload(&url, &model);
            let vrij = resourcemonitor::werkgeheugen().map(|(_, v)| v);
            println!("ronde {} | {} | vrij werkgeheugen {vrij:?} MB", ronde + 1, STANDEN[stand]);
            geheugen.push(vrij);
            let mut gesprek = None;
            for (n, (soort, vervolg, tekst)) in VRAGEN.iter().enumerate() {
                if !vervolg {
                    gesprek = None;
                }
                resourcemonitor::vergeet_tijden();
                let t = Instant::now();
                let view = assistent::ask_agent_streaming(&conn, &paths, &settings, &Endpoints::default(), assistent::ARIA, gesprek, tekst, Box::new(|_| {}));
                let ms = t.elapsed().as_millis();
                let (tekst_uit, bron) = match view {
                    Ok(v) => {
                        gesprek = Some(v.conversation.id);
                        v.messages.last().map(|m| (m.content.clone(), m.model_used.clone().unwrap_or_default())).unwrap_or_default()
                    }
                    Err(e) => (format!("FOUT: {e}"), String::new()),
                };
                let tijden = resourcemonitor::laatste_tijden();
                let zonder_ai = bron.starts_with("ARNET zelf") || bron.starts_with("Eerder antwoord van");
                let gelukt = !tekst_uit.trim().is_empty() && !tekst_uit.starts_with("FOUT:") && !tekst_uit.starts_with("Het lukte me nu niet") && (zonder_ai || tijden.is_some());
                println!("ronde {} | {} | {soort} | {ms} ms | gelukt {gelukt} | bron {bron:?} | {tijden:?}", ronde + 1, STANDEN[stand]);
                if ronde == 0 {
                    writeln!(antwoorden, "### {} · {tekst}\n\n*{} · {bron}*\n\n{tekst_uit}\n", STANDEN[stand], s(Some(ms))).unwrap();
                }
                alles.push(Uitslag { stand, vraag: n, ms, gelukt, zonder_ai, laden_ms: tijden.map(|t| t.laden_ms) });
            }
        }
    }
    let van = |stand: usize| alles.iter().filter(move |u| u.stand == stand);
    let mut r = format!("# FastPath-meting met `{model}`\n\n{} vragen, {rondes} rondes per stand, wisselende volgorde. Tijd = tot het hele antwoord klaar is; het midden van de gelukte antwoorden.\n\n| Vraag | {} |\n|---|---|---|---|\n", VRAGEN.len(), STANDEN.join(" | "));
    for (n, (soort, _, tekst)) in VRAGEN.iter().enumerate() {
        write!(r, "| {soort}: \"{tekst}\" |").unwrap();
        for stand in 0..STANDEN.len() {
            let u: Vec<_> = van(stand).filter(|u| u.vraag == n).collect();
            let ok = u.iter().filter(|u| u.gelukt).count();
            let bron = if u.iter().all(|u| u.zonder_ai) { ", zonder AI" } else { "" };
            write!(r, " {}{bron}{} |", s(midden(u.iter().filter(|u| u.gelukt).map(|u| u.ms).collect())), if ok < u.len() { format!(" ({ok} van {} gelukt)", u.len()) } else { String::new() }).unwrap();
        }
        r.push('\n');
    }
    let mut regel = |naam: &str, f: &dyn Fn(usize) -> String| writeln!(r, "| **{naam}** | {} |", (0..STANDEN.len()).map(f).collect::<Vec<_>>().join(" | ")).unwrap();
    regel("Hele ronde, gemiddeld (met mislukte vragen)", &|x| s(Some(van(x).map(|u| u.ms).sum::<u128>() / rondes as u128)));
    regel("Gelukt", &|x| format!("{} van {}", van(x).filter(|u| u.gelukt).count(), van(x).count()));
    regel("Model (her)laden, langer dan 1 s", &|x| format!("{} keer", van(x).filter(|u| u.laden_ms.is_some_and(|l| l >= 1000)).count()));
    let vrij: Vec<u64> = geheugen.into_iter().flatten().collect();
    if let (Some(min), Some(max)) = (vrij.iter().min(), vrij.iter().max()) {
        writeln!(r, "\nVrij werkgeheugen bij de start van een stand: {min} tot {max} MB.").unwrap();
    }
    println!("{r}");
    std::fs::write(&out, format!("{r}\n## Antwoorden (eerste ronde)\n\n{antwoorden}")).unwrap();
}
