//! B548: ARIA lost een probleem op tot het bewezen is (fase 3 van "niet opgeven", na B535 en B536).
//!
//! Bij een probleem (een fout, een test die faalt, een programma dat niet werkt) is een oplossing pas **bewezen** als
//! na de laatste wijziging een test slaagt: een testopdracht in de terminal (`npm test`, `cargo test`, `pytest`, …),
//! de vaste ArnetOS-tests, of dezelfde opdracht die eerst faalde en nu wel lukt. ARNET leest dat zelf uit de echte
//! uitkomsten in het gesprek, niet uit wat het model zegt.
//! - Faalt de test na een wijziging en geeft ARIA geen nieuwe stap, dan bedenkt ze meteen een **andere aanpak**
//!   (foutmelding opzoeken, de code lezen, een andere wijziging): [`herkansing`].
//! - Is er gewijzigd maar nog niet getest, dan stelt ze eerst de test voor.
//! - Begrensd: hooguit [`MAX_POGINGEN`] wijzigingen en [`MAX_HERKANSINGEN`] extra AI-aanroepen per vraag; daarna een
//!   eerlijke [`tussenstand`].
//!
//! Elke wijziging en elke opdracht blijft op de klik van de gebruiker wachten, zoals altijd.

/// Begin van een antwoord waarmee ARIA na een mislukte test verder gaat.
pub const HERKANSING_KOP: &str = "Nog niet opgelost";
/// Hooguit zoveel toegepaste wijzigingen per vraag; daarna een tussenstand.
pub const MAX_POGINGEN: usize = 5;
/// Hooguit zoveel herkansingen (elk één extra AI-aanroep) per vraag.
pub const MAX_HERKANSINGEN: usize = 3;

/// Opdrachten die als test gelden (begin van de opdracht, kleine letters).
const TESTOPDRACHTEN: &[&str] = &[
    "npm test", "npm run test", "npm t", "npx vitest", "npx jest", "yarn test", "pnpm test", "pnpm run test", "bun test", "vitest", "jest",
    "cargo test", "cargo nextest", "pytest", "python -m pytest", "py -m pytest", "python -m unittest", "go test", "dotnet test", "mvn test",
    "./mvnw test", "gradle test", "./gradlew test", "gradlew test", "phpunit", "vendor/bin/phpunit", "composer test", "rspec", "bundle exec rspec",
    "rake test", "mix test", "swift test", "ctest", "make test", "make check", "deno test", "flutter test", "dart test",
];

/// Is dit een testopdracht?
pub fn is_testopdracht(opdracht: &str) -> bool {
    let o = opdracht.trim().to_lowercase();
    TESTOPDRACHTEN.iter().any(|t| o == *t || o.starts_with(&format!("{t} ")))
}

/// Hoe het probleem er nu voor staat, volgens de echte uitkomsten.
#[derive(Clone, Debug, PartialEq)]
pub enum Stand {
    /// Nog niets gewijzigd.
    Geen,
    /// Gewijzigd, nog niet getest na de laatste wijziging.
    NietGetest,
    /// Na de laatste wijziging geslaagd: deze opdracht.
    Opgelost(String),
    /// Na de laatste wijziging mislukt: opdracht en de belangrijkste foutregels.
    Mislukt(String, Vec<String>),
}

/// Het probleem tot nu toe bij de laatste vraag.
#[derive(Clone, Debug, PartialEq)]
pub struct Probleem {
    pub stand: Stand,
    /// Toegepaste wijzigingen (pogingen), met per poging de gewijzigde bestanden.
    pub pogingen: Vec<String>,
}

#[derive(Debug)]
enum Uitkomst {
    Wijziging(String),
    Run { opdracht: String, gelukt: bool, fouten: Vec<String> },
}

fn foutregels(tekst: &str) -> Vec<String> {
    const SIGNAAL: &[&str] = &["error", "fout", "fail", "panicked", "assert", "exception", "traceback", "expected", "verwacht", "✗", "×", "cannot", "not found", "undefined"];
    let mut uit: Vec<String> = Vec::new();
    for l in tekst.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let k = l.to_lowercase();
        if SIGNAAL.iter().any(|s| k.contains(s)) && !k.starts_with("terminal:") && !uit.iter().any(|u| u == l) {
            uit.push(l.chars().take(160).collect());
        }
        if uit.len() == 4 {
            break;
        }
    }
    uit
}

fn lees_een(c: &str) -> Option<Uitkomst> {
    let c = c.trim_start();
    let eerste = c.lines().next().unwrap_or("");
    // Een toegepaste wijziging (ArnetOS of werkmap) of een teruggezet bestand: alleen ARNET's eigen meldingen.
    if eerste.contains("(gecontroleerd op schijf)")
        && (c.starts_with("ArnetOS-bestand \"") && (eerste.contains("bijgewerkt") || eerste.contains("teruggezet"))
            || c.starts_with("Bestand \"") && (eerste.contains("in je werkmap") || eerste.contains("teruggezet")))
    {
        let pad = c.split('"').nth(1).unwrap_or("").to_string();
        return Some(Uitkomst::Wijziging(pad));
    }
    // De vaste ArnetOS-tests: "cargo test …: GESLAAGD (…)" op de eerste regel.
    if is_testopdracht(eerste.split(':').next().unwrap_or("")) && (eerste.contains(": GESLAAGD (") || eerste.contains(": MISLUKT (") || eerste.contains(": afgebroken na")) {
        let gelukt = eerste.contains(": GESLAAGD (");
        let opdracht = eerste.split(':').next().unwrap_or("").trim().to_string();
        return Some(Uitkomst::Run { opdracht, gelukt, fouten: if gelukt { Vec::new() } else { foutregels(&c[eerste.len()..]) } });
    }
    // Een terminalopdracht (ook "ARIA voerde dit zelf uit …" ervoor): "Terminal: klaar (code 0)." en "> opdracht".
    let pos = c.find("Terminal: ")?;
    let t = &c[pos..];
    let kop = t.lines().next().unwrap_or("");
    let opdracht = t.lines().find_map(|l| l.strip_prefix("> ")).unwrap_or("").trim().to_string();
    if opdracht.is_empty() {
        return None;
    }
    let gelukt = kop.starts_with("Terminal: klaar (code 0)");
    let rest: String = t.lines().skip_while(|l| !l.starts_with("> ")).skip(1).collect::<Vec<_>>().join("\n");
    Some(Uitkomst::Run { opdracht, gelukt, fouten: if gelukt { Vec::new() } else { foutregels(&rest) } })
}

/// Lees de uitkomsten (in volgorde) sinds de vraag.
pub fn lees(uitkomsten: &[&str]) -> Probleem {
    let mut pogingen: Vec<String> = Vec::new();
    let mut stand = Stand::Geen;
    // Opdrachten die faalden vóór de laatste wijziging: lukken ze daarna, dan is dat ook bewijs.
    let mut faalde: Vec<String> = Vec::new();
    let mut voor_wijziging: Vec<String> = Vec::new();
    for u in uitkomsten.iter().filter_map(|c| lees_een(c)) {
        match u {
            Uitkomst::Wijziging(pad) => {
                // Meerdere bestanden direct na elkaar horen bij dezelfde poging.
                if stand == Stand::NietGetest {
                    if let Some(l) = pogingen.last_mut() {
                        if !l.split(", ").any(|p| p == pad) {
                            l.push_str(&format!(", {pad}"));
                        }
                    }
                } else {
                    pogingen.push(pad);
                }
                voor_wijziging.append(&mut faalde.clone());
                stand = Stand::NietGetest;
            }
            Uitkomst::Run { opdracht, gelukt, fouten } => {
                let norm = opdracht.trim().to_lowercase();
                if !gelukt {
                    faalde.push(norm.clone());
                }
                if pogingen.is_empty() {
                    continue;
                }
                let telt = is_testopdracht(&opdracht) || voor_wijziging.contains(&norm);
                if !telt {
                    continue;
                }
                stand = if gelukt { Stand::Opgelost(opdracht) } else { Stand::Mislukt(opdracht, fouten) };
            }
        }
    }
    Probleem { stand, pogingen }
}

/// Het label onder een bewezen oplossing.
pub fn label(p: &Probleem) -> Option<String> {
    match &p.stand {
        Stand::Opgelost(o) => Some(format!(
            "Opgelost en bewezen: `{o}` slaagt na {} {}",
            p.pogingen.len(),
            if p.pogingen.len() == 1 { "wijziging" } else { "wijzigingen" }
        )),
        _ => None,
    }
}

fn eerdere(p: &Probleem) -> String {
    p.pogingen.iter().enumerate().map(|(i, b)| format!("{}. {b}", i + 1)).collect::<Vec<_>>().join("; ")
}

/// De opdracht aan ARIA als ze zonder nieuwe stap antwoordt terwijl het nog niet bewezen is.
pub fn herkansing(p: &Probleem) -> String {
    match &p.stand {
        Stand::Mislukt(o, fouten) => format!(
            "--- ARNET-controle (B548): NIET opgelost. Na je laatste wijziging faalt `{o}` nog{}. Eerdere pogingen (gewijzigde bestanden): {}. \
Geef niet op en herhaal geen eerdere poging: bedenk een ANDERE aanpak. Zoek de kern van de foutmelding op internet (internet_opzoeken), \
lees het betrokken stuk code, of stel een andere wijziging voor (arnet_code_wijzigen of werkmap_wijzigen). Begin je antwoord met \
'Nieuwe aanpak: ' en één zin wat je nu anders doet, en vraag één nieuwe stap aan. Zeg niet dat het opgelost is. ---",
            if fouten.is_empty() { String::new() } else { format!(": {}", fouten.join(" | ")) },
            eerdere(p),
        ),
        _ => "--- ARNET-controle (B548): je wijziging is nog NIET getest, dus niet bewezen. Stel nu de test voor die laat zien \
of het probleem weg is (terminal_opdracht met bijv. `npm test`, `cargo test` of `pytest`, of dezelfde opdracht die eerst faalde; \
voor ArnetOS zelf de vaste tests). Begin je antwoord met 'Nieuwe aanpak: ' en één zin. Zeg niet dat het opgelost is. ---"
            .to_string(),
    }
}

/// Het antwoord waarmee ARIA na een herkansing verder gaat.
pub fn verder(p: &Probleem, aanpak: &str) -> String {
    let aanpak = aanpak.trim();
    let aanpak = aanpak.strip_prefix("Nieuwe aanpak:").map(str::trim).unwrap_or(aanpak);
    let wat = match &p.stand {
        Stand::Mislukt(o, fouten) => format!(
            "`{o}` faalt nog na wijziging {}{}",
            p.pogingen.len(),
            fouten.first().map(|f| format!(": {f}")).unwrap_or_default()
        ),
        _ => format!("wijziging {} is nog niet getest", p.pogingen.len()),
    };
    format!("{HERKANSING_KOP} (poging {}): {wat}.\nNieuwe aanpak: {aanpak}", p.pogingen.len())
}

/// Eerlijke tussenstand als ARIA niet verder kan of mag.
pub fn tussenstand(p: &Probleem, reden: &str) -> String {
    let nog = match &p.stand {
        Stand::Mislukt(o, fouten) => format!(
            "`{o}` faalt nog{}",
            if fouten.is_empty() { String::new() } else { format!(" ({})", fouten.iter().take(2).cloned().collect::<Vec<_>>().join(" | ")) }
        ),
        _ => "de laatste wijziging is nog niet getest".to_string(),
    };
    format!(
        "(Tussenstand: nog niet opgelost, want {reden}. Geprobeerd: {}. Wat nog niet werkt: {nog}. Er is niets als opgelost gemeld; vraag gerust verder of geef meer informatie over de fout.)",
        if p.pogingen.is_empty() { "nog geen wijziging".to_string() } else { eerdere(p) },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIJZIG: &str = "Bestand \"src/som.js\" in je werkmap aangepast (gecontroleerd op schijf). Automatische back-up: 3.\n```diff\n-a\n+b\n```";
    const ROOD: &str = "Terminal: mislukt (code 1).\nMap: C:\\x\n> npm test\nFAIL src/som.test.js\n  ✗ telt op\n    Expected: 3\n    Received: 4";
    const GROEN: &str = "Terminal: klaar (code 0).\nMap: C:\\x\n> npm test\nTests: 3 passed";

    #[test]
    fn b548_testopdrachten() {
        assert!(is_testopdracht("npm test"));
        assert!(is_testopdracht("cargo test --lib som"));
        assert!(is_testopdracht("python -m pytest -q"));
        assert!(!is_testopdracht("npm install"));
        assert!(!is_testopdracht("npm testen-iets"));
        assert!(!is_testopdracht("del /s *"));
    }

    #[test]
    fn b548_stand_volgt_de_echte_uitkomsten() {
        assert_eq!(lees(&[ROOD]).stand, Stand::Geen, "eerst alleen het probleem gezien");
        assert_eq!(lees(&[ROOD, WIJZIG]).stand, Stand::NietGetest);
        let p = lees(&[ROOD, WIJZIG, ROOD]);
        match &p.stand {
            Stand::Mislukt(o, f) => {
                assert_eq!(o, "npm test");
                assert!(f.iter().any(|r| r.contains("FAIL src/som.test.js")) && f.iter().any(|r| r.contains("Expected: 3")), "{f:?}");
            }
            s => panic!("{s:?}"),
        }
        assert!(herkansing(&p).contains("ANDERE aanpak") && herkansing(&p).contains("1. src/som.js"));
        let p = lees(&[ROOD, WIJZIG, ROOD, WIJZIG, GROEN]);
        assert_eq!(p.stand, Stand::Opgelost("npm test".into()));
        assert_eq!(p.pogingen.len(), 2);
        assert_eq!(label(&p).unwrap(), "Opgelost en bewezen: `npm test` slaagt na 2 wijzigingen");
        // Een nieuwe wijziging na een groene test: weer niet getest.
        assert_eq!(lees(&[WIJZIG, GROEN, WIJZIG]).stand, Stand::NietGetest);
    }

    #[test]
    fn b548_dezelfde_opdracht_die_eerst_faalde_telt_als_bewijs_andere_niet() {
        let faalt = "Terminal: mislukt (code 1).\nMap: C:\\x\n> node app.js\nTypeError: x is undefined";
        let lukt = "ARIA voerde dit zelf uit, onder jouw goedkeuring voor deze taak (stoppen: de noodstop).\nTerminal: klaar (code 0).\nMap: C:\\x\n> node app.js\nok";
        assert_eq!(lees(&[faalt, WIJZIG, lukt]).stand, Stand::Opgelost("node app.js".into()));
        let ander = "Terminal: klaar (code 0).\nMap: C:\\x\n> dir\nbestanden";
        assert_eq!(lees(&[faalt, WIJZIG, ander]).stand, Stand::NietGetest, "een willekeurige opdracht bewijst niets");
        // De vaste ArnetOS-tests tellen ook.
        let arnet = "ArnetOS-bestand \"crates/arnet-core/src/a.rs\" bijgewerkt (gecontroleerd op schijf).";
        let tests = "cargo test (kern): GESLAAGD (12 s)";
        assert_eq!(lees(&[arnet, tests]).stand, Stand::Opgelost("cargo test (kern)".into()));
        // Twee bestanden direct na elkaar = één poging.
        let twee = "Bestand \"src/b.js\" in je werkmap aangepast (gecontroleerd op schijf).";
        assert_eq!(lees(&[WIJZIG, twee, ROOD]).pogingen, vec!["src/som.js, src/b.js".to_string()]);
    }

    #[test]
    fn b548_teksten() {
        let p = lees(&[ROOD, WIJZIG, ROOD]);
        let v = verder(&p, "Nieuwe aanpak: ik zoek de foutmelding op.");
        assert!(v.starts_with("Nog niet opgelost (poging 1): `npm test` faalt nog na wijziging 1: FAIL src/som.test.js.\nNieuwe aanpak: ik zoek de foutmelding op."), "{v}");
        let t = tussenstand(&p, "het maximum van 5 pogingen is bereikt");
        assert!(t.contains("nog niet opgelost") && t.contains("1. src/som.js") && t.contains("`npm test` faalt nog"), "{t}");
        assert!(herkansing(&lees(&[WIJZIG])).contains("nog NIET getest"));
    }
}
