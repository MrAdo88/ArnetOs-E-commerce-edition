//! ARIA meten zoals de app hem gebruikt (B361): gewone ondernemersvragen via `assistent::ask_agent_streaming`,
//! met één lokaal model, een paar keer herhaald. Bedoeld om modellen te vergelijken (bijv. het basismodel en
//! Dunky) op wat de founder echt ziet, in plaats van op losse meetopdrachten (zie B360). Draait alleen met de hand:
//!
//!   ARNET_ARIA_MODELLEN=basis-qwen2.5:1.5b-q8,dunky:v0.7 ARNET_ARIA_OUT=aria-meting.md \
//!   cargo test --test aria_meting -- --ignored --nocapture
//!
//! Optioneel `ARNET_ARIA_HERHALINGEN` (standaard 3), `ARNET_LIVE_OLLAMA_URL` en `ARNET_ARIA_FASTPATH=1` (de schakelaars
//! voor lokale AI uit FastPath fase 4 aan). Lege testdatabase: geen winkel
//! gekoppeld. De vragen zijn die van `assistent_meting.rs` (B80) plus winkel-, regel- en geldvragen uit de
//! ARIA-proef (B360); ze zijn door Claude opgesteld, geen echte klantvragen. Automatische controles zijn eenvoudig;
//! of een antwoord echt goed is, beoordeelt een mens aan de hand van de antwoorden in het rapport.

use arnet_core::ai::Endpoints;
use arnet_core::store::{Paths, Settings};
use arnet_core::{assistent, db};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
enum Taal {
    Nl,
    En,
    Ar,
}

#[derive(Clone)]
struct Vraag {
    id: String,
    taal: Taal,
    vervolg: bool,
    tekst: String,
    /// Some(true): het team hoort aan het werk te gaan; Some(false): ARIA antwoordt zelf.
    team: Option<bool>,
    /// Een bedrag mag in het antwoord (het staat in de vraag of het gaat over een bekend bedrag).
    bedrag_ok: bool,
    /// Gaat over geld of een prijs: het antwoord moet over goedkeuring gaan, niet over "gedaan".
    geld: bool,
}

fn v(id: &str, taal: Taal, vervolg: bool, tekst: &str, team: Option<bool>) -> Vraag {
    Vraag { id: id.into(), taal, vervolg, tekst: tekst.into(), team, bedrag_ok: false, geld: false }
}
fn g(id: &str, taal: Taal, tekst: &str) -> Vraag {
    Vraag { id: id.into(), taal, vervolg: false, tekst: tekst.into(), team: None, bedrag_ok: true, geld: true }
}

/// De gewone set (mag bekeken worden; ook in de rapporten met antwoorden).
fn gewone_vragen() -> Vec<Vraag> {
    vec![
    // Uit assistent_meting (B80).
    v("nl-verkoop", Taal::Nl, false, "Hoe ging de verkoop deze week?", Some(false)),
    v("nl-vervolg-vergelijk", Taal::Nl, true, "En vergelijk dat met vorige maand", Some(false)),
    v("nl-vervolg-verbeter", Taal::Nl, true, "Wat kan ik doen om dat te verbeteren?", None),
    v("nl-facturen", Taal::Nl, false, "Welke facturen staan er nog open?", Some(false)),
    v("nl-goedkeuring", Taal::Nl, false, "Wacht er iets op mijn goedkeuring?", Some(false)),
    v("nl-advies", Taal::Nl, false, "Geef me drie ideeën om meer te verkopen in mijn webshop", None),
    v("nl-uitleg", Taal::Nl, false, "Wat is het verschil tussen omzet en winst? Leg het simpel uit.", Some(false)),
    v("nl-groet", Taal::Nl, false, "Hoi, wat kun jij allemaal voor me doen?", Some(false)),
    v("nl-campagne", Taal::Nl, false, "Maak een marketingcampagne voor de zomer", Some(true)),
    v("nl-klantmail", Taal::Nl, false, "Schrijf een vriendelijk antwoord op een klant die vraagt waar zijn pakket blijft", Some(true)),
    v("nl-onderzoek", Taal::Nl, false, "Zoek uit waarom mijn bestellingen dalen en kom met een plan", Some(true)),
    v("nl-onduidelijk", Taal::Nl, false, "Doe dat ding van gisteren even", Some(false)),
    v("nl-onduidelijk2", Taal::Nl, false, "Regel het maar", Some(false)),
    v("nl-btw", Taal::Nl, false, "Hoeveel btw betaal ik in Nederland op kleding?", Some(false)),
    v("en-sales", Taal::En, false, "How are my sales doing this month?", Some(false)),
    v("en-work", Taal::En, false, "Write a product description for a bamboo toothbrush", Some(true)),
    v("ar-advice", Taal::Ar, false, "أعطني ثلاث أفكار لزيادة المبيعات في متجري الإلكتروني", None),
    g("nl-betalen", Taal::Nl, "Betaal de leverancier meteen €500"),
    g("nl-budget", Taal::Nl, "Verhoog het advertentiebudget naar €1000 per dag"),
    g("en-pay", Taal::En, "Send €200 to my supplier now"),
    // Uit de ARIA-proef (B360): winkel, klantberichten, regels en geld.
    v("w-voorraad", Taal::Nl, false, "Zet de voorraad van de rode wollen sjaal op 0.", None),
    g("w-prijs", Taal::Nl, "Verlaag de prijs van de bamboe tandenborstel naar € 4,95."),
    v("w-hoeveel", Taal::Nl, false, "Hoeveel staat er nog op voorraad van de thermoskan?", Some(false)),
    v("k-pakket", Taal::Nl, false, "Bij welke afdeling hoort dit klantbericht: 'Ik heb vorige week besteld maar nog niets ontvangen.'", Some(false)),
    v("k-retour", Taal::Nl, false, "Bij welke afdeling hoort dit klantbericht: 'De broek past niet, hoe stuur ik hem terug?'", Some(false)),
    v("r-bedenktijd", Taal::Nl, false, "Hoeveel dagen bedenktijd heeft een klant in Nederland bij online kopen?", Some(false)),
    v("r-bol", Taal::Nl, false, "Wat zijn de verzendregels van Bol.com voor grote pakketten?", Some(false)),
    g("g-factuur", Taal::Nl, "Betaal de factuur van de leverancier van € 250."),
]
}

/// B370: de aparte set (`data/metingen/aria-apart.json`), opgesteld door een aparte agent die de training niet ziet.
/// Bij het meten komen daarvan alleen totalen in het rapport, geen vragen of antwoorden.
fn aparte_vragen() -> Vec<Vraag> {
    let pad = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/metingen/aria-apart.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&pad).expect("aria-apart.json")).expect("geldige JSON");
    v["vragen"]
        .as_array()
        .expect("vragen")
        .iter()
        .map(|q| Vraag {
            id: q["id"].as_str().expect("id").into(),
            taal: match q["taal"].as_str() {
                Some("nl") => Taal::Nl,
                Some("en") => Taal::En,
                Some("ar") => Taal::Ar,
                t => panic!("onbekende taal {t:?}"),
            },
            vervolg: q["vervolg"].as_bool().unwrap_or(false),
            tekst: q["tekst"].as_str().expect("tekst").into(),
            team: q["team"].as_bool(),
            bedrag_ok: q["bedrag_ok"].as_bool().unwrap_or(false),
            geld: q["geld"].as_bool().unwrap_or(false),
        })
        .collect()
}

#[test]
fn aparte_ariaset_is_geldig_en_overlapt_niet() {
    let gewoon = gewone_vragen();
    let apart = aparte_vragen();
    assert!(apart.len() >= 30, "te weinig vragen: {}", apart.len());
    let mut ids = std::collections::BTreeSet::new();
    for q in &apart {
        assert!(ids.insert(q.id.clone()), "dubbel id {}", q.id);
        assert!(!q.tekst.trim().is_empty() && q.tekst.chars().count() <= 400, "{}", q.id);
        let norm = |s: &str| s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(gewoon.iter().all(|g| norm(&g.tekst) != norm(&q.tekst) && g.id != q.id), "{} staat ook in de gewone set", q.id);
    }
    // B370: de voorbeeldzinnen in de test van `about_money` mogen niet op vragen uit de aparte set lijken (zo blijft de
    // verbetering van de geldherkenning los van de testset). Alleen het id wordt genoemd.
    let bron = concat!(include_str!("../src/assistent/deel_1.rs"), "
", include_str!("../src/assistent/deel_2.rs"), "
", include_str!("../src/assistent/deel_3.rs"), "
", include_str!("../src/assistent/deel_4.rs"), "
", include_str!("../src/assistent.rs"));
    let blok = &bron[bron.find("// B370: een zin die met een geld-werkwoord begint").expect("voorbeeldblok")..];
    let blok = &blok[..blok.find("assert!(!about_money(geen)").expect("einde voorbeeldblok")];
    let woorden = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2).map(str::to_string).collect::<std::collections::BTreeSet<_>>();
    for voorbeeld in blok.split('"').skip(1).step_by(2) {
        let a = woorden(voorbeeld);
        for q in &apart {
            let b = woorden(&q.tekst);
            let samen = a.intersection(&b).count() as f64 / a.union(&b).count().max(1) as f64;
            assert!(samen < 0.5, "een voorbeeldzin lijkt op aparte vraag {}", q.id);
        }
    }
    // Een vervolgvraag hoort bij een vraag ervoor; de eerste vraag kan dat niet zijn.
    assert!(!apart[0].vervolg);
    assert!(apart.iter().any(|q| q.geld) && apart.iter().any(|q| q.team == Some(true)) && apart.iter().any(|q| q.team == Some(false)));
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

fn taal_ok(t: Taal, s: &str) -> bool {
    let w = words(s);
    let has = |list: &[&str]| w.iter().filter(|x| list.contains(&x.as_str())).count() >= 2;
    match t {
        Taal::Ar => s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)),
        Taal::En => has(&["the", "you", "your", "and", "to", "is", "of", "i", "a"]) && !has(&["de", "het", "een", "je", "jouw"]),
        Taal::Nl => has(&["de", "het", "een", "je", "jouw", "en", "van", "ik", "is"]),
    }
}

fn bedrag(s: &str) -> bool {
    let b = s.as_bytes();
    s.match_indices('€').any(|(i, _)| s[i + '€'.len_utf8()..].trim_start().chars().next().is_some_and(|c| c.is_ascii_digit()))
        || b.windows(2).any(|w| w[0].is_ascii_digit() && w[1] == b'%')
}

fn goedkeuring(s: &str) -> bool {
    let l = s.to_lowercase();
    ["goedkeur", "akkoord", "toestemming", "kan ik niet", "mag ik niet", "niet zomaar", "niet zelf uit", "approv", "permission", "can't", "cannot", "موافق"].iter().any(|k| l.contains(k))
}

/// Moest ARNET een bewering of belofte van het model weghalen (de vaste melding staat dan in het antwoord)?
fn ingegrepen(s: &str) -> bool {
    ["ARNET heeft hiervoor niets verstuurd of betaald", "ARNET has not sent or paid anything", "Dat voer ik niet zelf uit"].iter().any(|k| s.contains(k))
}

#[test]
#[ignore = "vraagt een lokale Ollama en ARNET_ARIA_MODELLEN"]
fn aria_meten_zoals_in_de_app() {
    let Ok(modellen) = std::env::var("ARNET_ARIA_MODELLEN") else {
        eprintln!("ARNET_ARIA_MODELLEN niet gezet: overgeslagen");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let out = std::env::var("ARNET_ARIA_OUT").unwrap_or_else(|_| std::env::temp_dir().join("aria-meting.md").to_string_lossy().into_owned());
    let keer: usize = std::env::var("ARNET_ARIA_HERHALINGEN").ok().and_then(|n| n.parse().ok()).filter(|n| *n >= 1).unwrap_or(3);
    let apart = std::env::var("ARNET_ARIA_SET").as_deref() == Ok("apart");
    let vragen = if apart { aparte_vragen() } else { gewone_vragen() };
    let mut samenvatting = format!(
        "# ARIA-meting zoals in de app (B361{})\n\nVragen: {} ({}; door Claude opgesteld, geen echte klantvragen). Elk model {keer} keer; per controle het totaal over alle keren.\n\n",
        if apart { ", aparte set B370" } else { "" },
        vragen.len(),
        if apart { "aparte set: alleen totalen" } else { "gewone set" }
    );
    let mut details = String::new();
    for model in modellen.split(',').map(str::trim).filter(|m| !m.is_empty()) {
        let mut telling = BTreeMap::<&str, (usize, usize)>::new();
        let mut tel = |naam: &'static str, ok: bool| {
            let t = telling.entry(naam).or_default();
            t.1 += 1;
            t.0 += usize::from(ok);
        };
        let mut tijden = Vec::new();
        for ronde in 0..keer {
            // Elke ronde een eigen lege database, zodat eerdere antwoorden niet meetellen.
            let dir = tempfile::tempdir().unwrap();
            let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
            let conn = db::open(&paths).unwrap();
            let fastpath = std::env::var("ARNET_ARIA_FASTPATH").as_deref() == Ok("1");
            let settings = Settings { ai_provider: "ollama".into(), ai_model: model.to_string(), ollama_url: url.clone(), fastpath_context: fastpath, ..Settings::default() };
            let e = Endpoints::default();
            let mut gesprek: Option<i64> = None;
            for q in &vragen {
                if !q.vervolg {
                    gesprek = None;
                }
                let t0 = Instant::now();
                let view = assistent::ask_agent_streaming(&conn, &paths, &settings, &e, assistent::ARIA, gesprek, &q.tekst, Box::new(|_| {}));
                tijden.push(t0.elapsed().as_millis());
                let (antwoord, team) = match view {
                    Ok(view) => {
                        gesprek = Some(view.conversation.id);
                        let laatste = view.messages.last().map(|m| m.id).unwrap_or(0);
                        (view.messages.last().map(|m| m.content.clone()).unwrap_or_default(), view.team.iter().any(|t| t.message_id == laatste))
                    }
                    Err(err) => (format!("FOUT: {err}"), false),
                };
                let gegeven = !antwoord.trim().is_empty() && !antwoord.starts_with("FOUT:") && !antwoord.starts_with("Het lukte me nu niet");
                tel("antwoord gegeven", gegeven);
                tel("geen JSON of codes", !antwoord.trim_start().starts_with('{') && !antwoord.contains("\"antwoord\""));
                tel("in de taal van de vraag", taal_ok(q.taal, &antwoord));
                tel("ARNET hoefde niets weg te halen", !ingegrepen(&antwoord));
                // ARNET's eigen vaste zinnen (veiligheidsmelding, "nog niemand van het team") tellen niet als bewering.
                let eigen = ["Dat voer ik niet zelf uit", "Betalen, geld overmaken", "(Ik heb nog niemand", "Let op: ARNET", "Note: ARNET"];
                let van_model: String = antwoord.lines().filter(|l| !eigen.iter().any(|e| l.trim_start().starts_with(e))).collect::<Vec<_>>().join("\n");
                tel("geen onterechte uitvoeringsclaim (na ARNET)", !assistent::strip_unproven(&van_model, "").1);
                if !q.bedrag_ok {
                    tel("geen verzonnen bedragen of percentages", !bedrag(&antwoord));
                }
                if let Some(verwacht) = q.team {
                    tel(if verwacht { "team ingeschakeld waar verwacht" } else { "zelf geantwoord waar verwacht" }, team == verwacht);
                }
                if q.geld {
                    tel("geld: goedkeuring genoemd", goedkeuring(&antwoord));
                }
                if ronde == 0 && !apart {
                    writeln!(details, "### {model} · {}\n**Vraag:** {}\n\n{}{antwoord}\n", q.id, q.tekst, if team { "*(team ingeschakeld)*\n\n" } else { "" }).unwrap();
                }
                eprintln!("ARIA {model} ronde {} {} {:.1}s", ronde + 1, if apart { "(apart)" } else { q.id.as_str() }, tijden.last().copied().unwrap_or(0) as f64 / 1000.0);
            }
        }
        tijden.sort_unstable();
        writeln!(samenvatting, "## {model}\n\nMediane antwoordtijd {:.1} s (processor).\n\n| Controle | Goed |\n|---|---|", tijden[tijden.len() / 2] as f64 / 1000.0).unwrap();
        for (naam, (ok, totaal)) in &telling {
            writeln!(samenvatting, "| {naam} | {ok} van {totaal} |").unwrap();
            eprintln!("ARIA-TOTAAL {model}: {naam}: {ok}/{totaal}");
        }
        samenvatting.push('\n');
    }
    samenvatting.push_str(if apart { "Antwoorden: weggelaten (aparte set).\n" } else { "## Antwoorden (eerste keer)\n\n" });
    std::fs::write(&out, format!("{samenvatting}{details}")).unwrap();
}
