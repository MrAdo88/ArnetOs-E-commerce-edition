//! Controle op beloofde voorstellen (Fase 4, vaardigheid 2).
//!
//! Belooft een antwoord van ARIA dat er een voorstel, kaart of knop klaarstaat,
//! terwijl er geen voorstel bij het antwoord hoort, dan geeft `corrigeer` een
//! korte eerlijke correctiezin terug. Pure functies, zonder neveneffecten.

/// De correctiezin die achter een loze belofte komt.
pub const CORRECTIE: &str =
    "Let op: bij dit antwoord staat geen voorstel of knop. Er is niets klaargezet; vraag het me opnieuw.";

/// Stukjes tekst (kleine letters) die beloven dat er iets klaarstaat.
const BELOFTES: &[&str] = &[
    "klik op toepassen",
    "klik op bevestigen",
    "klik op uitvoeren",
    "knop toepassen",
    "knop bevestigen",
    "knop uitvoeren",
    "je ziet het voorstel",
    "je ziet de wijziging",
    "je ziet de kaart",
    "als voorstel",
    "stel de wijziging nu voor",
    "stel ik nu voor",
    "ik stel nu voor",
];

/// Stukjes tekst die juist zeggen dat er (nog) niets klaarstaat.
const ONTKENNINGEN: &[&str] = &[
    "nog geen",
    "nog niets",
    "geen voorstel",
    "geen wijziging",
    "geen kaart",
    "geen knop",
    "niets klaar",
    "niet klaar",
    "niet voorgesteld",
];

/// Waar het om moet gaan voordat "staat klaar" een belofte is ("De koffie staat klaar" is er geen).
const ONDERWERPEN: &[&str] = &["voorstel", "wijziging", "kaart", "knop"];

fn zin_belooft(zin: &str) -> bool {
    if ONTKENNINGEN.iter().any(|o| zin.contains(o)) {
        return false;
    }
    // B572: ook "Daarna staat de testknop voor core klaar" herkennen (onderwerp tussen "staat" en "klaar").
    let staat_klaar = (zin.contains("staat klaar")
        || zin.contains("staan klaar")
        || (zin.contains("staat ") && (zin.ends_with("klaar") || zin.contains(" klaar")))
        || (zin.contains("staan ") && (zin.ends_with("klaar") || zin.contains(" klaar"))))
        && ONDERWERPEN.iter().any(|o| zin.contains(o));
    // Live gezien (18-12, na de eerste versie): "Ik stel nu de groene knop voor in index.html" en "Bevestig hem met
    // Toepassen", zonder voorstel erbij. De woorden staan dan niet naast elkaar, dus per zin op de losse delen letten.
    let knop = ["toepassen", "bevestigen", "uitvoeren"].iter().any(|k| zin.contains(&format!("met {k}")) || zin.contains(&format!("op {k}")));
    let aangewezen = knop && ["bevestig", "klik"].iter().any(|w| zin.contains(w));
    let stelt_voor = zin.contains(" nu ") && (zin.contains("ik stel ") || zin.contains("stel ik ")) && zin.contains(" voor");
    staat_klaar || aangewezen || stelt_voor || BELOFTES.iter().any(|b| zin.contains(b))
}

/// Geeft een correctiezin als `antwoord` een voorstel, kaart of knop belooft
/// terwijl `heeft_voorstel` false is; anders `None`.
pub fn corrigeer(antwoord: &str, heeft_voorstel: bool) -> Option<String> {
    if heeft_voorstel {
        return None;
    }
    // B572: opmaaktekens (zoals **Toepassen** of `Uitvoeren`) weghalen zodat markdown-nadruk de controle niet omzeilt.
    let klein: String = antwoord
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`' | '\'' | '"'))
        .collect();
    let belooft = klein
        .split(['.', '!', '?', ';', '\n'])
        .any(|zin| zin_belooft(zin.trim()));
    if belooft {
        Some(CORRECTIE.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echte_zin_1_wijziging_als_voorstel() {
        let r = corrigeer("Je ziet de wijziging als voorstel met de knop Toepassen.", false);
        assert_eq!(r.as_deref(), Some(CORRECTIE));
    }

    #[test]
    fn echte_zin_2_voorstel_met_knop() {
        let r = corrigeer(
            "Je ziet het voorstel met de knop Toepassen. Er verandert pas iets als jij klikt.",
            false,
        );
        assert_eq!(r.as_deref(), Some(CORRECTIE));
    }

    #[test]
    fn echte_zin_3_nog_geen_wijziging() {
        assert_eq!(corrigeer("Ik heb nog geen wijziging voorgesteld.", false), None);
    }

    #[test]
    fn met_voorstel_geen_correctie() {
        assert_eq!(corrigeer("Klik op Toepassen om het door te voeren.", true), None);
    }

    #[test]
    fn zonder_belofte_geen_correctie() {
        assert_eq!(corrigeer("De omzet van deze week is nog niet bekend.", false), None);
    }

    #[test]
    fn hoofdletters_maken_niet_uit() {
        let r = corrigeer("KLIK OP BEVESTIGEN om door te gaan.", false);
        assert_eq!(r.as_deref(), Some(CORRECTIE));
    }

    #[test]
    fn er_staat_nog_geen_voorstel() {
        assert_eq!(corrigeer("Er staat nog geen voorstel klaar.", false), None);
    }

    #[test]
    fn voorstel_staat_klaar_en_uitvoeren() {
        assert!(corrigeer("Het voorstel staat klaar.", false).is_some());
        assert!(corrigeer("Klik op Uitvoeren!", false).is_some());
        assert!(corrigeer("Ik stel de wijziging nu voor.", false).is_some());
    }

    #[test]
    fn staat_klaar_over_iets_anders_is_geen_belofte() {
        assert_eq!(corrigeer("Je rapport van deze week staat klaar in het scherm Rapporten.", false), None);
        assert_eq!(corrigeer("De bestellingen staan klaar om te verzenden.", false), None);
    }

    #[test]
    fn live_gezien_woorden_staan_niet_naast_elkaar() {
        assert!(corrigeer("Ik stel nu de groene knop voor in index.html.", false).is_some());
        assert!(corrigeer("De kleur is aangepast. Bevestig hem met Toepassen.", false).is_some());
        assert!(corrigeer("Klik daar op Uitvoeren; dat lukt alleen als Node.js op je computer staat.", false).is_some());
        assert_eq!(corrigeer("Ik stel voor dat je eerst de koppeling met Shopify vernieuwt.", false), None);
        assert_eq!(corrigeer("Wijzigingen toepassen doe je in het scherm Instellingen.", false), None);
    }

    #[test]
    fn correctiezin_zelf_geeft_geen_correctie() {
        assert_eq!(corrigeer(CORRECTIE, false), None);
    }

    #[test]
    fn b572_markdown_nadruk_en_testknop_staat_klaar_worden_gevangen() {
        assert_eq!(corrigeer("Klik op **Toepassen** als de diff klopt.", false).as_deref(), Some(CORRECTIE));
        assert_eq!(corrigeer("Klik per wijziging op **Toepassen** en daarna op de testknop.", false).as_deref(), Some(CORRECTIE));
        assert_eq!(corrigeer("Daarna staat de testknop voor core klaar.", false).as_deref(), Some(CORRECTIE));
        assert_eq!(corrigeer("Klik op `Uitvoeren` om te starten.", false).as_deref(), Some(CORRECTIE));
        assert_eq!(corrigeer("Er staat nog geen knop klaar.", false), None);
        assert_eq!(corrigeer("De koffie staat op tafel klaar.", false), None);
    }
}
