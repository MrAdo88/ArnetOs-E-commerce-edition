//! ARIA begrijpt een antwoord op haar eigen vraag (B211, "contextual intent interpreter").
//!
//! Alleen als er een openstaande ja/nee-vraag is (bijv. "Zeg het als het team dit moet oppakken")
//! kijkt ARNET of het antwoord "ja", "nee" of iets anders is. Zonder openstaande vraag is "goed" gewoon
//! een antwoord in het gesprek en nooit toestemming. Vaste regels, geen AI-aanroep: snel, gratis en
//! testbaar. Twijfel ("ja, maar alleen de eerste", "misschien", een vraag terug) = `Anders`: dan beslist
//! het gesprek (de AI), niet een gok. Hoog-risico-acties houden hun eigen bevestiging (knop, goedkeuring).
//!
//! Dezelfde regels staan voor de interface in `apps/command-center/src/lib/ariaIntent.ts`; de testzinnen
//! hieronder staan daar ook. Pas ze samen aan.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Ja,
    Nee,
    Anders,
}

/// Kleine letters, leestekens weg, veelvoorkomende schrijfwijzen gelijkgetrokken ("oké", "okey", "jaaa").
pub fn normalize(text: &str) -> String {
    let lower = text.to_lowercase();
    let cleaned: String = lower
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ë' => 'e',
            'ï' => 'i',
            c if c.is_alphanumeric() || c == '\'' || c == '\u{2019}' => c,
            _ => ' ',
        })
        .collect();
    cleaned
        .replace('\u{2019}', "'")
        .split_whitespace()
        .map(|w| match w {
            "oke" | "okey" | "okay" | "okee" | "okie" | "k" | "kk" | "oki" => "ok".to_string(),
            "yess" | "yes" | "yeah" | "yea" | "yup" | "yep" | "ye" => "yes".to_string(),
            "dont" => "don't".to_string(),
            w if w.len() >= 2 && w.chars().all(|c| c == 'j' || c == 'a') && w.starts_with('j') && w.ends_with('a') => "ja".to_string(),
            w if w.len() >= 3 && w.chars().all(|c| c == 'n' || c == 'e') && w.starts_with("ne") => "nee".to_string(),
            w => w.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// Zinnen die "ja" betekenen (heel of als begin van het antwoord).
const YES: [&str; 64] = [
    "ja", "jazeker", "ja zeker", "zeker", "zeker weten", "prima", "goed", "is goed", "dat is goed", "ok", "doe maar", "doe dat maar",
    "ga maar door", "ga door", "ga verder", "ga je gang", "akkoord", "klopt", "helemaal goed", "dat lijkt me goed", "lijkt me goed",
    "lijkt me prima", "graag", "ja graag", "natuurlijk", "uiteraard", "top", "perfect", "prima doe maar", "ja hoor", "is prima",
    "waarom niet", "geen probleem", "yes", "sure", "go ahead", "approved", "sounds good", "of course", "please do", "do it",
    "let's do it", "lets do it", "let's go", "go for it", "absolutely", "definitely", "fine", "alright", "all right", "right",
    "correct", "great", "why not", "no problem", "yes please", "please", "agreed", "موافق", "نعم", "حسنا", "تمام", "أكيد", "طيب",
];

// Zinnen die "nee" betekenen.
const NO: [&str; 34] = [
    "nee", "neen", "nope", "liever niet", "laat maar", "niet doen", "doe maar niet", "annuleren", "annuleer", "stop", "stop maar",
    "afgekeurd", "nooit", "niet nu", "nu niet", "nog niet", "hoeft niet", "no", "nah", "don't", "do not", "cancel", "not now",
    "never mind", "nevermind", "no thanks", "no thank you", "rather not", "not yet", "skip", "لا", "كلا", "لا شكرا", "ليس الآن",
];

// "Ja, maar …": een voorwaarde of correctie. Dan is het geen kaal ja.
const BUT: [&str; 14] = ["maar", "behalve", "alleen", "eerst", "wacht", "but", "except", "only", "first", "wait", "instead", "لكن", "فقط", "بدلا"];

// Twijfel is nooit toestemming.
const DOUBT: [&str; 12] = ["misschien", "weet niet", "geen idee", "denk het niet", "twijfel", "maybe", "perhaps", "not sure", "don't know", "i guess", "ربما", "لا أعرف"];

const PRAISE: [&str; 12] = ["goed gedaan", "goed zo", "goed bezig", "bedankt", "dank je", "dankjewel", "thanks", "thank you", "good job", "well done", "nice", "شكرا"];

/// "maar" in "doe maar", "laat maar" is geen voorwaarde; alleen een losse "maar" ("ja, maar …") telt.
fn has_condition(text: &str) -> bool {
    let mut rest = format!(" {text} ");
    for filler in [" doe dat maar ", " doe maar ", " ga maar door ", " laat maar ", " stop maar ", " gewoon maar ", " eerst maar "] {
        rest = rest.replace(filler, " ");
    }
    BUT.iter().any(|b| rest.contains(&format!(" {b} ")))
}

fn starts_with_phrase(text: &str, phrase: &str) -> bool {
    text == phrase || text.starts_with(&format!("{phrase} "))
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    text == phrase || text.starts_with(&format!("{phrase} ")) || text.ends_with(&format!(" {phrase}")) || text.contains(&format!(" {phrase} "))
}

/// Wat betekent dit antwoord op een ja/nee-vraag van ARIA?
pub fn classify(text: &str) -> Reply {
    let t = normalize(text);
    if t.is_empty() || text.trim_end().ends_with('?') {
        return Reply::Anders;
    }
    let words = t.split(' ').count();
    if DOUBT.iter().any(|d| contains_phrase(&t, d)) {
        return Reply::Anders;
    }
    // "Geen probleem", "waarom niet" en "no problem" zijn ja, ook al staat er "geen", "niet" of "no" in.
    let yes_despite_no = ["geen probleem", "waarom niet", "why not", "no problem", "no worries"];
    if yes_despite_no.iter().any(|p| contains_phrase(&t, p)) {
        return Reply::Ja;
    }
    let negative = NO.iter().any(|n| contains_phrase(&t, n));
    // Een compliment of bedankje ("goed gedaan", "thanks") is geen toestemming.
    if PRAISE.iter().any(|p| starts_with_phrase(&t, p)) {
        return Reply::Anders;
    }
    let positive = YES.iter().any(|y| starts_with_phrase(&t, y));
    match (positive, negative) {
        // "Nee, laat maar", "ok laat maar" (ok als opvulling): nee wint als het ontkennend afsluit of begint.
        (_, true) if NO.iter().any(|n| starts_with_phrase(&t, n)) => {
            if has_condition(&t) {
                Reply::Anders
            } else {
                Reply::Nee
            }
        }
        (true, true) => {
            // "Ok, laat maar" / "goed, niet doen": het laatste woord telt.
            if NO.iter().any(|n| t.ends_with(n)) {
                Reply::Nee
            } else {
                Reply::Anders
            }
        }
        (false, true) => {
            if words <= 6 {
                Reply::Nee
            } else {
                Reply::Anders
            }
        }
        (true, false) => {
            if has_condition(&t) || words > 8 {
                Reply::Anders
            } else {
                Reply::Ja
            }
        }
        (false, false) => Reply::Anders,
    }
}

/// B240 (Harness 2.0, "één ingang", stap 1): de gedeelde wegwijzer. De ARIA-chat (`assistent`) en de
/// opdrachtbalk (`opdracht`) vragen dit eerst, vóór er een AI aan te pas komt. Alleen wat zonder twijfel
/// te herkennen is krijgt een vaste route; al het andere blijft `Overig` en gaat zoals voorheen naar de AI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// "Wie doet wat?": ARNET antwoordt uit de eigen gegevens (rol, specialisme, lopend werk).
    WieDoetWat,
    /// Een vraag over de eigen gegevens: ARNET rekent het antwoord zelf uit (`opdracht::answer_question`).
    DataVraag { onderwerp: &'static str, periode: &'static str },
    /// B245: "Is mijn winkel gekoppeld?": de echte stand van Shopify, WooCommerce en bol.com.
    WinkelStatus,
    /// B247: "Hoe koppel ik Shopify?": vaste stappen per kanaal ("shopify", "woocommerce", "bol").
    KoppelHulp { kanaal: &'static str },
    Overig,
}

const WIE_DOET_WAT: [&str; 18] = [
    "wie doet wat", "wie is verantwoordelijk", "wie zijn verantwoordelijk", "welke agent doet", "welke agents doen", "wie zit er in mijn team",
    "wie zitten er in mijn team", "wie zijn mijn agents", "wat doen mijn agents", "wie van het team doet", "wie doet er wat",
    "who does what", "who is responsible", "who's responsible", "which agent does", "who is on my team", "who's on my team", "what do my agents do",
];

const STRATEGY_OR_HOWTO: [&str; 16] = [
    "hoe krijg", "hoe kan", "hoe moet", "hoe maak", "hoe verhoog", "hoe verbeter", "hoe bouw",
    "how do i", "how can i", "how to ", "how should", "how do we",
    "tips voor", "ideeen voor", "ideeën voor", "advies over",
];
/// FastPath fase 3: een open vraag (waarom, mening, advies, hoe schrijf je …) is geen vraag naar de stand, ook al staat
/// er "omzet" of "factuur" in. Hele woorden aan het begin, of een stuk van de zin.
const OPEN_VRAAG: [&str; 38] = [
    "waarom", "hoezo", "hoe komt", "hoe kwam", "waardoor", "hoe schrijf", "hoe stuur", "hoe werkt", "hoe werken", "hoe zorg", "hoe zou", "hoe doe ik", "hoe doe je", "hoe begin", "hoe voer",
    "wat vind", "wat denk", "wat raad", "wat zou", "wat als", "wat moet ik doen", "wat betekent", "wat zijn goede", "wat is een ", "goed genoeg", "voldoende om",
    "why", "how come", "how does a ", "how does an ", "how would", "what do you think", "what would", "what if", "what is a ", "what are good", "good enough", "enough to",
];
const FILE_SEARCH_PREFIX: [&str; 7] = ["waar is ", "waar staat ", "zoek ", "vind ", "find ", "search ", "open "];
const COMPOUND_COMMAND: [&str; 10] = [
    " en maak ", " en stuur ", " en verstuur ", " en schrijf ", " en zet ",
    " and create ", " and send ", " and make ", " and write ", " and set ",
];

/// `deel` staat in `t` en begint daar bij een nieuw woord.
fn bevat_vanaf_woord(t: &str, deel: &str) -> bool {
    t.match_indices(deel).any(|(i, _)| !t[..i].chars().next_back().is_some_and(char::is_alphanumeric))
}

/// FastPath fase 3: hoe zeker is de wegwijzer? Alleen `Zeker` mag de AI in de chat overslaan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zekerheid {
    /// Elk woord van de vraag is bekend en het antwoord dekt de hele vraag.
    Zeker,
    /// Het onderwerp is herkend, maar er staat iets bij wat een vast antwoord niet kan weten.
    Twijfel,
    Onbekend,
}

// Vraagwoorden en opvulling die niets aan de vraag veranderen.
const VULLING: [&str; 36] = [
    "hoe", "hoeveel", "wat", "welke", "is", "zijn", "staan", "staat", "gaat", "heb", "hebben", "we", "ik", "wij", "mijn", "onze", "ons", "de", "het", "er", "in", "van", "met",
    "nu", "nog", "deze", "dit", "voor", "op", "mij", "totale", "totaal", "aria", "hoi", "eigenlijk", "even",
];
const PERIODE: [&str; 3] = ["vandaag", "week", "maand"];

/// Elk woord moet bekend zijn. "Hoe was de omzet vorige week?", "… van Jansen", "… vergeleken met mei" heeft een woord
/// dat het vaste antwoord niet kent: dan is het twijfel en antwoordt de AI, die het gesprek en dezelfde cijfers heeft.
pub fn zekerheid(text: &str) -> (Route, Zekerheid) {
    let route = route(text);
    let t = text.trim().to_lowercase();
    let w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // Een teken als "$" of "+" kan de vraag veranderen; bij het knippen in woorden zou het verdwijnen.
    let vreemd = t.chars().any(|c| !c.is_alphanumeric() && !c.is_whitespace() && !"?!.,'’".contains(c));
    let periodes = w.iter().filter(|x| PERIODE.contains(x)).count();
    let heeft = |l: &[&str]| w.iter().any(|x| l.contains(x));
    let bekend = |extra: &[&str]| w.iter().all(|x| VULLING.contains(x) || PERIODE.contains(x) || extra.contains(x));
    // "Wat is omzet?" vraagt uitleg; "wat is mijn omzet" of "hoeveel …" vraagt de stand.
    let eigen = heeft(&["mijn", "onze", "we", "ik", "wij", "ons", "mij", "hoeveel", "welke", "ging", "staan", "staat", "lopen"]) || periodes == 1;
    let zeker = match &route {
        Route::Overig => return (route, Zekerheid::Onbekend),
        Route::WieDoetWat => true,
        // Zonder periode zou ARNET er zelf een kiezen; twee periodes passen niet in één antwoord.
        // "Wat verkoop ik deze maand?" vraagt om producten, niet om een totaal.
        Route::DataVraag { onderwerp: "verkoop", .. } => periodes == 1 && !w.windows(2).any(|p| matches!(p, ["verkoop", "ik"] | ["ik", "verkoop"] | ["verkopen", "we" | "wij"] | ["we" | "wij", "verkopen"])) && bekend(&["verkoop", "verkopen", "omzet", "bestellingen", "binnengekomen", "was", "waren", "ging", "gemaakt", "gehad"]),
        // Het vaste antwoord gaat over openstaande facturen.
        Route::DataVraag { onderwerp: "facturen", .. } => periodes == 0 && eigen && heeft(&["open", "openstaande", "laat"]) && bekend(&["facturen", "open", "openstaande", "te", "laat"]),
        Route::DataVraag { onderwerp: "goedkeuringen", .. } => periodes == 0 && eigen && bekend(&["goedkeuringen", "goedkeuring", "goedkeuren", "wacht", "wachten", "moet", "open", "openstaande"]),
        // Alleen lopend werk: geblokkeerd werk dat op de gebruiker wacht, staat niet in het vaste antwoord.
        Route::DataVraag { onderwerp: "taken", .. } => periodes == 0 && heeft(&["lopen", "lopende"]) && bekend(&["taken", "lopen", "lopende"]),
        // Het vaste antwoord gaat altijd over vandaag.
        Route::DataVraag { onderwerp: "logboek", .. } => heeft(&["vandaag"]) && periodes == 1 && bekend(&["logboek", "actielogboek"]),
        Route::DataVraag { onderwerp: "automatiseringen", .. } => periodes == 0 && eigen && bekend(&["automatiseringen", "routines", "automatische", "lopen", "aan", "actief"]),
        // Ook "bestverkocht": dat vaste antwoord kent alleen Shopify.
        Route::DataVraag { .. } => false,
        Route::WinkelStatus => periodes == 0 && bekend(&["winkel", "winkels", "webshop", "shopify", "woocommerce", "bol", "com", "gekoppeld", "verbonden", "aangesloten", "al", "goed"]),
        Route::KoppelHulp { .. } => {
            // Precies één kanaal genoemd: "hoe koppel ik Shopify aan WooCommerce?" is iets anders.
            let kanalen = [&["shopify"][..], &["woocommerce", "wordpress"], &["bol"]].iter().filter(|k| heeft(k)).count();
            // "Hoe sluit ik mijn winkel?" gaat over sluiten, "hoe sluit ik … aan?" over koppelen.
            periodes == 0 && kanalen == 1 && (!heeft(&["sluit"]) || heeft(&["aan"])) && bekend(&["koppel", "verbind", "sluit", "aan", "shopify", "woocommerce", "wordpress", "bol", "com", "winkel", "webshop", "arnet"])
        }
    };
    (route, if zeker && !vreemd { Zekerheid::Zeker } else { Zekerheid::Twijfel })
}

pub fn route(text: &str) -> Route {
    let t = text.trim().to_lowercase();
    if WIE_DOET_WAT.iter().any(|p| t.contains(p)) {
        return Route::WieDoetWat;
    }
    // B245 (klantsimulatie ARIA-001): statusvragen waarvan het antwoord in ARNET zelf staat.
    if ["wat wacht op mij", "wat wacht er op mij", "wat moet ik goedkeuren", "what is waiting for me", "what's waiting for me"].iter().any(|p| t.contains(p)) {
        return Route::DataVraag { onderwerp: "goedkeuringen", periode: "week" };
    }
    // B247 (klantsimulatie SHOPIFY-001): uitleg hoe je een winkel koppelt.
    if ["hoe koppel", "hoe verbind", "hoe sluit ik", "how do i connect", "how to connect", "how do i link"].iter().any(|p| t.contains(p)) {
        let kanaal = if t.contains("woo") || t.contains("wordpress") {
            Some("woocommerce")
        } else if t.contains("bol") {
            Some("bol")
        } else if t.contains("shopify") || t.contains("winkel") || t.contains("webshop") || t.contains("store") || t.contains("shop") {
            Some("shopify")
        } else {
            None
        };
        if let Some(kanaal) = kanaal {
            return Route::KoppelHulp { kanaal };
        }
    }
    let shop = ["winkel", "webshop", "shopify", "woocommerce", "bol.com", "store", "shop"].iter().any(|w| t.contains(w));
    let linked = ["gekoppeld", "verbonden", "aangesloten", "connected", "linked"].iter().any(|w| t.contains(w));
    if shop && linked && (text.trim_end().ends_with('?') || t.starts_with("is ") || t.starts_with("zijn ") || t.starts_with("are ")) {
        return Route::WinkelStatus;
    }
    if STRATEGY_OR_HOWTO.iter().any(|p| t.contains(p))
        || OPEN_VRAAG.iter().any(|p| bevat_vanaf_woord(&t, p))
        || FILE_SEARCH_PREFIX.iter().any(|p| t.starts_with(p))
        || COMPOUND_COMMAND.iter().any(|p| t.contains(p))
    {
        return Route::Overig;
    }
    let words: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // Alleen echte vragen (geen opdrachten als "maak een factuur"): vraagwoord vooraan of een vraagteken.
    let question = text.trim_end().ends_with('?')
        || words.first().is_some_and(|w| ["hoe", "hoeveel", "wat", "welke", "wanneer", "staan", "zijn", "is", "how", "what", "which", "when", "are"].contains(w));
    let command = words.first().is_some_and(|w| ["maak", "stuur", "verstuur", "schrijf", "zet", "pas", "create", "send", "write", "make", "set"].contains(w));
    if !question || command {
        return Route::Overig;
    }
    let has = |list: &[&str]| words.iter().any(|w| list.iter().any(|k| w.starts_with(k)));
    // B248: "wat is mijn best verkopende product?" (vóór het algemene onderwerp verkoop).
    if ["best verkop", "bestverkop", "best verkocht", "bestverkocht", "meest verkocht", "bestseller", "best selling", "best-selling", "top product", "topproduct"].iter().any(|p| t.contains(p)) {
        let periode = if has(&["vandaag", "today"]) { "vandaag" } else if has(&["week"]) { "week" } else { "maand" };
        return Route::DataVraag { onderwerp: "bestverkocht", periode };
    }
    let onderwerp = if has(&["factu", "invoice"]) {
        "facturen"
    } else if has(&["verkoop", "verkocht", "omzet", "bestelling", "sales", "revenue", "orders"]) {
        "verkoop"
    } else if has(&["goedkeuring", "approval"]) {
        "goedkeuringen"
    } else if has(&["taken", "taak", "tasks"]) {
        "taken"
    } else if has(&["logboek"]) {
        "logboek"
    } else if has(&["automatiser", "automation", "routine", "voorraadsync"]) {
        "automatiseringen"
    } else if has(&["exposure", "clipper"]) {
        "exposure"
    } else {
        return Route::Overig;
    };
    let periode = if has(&["vandaag", "today"]) {
        "vandaag"
    } else if has(&["maand", "month"]) {
        "maand"
    } else {
        "week"
    };
    Route::DataVraag { onderwerp, periode }
}

/// B320: verwijst een bericht terug naar iets eerder in het gesprek ("zoek dat op internet", "zijn die
/// uitverkocht?", "en die?", "zoek meer informatie daarover")? Dan hoort het niet bij een vaste route
/// (bestanden zoeken, een vast winkelantwoord) die alleen naar deze ene zin kijkt, maar bij de AI die het
/// gesprek kent. Vaste regels, geen AI: verwijswoord vlak na een zoek- of vraagwoord, na een voorzetsel
/// ("naar dat idee"), een woord als "daarover", of een bericht dat alleen uit een verwijswoord bestaat.
/// "het" telt alleen als het niet vóór een zelfstandig naamwoord staat ("zoek het rapport" is geen verwijzing).
/// Dezelfde regels en testzinnen staan in `ariaIntent.ts` (`refersBack`).
pub fn verwijst_terug(text: &str) -> bool {
    const ALTIJD: [&str; 10] = ["daarvan", "daarover", "daarmee", "daaruit", "hiervan", "hierover", "ervan", "erover", "eraan", "daarnaar"];
    const VERWIJS: [&str; 10] = ["dat", "die", "dit", "deze", "that", "those", "these", "this", "it", "them"];
    const START: [&str; 30] = [
        "zoek", "vind", "open", "toon", "lees", "zijn", "is", "kost", "kosten", "heeft", "hebben", "wat", "hoeveel", "waar", "wanneer",
        "welke", "search", "find", "look", "show", "read", "are", "does", "do", "what", "how", "where", "when", "which", "google",
    ];
    const NA_HET: [&str; 9] = ["op", "online", "na", "maar", "ook", "nog", "even", "eens", "up"];
    const VOORZETSEL: [&str; 6] = ["naar", "over", "for", "about", "van", "of"];
    let lower = text.to_lowercase();
    let mut words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    while words.first().is_some_and(|w| ["en", "and", "ok", "oke", "okay"].contains(w)) {
        words.remove(0);
    }
    if words.is_empty() {
        return false;
    }
    if words.len() <= 2 && words.iter().all(|w| VERWIJS.contains(w) || *w == "het" || *w == "ook") {
        return true;
    }
    if words.iter().any(|w| ALTIJD.contains(w)) {
        return true;
    }
    if START.contains(&words[0]) {
        for i in 1..words.len().min(3) {
            if VERWIJS.contains(&words[i]) || (words[i] == "het" && words.get(i + 1).is_none_or(|n| NA_HET.contains(n))) {
                return true;
            }
        }
    }
    words.windows(2).any(|w| VOORZETSEL.contains(&w[0]) && VERWIJS.contains(&w[1]))
}

#[cfg(test)]
pub(crate) const TEST_VERWIJST: [&str; 16] = [
    "zoek dat op internet", "zoek het op internet", "zoek dat op", "zoek die op google", "zoek op internet naar dat idee",
    "zoek meer informatie daarover", "waar staat dat", "Zijn die uitverkocht?", "kost dat minder dan 20 euro?", "En die?",
    "en hoeveel kost die?", "search that on the web", "look it up online", "what does it cost?", "welke van die producten zijn uitverkocht?",
    "Wat is het?",
];

#[cfg(test)]
pub(crate) const TEST_VERWIJST_NIET: [&str; 14] = [
    "zoek de factuur van Jansen", "zoek op internet naar racefietsen", "welke producten kosten minder dan 10 euro?", "is bestelling #1002 betaald?",
    "zoek het rapport van mei", "wat is het weer in Utrecht?", "hoeveel producten hebben we die minder dan 10 euro kosten?", "wat kost de blauwe muts?",
    "ik denk dat de mutsen op zijn", "open Downloads", "Wie doet wat in mijn team?", "Hoe gaat het?", "is het weer morgen goed?", "Hoi",
];

/// Open vragen met een bekend onderwerpwoord (zelfde lijst als `TEST_OPEN_VRAAG` in `ariaIntent.ts`).
#[cfg(test)]
pub(crate) const TEST_OPEN_VRAAG: [&str; 21] = [
    "waarom daalt mijn omzet?", "hoe komt het dat mijn omzet daalt?", "wat vind je van mijn verkoop?", "is mijn omzet goed genoeg om iemand aan te nemen?",
    "wat zijn goede taken voor een stagiair?", "hoe schrijf ik een factuur?", "Hoe werkt een factuur?", "Wat betekent omzet?", "Wat zou jij doen aan mijn verkoop?", "wat is een factuur?",
    "Why are my sales down?", "What do you think of my revenue?", "How does an invoice work?", "Weet je waarom de verkoop vandaag laag is?", "Wat als mijn omzet halveert?", "Is my revenue good enough to hire?",
    "Waarom is de verkoop weer laag vandaag?", "Hoe komt het dat de verkoop weer lager is?", "Waarom lukt het ophalen van mijn bestellingen niet?", "Hoe werkt het ophalen van bestellingen?", "Why did the sync of my orders fail?",
];

#[cfg(test)]
pub(crate) const TEST_JA: [&str; 28] = [
    "Ja", "jazeker", "Zeker!", "Prima", "Goed", "Is goed", "Oké", "oke", "OK", "Doe maar", "Ga maar door", "Akkoord", "Klopt",
    "Helemaal goed", "Sounds good", "Yes", "Sure", "Go ahead", "Approved", "موافق", "نعم", "Prima, doe maar.", "Ja hoor, ga je gang.",
    "Dat lijkt me goed.", "Yes, please.", "jaaa", "geen probleem", "ok doe maar",
];

#[cfg(test)]
pub(crate) const TEST_NEE: [&str; 15] = [
    "Nee", "Nope", "Liever niet", "Laat maar", "Niet doen", "Annuleren", "Stop maar", "Afgekeurd", "No", "Don't", "Cancel",
    "Not now", "لا", "Nee, laat maar.", "ok, laat maar",
];

#[cfg(test)]
pub(crate) const TEST_ANDERS: [&str; 10] = [
    "Ja, maar alleen de eerste", "Misschien", "Wat bedoel je?", "Hoe gaat het met je?", "Yes but only for Instagram",
    "Wat is het weer in Utrecht", "Hoi", "Bedankt, goed gedaan", "I don't know", "Zet eerst de prijzen goed en daarna pas de foto's",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b320_vervolgzin_verwijst_terug_naar_het_gesprek() {
        for t in TEST_VERWIJST {
            assert!(verwijst_terug(t), "{t}");
        }
        for t in TEST_VERWIJST_NIET {
            assert!(!verwijst_terug(t), "{t}");
        }
    }

    #[test]
    fn b240_gedeelde_wegwijzer() {
        use Route::*;
        assert_eq!(route("Wie doet wat in mijn team?"), WieDoetWat);
        assert_eq!(route("Hoe ging de verkoop deze week?"), DataVraag { onderwerp: "verkoop", periode: "week" });
        assert_eq!(route("Welke facturen zijn te laat?"), DataVraag { onderwerp: "facturen", periode: "week" });
        assert_eq!(route("Wat staat er vandaag in het logboek?"), DataVraag { onderwerp: "logboek", periode: "vandaag" });
        assert_eq!(route("How were sales this month?"), DataVraag { onderwerp: "verkoop", periode: "maand" });
        assert_eq!(route("Hoeveel goedkeuringen wachten er?"), DataVraag { onderwerp: "goedkeuringen", periode: "week" });
        assert_eq!(route("Welke automatiseringen lopen er?"), DataVraag { onderwerp: "automatiseringen", periode: "week" });
        assert_eq!(route("Staan mijn automatische routines aan?"), DataVraag { onderwerp: "automatiseringen", periode: "week" });
        assert_eq!(route("Hoe staat de voorraadsync ervoor?"), DataVraag { onderwerp: "automatiseringen", periode: "week" });
        assert_eq!(route("Which automations are running?"), DataVraag { onderwerp: "automatiseringen", periode: "week" });
        // B245: statusvragen uit de klantsimulatie
        assert_eq!(route("Wat wacht op mij?"), DataVraag { onderwerp: "goedkeuringen", periode: "week" });
        assert_eq!(route("Welke taken lopen nog?"), DataVraag { onderwerp: "taken", periode: "week" });
        assert_eq!(route("Is mijn winkel gekoppeld?"), WinkelStatus);
        assert_eq!(route("Is Shopify connected?"), WinkelStatus);
        assert_eq!(route("Koppel mijn winkel"), Overig);
        // B248: best verkopend product is een vraag; het doel "verhoog de verkoop" blijft een opdracht voor de AI
        assert_eq!(route("Wat is mijn best verkopende product?"), DataVraag { onderwerp: "bestverkocht", periode: "maand" });
        assert_eq!(route("What are my bestsellers this week?"), DataVraag { onderwerp: "bestverkocht", periode: "week" });
        assert_eq!(route("Ik wil de verkoop van mijn best verkopende product verhogen"), Overig);
        // B247: uitleg per kanaal
        assert_eq!(route("Hoe koppel ik Shopify?"), KoppelHulp { kanaal: "shopify" });
        assert_eq!(route("hoe koppel ik mijn WooCommerce winkel"), KoppelHulp { kanaal: "woocommerce" });
        assert_eq!(route("How do I connect bol.com?"), KoppelHulp { kanaal: "bol" });
        assert_eq!(route("Hoe koppel ik Gmail?"), Overig);
        // Opdrachten, strategievragen, bestandszoekopdrachten en gewone gesprekken gaan zoals voorheen naar de AI
        for t in [
            "Maak een factuur voor Jansen van 50 euro",
            "Maak een automatisering voor elke ochtend",
            "Hoe maak ik een automatisering?",
            "Schrijf een post over de zomeractie",
            "Wat is het weer in Utrecht?",
            "Hoi",
            "Ja",
            "Verkoop meer!",
            "Hoe krijg ik meer verkoop?",
            "How can I increase sales of my best-selling product?",
            "Hoe staan de facturen en maak een concept",
            "Waar is de factuur van Jansen?",
        ] {
            assert_eq!(route(t), Overig, "{t}");
        }
    }

    #[test]
    fn fastpath_open_vragen_gaan_niet_naar_een_vast_antwoord() {
        for t in TEST_OPEN_VRAAG {
            assert_eq!(zekerheid(t), (Route::Overig, Zekerheid::Onbekend), "{t}");
        }
    }

    #[test]
    fn fastpath_statusvragen_houden_hun_vaste_antwoord() {
        for t in ["Hoe doet mijn verkoop het vandaag?", "Hoe doen we het qua omzet deze week?", "How does my revenue look this week?", "What does my revenue look like?"] {
            assert!(matches!(route(t), Route::DataVraag { onderwerp: "verkoop", .. }), "{t}");
        }
    }

    #[test]
    fn fastpath_alleen_zeker_als_elk_woord_bekend_is() {
        for t in [
            "Hoe ging de verkoop deze week?", "Hoeveel omzet heb ik vandaag?", "wat is mijn omzet deze maand", "Welke facturen zijn te laat?", "Hoeveel goedkeuringen wachten er?", "Wat wacht op mij?",
            "Welke taken lopen nog?", "Wat staat er vandaag in het logboek?", "Staan mijn automatische routines aan?", "Is mijn winkel gekoppeld?", "Hoe koppel ik Shopify?", "Hoeveel bestellingen hebben we vandaag gehad?", "Hoe sluit ik Shopify aan?",
            "Wie doet wat in mijn team?",
        ] {
            assert_eq!(zekerheid(t).1, Zekerheid::Zeker, "{t}");
        }
        for t in [
            "Wat is omzet?", "Wat zijn taken?", "wat zijn facturen", "Hoe was de omzet vorige week?", "Hoeveel omzet heb ik?", "Wat is de omzet van gisteren?", "Hoeveel omzet heb ik deze week en deze maand?",
            "Welke facturen van Jansen zijn te laat?", "Is mijn omzet deze week goed?", "Is de omzet deze week hoger dan in mei?", "Welke taken heeft Marketing?", "Hoeveel bestellingen deze week uit België?",
            "Wat stond er deze week in het logboek?", "Welke facturen zijn vandaag te laat?", "Is mijn winkel gekoppeld met Instagram?", "Hoe koppel ik Shopify aan Gmail?", "Hoeveel verkoop ik deze week niet?",
            "Welke taken moet ik vandaag eerst doen?", "Wat verkoop ik deze maand?", "Hoe sluit ik mijn Shopify winkel?", "Welke taken heb ik gemaakt?", "Hoeveel taken hebben we gehad?", "Welke taken staan open?", "Welke goedkeuringen heb ik gehad?",
            "Wat is mijn omzet deze week in $?", "Hoe gaat de verkoop van week op week?", "Wat is mijn best verkopende product deze maand?", "Hoeveel facturen heb ik gemaakt?", "Hoe koppel ik Shopify aan WooCommerce?", "Hoe koppel ik mijn winkel?", "wat is mijn omzet deze week in dollars", "Hoe staan mijn facturen en taken?",
        ] {
            assert_eq!(zekerheid(t).1, Zekerheid::Twijfel, "{t}");
        }
        assert_eq!(zekerheid("Hoi").1, Zekerheid::Onbekend);
    }

    #[test]
    fn ja_nee_en_twijfel_in_drie_talen() {
        for t in TEST_JA {
            assert_eq!(classify(t), Reply::Ja, "{t}");
        }
        for t in TEST_NEE {
            assert_eq!(classify(t), Reply::Nee, "{t}");
        }
        for t in TEST_ANDERS {
            assert_eq!(classify(t), Reply::Anders, "{t}");
        }
    }

    #[test]
    fn schrijfwijzen_worden_gelijkgetrokken() {
        assert_eq!(normalize("Oké!!  Doe   maar."), "ok doe maar");
        assert_eq!(normalize("Jaaaa"), "ja");
        assert_eq!(normalize("Neeee"), "nee");
        assert_eq!(normalize("Yeah"), "yes");
    }
}
