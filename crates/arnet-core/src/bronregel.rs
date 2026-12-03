//! Bronregel onder een antwoord (B400, ARIA's wens uit het interview, `docs/ARIA-FEEDBACK.md`).
//!
//! Noemt een antwoord getallen of bedragen, dan zegt ARNET zelf (niet het taalmodel) waar die vandaan kunnen komen:
//! de feiten die ARNET bij deze vraag meegaf (regels "- Label: …" uit `brain_core::feiten`), goedgekeurde kennis,
//! bijlagen, of de eigen woorden van de gebruiker. Gaf ARNET niets mee, dan staat er eerlijk "eigen inschatting van het
//! taalmodel". Staan sommige getallen in geen van die bronnen, dan staat dat er ook bij. Geen getallen: geen regel
//! (een groet of uitleg krijgt geen ruis).

/// Getallen in een tekst, alleen de cijfers ("€1.200,50" → "120050"). Een los cijfer (1–9, vaak een opsomming) telt
/// niet mee.
fn getallen(tekst: &str) -> Vec<String> {
    let mut uit = Vec::new();
    for woord in tekst.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '/' | ':' | ';' | '“' | '”' | '"')) {
        let cijfers: String = woord.chars().filter(char::is_ascii_digit).collect();
        if cijfers.is_empty() || (cijfers.len() == 1 && !woord.contains(['€', '%', '$'])) {
            continue;
        }
        // Alleen woorden die echt een getal zijn (cijfers met scheidingstekens, valuta of procent), geen "B208" of "#1002x".
        if woord.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '€' | '%' | '$' | '-' | '+' | '#' | 'x' | '×')) {
            if !uit.contains(&cijfers) {
                uit.push(cijfers);
            }
        }
    }
    uit
}

/// Labels van de feitenregels die echt gegevens bevatten ("- Verkoop deze week: …"), zonder "niet beschikbaar".
fn feitlabels(feiten: &str) -> Vec<String> {
    let mut uit: Vec<String> = Vec::new();
    for regel in feiten.lines() {
        let Some(rest) = regel.trim_start().strip_prefix("- ") else { continue };
        let Some((label, waarde)) = rest.split_once(':') else { continue };
        let leeg = ["niet beschikbaar", "nog geen", "staan niet in arnet", "niet gekoppeld"].iter().any(|w| waarde.to_lowercase().contains(w));
        let label = label.trim();
        if leeg || label.is_empty() || label.chars().count() > 60 || uit.iter().any(|x| x == label) {
            continue;
        }
        uit.push(label.to_string());
    }
    uit
}

/// Over de winkel? Dan hoort de tijd van de laatste ophaalronde erbij.
fn over_winkel(labels: &[String]) -> bool {
    labels.iter().any(|l| {
        let l = l.to_lowercase();
        ["verkoop", "product", "bestelling", "omzet", "winkel", "voorraad", "shopify", "best verkopende"].iter().any(|w| l.contains(w))
    })
}

/// De bronregel, of `None` als het antwoord geen getallen noemt.
/// `eigen_woorden`: wat de gebruiker in dit gesprek zelf schreef. `winkel_opgehaald`: tijdstip (UTC) van de laatste
/// ophaalronde bij de winkel, als die er is.
pub fn regel(antwoord: &str, feiten: &str, kennis: &str, bijlagen: usize, eigen_woorden: &str, winkel_opgehaald: Option<&str>, en: bool) -> Option<String> {
    let in_antwoord = getallen(antwoord);
    if in_antwoord.is_empty() {
        return None;
    }
    let labels = feitlabels(feiten);
    let mut bronnen: Vec<String> = labels.iter().take(5).cloned().collect();
    if labels.len() > 5 {
        bronnen.push(if en { format!("{} more", labels.len() - 5) } else { format!("nog {} andere", labels.len() - 5) });
    }
    if let (true, Some(tijd)) = (over_winkel(&labels), winkel_opgehaald) {
        let lokaal = chrono::DateTime::parse_from_rfc3339(tijd).map(|t| t.with_timezone(&chrono::Local).format("%d-%m %H:%M").to_string()).unwrap_or_default();
        if !lokaal.is_empty() {
            bronnen.push(if en { format!("shop data fetched {lokaal}") } else { format!("winkelgegevens opgehaald {lokaal}") });
        }
    }
    if !kennis.trim().is_empty() {
        bronnen.push(if en { "your approved knowledge and shop terms".into() } else { "jouw goedgekeurde kennis en winkelvoorwaarden".into() });
    }
    if bijlagen > 0 {
        bronnen.push(if en { "your attachment(s)".into() } else { "jouw bijlage(n)".into() });
    }
    let bekend: Vec<String> = getallen(&format!("{feiten}\n{kennis}\n{eigen_woorden}"));
    let eigen: Vec<String> = getallen(eigen_woorden);
    if in_antwoord.iter().any(|g| eigen.contains(g)) {
        bronnen.push(if en { "what you said yourself".into() } else { "jouw eigen opgave".into() });
    }
    let onbekend = in_antwoord.iter().filter(|g| !bekend.contains(g)).count();
    if bronnen.is_empty() {
        return Some(if en {
            "Source: the language model's own estimate, not your data in ARNET. Check it before you rely on it.".into()
        } else {
            "Bron: eigen inschatting van het taalmodel, niet uit je gegevens in ARNET. Controleer dit voordat je erop bouwt.".into()
        });
    }
    let extra = match (onbekend, en) {
        (0, _) => String::new(),
        (n, false) => format!(" Let op: {n} getal(len) staan niet in deze bronnen (eigen inschatting)."),
        (n, true) => format!(" Note: {n} number(s) are not in these sources (own estimate)."),
    };
    Some(if en { format!("Source: {}.{extra}", bronnen.join(", ")) } else { format!("Bron: {}.{extra}", bronnen.join(", ")) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b400_geen_getallen_geen_regel() {
        assert_eq!(regel("Hoi! Waarmee kan ik je helpen?", "- Verkoop deze week: €120", "", 0, "hoi", None, false), None);
        // Een opsomming met losse cijfers telt niet.
        assert_eq!(regel("1. Open de app\n2. Kies Instellingen", "", "", 0, "hoe?", None, false), None);
    }

    #[test]
    fn b400_bronnen_uit_de_meegegeven_feiten() {
        let feiten = "- Verkoop deze week: 3 bestellingen, €149,85\n- Producten: Bamboe tandenborstel €5,95\n- WooCommerce: niet gekoppeld";
        let r = regel("Je verkocht deze week voor €149,85.", feiten, "", 0, "hoe ging de verkoop?", Some("2026-12-02T13:05:00Z"), false).unwrap();
        assert!(r.starts_with("Bron: Verkoop deze week, Producten, winkelgegevens opgehaald "), "{r}");
        assert!(!r.contains("WooCommerce") && !r.contains("Let op"), "{r}");
    }

    #[test]
    fn b400_eerlijk_bij_eigen_inschatting() {
        // Niets meegegeven: eigen inschatting.
        let r = regel("De gemiddelde conversie is 2,5%.", "(geen cijfers nodig)", "", 0, "wat is normaal?", None, false).unwrap();
        assert!(r.starts_with("Bron: eigen inschatting van het taalmodel"), "{r}");
        // Wel feiten, maar een getal dat er niet in staat: dat staat erbij.
        let r = regel("Je verkocht €149,85 en de marge is 38%.", "- Verkoop deze week: €149,85", "", 0, "x", None, false).unwrap();
        assert!(r.contains("Verkoop deze week") && r.contains("1 getal(len) staan niet in deze bronnen"), "{r}");
        // Het getal kwam van de gebruiker zelf.
        let r = regel("Met een inkoop van €16 en een prijs van €49,95 is je marge €17,25.", "", "", 0, "inkoop €16, prijs €49,95", None, false).unwrap();
        assert!(r.starts_with("Bron: jouw eigen opgave.") && r.contains("1 getal(len) staan niet"), "{r}");
    }

    #[test]
    fn b400_kennis_bijlagen_en_engels() {
        let r = regel("Retour binnen 14 dagen.", "", "Bekende kennis: retour binnen 14 dagen", 1, "retour?", None, true).unwrap();
        assert_eq!(r, "Source: your approved knowledge and shop terms, your attachment(s).");
    }
}
