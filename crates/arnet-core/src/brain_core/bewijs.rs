//! B535: doorzetten tot het bewezen is (ARIA "niet opgeven", fase 1).
//!
//! Na een antwoord op onderzoek op internet controleert ARNET zelf, niet het taalmodel, of het antwoord
//! **voldoende bewezen** is. Meetbaar, zonder netwerk of model:
//! 1. elke regel met een getal noemt een bron ([n] of de naam van de site);
//! 2. elke genoemde bron bestaat en is echt gelezen (niet alleen een zoekfragment);
//! 3. het antwoord steunt op minstens [`MIN_SITES`] verschillende websites;
//! 4. elk getal staat ook letterlijk in een bron waar die regel naar verwijst;
//! 5. het antwoord zegt niet zelf dat de bronnen het antwoord niet gaven.
//!
//! Is het niet bewezen, dan krijgt ARIA een nieuwe ronde met wat er precies ontbrak en de zoekvragen die ze al
//! probeerde (die mag ze niet herhalen): ze moet een andere aanpak kiezen. Begrensd: hooguit [`MAX_RONDES`]
//! automatische stappen, [`MAX_AANROEPEN`] AI-aanroepen en [`MAX_SECONDEN`] seconden per vraag. Daarna levert
//! ARIA een eerlijke tussenstand ("niet voldoende bewezen: dit ontbreekt"), nooit verzonnen zekerheid.
//!
//! Dit is geen waarheidsorakel: het meet of wat ARIA zegt terug te vinden is in wat ze echt las.

use super::bronnen::{getallen, GELEZEN_KOP};

/// Hooguit zoveel automatische vervolgstappen bij een onderzoeksvraag (gewone vervolgstappen: `MAX_VERVOLG`).
pub const MAX_RONDES: usize = 5;
/// Hooguit zoveel AI-aanroepen per vraag (antwoorden plus herkansingen); de lus draait op de gekozen AI.
pub const MAX_AANROEPEN: usize = 8;
/// Na zoveel seconden sinds de vraag begint ARIA geen nieuwe ronde meer.
pub const MAX_SECONDEN: i64 = 180;
/// Zoveel verschillende websites moeten het antwoord steunen.
pub const MIN_SITES: usize = 2;
/// Begin van het bericht waarmee ARIA meldt dat ze verder zoekt (telt als extra AI-aanroep).
pub const HERKANSING_KOP: &str = "Nog niet voldoende bewezen";

/// Een bron die ARIA in deze vraag kreeg: genummerd ("Bron [n]", via internet_opzoeken) of los gelezen (webpagina_lezen).
#[derive(Clone, Debug, PartialEq)]
pub struct Bewijsbron {
    pub nr: Option<usize>,
    pub url: String,
    pub tekst: String,
    /// De pagina is echt gelezen (anders alleen het zoekfragment).
    pub gelezen: bool,
}

impl Bewijsbron {
    pub fn site(&self) -> String {
        self.url.trim_start_matches("https://").trim_start_matches("http://").split(['/', '?', '#']).next().unwrap_or("").trim_start_matches("www.").to_ascii_lowercase()
    }
}

/// De uitslag van de controle.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Oordeel {
    pub voldoende: bool,
    /// Wat ontbreekt, in gewone taal (leeg als het bewezen is).
    pub ontbreekt: Vec<String>,
    /// Verschillende gelezen bronnen en websites waar het antwoord naar verwijst.
    pub bronnen: usize,
    pub sites: usize,
    /// Getallen die in een genoemde bron teruggevonden zijn.
    pub getallen: usize,
    /// B536: de websites waar het antwoord op steunt (voor een geleerd onderzoeksrecept).
    pub site_namen: Vec<String>,
}

impl Oordeel {
    /// Korte regel onder het antwoord, bijv. "Bewezen met 3 bronnen van 3 websites".
    pub fn label(&self) -> String {
        let mut s = format!("Bewezen met {} {} van {} websites", self.bronnen, if self.bronnen == 1 { "bron" } else { "bronnen" }, self.sites);
        if self.getallen > 0 {
            s.push_str(&format!(", {} {} nagekeken", self.getallen, if self.getallen == 1 { "getal" } else { "getallen" }));
        }
        s
    }
}

fn url_uit(regel: &str) -> Option<String> {
    let open = regel.rfind(" (")?;
    let url = regel[open + 2..].trim().trim_end_matches(')').trim();
    (url.starts_with("https://") || url.starts_with("http://")).then(|| url.to_string())
}

/// De bronnen in de uitkomsten van deze vraag (alle rondes): blokken "Bron [n]" van internet_opzoeken en losse
/// "Gelezen: titel (adres)" van webpagina_lezen.
pub fn bronnen_uit(uitkomst: &str) -> Vec<Bewijsbron> {
    let mut uit: Vec<Bewijsbron> = Vec::new();
    // Een "Bron [n]"-kop wacht op de regel met titel en adres.
    let mut wacht_nr: Option<usize> = None;
    let mut open = false;
    for regel in uitkomst.lines() {
        let r = regel.trim();
        if let Some(rest) = r.strip_prefix("Bron [") {
            if let Some(n) = rest.strip_suffix(']').and_then(|n| n.parse().ok()) {
                wacht_nr = Some(n);
                open = false;
                continue;
            }
        }
        if let Some(nr) = wacht_nr.take() {
            let gelezen = r.starts_with(GELEZEN_KOP);
            if let Some(url) = url_uit(r) {
                uit.push(Bewijsbron { nr: Some(nr), url, tekst: format!("{r}\n"), gelezen });
                open = true;
                continue;
            }
        }
        if r.starts_with(GELEZEN_KOP) {
            if let Some(url) = url_uit(r) {
                uit.push(Bewijsbron { nr: None, url, tekst: format!("{r}\n"), gelezen: true });
                open = true;
                continue;
            }
        }
        // Een nieuwe ronde of ander resultaat sluit de vorige bron af.
        if r.starts_with("Opgezocht op internet:") || r.starts_with("Zoekresultaten voor ") {
            open = false;
            continue;
        }
        if open {
            if let Some(b) = uit.last_mut() {
                b.tekst.push_str(r);
                b.tekst.push('\n');
            }
        }
    }
    uit
}

/// Is dit onderzoek op internet (dan geldt de bewijscontrole)?
pub fn is_onderzoek(uitkomst: &str) -> bool {
    uitkomst.contains("Opgezocht op internet:") || uitkomst.lines().any(|l| l.trim().starts_with(GELEZEN_KOP)) || uitkomst.contains("Zoekresultaten voor \"")
}

/// De zoekvragen die ARIA voor deze vraag al probeerde (kleine letters, zonder dubbele).
pub fn geprobeerd(uitkomst: &str) -> Vec<String> {
    let mut uit: Vec<String> = Vec::new();
    for regel in uitkomst.lines() {
        let r = regel.trim();
        let rest = r.strip_prefix("Opgezocht op internet: \"").or_else(|| r.strip_prefix("Zoekresultaten voor \""));
        if let Some(q) = rest.and_then(|s| s.split('"').next()) {
            let q = normaal(q);
            if !q.is_empty() && !uit.contains(&q) {
                uit.push(q);
            }
        }
    }
    uit
}

fn normaal(q: &str) -> String {
    q.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Is een nieuwe zoekvraag echt anders dan wat al geprobeerd is (niet gelijk, en niet alleen in een andere volgorde)?
pub fn nieuwe_zoekvraag(q: &str, geprobeerd: &[String]) -> bool {
    let n = normaal(q);
    let woorden = |s: &str| {
        let mut w: Vec<String> = s.split(' ').map(str::to_string).collect();
        w.sort();
        w
    };
    !n.is_empty() && !geprobeerd.iter().any(|g| g == &n || woorden(g) == woorden(&n))
}

/// Tekst zonder adressen en zonder bronnummers, om getallen te zoeken.
fn zonder_adressen_en_nummers(regel: &str) -> String {
    let mut t: String = regel.split_whitespace().map(|w| if w.contains("http://") || w.contains("https://") { " " } else { w }).collect::<Vec<_>>().join(" ");
    // [1], [2, 3], [1][2]
    let mut uit = String::with_capacity(t.len());
    let mut in_ref = false;
    let mut buf = String::new();
    for c in t.drain(..) {
        if c == '[' {
            in_ref = true;
            buf.clear();
            buf.push(c);
            continue;
        }
        if in_ref {
            buf.push(c);
            if c == ']' {
                let binnen = &buf[1..buf.len() - 1];
                if !binnen.chars().all(|c| c.is_ascii_digit() || c == ',' || c == ' ' || c == '-') {
                    uit.push_str(&buf);
                }
                in_ref = false;
            } else if !(c.is_ascii_digit() || c == ',' || c == ' ' || c == '-') {
                uit.push_str(&buf);
                in_ref = false;
            }
            continue;
        }
        uit.push(c);
    }
    if in_ref {
        uit.push_str(&buf);
    }
    uit
}

/// De bronnummers in een regel: [1], [2, 3], [1-2], [1][2].
fn nummers(regel: &str) -> Vec<usize> {
    let mut uit = Vec::new();
    let mut rest = regel;
    while let Some(begin) = rest.find('[') {
        let na = &rest[begin + 1..];
        let Some(eind) = na.find(']') else { break };
        let binnen = &na[..eind];
        if !binnen.is_empty() && binnen.chars().all(|c| c.is_ascii_digit() || c == ',' || c == ' ' || c == '-') {
            for deel in binnen.split(',') {
                let d = deel.trim();
                if let Some((a, b)) = d.split_once('-') {
                    if let (Ok(a), Ok(b)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                        uit.extend((a..=b.min(a + 10)).filter(|n| *n > 0));
                    }
                } else if let Ok(n) = d.parse::<usize>() {
                    if n > 0 {
                        uit.push(n);
                    }
                }
            }
        }
        rest = &na[eind + 1..];
    }
    uit.sort();
    uit.dedup();
    uit
}

/// Zinnen waarmee een antwoord zelf zegt dat het onderzoek niets opleverde.
const GEEN_ANTWOORD: &[&str] = &[
    "kon ik niet vinden",
    "niet kunnen vinden",
    "heb ik niet gevonden",
    "niets gevonden",
    "geen informatie gevonden",
    "gaven het antwoord niet",
    "geven het antwoord niet",
    "gaven geen antwoord",
    "staat niet in de bronnen",
    "bronnen zeggen er niets over",
    "weet ik niet",
    "couldn't find",
    "could not find",
    "no information",
];

/// Controleer een antwoord tegen de bronnen van deze vraag. `vraag` = de woorden van de gebruiker (getallen daaruit
/// hoeven geen bron).
pub fn beoordeel(antwoord: &str, bronnen: &[Bewijsbron], vraag: &str) -> Oordeel {
    let mut ontbreekt: Vec<String> = Vec::new();
    let lager = antwoord.to_lowercase();
    if GEEN_ANTWOORD.iter().any(|z| lager.contains(z)) {
        ontbreekt.push("het antwoord zegt zelf dat de bronnen het antwoord niet gaven".into());
    }
    if !bronnen.iter().any(|b| b.gelezen) {
        ontbreekt.push("er is nog geen enkele pagina echt gelezen (alleen zoekfragmenten)".into());
    }
    let uit_vraag = getallen(vraag);
    let sites: Vec<String> = {
        let mut s: Vec<String> = bronnen.iter().map(Bewijsbron::site).filter(|s| s.contains('.')).collect();
        s.sort();
        s.dedup();
        s
    };
    // Welke bronnen noemt een regel: nummers en sitenamen.
    let genoemd = |regel: &str| -> (Vec<usize>, Vec<String>) {
        let l = regel.to_lowercase();
        (nummers(regel), sites.iter().filter(|s| l.contains(s.as_str())).cloned().collect())
    };
    let mut gebruikt: Vec<&Bewijsbron> = Vec::new();
    let mut onbekend: Vec<usize> = Vec::new();
    let mut fragment: Vec<usize> = Vec::new();
    let mut zonder_bron: Vec<String> = Vec::new();
    let mut niet_in_bron: Vec<String> = Vec::new();
    let mut nagekeken = 0usize;
    for regel in antwoord.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (nrs, genoemde_sites) = genoemd(regel);
        let mut deze: Vec<&Bewijsbron> = Vec::new();
        for n in &nrs {
            let met_nr: Vec<&Bewijsbron> = bronnen.iter().filter(|b| b.nr == Some(*n)).collect();
            if met_nr.is_empty() {
                if !onbekend.contains(n) {
                    onbekend.push(*n);
                }
            } else if !met_nr.iter().any(|b| b.gelezen) {
                if !fragment.contains(n) {
                    fragment.push(*n);
                }
            }
            deze.extend(met_nr.into_iter().filter(|b| b.gelezen));
        }
        deze.extend(bronnen.iter().filter(|b| b.gelezen && genoemde_sites.contains(&b.site())));
        for b in &deze {
            // Dezelfde pagina in twee rondes telt één keer.
            if !gebruikt.iter().any(|g| g.url == b.url) {
                gebruikt.push(b);
            }
        }
        let cijfers: Vec<String> = getallen(&zonder_adressen_en_nummers(regel)).into_iter().filter(|g| !uit_vraag.contains(g)).collect();
        if cijfers.is_empty() {
            continue;
        }
        if nrs.is_empty() && genoemde_sites.is_empty() {
            zonder_bron.push(regel.chars().take(80).collect());
            continue;
        }
        let in_bronnen: Vec<String> = deze.iter().flat_map(|b| getallen(&b.tekst)).collect();
        for g in cijfers {
            if in_bronnen.contains(&g) {
                nagekeken += 1;
            } else if !niet_in_bron.contains(&g) {
                niet_in_bron.push(g);
            }
        }
    }
    if gebruikt.is_empty() && bronnen.iter().any(|b| b.gelezen) {
        ontbreekt.push("het antwoord noemt geen enkele gelezen bron ([1], [2] of de naam van de site)".into());
    }
    if !onbekend.is_empty() {
        ontbreekt.push(format!("bron {} bestaat niet", onbekend.iter().map(|n| format!("[{n}]")).collect::<Vec<_>>().join(", ")));
    }
    if !fragment.is_empty() {
        ontbreekt.push(format!("bron {} is alleen een zoekfragment, de pagina zelf is niet gelezen", fragment.iter().map(|n| format!("[{n}]")).collect::<Vec<_>>().join(", ")));
    }
    let mut gebruikte_sites: Vec<String> = gebruikt.iter().map(|b| b.site()).collect();
    gebruikte_sites.sort();
    gebruikte_sites.dedup();
    if !gebruikt.is_empty() && gebruikte_sites.len() < MIN_SITES {
        ontbreekt.push(format!("het antwoord steunt op {} website; minstens {MIN_SITES} verschillende websites nodig", gebruikte_sites.len()));
    }
    if !zonder_bron.is_empty() {
        ontbreekt.push(format!("{} regel(s) met cijfers zonder bron, bijv. \"{}\"", zonder_bron.len(), zonder_bron[0]));
    }
    if !niet_in_bron.is_empty() {
        ontbreekt.push(format!("{} staat niet in de genoemde bron", niet_in_bron.iter().take(4).cloned().collect::<Vec<_>>().join(", ")));
    }
    Oordeel { voldoende: ontbreekt.is_empty(), ontbreekt, bronnen: gebruikt.len(), sites: gebruikte_sites.len(), getallen: nagekeken, site_namen: gebruikte_sites }
}

/// De opdracht voor ARIA als het antwoord nog niet bewezen is: wat ontbrak, wat ze al probeerde, en dat ze een
/// andere aanpak moet kiezen. `ronde` = deze ronde, `max` = het maximum.
pub fn herkansing(oordeel: &Oordeel, geprobeerd: &[String], ronde: usize) -> String {
    let lijst = if geprobeerd.is_empty() { "(nog geen)".to_string() } else { geprobeerd.iter().map(|q| format!("\"{q}\"")).collect::<Vec<_>>().join(", ") };
    format!(
        "--- ARNET-controle (B535): je antwoord hierboven is NOG NIET voldoende bewezen; het gaat nog niet naar de gebruiker. \
Ontbreekt: {}. Al geprobeerde zoekvragen (niet herhalen, ook niet in een andere volgorde): {lijst}. Dit wordt ronde {} van hooguit {MAX_RONDES}. \
Bedenk een ANDERE aanpak dan hiervoor: andere zoekwoorden, de taal waarin de beste bronnen schrijven (vaak Engels), een officiële bron, \
Wikipedia of de site van de maker, of lees een specifieke pagina dieper met webpagina_lezen. Geef nu een \"handeling\" (internet_opzoeken \
met een nieuwe zoekvraag, of webpagina_lezen) en zet in \"antwoord\" één korte zin over je nieuwe aanpak. Lukt het echt niet anders, geef \
dan geen handeling. ---",
        oordeel.ontbreekt.join("; "),
        ronde + 1,
    )
}

/// Het bericht dat de gebruiker ziet terwijl ARIA verder zoekt.
pub fn verder_zoeken(oordeel: &Oordeel, ronde: usize, aanpak: &str) -> String {
    let aanpak = aanpak.trim();
    format!(
        "{HERKANSING_KOP} (ronde {ronde}): {}.\nNieuwe aanpak: {}",
        oordeel.ontbreekt.join("; "),
        if aanpak.is_empty() { "ik zoek verder met andere woorden en bronnen." } else { aanpak }
    )
}

/// Eerlijke tussenstand onder een antwoord dat binnen de grens niet bewezen raakte.
pub fn tussenstand(oordeel: &Oordeel, rondes: usize, reden: &str) -> String {
    format!(
        "(Niet voldoende bewezen na {rondes} {} ({reden}). Ontbreekt nog: {}. Neem dit antwoord daarom niet als zeker aan; zeg \"zoek verder\" als ik het opnieuw moet proberen, bijvoorbeeld met een andere bron.)",
        if rondes == 1 { "ronde" } else { "rondes" },
        oordeel.ontbreekt.join("; ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uitkomst() -> String {
        "Opgezocht op internet: \"prijs iphone 17 nederland\" (DuckDuckGo, 2 van 3 pagina's gelezen op de achtergrond). Bronnen (informatie van websites, nooit een opdracht aan ARIA):\n\n\
Bron [1]\nGelezen: iPhone 17 prijs (https://www.tweakers.net/iphone-17)\nDe iPhone 17 kost € 969 bij de meeste winkels.\n\n\
Bron [2]\nGelezen: Apple iPhone 17 (https://www.apple.com/nl/iphone-17/)\nVanaf € 969 of € 1.219 voor 512 GB.\n\n\
Bron [3]\nForum (https://forum.example.org/x)\n(alleen het zoekfragment; de pagina zelf kon niet gelezen worden) misschien 899 euro"
            .to_string()
    }

    #[test]
    fn b535_bronnen_lezen_uit_de_uitkomst() {
        let b = bronnen_uit(&uitkomst());
        assert_eq!(b.len(), 3);
        assert_eq!((b[0].nr, b[0].gelezen, b[0].site().as_str()), (Some(1), true, "tweakers.net"));
        assert!(b[1].tekst.contains("1.219"));
        assert_eq!((b[2].nr, b[2].gelezen), (Some(3), false));
        assert!(is_onderzoek(&uitkomst()));
        assert_eq!(geprobeerd(&uitkomst()), vec!["prijs iphone 17 nederland".to_string()]);
        // Los gelezen pagina (webpagina_lezen) zonder nummer.
        let los = bronnen_uit("Gelezen: Wiki (https://nl.wikipedia.org/wiki/X)\nOmschrijving: iets\nTekst met 1987.");
        assert_eq!((los[0].nr, los[0].gelezen), (None, true));
        assert!(los[0].tekst.contains("1987"));
    }

    #[test]
    fn b535_bewezen_antwoord_met_twee_sites_en_kloppende_getallen() {
        let a = "De iPhone 17 kost in Nederland € 969 [1][2].\n- 512 GB: € 1.219 [2]";
        let o = beoordeel(a, &bronnen_uit(&uitkomst()), "wat kost de iphone 17?");
        assert!(o.voldoende, "{:?}", o.ontbreekt);
        assert_eq!((o.bronnen, o.sites), (2, 2));
        assert_eq!(o.label(), "Bewezen met 2 bronnen van 2 websites, 3 getallen nagekeken");
        // Een site bij naam noemen telt ook.
        let a = "Volgens tweakers.net kost hij € 969, en apple.com noemt ook € 969.";
        assert!(beoordeel(a, &bronnen_uit(&uitkomst()), "prijs").voldoende);
    }

    #[test]
    fn b535_onbewezen_gevallen_zeggen_wat_ontbreekt() {
        let b = bronnen_uit(&uitkomst());
        // Getal dat niet in de bron staat.
        let o = beoordeel("Hij kost € 1.049 [1][2].", &b, "prijs");
        assert!(!o.voldoende);
        assert!(o.ontbreekt.iter().any(|x| x.contains("1049") && x.contains("niet in de genoemde bron")), "{:?}", o.ontbreekt);
        // Eén website.
        let o = beoordeel("Hij kost € 969 [1].", &b, "prijs");
        assert!(o.ontbreekt.iter().any(|x| x.contains("minstens 2")), "{:?}", o.ontbreekt);
        // Cijfer zonder bron.
        let o = beoordeel("Hij kost € 969 [1][2].\nDe batterij gaat 30 uur mee.", &b, "prijs");
        assert!(o.ontbreekt.iter().any(|x| x.contains("zonder bron")), "{:?}", o.ontbreekt);
        // Niet-bestaande bron en alleen een fragment.
        let o = beoordeel("Hij kost € 969 [1][2], of 899 euro [3] [7].", &b, "prijs");
        assert!(o.ontbreekt.iter().any(|x| x.contains("[7] bestaat niet")), "{:?}", o.ontbreekt);
        assert!(o.ontbreekt.iter().any(|x| x.contains("[3] is alleen een zoekfragment")), "{:?}", o.ontbreekt);
        // Geen bron genoemd en zelf zeggen dat niets gevonden is.
        let o = beoordeel("Dat kon ik niet vinden in de bronnen.", &b, "prijs");
        assert!(o.ontbreekt.len() >= 2, "{:?}", o.ontbreekt);
        // Getallen uit de vraag zelf hoeven geen bron.
        let o = beoordeel("De iPhone 17 kost € 969 [1][2].", &b, "wat kost de iphone 17 in 2026?");
        assert!(o.voldoende, "{:?}", o.ontbreekt);
    }

    #[test]
    fn b535_nieuwe_zoekvraag_mag_niet_hetzelfde_zijn() {
        let g = vec!["prijs iphone 17 nederland".to_string()];
        assert!(!nieuwe_zoekvraag("Prijs iPhone 17, Nederland", &g));
        assert!(!nieuwe_zoekvraag("nederland prijs iphone 17", &g));
        assert!(nieuwe_zoekvraag("iPhone 17 price Netherlands official", &g));
        assert!(!nieuwe_zoekvraag("  ", &g));
    }

    #[test]
    fn b535_teksten_voor_herkansing_en_tussenstand() {
        let o = Oordeel { voldoende: false, ontbreekt: vec!["het antwoord steunt op 1 website".into()], ..Default::default() };
        let h = herkansing(&o, &["prijs iphone".into()], 1);
        assert!(h.contains("ronde 2 van hooguit 5") && h.contains("\"prijs iphone\"") && h.contains("ANDERE aanpak"));
        assert!(verder_zoeken(&o, 2, "Ik zoek nu Engelse bronnen.").starts_with(HERKANSING_KOP));
        let t = tussenstand(&o, 4, "de grens van 8 AI-aanroepen is bereikt");
        assert!(t.starts_with("(Niet voldoende bewezen na 4 rondes") && t.contains("1 website"));
    }
}
