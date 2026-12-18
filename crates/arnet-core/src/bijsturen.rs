//! ARIA leert van bijsturen in de chat (ARIA-interview ronde 3, fase D).
//!
//! Twee signalen dat ARIA de vorige vraag anders begreep dan bedoeld:
//! - **Correctie**: het bericht begint met "ik bedoelde …", "nee, ik bedoel …" of "I meant …" en daarna staat iets
//!   bruikbaars ("ik bedoelde voor Instagram"). "Ik bedoelde het niet zo" of "ik bedoel het goed" zegt niet wát er bedoeld
//!   werd en levert dus niets op.
//! - **Opnieuw gevraagd**: binnen `KORT_MINUTEN` minuten vrijwel dezelfde vraag, met een paar woorden erbij ("maak een
//!   post over de yogamat" → "maak een korte post over de yogamat voor Instagram"). Die extra woorden zijn wat de gebruiker
//!   bedoelde. Precies dezelfde vraag nog eens (bijv. na een fout) zegt niets over een voorkeur; andere getallen of een
//!   "niet" erbij maken het een andere vraag.
//!
//! Dan stelt ARIA één voorkeur voor via de bestaande weg (`brain_core` → `geheugen::propose`, één brein: B208). Die wacht
//! op "ja" van de gebruiker en wordt tot dan niet gebruikt; `geheugen::propose` weigert wat er al (bijna letterlijk) staat
//! of al wacht. Alleen regels, geen AI, en alleen de eigen woorden van de gebruiker: niets verzonnen. Teksten met een
//! e-mailadres, een lang nummer (telefoon, IBAN, ordernummer) of iets dat op een sleutel lijkt, worden nooit voorgesteld.

use crate::geheugen::{looks_secret, NewMemory};

/// "Kort na elkaar": zo lang mag de vorige vraag geleden zijn voor "opnieuw gevraagd".
pub const KORT_MINUTEN: i64 = 10;
/// Review M4: zo lang na de vorige vraag telt "ik bedoelde …" nog als correctie daarvan.
pub const CORRECTIE_MINUTEN: i64 = 30;

/// Review M4: woorden waarmee een nieuwe vraag begint. "Ik bedoel, hoeveel omzet had ik?" is een nieuwe vraag, geen correctie.
const VRAAGWOORDEN: &[&str] = &[
    "wat", "hoe", "hoeveel", "waar", "wanneer", "waarom", "welke", "welk", "wie", "kun", "kan", "kunnen", "wil", "mag", "moet", "is", "zijn",
    "heb", "heeft", "hebben", "what", "how", "where", "when", "why", "which", "who", "can", "could", "would", "will", "do", "does", "did",
    "is", "are", "should", "shall", "may",
];

/// Review K9: eigennamen in de vraag (klant, persoon) horen niet in een voorstel. Alleen deze namen met een hoofdletter
/// (kanalen en tijdsaanduidingen) zijn geen persoonsgegevens.
const NAMEN_TOEGESTAAN: &[&str] = &[
    "instagram", "facebook", "tiktok", "shopify", "whatsapp", "youtube", "pinterest", "google", "linkedin", "bol", "bol.com", "amazon",
    "woocommerce", "etsy", "meta", "aria", "arnet", "x", "i", "ik", "nederland", "belgië", "belgie", "europa", "january", "february",
    "march", "april", "may", "june", "july", "august", "september", "october", "november", "december", "monday", "tuesday",
    "wednesday", "thursday", "friday", "saturday", "sunday", "black", "friday", "cyber", "monday", "kerst", "pasen", "sinterklaas",
];

/// Wat ARIA in het bericht herkent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bijsturing {
    /// "Ik bedoelde …": wat er na de kop staat.
    Correctie(String),
    /// Vrijwel dezelfde vraag opnieuw: de woorden die erbij kwamen.
    Herhaling(Vec<String>),
}

/// Koppen van een correctie, langste eerst (anders past "ik bedoel" al op "ik bedoelde").
const KOPPEN: &[&str] = &[
    "wat ik bedoelde was", "wat ik bedoel is", "what i meant was", "what i mean is", "ik bedoelde eigenlijk", "ik bedoel eigenlijk",
    "i actually meant", "ik bedoelde", "ik bedoel", "i meant", "i mean",
];

/// Woorden waarmee een correctie mag beginnen ("nee, ik bedoelde …", "sorry, I meant …").
const AANLOOP: &[&str] = & ["nee", "neen", "no", "nope", "sorry", "excuus", "oeps", "oh", "nou", "nah"];

/// Woorden die niets zeggen over wat er bedoeld werd.
const LEEG: &[&str] = &[
    "het", "een", "dat", "dit", "die", "deze", "niet", "wel", "geen", "ook", "maar", "eigenlijk", "gewoon", "juist", "anders", "iets",
    "niets", "goed", "echt", "sorry", "jij", "jou", "dus", "nou", "toch", "zoals", "wat", "mij", "mijn", "was", "ben", "bedoel",
    "bedoelde", "precies", "helemaal", "meer", "minder", "hier", "daar", "zei", "zeg", "zo'n", "van", "had", "voor", "met", "naar",
    "uit", "the", "that", "this", "not", "like", "just", "something", "nothing", "else", "actually", "what", "you", "mean", "meant",
    "really", "thing", "and", "but", "said", "say", "all", "for", "with", "from",
];

/// Woorden die de betekenis omdraaien: staat er een bij of valt er een weg, dan is het een andere vraag.
const ONTKENNING: &[&str] = & ["niet", "geen", "nooit", "not", "no", "never", "zonder", "without"];

fn woorden(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '\'')).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// Woorden van 3+ tekens die iets zeggen (geen vulwoorden).
fn inhoud(s: &str) -> Vec<String> {
    woorden(s).into_iter().filter(|w| w.chars().count() >= 3 && !LEEG.contains(&w.as_str())).collect()
}

/// `s` begint (hoofdletterongevoelig) met `kop` als heel woord; geeft de rest.
fn na_kop<'a>(s: &'a str, kop: &str) -> Option<&'a str> {
    let n = kop.len();
    if s.len() < n || !s.is_char_boundary(n) || !s[..n].eq_ignore_ascii_case(kop) {
        return None;
    }
    let rest = &s[n..];
    match rest.chars().next() {
        Some(c) if c.is_alphanumeric() => None,
        _ => Some(rest),
    }
}

/// Persoonsgegevens of iets geheims: nooit voorstellen.
fn gevoelig(s: &str) -> bool {
    let mut cijfers = 0;
    for c in s.chars() {
        if c.is_ascii_digit() {
            cijfers += 1;
            if cijfers >= 6 {
                return true;
            }
        } else if !matches!(c, ' ' | '.' | '-') {
            cijfers = 0;
        }
    }
    s.contains('@') || looks_secret(s) || eigennaam(s)
}

/// Review K9: staat er een woord met een hoofdletter dat niet aan het begin van een zin staat en geen bekend kanaal of
/// tijdsaanduiding is? Dan kan het een naam van een klant of persoon zijn: geen voorstel.
fn eigennaam(s: &str) -> bool {
    let mut zinsbegin = true;
    for w in s.split_whitespace() {
        let schoon = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '.');
        let schoon = schoon.trim_end_matches('.');
        let hoofdletter = schoon.chars().next().is_some_and(char::is_uppercase);
        if hoofdletter && !zinsbegin && !NAMEN_TOEGESTAAN.contains(&schoon.to_lowercase().as_str()) {
            return true;
        }
        zinsbegin = w.ends_with(['.', '!', '?', ':']) || w.trim_matches(|c: char| !c.is_alphanumeric()).is_empty();
    }
    false
}

/// "Ik bedoelde …": wat er bedoeld werd, of `None` als het geen correctie is of er niets bruikbaars staat.
pub fn correctie(text: &str) -> Option<String> {
    let mut s = text.trim();
    // Hooguit twee aanloopwoorden ("nee sorry, ik bedoelde …").
    for _ in 0..2 {
        if let Some(rest) = AANLOOP.iter().find_map(|a| na_kop(s, a)) {
            s = rest.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '!' | '.' | ';' | ':' | '-'));
        }
    }
    let rest = KOPPEN.iter().find_map(|k| na_kop(s, k))?;
    let bedoeld = rest
        .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ':' | ';' | '-' | '…'))
        .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '.' | '!' | '?' | '…'))
        .trim_matches(|c: char| matches!(c, '"' | '\'' | '“' | '”'))
        .trim();
    // Een hele lap tekst is een nieuwe opdracht, geen bijsturing. Review M4: een vraag ook ("I mean, can you also …?").
    let ws = woorden(bedoeld);
    let eerste = ws.first().cloned().unwrap_or_default();
    // "Ik bedoelde wat korter" is geen vraag: "wat" + een vergrotende trap.
    let wat_korter = eerste == "wat" && ws.get(1).is_some_and(|w| w.ends_with("er"));
    let vraag = text.trim_end().ends_with('?') || (VRAAGWOORDEN.contains(&eerste.as_str()) && !wat_korter);
    if inhoud(bedoeld).is_empty() || bedoeld.chars().count() > 160 || bedoeld.contains('\n') || vraag {
        return None;
    }
    Some(bedoeld.to_string())
}

/// Vrijwel dezelfde vraag opnieuw, met een paar woorden erbij: die woorden (in de volgorde van het nieuwe bericht).
pub fn herhaling(vorige: &str, nu: &str) -> Option<Vec<String>> {
    if nu.contains('\n') || nu.chars().count() > 300 {
        return None;
    }
    let a: std::collections::BTreeSet<String> = inhoud(vorige).into_iter().collect();
    let b_lijst = inhoud(nu);
    let b: std::collections::BTreeSet<String> = b_lijst.iter().cloned().collect();
    if a.len() < 3 {
        return None;
    }
    // Andere getallen of een ontkenning erbij/eraf: een andere vraag, geen bijsturing.
    let getallen = |s: &str| woorden(s).into_iter().filter(|w| w.chars().any(|c| c.is_ascii_digit())).collect::<std::collections::BTreeSet<_>>();
    let ontkend = |s: &str| woorden(s).into_iter().filter(|w| ONTKENNING.contains(&w.as_str())).collect::<std::collections::BTreeSet<_>>();
    if getallen(vorige) != getallen(nu) || ontkend(vorige) != ontkend(nu) {
        return None;
    }
    // Review M3: alle inhoudswoorden van de vorige vraag staan er weer in; er komt alleen iets bij. Een vervangen woord
    // ("blauwe" → "rode", "Instagram" → "Facebook") is een andere vraag, geen aanvulling.
    if !a.is_subset(&b) {
        return None;
    }
    let mut erbij: Vec<String> = Vec::new();
    for w in b_lijst {
        if !a.contains(&w) && !erbij.contains(&w) {
            erbij.push(w);
        }
    }
    (!erbij.is_empty() && erbij.len() <= 4).then_some(erbij)
}

/// Wat het bericht aan bijsturing van de vorige vraag bevat. `seconden`: hoe lang de vorige vraag geleden is (review K12:
/// in seconden, zodat 10 minuten en 59 seconden niet als "10 minuten" telt).
pub fn herken(vorige: &str, nu: &str, seconden: i64) -> Option<Bijsturing> {
    if gevoelig(vorige) || gevoelig(nu) || seconden < 0 {
        return None;
    }
    if let Some(b) = correctie(nu) {
        // Review M4: een correctie slaat alleen op een vraag van kort daarvoor.
        return (seconden <= CORRECTIE_MINUTEN * 60).then_some(Bijsturing::Correctie(b));
    }
    // Een bericht dat met "ik bedoel" begint maar niets bruikbaars zegt, is nooit een herhaling.
    if correctie_kop(nu) {
        return None;
    }
    if seconden <= KORT_MINUTEN * 60 {
        return herhaling(vorige, nu).map(Bijsturing::Herhaling);
    }
    None
}

/// Gaat dit bericht over wat er bedoeld werd ("ik bedoel …", "I meant …")? Zo'n bericht is zelf nooit "de vorige vraag"
/// waar een volgende correctie of herhaling op slaat.
pub fn correctie_kop(text: &str) -> bool {
    let l = text.trim().to_lowercase();
    l.contains("ik bedoel") || l.contains("i meant") || l.starts_with("i mean")
}

fn kort(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        s
    } else {
        format!("{}…", s.chars().take(max).collect::<String>().trim_end())
    }
}

/// Het voorstel voor het geheugen bij een herkende bijsturing, of `None`. Het voorstel gaat via `brain_core` naar
/// `geheugen::propose` en wacht op de gebruiker. `agent_id`: leeg bij ARIA (gedeeld, zoals de andere chatvoorstellen),
/// anders de agent met wie de gebruiker praat. `vorige_tijd` is UTC (`store::now()`).
pub fn voorstel(vorige: &str, vorige_tijd: &str, nu: &str, agent_id: Option<&str>, door: &str, gesprek: i64, en: bool) -> Option<NewMemory> {
    let geleden = chrono::DateTime::parse_from_rfc3339(vorige_tijd).ok().map(|t| (chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_seconds())?;
    // De vraag staat in de titel (komt mee in de context en helpt bij het zoeken), wat bedoeld werd in de inhoud: zo zijn
    // twee verschillende bijsturingen bij dezelfde vraag nooit "dubbel" (`geheugen::lijkt_op` vergelijkt de inhoud).
    let vraag = kort(vorige, 80);
    let dag = chrono::Local::now().format("%Y-%m-%d");
    let (title, content, hoe) = match herken(vorige, nu, geleden)? {
        Bijsturing::Correctie(bedoeld) if en => (format!("With \"{vraag}\""), format!("The user means: {bedoeld}."), "\"I meant …\""),
        Bijsturing::Correctie(bedoeld) => (format!("Bij \"{vraag}\""), format!("De gebruiker bedoelt: {bedoeld}."), "\"ik bedoelde …\""),
        Bijsturing::Herhaling(erbij) if en => (format!("With \"{vraag}\""), format!("The user also wants: {}.", erbij.join(", ")), "asked again"),
        Bijsturing::Herhaling(erbij) => (format!("Bij \"{vraag}\""), format!("De gebruiker wil ook: {}.", erbij.join(", ")), "opnieuw gevraagd"),
    };
    Some(NewMemory {
        agent_id: agent_id.map(str::to_string),
        kind: "voorkeur".into(),
        project: String::new(),
        title,
        content,
        source: format!("{door}, gesprek #{gesprek}: bijgestuurd ({hoe}) op {dag}"),
        checked_at: None,
        geldig_tot: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::Paths;

    fn net_geleden(min: i64) -> String {
        (chrono::Utc::now() - chrono::Duration::minutes(min)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }

    #[test]
    fn correctie_herkent_wat_er_bedoeld_werd() {
        for (tekst, verwacht) in [
            ("ik bedoelde voor Instagram", "voor Instagram"),
            ("Nee, ik bedoel de blauwe yogamat.", "de blauwe yogamat"),
            ("nee sorry, ik bedoelde: alleen de producten met korting", "alleen de producten met korting"),
            ("Ik bedoelde eigenlijk een korte tekst", "een korte tekst"),
            ("I meant the newsletter for January!", "the newsletter for January"),
            ("No, I mean shorter sentences", "shorter sentences"),
            ("wat ik bedoelde was een overzicht per week", "een overzicht per week"),
            ("ik bedoelde wat korter", "wat korter"),
        ] {
            assert_eq!(correctie(tekst).as_deref(), Some(verwacht), "{tekst}");
        }
    }

    #[test]
    fn correctie_zonder_iets_bruikbaars_of_zonder_kop_telt_niet() {
        for tekst in [
            "ik bedoelde het niet zo",
            "Ik bedoel het goed",
            "nee, ik bedoel dat niet",
            "sorry, ik bedoelde niets",
            "I meant it",
            "I didn't mean that",
            "Wat bedoel je?",
            "Wat bedoel je met marge?",
            "Dat bedoelde ik niet",
            "Ik bedoelaar",
            "maak een post over de yogamat",
        ] {
            assert_eq!(correctie(tekst), None, "{tekst}");
        }
        // Een hele opdracht na "ik bedoel" is geen bijsturing.
        assert_eq!(correctie(&format!("ik bedoel {}", "een heel lang verhaal ".repeat(12))), None);
    }

    #[test]
    fn opnieuw_vragen_met_woorden_erbij_is_een_herhaling() {
        assert_eq!(
            herhaling("maak een post over de nieuwe yogamat", "maak een korte post over de nieuwe yogamat voor Instagram"),
            Some(vec!["korte".to_string(), "instagram".to_string()])
        );
        assert_eq!(herhaling("Write a product description for the bamboo case", "Write a short product description for the bamboo case"), Some(vec!["short".to_string()]));
    }

    #[test]
    fn precies_hetzelfde_of_een_andere_vraag_is_geen_herhaling() {
        // Precies hetzelfde nog eens (bijv. na een fout): niets te leren.
        assert_eq!(herhaling("maak een post over de nieuwe yogamat", "Maak een post over de nieuwe yogamat!"), None);
        // Andere getallen: een andere vraag.
        assert_eq!(herhaling("wat was mijn omzet in november 2026", "wat was mijn omzet in oktober 2026"), None);
        assert_eq!(herhaling("toon de bestellingen van week 49", "toon de bestellingen van week 50 per land"), None);
        // Een "niet" erbij draait de vraag om.
        assert_eq!(herhaling("stuur de nieuwsbrief naar alle klanten", "stuur de nieuwsbrief niet naar alle klanten"), None);
        // Review M3: een vervangen woord is geen aanvulling.
        assert_eq!(herhaling("maak een post over de yogamat voor Instagram", "maak een post over de yogamat voor Facebook"), None);
        assert_eq!(herhaling("maak een post over de blauwe yogamat", "maak een korte post over de rode yogamat"), None);
        // Te weinig overlap of te kort.
        assert_eq!(herhaling("hoe gaat het", "hoe gaat het met de winkel"), None);
        assert_eq!(herhaling("maak een post over de yogamat", "wat is de btw op schoenen in België"), None);
        // Veel erbij: een nieuwe opdracht.
        assert_eq!(herhaling("maak een post over de yogamat", "maak een post over de yogamat met korting tot zondag en een link naar de winkel en een foto"), None);
    }

    #[test]
    fn herken_let_op_tijd_en_gevoelige_gegevens() {
        let vorige = "maak een post over de nieuwe yogamat";
        let nu = "maak een korte post over de nieuwe yogamat";
        assert!(matches!(herken(vorige, nu, 120), Some(Bijsturing::Herhaling(_))));
        assert!(matches!(herken(vorige, nu, KORT_MINUTEN * 60), Some(Bijsturing::Herhaling(_))), "precies op de grens");
        assert_eq!(herken(vorige, nu, KORT_MINUTEN * 60 + 59), None, "10 min 59 s is te lang (review K12)");
        // Een correctie mag tot 30 minuten later, daarna niet meer (review M4).
        assert!(matches!(herken(vorige, "ik bedoelde voor Instagram", 25 * 60), Some(Bijsturing::Correctie(_))));
        assert_eq!(herken(vorige, "ik bedoelde voor Instagram", CORRECTIE_MINUTEN * 60 + 1), None);
        // Review M4: een nieuwe vraag na "ik bedoel," is geen correctie.
        assert_eq!(herken(vorige, "I mean, can you also check the stock levels?", 30), None);
        assert_eq!(herken(vorige, "ik bedoel, hoeveel omzet had ik vandaag?", 30), None);
        assert_eq!(herken(vorige, "ik bedoelde welke kleur het best verkoopt", 30), None);
        // Review K9: een naam van een klant of persoon: geen voorstel; kanalen wel.
        assert_eq!(herken("schrijf een mail aan de klant", "ik bedoelde de mail aan Jan de Vries", 30), None);
        assert_eq!(herken("Stuur Petra een bedankje voor haar bestelling", "Stuur Petra een kort bedankje voor haar bestelling", 30), None);
        assert!(herken(vorige, "Nee, ik bedoelde voor Instagram en TikTok", 30).is_some());
        // E-mailadres, lang nummer of sleutel: nooit.
        assert_eq!(herken(vorige, "ik bedoelde jan@voorbeeld.nl", 1), None);
        assert_eq!(herken(vorige, "ik bedoelde 06 1234 5678", 1), None);
        assert_eq!(herken("stuur de factuur naar NL91ABNA0417164300", "ik bedoelde de oude factuur", 1), None);
        assert_eq!(herken(vorige, "ik bedoelde sk-abc123", 1), None);
        // "Ik bedoelde het niet zo" na vrijwel dezelfde vraag: ook geen herhaling.
        assert_eq!(herken("ik bedoel het niet zo erg", "ik bedoel het niet zo", 1), None);
    }

    #[test]
    fn voorstel_gaat_via_het_geheugen_wacht_op_ja_en_komt_niet_dubbel() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = open_in_memory().unwrap();
        let n = voorstel("maak een post over de nieuwe yogamat", &net_geleden(1), "nee, ik bedoelde voor Instagram", None, "ARIA", 7, false).unwrap();
        assert_eq!((n.title.as_str(), n.content.as_str()), ("Bij \"maak een post over de nieuwe yogamat\"", "De gebruiker bedoelt: voor Instagram."));
        assert!(n.source.starts_with("ARIA, gesprek #7: bijgestuurd (\"ik bedoelde …\") op "), "{}", n.source);
        let m = crate::brain_core::herinnering(&conn, &p, crate::brain_core::Verzoek::StelHerinneringVoor { herinnering: &n, door: "ARIA" }).unwrap();
        assert!(!m.approved, "wacht op ja");
        assert!(crate::geheugen::search(&conn, "ceo", "post yogamat instagram", 5).unwrap().is_empty(), "nog niet gebruikt");
        // Dezelfde bijsturing nog eens: geen tweede voorstel.
        let n2 = voorstel("maak een post over de nieuwe yogamat", &net_geleden(1), "Ik bedoelde voor Instagram.", None, "ARIA", 8, false).unwrap();
        let dubbel = crate::brain_core::herinnering(&conn, &p, crate::brain_core::Verzoek::StelHerinneringVoor { herinnering: &n2, door: "ARIA" });
        assert!(dubbel.unwrap_err().starts_with("Dit staat al in het geheugen"));
        assert_eq!(crate::geheugen::voorstellen(&conn).unwrap().len(), 1);
        // Opnieuw gevraagd binnen 10 minuten, in het Engels.
        let h = voorstel("Write a product description for the bamboo case", &net_geleden(3), "Write a short product description for the bamboo case", Some("marketing"), "Marketing", 9, true).unwrap();
        assert_eq!(h.agent_id.as_deref(), Some("marketing"));
        assert_eq!((h.title.as_str(), h.content.as_str()), ("With \"Write a product description for the bamboo case\"", "The user also wants: short."));
        // Een andere bijsturing bij dezelfde vraag is wél een nieuw voorstel (niet "dubbel").
        let ander = voorstel("maak een post over de nieuwe yogamat", &net_geleden(1), "ik bedoelde voor Facebook", None, "ARIA", 8, false).unwrap();
        crate::brain_core::herinnering(&conn, &p, crate::brain_core::Verzoek::StelHerinneringVoor { herinnering: &ander, door: "ARIA" }).unwrap();
        assert_eq!(crate::geheugen::voorstellen(&conn).unwrap().len(), 2);
        // Niets bruikbaars, te lang geleden of een onleesbare tijd: geen voorstel.
        assert!(voorstel("maak een post over de nieuwe yogamat", &net_geleden(1), "ik bedoelde het niet zo", None, "ARIA", 7, false).is_none());
        assert!(voorstel("maak een post over de nieuwe yogamat", &net_geleden(30), "maak een korte post over de nieuwe yogamat", None, "ARIA", 7, false).is_none());
        assert!(voorstel("maak een post over de nieuwe yogamat", &net_geleden(45), "ik bedoelde voor Instagram", None, "ARIA", 7, false).is_none(), "correctie te laat");
        assert!(voorstel("maak een post over de nieuwe yogamat", "gisteren", "ik bedoelde voor Instagram", None, "ARIA", 7, false).is_none());
    }
}
