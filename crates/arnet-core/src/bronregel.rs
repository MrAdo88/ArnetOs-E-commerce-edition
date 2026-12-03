//! Bronregel onder een antwoord (B400, ARIA's wens uit het interview, `docs/ARIA-FEEDBACK.md`).
//!
//! Noemt het taalmodel getallen of bedragen, dan zegt ARNET zelf (niet het taalmodel) waar die vandaan komen. Alleen
//! bronnen waarvan een getal echt in het antwoord staat, worden genoemd: feiten die ARNET bij deze vraag meegaf
//! (`brain_core::feiten`), goedgekeurde kennis, de eigen woorden van de gebruiker. Komt geen enkel getal uit een bron,
//! dan staat er eerlijk "eigen inschatting van het taalmodel" (met bijlagen erbij: "mogelijk uit je bijlage"). Staan
//! sommige getallen nergens, dan staat dat erbij. Geen getallen: geen regel.

/// Een getal als vaste tekst, los van de schrijfwijze: "€1.200,50", "1200.5" en "1.200,50" worden "1200.5";
/// "€69,00", "€69,-" en "69" worden "69". `None` voor iets dat geen getal is.
fn waarde(ruw: &str) -> Option<String> {
    let s = ruw.trim_matches(|c: char| !c.is_ascii_digit());
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) {
        return None;
    }
    let (punten, kommas) = (s.matches('.').count(), s.matches(',').count());
    let na = |sep: char| s.rsplit(sep).next().map_or(0, str::len);
    let genormaliseerd = match (punten, kommas) {
        (0, 0) => s.to_string(),
        // Nederlands "1.200,50" of Engels "1,200.50": het laatste teken is de decimaal.
        (_, _) if punten > 0 && kommas > 0 => {
            if s.rfind(',') > s.rfind('.') { s.replace('.', "").replace(',', ".") } else { s.replace(',', "") }
        }
        // Eén scheidingsteken met precies 3 cijfers erachter (en niet "0,500"): duizendtallen.
        _ => {
            let sep = if kommas > 0 { ',' } else { '.' };
            let duizend = na(sep) == 3 && (punten + kommas > 1 || !s.starts_with('0'));
            if duizend { s.replace(sep, "") } else if punten + kommas == 1 { s.replace(',', ".") } else { return None }
        }
    };
    let n: f64 = genormaliseerd.parse().ok()?;
    let mut t = format!("{n:.2}");
    while t.contains('.') && (t.ends_with('0') || t.ends_with('.')) {
        t.pop();
    }
    Some(t)
}

/// Alle getallen in een tekst. Een los klein getal (onder de 10, zonder € of %) telt niet: dat is meestal een
/// opsomming of "2 stappen". Een genummerde regel ("10. Kies …") ook niet. Datums ("2026-11-19") worden losse delen.
pub fn getallen(tekst: &str) -> Vec<String> {
    let mut uit = Vec::new();
    for regel in tekst.lines() {
        let regel = regel.trim_start();
        // "10. Kies …" of "3) Open …": het nummer van de opsomming overslaan.
        let regel = match regel.find(|c: char| !c.is_ascii_digit()) {
            Some(i) if i > 0 && regel[i..].starts_with(['.', ')']) && regel[i + 1..].starts_with(' ') => &regel[i + 1..],
            _ => regel,
        };
        let tekens: Vec<char> = regel.chars().collect();
        let mut i = 0;
        while i < tekens.len() {
            if !tekens[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let begin = i;
            while i < tekens.len() && (tekens[i].is_ascii_digit() || (matches!(tekens[i], '.' | ',') && tekens.get(i + 1).is_some_and(char::is_ascii_digit))) {
                i += 1;
            }
            let stuk: String = tekens[begin..i].iter().collect();
            let ervoor = tekens[..begin].iter().rev().find(|c| !c.is_whitespace() && **c != '*');
            let erna = tekens[i..].iter().find(|c| !c.is_whitespace() && **c != '*');
            let bedrag = ervoor.is_some_and(|c| matches!(c, '€' | '$')) || erna.is_some_and(|c| *c == '%');
            // Onderdeel van een woord of code ("B208", "v0.24", "qwen3"): geen getal.
            if begin > 0 && tekens[begin - 1].is_alphabetic() {
                continue;
            }
            if let Some(w) = waarde(&stuk) {
                let klein = w.parse::<f64>().is_ok_and(|n| n < 10.0);
                if (bedrag || !klein) && !uit.contains(&w) {
                    uit.push(w);
                }
            }
        }
    }
    uit
}

/// Bekende labels van `brain_core::feiten::verzamel`; een andere regel uit de winkel heet "productgegevens".
const LABELS: [&str; 15] = [
    "Actielogboek vandaag", "Automatiseringen & routines", "Bedrijfscontext per winkel", "Best verkopende producten", "Bestelling",
    "Facturen", "Goedkeuringen", "Hardware van deze computer", "Producten", "Taken", "Verkoop deze maand", "Verkoop deze week",
    "Verkoop vandaag", "WooCommerce", "bol.com",
];

fn label_van(regel: &str, en: bool) -> String {
    let kaal = regel.trim_start().trim_start_matches("- ");
    let voor = kaal.split([':', '(']).next().unwrap_or_default().trim();
    if let Some(l) = LABELS.iter().find(|l| voor == **l || voor.starts_with(&format!("{l} "))) {
        return (*l).to_string();
    }
    if en { "product data from your shop".into() } else { "productgegevens uit je winkel".into() }
}

fn over_winkel(regel: &str) -> bool {
    let l = regel.to_lowercase();
    ["verkoop", "product", "bestelling", "omzet", "winkel", "voorraad", "shopify", "€"].iter().any(|w| l.contains(w))
}

/// De bronregel, of `None` als het antwoord geen getallen noemt. `antwoord` is alleen de tekst van het taalmodel
/// (zonder wat ARNET er zelf onder zet). `bijlagen`: aantal bijlagen en foto's bij deze vraag. `winkel_opgehaald`:
/// tijdstip (UTC, RFC 3339) van de laatste ophaalronde bij de winkel. `en`: Engels in plaats van Nederlands.
pub fn regel(antwoord: &str, feiten: &str, kennis: &str, bijlagen: usize, eigen_woorden: &str, winkel_opgehaald: Option<&str>, en: bool) -> Option<String> {
    let in_antwoord = getallen(antwoord);
    if in_antwoord.is_empty() {
        return None;
    }
    let mut bronnen: Vec<String> = Vec::new();
    let mut gevonden: Vec<&String> = Vec::new();
    let mut winkel = false;
    for regel in feiten.lines().filter(|r| !r.trim().is_empty()) {
        let hier = getallen(regel);
        let raak: Vec<&String> = in_antwoord.iter().filter(|g| hier.contains(g)).collect();
        if raak.is_empty() {
            continue;
        }
        gevonden.extend(raak);
        let label = label_van(regel, en);
        if !bronnen.contains(&label) {
            bronnen.push(label);
        }
        winkel |= over_winkel(regel);
    }
    if bronnen.len() > 5 {
        let meer = bronnen.len() - 5;
        bronnen.truncate(5);
        bronnen.push(if en { format!("{meer} more") } else { format!("nog {meer} andere") });
    }
    if let (true, Some(tijd)) = (winkel, winkel_opgehaald) {
        if let Ok(t) = chrono::DateTime::parse_from_rfc3339(tijd) {
            let lokaal = t.with_timezone(&chrono::Local).format("%d-%m %H:%M");
            bronnen.push(if en { format!("shop data fetched {lokaal}") } else { format!("winkelgegevens opgehaald {lokaal}") });
        }
    }
    let uit_kennis: Vec<&String> = in_antwoord.iter().filter(|g| getallen(kennis).contains(g)).collect();
    if !uit_kennis.is_empty() {
        gevonden.extend(uit_kennis);
        bronnen.push(if en { "your approved knowledge and shop terms".into() } else { "jouw goedgekeurde kennis en winkelvoorwaarden".into() });
    }
    let uit_eigen: Vec<&String> = in_antwoord.iter().filter(|g| getallen(eigen_woorden).contains(g)).collect();
    if !uit_eigen.is_empty() {
        gevonden.extend(uit_eigen);
        bronnen.push(if en { "what you said yourself".into() } else { "jouw eigen opgave".into() });
    }
    let onbekend = in_antwoord.iter().filter(|g| !gevonden.contains(g)).count();
    let bijlage = match (bijlagen > 0 && onbekend > 0, en) {
        (false, _) => "",
        (true, false) => " Mogelijk uit je bijlage of foto: controleer dat zelf.",
        (true, true) => " Possibly from your attachment or photo: check it yourself.",
    };
    if bronnen.is_empty() {
        return Some(if en {
            format!("Source: the language model's own estimate, not your data in ARNET. Check it before you rely on it.{bijlage}")
        } else {
            format!("Bron: eigen inschatting van het taalmodel, niet uit je gegevens in ARNET. Controleer dit voordat je erop bouwt.{bijlage}")
        });
    }
    let extra = match (onbekend, en) {
        (0, _) => String::new(),
        (n, false) => format!(" Let op: {n} getal(len) staan niet in deze bronnen (eigen inschatting)."),
        (n, true) => format!(" Note: {n} number(s) are not in these sources (own estimate)."),
    };
    Some(if en { format!("Source: {}.{extra}{bijlage}", bronnen.join(", ")) } else { format!("Bron: {}.{extra}{bijlage}", bronnen.join(", ")) })
}

/// Haal een bronregel weg die het taalmodel zelf schreef: die zet ARNET eronder (anders twee, die elkaar tegenspreken).
pub fn zonder_eigen_bronregel(antwoord: &str) -> String {
    antwoord
        .lines()
        .filter(|r| {
            let l = r.trim().trim_start_matches(['*', '_', '(']).to_lowercase();
            !(l.starts_with("bron:") || l.starts_with("bronnen:") || l.starts_with("source:") || l.starts_with("sources:"))
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b400_getallen_los_van_de_schrijfwijze() {
        assert_eq!(getallen("€69,00 en €69,- en 69 euro"), vec!["69"]);
        assert_eq!(getallen("€1.200,50 of 1,200.50 of 1200.5"), vec!["1200.5"]);
        assert_eq!(getallen("**€149,85** en **38%**!"), vec!["149.85", "38"]);
        assert_eq!(getallen("Bestelling #1002 van 2026-11-19"), vec!["1002", "2026", "11", "19"]);
        assert_eq!(getallen("19 november 2026"), vec!["19", "2026"]);
        // Opsommingen, losse kleine getallen en codes tellen niet; een bedrag onder de 10 wel.
        assert!(getallen("1. Open de app\n10. Kies Instellingen\nIn 2 stappen, met B208 en qwen3").is_empty());
        assert_eq!(getallen("Inkoop €5,95 en 2,5%"), vec!["5.95", "2.5"]);
    }

    #[test]
    fn b400_geen_getallen_geen_regel() {
        assert_eq!(regel("Hoi! Waarmee kan ik je helpen?", "- Verkoop deze week: €120", "", 0, "hoi", None, false), None);
        assert_eq!(regel("1. Open de app\n2. Kies Instellingen", "", "", 0, "hoe?", None, false), None);
    }

    #[test]
    fn b400_alleen_bronnen_waarvan_een_getal_in_het_antwoord_staat() {
        let feiten = "- Verkoop vandaag: €0\n- Verkoop deze week: 3 bestellingen, €149,85\n- WooCommerce: niet gekoppeld";
        let r = regel("Je verkocht deze week voor **€149,85**.", feiten, "", 0, "hoe ging de verkoop?", Some("2026-12-02T13:05:00Z"), false).unwrap();
        assert!(r.starts_with("Bron: Verkoop deze week, winkelgegevens opgehaald "), "{r}");
        assert!(!r.contains("Verkoop vandaag") && !r.contains("WooCommerce") && !r.contains("Let op"), "{r}");
        // Een bestelling met een ISO-datum en een rond bedrag: alles gevonden.
        let feiten = "- Bestelling #1002 van 2026-11-19: €69,00, betaald. Producten: 1× Wollen plaid Oker (€69,00)";
        let r = regel("Bestelling #1002 van 19 november 2026 is betaald (€69).", feiten, "", 0, "is 1002 betaald?", None, false).unwrap();
        assert_eq!(r, "Bron: Bestelling, jouw eigen opgave.");
        // Productregels heten "productgegevens".
        let feiten = "Producten in de winkel (Shopify, uit de laatste ophaalronde): 20 producten.\n- Bamboe tandenborstel: €5,95, voorraad 12";
        let r = regel("De tandenborstel kost €5,95.", feiten, "", 0, "wat kost de tandenborstel?", None, false).unwrap();
        assert_eq!(r, "Bron: productgegevens uit je winkel.");
    }

    #[test]
    fn b400_eerlijk_bij_eigen_inschatting() {
        // Niets meegegeven, of wel feiten maar geen enkel getal eruit: eigen inschatting, zonder de feiten te noemen.
        let r = regel("De gemiddelde conversie is 2,5%.", "- Verkoop deze week: €149,85", "", 0, "wat is normaal?", None, false).unwrap();
        assert!(r.starts_with("Bron: eigen inschatting van het taalmodel") && !r.contains("Verkoop"), "{r}");
        // Deels: dan staat erbij hoeveel getallen nergens staan.
        let r = regel("Je verkocht €149,85 en de marge is 38%.", "- Verkoop deze week: €149,85", "", 0, "x", None, false).unwrap();
        assert!(r.starts_with("Bron: Verkoop deze week.") && r.contains("1 getal(len) staan niet in deze bronnen"), "{r}");
        // Een getal van de gebruiker zelf.
        let r = regel("Met €16 inkoop en €49,95 prijs is je marge €17,25.", "", "", 0, "inkoop €16, prijs €49,95", None, false).unwrap();
        assert!(r.starts_with("Bron: jouw eigen opgave.") && r.contains("1 getal(len) staan niet"), "{r}");
        // Een foto erbij: eerlijk "mogelijk uit je bijlage".
        let r = regel("Het totaal is €23,40.", "", "", 1, "wat is het totaal?", None, false).unwrap();
        assert!(r.starts_with("Bron: eigen inschatting") && r.ends_with("Mogelijk uit je bijlage of foto: controleer dat zelf."), "{r}");
    }

    #[test]
    fn b400_kennis_en_engels() {
        let r = regel("Returns within 14 days.", "", "Bekende kennis: retour binnen 14 dagen", 0, "returns?", None, true).unwrap();
        assert_eq!(r, "Source: your approved knowledge and shop terms.");
    }

    #[test]
    fn b400_eigen_bronregel_van_het_model_gaat_eruit() {
        assert_eq!(zonder_eigen_bronregel("Omzet €120.\n\n**Bron:** Shopify"), "Omzet €120.");
        assert_eq!(zonder_eigen_bronregel("De bron van je omzet is Shopify."), "De bron van je omzet is Shopify.");
    }
}
