//! Bediening met muis en toetsenbord (B268, veiligheidslaag): de regels voor "een agent bedient een
//! programma op het scherm". Dit bestand bevat **geen** muis of toetsenbord zelf; dat levert de app
//! (per besturingssysteem) via `Bureaublad`. Hier staat wat mag, wanneer er gestopt wordt en hoe de
//! uitkomst eerlijk wordt gemeld. Zonder aangesloten `Bureaublad` gebeurt er niets.
//!
//! Verloop (kijken → plannen → toestemming → doen → controleren):
//! 1. de agent stelt een **vaste lijst stappen** voor één programma voor (`computer.bedienen`);
//! 2. de gebruiker keurt precies die lijst goed (altijd, ongeacht autonomie; `werk::always_approval`);
//! 3. vóór elke stap: noodstop, staat bediening nog aan, en staat het **juiste venster** voor;
//! 4. na afloop: is het scherm veranderd? Zo niet, dan zegt de uitkomst dat eerlijk.
//!
//! Kijken (B272): `computer.kijken` maakt een beeld van **alleen het venster** van een toegestaan
//! programma en legt dat met een vraag voor aan het AI-model van de agent. Zelfde grenzen als bedienen
//! (aan, toegestaan programma, juiste venster voor, nooit ARNET of een wachtwoordvenster), en altijd met
//! goedkeuring: het beeld kan naar een online AI-dienst gaan en kan alles tonen wat in dat venster staat.
//!
//! Openen (fase 6, B305): `computer.openen` start een toegestaan programma of haalt het naar voren, en
//! `computer.website` opent een openbaar webadres in een toegestane browser. Daarna kan de agent kijken en
//! bedienen zoals bij elk ander programma. Webpagina's worden niet van binnenuit (via de WebView van ARNET)
//! bediend: alleen via het venster van de eigen browser van de gebruiker, met dezelfde poorten.
//!
//! Grenzen (bewust streng):
//! - **Standaard uit**: de gebruiker zet "Bediening" zelf aan, en alleen programma's die hij voor ARIA
//!   heeft toegestaan (`aria_apps_allowed`) mogen bediend worden.
//! - **Nooit ARNET zelf**: anders zou een agent op "Goedkeuren" kunnen klikken en zo zijn eigen
//!   toestemming geven. Ook nooit een venster dat om een wachtwoord of beheerdersrechten vraagt, en nooit
//!   een venster om te betalen of te bankieren (geld gaat altijd via de goedkeuringen van ARNET).
//! - **Geen sleutels typen**: tekst die op een sleutel of wachtwoord lijkt wordt geweigerd.
//! - **Alleen bekende toetscombinaties**; niets dat het systeem vergrendelt, afsluit of een venster sluit.
//! - **Plakken** (B492) kan tot 8.000 tekens met witregels; de goedkeuring toont de hele tekst. Plakken verstuurt
//!   niets: een klik op versturen of Enter is een eigen stap.
//! - Hooguit 20 stappen per goedkeuring; staat er een ander venster voor, dan stopt de reeks meteen.

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

use crate::geheugen::looks_secret;
use crate::store::{append_log, emergency_active, Paths, Settings};

pub const MAX_STAPPEN: usize = 20;
const MAX_TEKST: usize = 500;
pub const MAX_PLAK: usize = 8_000;
const MAX_COORD: i64 = 20_000;

/// Toetscombinaties die mogen (kleine letters, met +).
pub const TOETSEN: [&str; 24] = [
    "enter", "tab", "shift+tab", "escape", "backspace", "delete", "spatie", "omhoog", "omlaag", "links", "rechts", "home", "end", "pageup", "pagedown",
    "ctrl+a", "ctrl+c", "ctrl+v", "ctrl+x", "ctrl+z", "ctrl+s", "ctrl+f", "ctrl+n", "ctrl+o",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Stap {
    Klik { x: i32, y: i32, rechts: bool },
    Typ { tekst: String },
    Plak { tekst: String },
    Toets { combinatie: String },
    Scroll { regels: i32 },
    Wacht { ms: u64 },
}

/// Het venster dat nu voor staat.
#[derive(Clone, Debug, PartialEq)]
pub struct Venster {
    /// Naam van het programma (zoals het systeem die geeft).
    pub app: String,
    pub titel: String,
}

/// Een beeld van het venster dat voor staat (B272).
#[derive(Clone, Debug, PartialEq)]
pub struct Beeld {
    pub png: Vec<u8>,
    pub breedte: u32,
    pub hoogte: u32,
    /// Waar de linkerbovenhoek van het beeld op het scherm staat (voor klikken op een plek uit het beeld).
    pub x: i32,
    pub y: i32,
}

/// Grootste beeld dat naar een AI-model gaat.
pub const MAX_BEELD_BYTES: usize = 4 * 1024 * 1024;

/// Wat de app per besturingssysteem levert. Elke aanroep is echt: geen nagebootste uitkomst.
pub trait Bureaublad: Send + Sync {
    fn venster_voor(&self) -> Result<Venster, String>;
    /// Een venster waarvoor `past` ja zegt naar voren halen; `true` alleen als het daarna echt voor staat.
    /// Standaard: kan hier (nog) niet.
    fn naar_voren(&self, _past: &dyn Fn(&Venster) -> bool) -> Result<bool, String> {
        Err("Een venster naar voren halen kan op dit systeem nog niet".into())
    }
    /// Een PNG van alleen het venster dat voor staat. Standaard: kan hier (nog) niet.
    fn beeld(&self) -> Result<Beeld, String> {
        Err("Een beeld van een venster maken kan op dit systeem nog niet".into())
    }
    /// B509: de tekst van het klembord nemen en het klembord leegmaken. Standaard: kan hier (nog) niet.
    fn klembord_nemen(&self) -> Result<String, String> {
        Err("Een sleutel van het klembord overnemen kan nu alleen op Windows".into())
    }
    /// Een vingerafdruk van wat er nu op het scherm staat (om "veranderd" te kunnen vaststellen).
    fn schermafdruk(&self) -> Result<u64, String>;
    fn doe(&self, stap: &Stap) -> Result<(), String>;
    /// B310: waar het venster op het scherm staat (x, y, breedte, hoogte), om te controleren dat een klik binnen
    /// het venster valt. Standaard afgeleid van het beeld; `None` = niet te bepalen op dit systeem.
    fn vlak(&self) -> Option<(i32, i32, u32, u32)> {
        self.beeld().ok().map(|b| (b.x, b.y, b.breedte, b.hoogte))
    }
}

static BUREAUBLAD: OnceLock<Mutex<Option<Box<dyn Bureaublad>>>> = OnceLock::new();

/// De app sluit hier haar echte muis/toetsenbord aan (of haalt het weg met `None`).
pub fn sluit_aan(desk: Option<Box<dyn Bureaublad>>) {
    *BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner()) = desk;
}

fn tekst<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("").trim()
}

/// De stappen uit de invoer van het gereedschap, streng gecontroleerd. Onbekend of onveilig = fout, niets "ongeveer".
pub fn lees_stappen(invoer: &Value) -> Result<Vec<Stap>, String> {
    let lijst = invoer["stappen"].as_array().ok_or("Geef \"stappen\": een lijst met wat er op het scherm moet gebeuren")?;
    if lijst.is_empty() || lijst.len() > MAX_STAPPEN {
        return Err(format!("Geef 1 tot {MAX_STAPPEN} stappen per keer"));
    }
    lijst
        .iter()
        .map(|s| {
            let coord = |k: &str| s[k].as_i64().filter(|n| (0..=MAX_COORD).contains(n)).map(|n| n as i32).ok_or(format!("Bij klikken horen \"x\" en \"y\" (0 tot {MAX_COORD})"));
            match tekst(s, "soort") {
                "klik" => Ok(Stap::Klik { x: coord("x")?, y: coord("y")?, rechts: s["rechts"].as_bool().unwrap_or(false) }),
                "typ" => {
                    let t = s["tekst"].as_str().unwrap_or("");
                    // B545: een plaatshouder voor een opgeslagen login; ARNET typt de echte waarde zelf.
                    if crate::inloggegevens::PLAATSHOUDERS.contains(&t.trim()) {
                        if tekst(invoer, "inlog").is_empty() {
                            return Err(format!("\"{}\" kan alleen met \"inlog\": de naam van een opgeslagen login", t.trim()));
                        }
                        return Ok(Stap::Typ { tekst: t.trim().to_string() });
                    }
                    if crate::inloggegevens::PLAATSHOUDERS.iter().any(|p| t.contains(p)) {
                        return Err(format!("Een plaatshouder zoals {} staat alleen in een eigen typstap, zonder andere tekst", crate::inloggegevens::WACHTWOORD));
                    }
                    if t.is_empty() || t.chars().count() > MAX_TEKST || t.chars().any(|c| c.is_control() && c != '\n') {
                        return Err(format!("Typen: 1 tot {MAX_TEKST} tekens, zonder stuurtekens. Langere tekst of tekst met witregels: gebruik soort \"plak\""));
                    }
                    if looks_secret(t) {
                        return Err("Dit lijkt een sleutel of wachtwoord; die typt ARNET nooit in een ander programma".into());
                    }
                    Ok(Stap::Typ { tekst: t.to_string() })
                }
                "plak" => {
                    let t = s["tekst"].as_str().unwrap_or("").replace("\r\n", "\n");
                    if t.trim().is_empty() || t.chars().count() > MAX_PLAK || t.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
                        return Err(format!("Plakken: 1 tot {MAX_PLAK} tekens, zonder stuurtekens"));
                    }
                    // Wat de gebruiker in de goedkeuring leest, is precies wat er geplakt wordt.
                    if crate::computer::misleidend(&t) {
                        return Err("Deze tekst bevat onzichtbare of omdraaiende tekens; die plakt ARNET niet. Geef de tekst zonder die tekens".into());
                    }
                    if looks_secret(&t) {
                        return Err("Dit lijkt een sleutel of wachtwoord te bevatten; die plakt ARNET nooit in een ander programma".into());
                    }
                    Ok(Stap::Plak { tekst: t })
                }
                "toets" => {
                    let c = tekst(s, "combinatie").to_lowercase();
                    if !TOETSEN.contains(&c.as_str()) {
                        return Err(format!("De toets \"{c}\" mag niet. Wel: {}", TOETSEN.join(", ")));
                    }
                    Ok(Stap::Toets { combinatie: c })
                }
                "scroll" => s["regels"].as_i64().filter(|n| (-50..=50).contains(n) && *n != 0).map(|n| Stap::Scroll { regels: n as i32 }).ok_or("Scrollen: \"regels\" van -50 tot 50 (niet 0)".to_string()),
                "wacht" => s["ms"].as_u64().filter(|n| (1..=5000).contains(n)).map(|ms| Stap::Wacht { ms }).ok_or("Wachten: \"ms\" van 1 tot 5000".to_string()),
                anders => Err(format!("Onbekende stap \"{anders}\". Kies klik, typ, plak, toets, scroll of wacht")),
            }
        })
        .collect()
}

/// De stappen in gewone taal, voor de goedkeuring.
pub fn omschrijving(stappen: &[Stap]) -> String {
    omschrijving_vanaf(stappen, 1)
}

/// Zoals `omschrijving`, met de nummers vanaf `eerste` (een deel van een reeks houdt zijn eigen nummers).
fn omschrijving_vanaf(stappen: &[Stap], eerste: usize) -> String {
    stappen
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let wat = match s {
                Stap::Klik { x, y, rechts } => format!("{} op punt ({x}, {y})", if *rechts { "rechts klikken" } else { "klikken" }),
                Stap::Typ { tekst } if tekst == crate::inloggegevens::GEBRUIKERSNAAM => "de gebruikersnaam van de login typen".to_string(),
                Stap::Typ { tekst } if tekst == crate::inloggegevens::WACHTWOORD => "het wachtwoord typen (dat doet ARNET zelf; niemand ziet het)".to_string(),
                Stap::Typ { tekst } if tekst == crate::inloggegevens::CODE => "de code van de authenticator typen (ARNET maakt hem zelf)".to_string(),
                Stap::Typ { tekst } => format!("typen: \"{}\"", tekst.replace('\n', " ⏎ ")),
                // Kort, voor verslag en logboek; de goedkeuring toont de hele tekst eronder (`aanvraag_tekst`).
                Stap::Plak { tekst } => {
                    let begin: String = tekst.chars().take(80).collect::<String>().replace('\n', " ⏎ ").replace('\t', " ");
                    format!("plakken ({} tekens): \"{begin}{}\"", tekst.chars().count(), if tekst.chars().count() > 80 { "…" } else { "" })
                }
                Stap::Toets { combinatie } => format!("toets {combinatie}"),
                Stap::Scroll { regels } => format!("scrollen ({regels} regels)"),
                Stap::Wacht { ms } => format!("{ms} ms wachten"),
            };
            format!("{}. {wat}", i + eerste)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Wat er van een reeks is gedaan (en wat niet), voor het verslag: zonder dit zei het verslag alleen "1 van 1 stappen
/// uitgevoerd" en kon niemand later nagaan welke klik of tekst dat was. Lange tekst wordt ingekort.
fn gedaan_tekst(stappen: &[Stap], gedaan: usize) -> String {
    let kort = |s: &[Stap], eerste: usize| {
        let t = omschrijving_vanaf(s, eerste);
        if t.chars().count() > 220 { format!("{}…", t.chars().take(220).collect::<String>()) } else { t }
    };
    let (wel, niet) = stappen.split_at(gedaan.min(stappen.len()));
    let mut uit = if wel.is_empty() { String::new() } else { format!(" Gedaan: {}.", kort(wel, 1)) };
    if !niet.is_empty() {
        uit.push_str(&format!(" Niet gedaan: {}.", kort(niet, wel.len() + 1)));
    }
    uit
}

/// Titel en uitleg van de goedkeuring: welk programma, welke stappen, wat het gevolg is.
pub fn aanvraag_tekst(wie: &str, app: &str, stappen: &[Stap]) -> (String, String) {
    // B492: een tekst om te plakken staat er helemaal in, als laatste, zodat de uitleg van ARNET er niet in verdwijnt.
    let plakken: String = stappen
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match s {
            Stap::Plak { tekst } => Some(format!("\n\nHele tekst van stap {} (via je klembord, dat ARNET daarna terugzet):\n{tekst}", i + 1)),
            _ => None,
        })
        .collect();
    (
        format!("{app} bedienen met muis en toetsenbord ({} stappen)", stappen.len()),
        format!(
            "{wie} wil het programma {app} bedienen. De stappen, in deze volgorde: {}. ARNET haalt {app} na je goedkeuring naar voren, doet alleen deze stappen, alleen zolang {app} voor staat, en stopt meteen bij de noodstop. Wat een klik of toets in {app} verandert, kan ARNET niet terugdraaien; kijk dus of de stappen kloppen.{plakken}",
            omschrijving(stappen)
        ),
    )
}

/// B516: de afrekenpagina van een webwinkel. Bekijken mag; klikken alleen in een reeks met een apart goedgekeurd akkoord
/// (bestellen). Het betalen zelf (bank, iDEAL, PayPal, kaart) blijft altijd bij de gebruiker.
const AFREKENEN: [&str; 4] = ["afrekenen", "checkout", "check-out", "kassa"];

/// B554: een titel zoals hij te lezen is. Edge zet een onzichtbare spatie in zijn naam ("Microsoft\u{200b} Edge");
/// daardoor herkende ARNET het Edge-venster niet en kwam het nooit naar voren. Onzichtbare tekens gaan eruit, een
/// harde spatie wordt een gewone. Zo glipt er ook geen "sign\u{200b}in" of "check\u{200b}out" langs de controles.
pub fn leesbaar(tekst: &str) -> String {
    tekst
        .chars()
        .filter(|c| !matches!(c, '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}'))
        .map(|c| if matches!(c, '\u{00A0}' | '\u{202F}' | '\u{2007}') { ' ' } else { c })
        .collect()
}

fn afrekenvenster(v: &Venster) -> bool {
    let titel = leesbaar(&v.titel).to_lowercase();
    AFREKENEN.iter().any(|w| titel.contains(w))
}

const AFREKENEN_ZONDER_AKKOORD: &str = "Dit is een afrekenpagina: hier klikt een agent alleen met een apart goedgekeurd akkoord (bestellen)";

/// B508: begin van de melding bij een inlogvenster. De opdracht wacht dan op de gebruiker (`werk::inlog_blokkade`).
pub const INLOGGEN: &str = "Inloggen nodig";

/// Vensters die een agent nooit bedient: ARNET zelf (anders keurt hij zichzelf goed) en vragen om een
/// wachtwoord of beheerdersrechten.
fn verboden_venster(v: &Venster) -> Option<&'static str> {
    let (app, titel) = (leesbaar(&v.app).to_lowercase(), leesbaar(&v.titel).to_lowercase());
    // B555: ARNET zelf herken je aan het programma of aan de naam van zijn eigen venster, niet aan elk woord "arnet" in
    // een titel: een winkel die "arnet-test" heet, maakte elke Shopify-pagina in de browser onbedienbaar.
    if app.contains("arnet") || ["arnet command center", "arnet desktop"].iter().any(|w| titel.contains(w)) {
        return Some("ARNET zelf wordt nooit door een agent bediend");
    }
    // B545: een inlogvenster van een site of programma waarvoor de gebruiker een login heeft opgeslagen, mag een agent
    // bekijken en bedienen (ARNET typt het wachtwoord zelf). Nooit een inlog- of wachtwoordvraag van het systeem zelf.
    let systeem = SYSTEEMVENSTERS.iter().any(|w| app.contains(w) || titel.contains(w));
    let login_past = !systeem && LOGINS.with(|l| l.borrow().iter().any(|h| crate::inloggegevens::past_bij(h, &app, &titel)));
    if login_past {
        return geld_venster(&titel);
    }
    // B508: een inlogvenster: de gebruiker logt zelf in, daarna gaat de opdracht verder.
    if ["aanmelden", "sign in", "sign-in", "log in", "login", "inloggen"].iter().any(|w| app.contains(w) || titel.contains(w)) {
        return Some("Inloggen nodig: dit venster vraagt om in te loggen. Een agent logt nooit zelf in en typt geen wachtwoord");
    }
    let gevoelig = ["wachtwoord", "password", "authenticat", "verificatie vereist", "polkit", "sudo", "beheerder", "administrator", "gebruikersaccountbeheer", "user account control", "windows-beveiliging", "windows security", "credential", "securityagent", "coreautha", "coreservicesuiagent", "sleutelhanger", "keychain", "keyring", "aanmelden", "sign in", "log in", "inloggen"];
    if gevoelig.iter().any(|w| app.contains(w) || titel.contains(w)) {
        return Some("Een venster dat om een wachtwoord, inlog of beheerdersrechten vraagt wordt nooit door een agent bediend");
    }
    geld_venster(&titel)
}

/// B545: vensters van het systeem zelf (beheerdersrechten, sleutelkluis): daar logt een agent nooit in.
const SYSTEEMVENSTERS: [&str; 15] = [
    "polkit", "sudo", "beheerder", "administrator", "gebruikersaccountbeheer", "user account control", "windows-beveiliging", "windows security", "credential", "securityagent", "coreautha",
    "coreservicesuiagent", "sleutelhanger", "keychain", "keyring",
];

std::thread_local! {
    /// B545: de herkenningswoorden van de opgeslagen logins, gezet bij het begin van kijken of bedienen (`met_logins`).
    static LOGINS: std::cell::RefCell<Vec<Vec<String>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// B545: de opgeslagen logins gelden voor de vensterregels van deze aanroep.
pub fn met_logins(paths: &Paths) {
    let h = crate::inloggegevens::herkenningen(paths);
    LOGINS.with(|l| *l.borrow_mut() = h);
}

fn geld_venster(titel: &str) -> Option<&'static str> {
    // Fase 6 (B305): geld. Een agent bedient nooit een betaal- of bankvenster; bij twijfel niet.
    let geld = [
        "betalen", "betaling", "betaal", "afrekenen", "checkout", "check-out", "payment", "ideal", "creditcard", "credit card", "bankieren", "paypal", "klarna", "bancontact", "pay with", "kassa",
        "rabobank", "abn amro", "mijn ing", "ing bankieren", "ing.nl", "bunq", "sns bank", "asn bank", "triodos", "knab", "regiobank", "revolut", "stripe", "mollie", "adyen", "afterpay", "riverty", "apple pay", "google pay", "wero",
    ];
    if geld.iter().any(|w| titel.contains(w) && !AFREKENEN.contains(w)) {
        return Some("Een venster om te betalen of te bankieren wordt nooit door een agent bediend; betalingen lopen altijd via de goedkeuringen van ARNET");
    }
    None
}

/// Hoort het venster bij dit programma? Aan de programmanaam die het systeem geeft, of aan het eind van de
/// titel ("notitie.txt - Kladblok", "Nieuws — Mozilla Firefox"). B310: niet meer aan een stukje ergens in de
/// titel, want dan telde een webpagina die "Kladblok" heet als Kladblok. B467: ook de programmanaam moet als heel
/// woord kloppen: Kladblok (notepad) is geen Notepad++ en WordPad is geen Word.
fn hoort_bij(v: &Venster, app: &str) -> bool {
    let naam = app.trim().to_lowercase();
    let (prog, titel) = (leesbaar(&v.app).trim().to_lowercase(), leesbaar(&v.titel).trim().to_lowercase());
    !naam.is_empty() && (prog.chars().count() >= 3 && (woord_in(&prog, &naam, false) || woord_in(&naam, &prog, true)) || titel.ends_with(&naam))
}

/// Staat `woord` in `tekst` zonder dat er letters, cijfers of een + achter staan? Met `begin` mag er ook niets voor staan
/// ("chrome" in "google chrome"); zonder `begin` wel ("word" in "winword").
fn woord_in(tekst: &str, woord: &str, begin: bool) -> bool {
    let vast = |c: char| c.is_alphanumeric() || c == '+';
    tekst.match_indices(woord).any(|(i, _)| !tekst[i + woord.len()..].starts_with(vast) && !(begin && tekst[..i].ends_with(vast)))
}

/// Zo lang wacht een goedgekeurde stap tot het programma voor staat. Eerder werd maar één keer gekeken: stond er op dat
/// moment iets anders voor, dan was de goedkeuring meteen verbruikt.
const WACHT_SECONDEN: u64 = 20;

#[cfg(test)]
thread_local! {
    /// Een test die echt op een venster wacht, krijgt meer tijd (een drukke testcomputer is traag); de rest blijft snel.
    static TEST_WACHT: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::from_millis(250)) };
}

fn wachttijd() -> std::time::Duration {
    #[cfg(test)]
    return TEST_WACHT.with(|w| w.get());
    #[cfg(not(test))]
    std::time::Duration::from_secs(WACHT_SECONDEN)
}

/// Uitkomst van één poging om het goedgekeurde programma voor te krijgen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Poging {
    voor: bool,
    /// Kan dit systeem zelf een venster naar voren halen?
    kan: bool,
    /// Het programma heeft een venster dat een agent nooit bekijkt of bedient: waarom niet.
    geweigerd: Option<&'static str>,
}

/// Wie op Goedkeuren klikt, heeft ARNET zelf voor staan; zonder dit stopte elke goedgekeurde reeks meteen. Haalt alleen
/// het goedgekeurde programma naar voren, nooit een verboden venster, en alleen vóór de eerste stap: schuift er daarna
/// iets voor, dan stopt de reeks zoals altijd. Lukt het niet, dan weigeren de gewone controles daarna.
fn haal_voor(desk: &dyn Bureaublad, app_naam: &str) -> Poging {
    let geweigerd = std::cell::Cell::new(None);
    let mag_wel = std::cell::Cell::new(false);
    let past = |v: &Venster| {
        if !hoort_bij(v, app_naam) {
            return false;
        }
        let waarom = verboden_venster(v);
        if waarom.is_some() && geweigerd.get().is_none() {
            geweigerd.set(waarom);
        }
        mag_wel.set(mag_wel.get() || waarom.is_none());
        waarom.is_none()
    };
    if desk.venster_voor().is_ok_and(|v| past(&v)) {
        return Poging { voor: true, kan: true, geweigerd: None };
    }
    let r = desk.naar_voren(&past);
    let voor = r == Ok(true);
    Poging { voor, kan: r.is_ok(), geweigerd: if voor || mag_wel.get() { None } else { geweigerd.get() } }
}

/// Zoals `haal_voor`, op het aangesloten bureaublad. `None` = er is geen bureaublad aangesloten.
fn haal_voor_aangesloten(app_naam: &str) -> Option<Poging> {
    let slot = BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    slot.as_ref().map(|desk| haal_voor(desk.as_ref(), app_naam))
}

/// Wachten tot het programma voor staat, hooguit `wachttijd`. Stopt meteen bij de noodstop. Tussendoor is het bureaublad
/// vrij, en de gebruiker krijgt één melding wat er nodig is (als bureaubladmeldingen aan staan).
fn wacht_tot_voor(paths: &Paths, settings: &Settings, app_naam: &str) -> Option<Poging> {
    let begin = std::time::Instant::now();
    let mut gemeld = false;
    loop {
        let p = haal_voor_aangesloten(app_naam)?;
        if p.voor || emergency_active(paths) || begin.elapsed() >= wachttijd() {
            return Some(p);
        }
        if !gemeld {
            gemeld = true;
            meld_wachten(settings, app_naam, p.geweigerd.is_some());
        }
        std::thread::sleep(if cfg!(test) { std::time::Duration::from_millis(50) } else { std::time::Duration::from_millis(500) });
    }
}

fn meld_wachten(settings: &Settings, app_naam: &str, geweigerd: bool) {
    if cfg!(test) || !settings.notify_desktop {
        return;
    }
    let titel = format!("ARNET wacht op {app_naam}");
    let tekst = if geweigerd {
        format!("Zet in {app_naam} een leeg of ander document voor. Dit venster bekijkt of bedient ARNET nooit.")
    } else {
        format!("Klik op {app_naam}; dan gaat de goedgekeurde stap verder. Na {WACHT_SECONDEN} seconden stopt hij.")
    };
    std::thread::spawn(move || {
        let _ = crate::notify::send_desktop(crate::notify::DESKTOP_PROGRAM, &titel, &tekst);
    });
}

/// Uitleg voor de agent en de gebruiker. De titel staat er bewust niet in: die gaat anders mee naar het AI-model.
fn geweigerd_tekst(app_naam: &str, waarom: &str) -> String {
    format!("{app_naam} draait, maar heeft een venster of document voor staan dat ARNET niet toelaat. {waarom}. Vraag de gebruiker om in {app_naam} een leeg of ander document voor te zetten")
}

/// Vóór kijken en bedienen: het programma voor krijgen, en na het wachten opnieuw controleren of het nog mag.
/// `Ok(false)` = het kwam niet voor; de gewone controles daarna zeggen wat er wel voor stond.
fn klaar_voor(paths: &Paths, settings: &Settings, app_id: &str, app_naam: &str) -> Result<bool, String> {
    let begin = std::time::Instant::now();
    let Some(p) = wacht_tot_voor(paths, settings, app_naam) else { return Ok(false) };
    if emergency_active(paths) {
        return Err("Noodstop actief".into());
    }
    if let Some(waarom) = p.geweigerd {
        return Err(geweigerd_tekst(app_naam, waarom));
    }
    // Er kan intussen iets zijn uitgezet of ingetrokken; dat geldt ook voor een stap die al stond te wachten.
    if p.voor && begin.elapsed() >= std::time::Duration::from_secs(1) {
        let live = crate::store::load_settings(paths)?;
        poort(paths, &live, app_id, app_naam, "gedaan")?;
    }
    Ok(p.voor)
}

/// B509: het klembord nemen voor een sleutel (`sleutels::overnemen`). De waarde gaat nooit naar een agent.
pub fn klembord_nemen() -> Result<String, String> {
    let slot = BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    slot.as_ref().ok_or("Dit kan alleen terwijl ARNET open staat op een computer met een scherm")?.klembord_nemen()
}

/// B508: het (inlog)venster van een programma naar voren halen zodat de gebruiker kan inloggen. Alleen tonen: er wordt
/// niets geklikt of getypt. Nooit ARNET zelf of een betaal- of bankvenster.
pub fn inlogvenster_tonen(app_naam: &str) -> Result<bool, String> {
    LOGINS.with(|l| l.borrow_mut().clear());
    let slot = BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    let desk = slot.as_ref().ok_or("Dit kan alleen terwijl ARNET open staat op een computer met een scherm")?;
    let past = |v: &Venster| hoort_bij(v, app_naam) && verboden_venster(v).is_none_or(|w| w.starts_with(INLOGGEN));
    desk.naar_voren(&past)
}

/// Meteen bij de klik op Goedkeuren, want dan staat ARNET zelf nog voor en staat Windows het wisselen toe. Doet verder
/// niets: kijken en bedienen gebeurt pas in de goedgekeurde stap, met alle controles opnieuw.
pub fn naar_voren_bij_goedkeuring(paths: &Paths, app_id: &str) -> Result<bool, String> {
    let app = crate::desktop_apps::find(app_id).ok_or("Dit programma staat niet (meer) op deze computer")?;
    met_logins(paths);
    naar_voren_met(paths, &crate::store::load_settings(paths)?, app_id, &app.name)
}

fn naar_voren_met(paths: &Paths, settings: &Settings, app_id: &str, app_naam: &str) -> Result<bool, String> {
    poort(paths, settings, app_id, app_naam, "naar voren gehaald")?;
    Ok(haal_voor_aangesloten(app_naam).is_some_and(|p| p.voor))
}

/// Titel en uitleg van de goedkeuring om te kijken: welk programma, en waar het beeld heen gaat.
/// `waarheen`: per AI-keuze van de agent (naam, blijft het op deze computer?).
pub fn kijk_aanvraag_tekst(wie: &str, app: &str, vraag: &str, waarheen: &[(String, bool)]) -> (String, String) {
    let online: Vec<&str> = waarheen.iter().filter(|(_, lokaal)| !lokaal).map(|(n, _)| n.as_str()).collect();
    let bestemming = if online.is_empty() {
        "Het beeld gaat naar het AI-model op deze computer en verlaat de computer niet.".to_string()
    } else {
        format!("Het beeld kan naar een online AI-dienst gaan ({}) en verlaat dan deze computer.", online.join(", "))
    };
    (
        format!("Meekijken naar het venster van {app}"),
        format!(
            "{wie} wil één beeld maken van het venster van {app} en dat voorleggen aan zijn AI-model, met de vraag: \"{vraag}\". {bestemming} Alles wat op dat moment in het venster staat is op het beeld te zien, dus ook persoonlijke gegevens. Sluit of verberg eerst wat je niet wilt delen. ARNET kijkt alleen als {app} voor staat, nooit naar ARNET zelf of naar een wachtwoordvenster."
        ),
    )
}

/// Eén beeld maken van het venster van een toegestaan programma (na goedkeuring). Zelfde poorten als
/// bedienen; het venster wordt vóór en ná het maken gecontroleerd, zodat er nooit een beeld van een
/// ander venster wordt gebruikt.
pub fn kijk(paths: &Paths, settings: &Settings, wie: &str, app_id: &str, app_naam: &str) -> Result<Beeld, String> {
    met_logins(paths);
    if emergency_active(paths) {
        return Err("Noodstop actief: er wordt niet gekeken".into());
    }
    if !crate::volledige_toegang::bedienen_mag(settings) {
        return Err("Bediening met muis en toetsenbord staat uit, en daarmee ook meekijken. De gebruiker zet dat aan bij Instellingen → Computertoegang".into());
    }
    // B467: ook als een terminal of ARNET al eerder is toegestaan.
    if let Some(e) = crate::desktop_apps::nooit_bedienen(app_naam) {
        return Err(e.into());
    }
    if !crate::volledige_toegang::app_mag(&settings.aria_apps_allowed, app_id) {
        return Err(format!("{app_naam} staat niet op de lijst van programma's die bediend mogen worden (Instellingen → ARIA-acties)"));
    }
    let voor = klaar_voor(paths, settings, app_id, app_naam).map_err(|e| format!("{e}. Er is geen beeld gebruikt"))?;
    let slot = BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    let desk = slot.as_ref().ok_or("Meekijken kan alleen terwijl ARNET zelf open staat op een computer met een scherm (niet in de achtergronddienst)")?;
    let mag = |v: &Venster| -> Result<(), String> {
        if let Some(waarom) = verboden_venster(v) {
            return Err(format!("{} (voor stond: {}). Er is geen beeld gebruikt", waarom.replace("bediend", "bekeken"), v.titel));
        }
        if !hoort_bij(v, app_naam) {
            return Err(format!("{app_naam} staat niet voor; voor staat \"{}\". Er is geen beeld gebruikt", v.titel));
        }
        Ok(())
    };
    mag(&desk.venster_voor()?).map_err(|e| if voor { e } else { format!("{e}. ARNET heeft {WACHT_SECONDEN} seconden gewacht tot {app_naam} voor stond") })?;
    let beeld = desk.beeld()?;
    mag(&desk.venster_voor()?)?;
    if beeld.png.is_empty() || beeld.breedte == 0 || beeld.hoogte == 0 {
        return Err("Het beeld van het venster is leeg; er is niets verstuurd".into());
    }
    if beeld.png.len() > MAX_BEELD_BYTES {
        return Err(format!("Het beeld van het venster is te groot ({} MB, hooguit {} MB); er is niets verstuurd", beeld.png.len() / 1_048_576, MAX_BEELD_BYTES / 1_048_576));
    }
    append_log(paths, wie, "Scherm bekeken", &format!("{app_naam}: één beeld van het venster ({}×{})", beeld.breedte, beeld.hoogte))?;
    Ok(beeld)
}

/// De goedgekeurde stappen uitvoeren op het aangesloten bureaublad. `app_id` komt uit de lijst van
/// programma's die de gebruiker voor ARIA heeft toegestaan; `app_naam` is de naam waaraan het venster
/// wordt herkend. Stopt bij de eerste stap die niet kan of niet mag, en zegt hoe ver het kwam.
pub fn voer_uit(paths: &Paths, settings: &Settings, wie: &str, app_id: &str, app_naam: &str, stappen: &[Stap]) -> Result<String, String> {
    voer_uit_met(paths, settings, wie, app_id, app_naam, stappen, false, None)
}

/// Zoals `voer_uit`; `akkoord` = de gebruiker heeft deze reeks apart goedgekeurd om te bestellen of akkoord te gaan (B516).
/// `inlog` (B545): de opgeslagen login voor typstappen met een plaatshouder.
#[allow(clippy::too_many_arguments)]
pub fn voer_uit_met(paths: &Paths, settings: &Settings, wie: &str, app_id: &str, app_naam: &str, stappen: &[Stap], akkoord: bool, inlog: Option<&crate::inloggegevens::Inlog>) -> Result<String, String> {
    met_logins(paths);
    let plaatshouder = |s: &Stap| matches!(s, Stap::Typ { tekst } if crate::inloggegevens::PLAATSHOUDERS.contains(&tekst.as_str()));
    if inlog.is_none() && stappen.iter().any(plaatshouder) {
        return Err("Niet gedaan: een plaatshouder voor een login kan alleen met \"inlog\" (de naam van een opgeslagen login). Er is niets bediend".into());
    }
    if emergency_active(paths) {
        return Err("Noodstop actief: er wordt niets bediend".into());
    }
    if !crate::volledige_toegang::bedienen_mag(settings) {
        return Err("Bediening met muis en toetsenbord staat uit. De gebruiker zet dat aan bij Instellingen → Computertoegang".into());
    }
    // B467: ook als een terminal of ARNET al eerder is toegestaan.
    if let Some(e) = crate::desktop_apps::nooit_bedienen(app_naam) {
        return Err(e.into());
    }
    if !crate::volledige_toegang::app_mag(&settings.aria_apps_allowed, app_id) {
        return Err(format!("{app_naam} staat niet op de lijst van programma's die bediend mogen worden (Instellingen → ARIA-acties)"));
    }
    // B310: in een browser typt een agent geen klantgegevens of sleutels (bijv. in de adresbalk naar een andere site).
    if is_browser(app_naam) {
        let sleutels = crate::gevoelig::sleutels();
        for s in stappen {
            if let Stap::Typ { tekst } | Stap::Plak { tekst } = s {
                crate::gevoelig::check("computer.website", tekst, &sleutels).map_err(|e| format!("Niet gedaan: in een browser typt een agent dit niet. {e}"))?;
            }
        }
    }
    let kwam_voor = match klaar_voor(paths, settings, app_id, app_naam) {
        Ok(v) => v,
        Err(e) => {
            append_log(paths, wie, "Bediening gestopt", &format!("{app_naam}: na 0 van {} stappen: {e}", stappen.len()))?;
            return Err(format!("Gestopt na 0 van {} stappen: {e}. Er is niets bediend", stappen.len()));
        }
    };
    let slot = BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    let desk = slot.as_ref().ok_or("Bedienen kan alleen terwijl ARNET zelf open staat op een computer met een scherm (niet in de achtergronddienst)")?;
    // B310: een klik moet binnen het venster van het programma vallen, anders raakt hij wat erachter of ernaast staat.
    // Alleen als het juiste, toegestane venster voor staat: nooit een beeld van een ander of verboden venster.
    let venster_ok = desk.venster_voor().is_ok_and(|v| verboden_venster(&v).is_none() && (akkoord || !afrekenvenster(&v)) && hoort_bij(&v, app_naam));
    let vlak = if venster_ok && stappen.iter().any(|s| matches!(s, Stap::Klik { .. })) { desk.vlak() } else { None };
    if let Some((vx, vy, vb, vh)) = vlak {
        for s in stappen {
            if let Stap::Klik { x, y, .. } = s {
                if *x < vx || *y < vy || i64::from(*x) >= i64::from(vx) + i64::from(vb) || i64::from(*y) >= i64::from(vy) + i64::from(vh) {
                    return Err(format!("Niet gedaan: de klik op ({x}, {y}) valt buiten het venster van {app_naam} (dat staat op {vx},{vy}, {vb}×{vh}). Er is niets bediend"));
                }
            }
        }
    }
    let voor = desk.schermafdruk()?;
    append_log(paths, wie, "Bediening gestart", &format!("{app_naam}: {}", omschrijving(stappen)))?;
    let mut gedaan = 0;
    let uitkomst = (|| {
        for stap in stappen {
            if emergency_active(paths) {
                return Err("gestopt door de noodstop".to_string());
            }
            let v = desk.venster_voor()?;
            if let Some(waarom) = verboden_venster(&v).or((!akkoord && afrekenvenster(&v)).then_some(AFREKENEN_ZONDER_AKKOORD)) {
                return Err(format!("{waarom} (voor stond: {})", v.titel));
            }
            if !hoort_bij(&v, app_naam) {
                return Err(format!("{app_naam} staat niet (meer) voor; voor staat \"{}\". Er is niets in een ander venster gedaan", v.titel));
            }
            match stap {
                Stap::Wacht { ms } => std::thread::sleep(std::time::Duration::from_millis(*ms)),
                // B545: ARNET typt de echte waarde zelf, alleen in een venster dat bij deze login hoort. De waarde komt
                // in geen foutmelding, logboek of antwoord.
                Stap::Typ { tekst } if plaatshouder(stap) => {
                    let i = inlog.ok_or("geen login opgegeven")?;
                    if !i.past(&v.app, &v.titel) {
                        return Err(format!("dit venster hoort niet bij de login \"{}\" (herkend aan {}); daar typt ARNET geen inloggegevens (voor stond: {})", i.naam, i.herkenning.join(", "), v.titel));
                    }
                    let w = crate::inloggegevens::waarde(i, tekst)?;
                    desk.doe(&Stap::Typ { tekst: w }).map_err(|_| format!("typen van {tekst} is niet gelukt"))?;
                }
                s => desk.doe(s)?,
            }
            gedaan += 1;
        }
        Ok(())
    })();
    let veranderd = desk.schermafdruk().map(|na| na != voor);
    let zichtbaar = match veranderd {
        Ok(true) if vlak.is_none() && stappen.iter().any(|s| matches!(s, Stap::Klik { .. })) => "Het scherm is daarna veranderd; of de klikken binnen het venster vielen, kon op dit systeem niet worden gecontroleerd.",
        Ok(true) => "Het scherm is daarna veranderd; of het resultaat klopt, moet je zelf of met een volgende controle nagaan.",
        Ok(false) => "Het scherm is daarna NIET veranderd: het is niet te zien dat de stappen iets hebben gedaan.",
        Err(_) => "Of het scherm veranderde kon niet worden vastgesteld.",
    };
    match uitkomst {
        Ok(()) => {
            append_log(paths, wie, "Bediening afgelopen", &format!("{app_naam}: {gedaan} van {} stappen", stappen.len()))?;
            Ok(format!("{gedaan} van {} stappen uitgevoerd in {app_naam}. {zichtbaar}{}", stappen.len(), gedaan_tekst(stappen, gedaan)))
        }
        Err(e) => {
            append_log(paths, wie, "Bediening gestopt", &format!("{app_naam}: na {gedaan} van {} stappen: {e}", stappen.len()))?;
            let gewacht = if kwam_voor { String::new() } else { format!(" ARNET heeft {WACHT_SECONDEN} seconden gewacht tot {app_naam} voor stond.") };
            Err(format!("Gestopt na {gedaan} van {} stappen: {e}.{gewacht} {zichtbaar}{}", stappen.len(), gedaan_tekst(stappen, gedaan)))
        }
    }
}

/// Titel en uitleg van de goedkeuring om een programma te openen of naar voren te halen (fase 6).
pub fn open_aanvraag_tekst(wie: &str, app: &str) -> (String, String) {
    (
        format!("Programma openen: {app}"),
        format!("{wie} wil {app} starten, of naar voren halen als het al draait, om het daarna te bekijken of te bedienen."),
    )
}

/// Titel en uitleg van de goedkeuring om een website te openen in een browser (fase 6).
/// `standaard`: op Windows opent het adres in de standaardbrowser, wat ook de gekozen browser is.
/// B550: `standaard` is alleen nog waar als ARNET de gekozen browser niet rechtstreeks kan starten
/// (zie `website_in_standaardbrowser`).
pub fn website_aanvraag_tekst(wie: &str, app: &str, adres: &str, standaard: bool) -> (String, String) {
    let waar = if standaard { format!("je standaardbrowser (Windows kiest die zelf; staat die niet als {app} op de lijst, dan kan de agent de pagina daarna niet bekijken of bedienen)") } else { app.to_string() };
    (
        if standaard { "Website openen in je standaardbrowser".to_string() } else { format!("Website openen in {app}") },
        format!(
            "{wie} wil dit adres openen in {waar}: {adres} Is je browser ergens ingelogd, dan opent de pagina ook ingelogd. Een wachtwoord vult ARNET alleen in met een login die je zelf hebt opgeslagen (Instellingen → Inloggegevens), en alleen in het venster dat bij die login hoort. Een bank- of betaalvenster bedient ARNET nooit."
        ),
    )
}

/// B550: gaat een adres voor dit programma naar de standaardbrowser van Windows (in plaats van naar het
/// programma zelf)? Alleen een Windows-snelkoppeling waarvan het programma niet te vinden is.
pub fn website_in_standaardbrowser(app: &crate::desktop_apps::InstalledApp) -> bool {
    app.id.starts_with("win:") && crate::desktop_apps::snelkoppeling_doel(app).is_none()
}

/// Namen waaraan een browser te herkennen is: een website gaat alleen naar een browser.
const BROWSERS: [&str; 12] = ["firefox", "google chrome", "chromium", "microsoft edge", "safari", "brave", "opera", "vivaldi", "browser", "librewolf", "epiphany", "waterfox"];

pub fn is_browser(naam: &str) -> bool {
    let n = naam.to_lowercase();
    // Programma's met een browsernaam erin die geen browser zijn (bijv. Chrome Remote Desktop).
    if ["remote desktop", "extern bureaublad"].iter().any(|w| n.contains(w)) {
        return false;
    }
    BROWSERS.iter().any(|b| n.contains(b)) || n == "chrome" || n == "edge"
}

/// Langste adres dat een agent mag openen: de gebruiker ziet het in de goedkeuring helemaal.
pub const MAX_ADRES: usize = 300;

/// Dezelfde poorten als bedienen: noodstop, bediening aan, en het programma staat op de lijst.
fn poort(paths: &Paths, settings: &Settings, app_id: &str, app_naam: &str, wat: &str) -> Result<(), String> {
    if emergency_active(paths) {
        return Err(format!("Noodstop actief: er wordt niets {wat}"));
    }
    if !crate::volledige_toegang::bedienen_mag(settings) {
        return Err("Bediening met muis en toetsenbord staat uit, en daarmee ook programma's en websites openen voor een agent. De gebruiker zet dat aan bij Instellingen → Computertoegang".into());
    }
    // B467: ook als een terminal of ARNET al eerder is toegestaan.
    if let Some(e) = crate::desktop_apps::nooit_bedienen(app_naam) {
        return Err(e.into());
    }
    if !crate::volledige_toegang::app_mag(&settings.aria_apps_allowed, app_id) {
        return Err(format!("{app_naam} staat niet op de lijst van programma's die bediend mogen worden (Instellingen → ARIA-acties)"));
    }
    Ok(())
}

/// Een toegestaan programma starten, of naar voren halen als het al draait (na goedkeuring). Zegt eerlijk
/// wat er te zien was: "staat vooraan" alleen als het systeem dat bevestigt.
pub fn openen(paths: &Paths, settings: &Settings, wie: &str, app_id: &str) -> Result<String, String> {
    let app = crate::desktop_apps::find(app_id).ok_or("Dit programma staat niet (meer) op deze computer")?;
    openen_met(paths, settings, wie, &app, &crate::desktop_apps::linux_dirs(), std::time::Duration::from_secs(10))
}

pub fn openen_met(paths: &Paths, settings: &Settings, wie: &str, app: &crate::desktop_apps::InstalledApp, dirs: &[std::path::PathBuf], wacht: std::time::Duration) -> Result<String, String> {
    poort(paths, settings, &app.id, &app.name, "geopend")?;
    let allowed = &settings.aria_apps_allowed;
    // Windows: op het venster zelf, want het proces heet vaak anders dan het programma ("Google Chrome" draait als chrome).
    if let Some(mut p) = haal_voor_aangesloten(&app.name).filter(|p| p.kan) {
        let mut gestart = String::new();
        if !p.voor {
            // Heeft het al een (verboden) venster, dan draait het al en hoeft het niet nog eens te starten.
            if p.geweigerd.is_none() {
                gestart = format!("{} ", crate::desktop_apps::launch_with(app, allowed, wacht, dirs)?.message);
            }
            p = wacht_tot_voor(paths, settings, &app.name).unwrap_or(p);
        }
        let vooraan = p.voor;
        append_log(paths, wie, "Programma geopend", &format!("{}: {}", app.name, if vooraan { "voorgrond" } else { "niet bevestigd" }))?;
        return Ok(if vooraan {
            format!("{gestart}{} staat vooraan (gecontroleerd).", app.name)
        } else if let Some(waarom) = p.geweigerd {
            format!("{gestart}{}.", geweigerd_tekst(&app.name, waarom))
        } else {
            format!("{gestart}Of {} vooraan staat, is niet bevestigd. Bekijken en bedienen controleren dat zelf vóór elke stap.", app.name)
        });
    }
    let mut focus = crate::desktop_apps::focus_with(app, allowed, dirs)?;
    let mut gestart = String::new();
    if focus.status == "draaide_niet" {
        let l = crate::desktop_apps::launch_with(app, allowed, wacht, dirs)?;
        gestart = format!("{} ", l.message);
        if l.status == "gestart" {
            // Even wachten tot het venster er is, dan naar voren halen.
            std::thread::sleep(std::time::Duration::from_millis(800));
            focus = crate::desktop_apps::focus_with(app, allowed, dirs)?;
        }
    }
    let voor = match focus.status.as_str() {
        "voorgrond" => format!("{} staat vooraan (gecontroleerd).", app.name),
        "draaide_niet" => format!("{} draait nog niet; bekijken of bedienen kan pas als het venster er is.", app.name),
        _ => format!("Of {} vooraan staat, is niet bevestigd: {} Bekijken en bedienen controleren dat zelf vóór elke stap.", app.name, focus.message),
    };
    append_log(paths, wie, "Programma geopend", &format!("{}: {}", app.name, focus.status))?;
    Ok(format!("{gestart}{voor}"))
}

/// Een openbaar webadres openen in een toegestane browser (na goedkeuring). Alleen http(s), geen lokale of
/// privé-adressen en geen inloggegevens in het adres (`aria_acties::open_url`). Of de pagina laadt, ziet
/// ARNET niet: daarvoor is `computer.kijken`.
pub fn website(paths: &Paths, settings: &Settings, wie: &str, app_id: &str, adres: &str) -> Result<String, String> {
    let app = crate::desktop_apps::find(app_id).ok_or("Deze browser staat niet (meer) op deze computer")?;
    website_met(paths, settings, wie, &app, adres, &crate::desktop_apps::linux_dirs(), std::time::Duration::from_secs(10))
}

pub fn website_met(paths: &Paths, settings: &Settings, wie: &str, app: &crate::desktop_apps::InstalledApp, adres: &str, dirs: &[std::path::PathBuf], wacht: std::time::Duration) -> Result<String, String> {
    let (url, host) = check_website(app, adres)?;
    poort(paths, settings, &app.id, &app.name, "geopend")?;
    crate::gevoelig::check("computer.website", &url, &crate::gevoelig::sleutels())?;
    // B550: op Windows krijgt de gekozen browser het adres zelf mee. Alleen als het programma achter de
    // snelkoppeling niet te vinden is, gaat het adres naar de standaardbrowser van Windows (en dat zeggen we).
    let doel = crate::desktop_apps::snelkoppeling_doel(app);
    let (l, waar) = match &doel {
        Some(exe) => (crate::desktop_apps::launch_url_with(app, &settings.aria_apps_allowed, wacht, dirs, exe, &url)?, format!("in {}", app.name)),
        None => (
            crate::desktop_apps::launch_file_with(app, &settings.aria_apps_allowed, wacht, dirs, Some(std::path::Path::new(&url)))?,
            if app.id.starts_with("win:") { format!("in je standaardbrowser (Windows kiest die zelf; ARNET kon {} niet rechtstreeks starten)", app.name) } else { format!("in {}", app.name) },
        ),
    };
    append_log(paths, wie, "Website geopend", &format!("{host} {waar}: {}", l.status))?;
    let hoe = match l.status.as_str() {
        "gestart" => "De browser is gestart.",
        "draaide_al" => "De browser draaide al; het adres is doorgegeven.",
        _ => "Het adres is doorgegeven aan het systeem, maar ik zie de browser niet draaien.",
    };
    Ok(format!("{url} geopend {waar}. {hoe} Of de pagina echt geladen is, ziet ARNET niet; kijk dat na met computer.kijken."))
}

/// Mag dit adres naar deze browser? Zonder iets te openen (ook om fouten vóór de goedkeuring te vangen).
pub fn check_website(app: &crate::desktop_apps::InstalledApp, adres: &str) -> Result<(String, String), String> {
    if !is_browser(&app.name) {
        return Err(format!("{} is geen browser; een website opent een agent alleen in een browser die op de lijst staat", app.name));
    }
    if adres.trim().chars().count() > MAX_ADRES {
        return Err(format!("Dit adres is te lang (hooguit {MAX_ADRES} tekens), zodat je het in de goedkeuring helemaal kunt lezen"));
    }
    let (url, host) = crate::aria_acties::open_url(adres)?;
    // Een agent opent websites op naam. Een IP-adres in welke schrijfwijze ook (127.1, 0x7f.0.0.1, 0177.0.0.1,
    // [::1]) kan een browser als intern adres lezen, ook als het er niet zo uitziet: dat gaat nooit.
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    let laatste = h.rsplit('.').next().unwrap_or("");
    let numeriek = |l: &str| !l.is_empty() && (l.chars().all(|c| c.is_ascii_digit()) || l.starts_with("0x"));
    if h.starts_with('[') || h.contains(':') || numeriek(laatste) || h.split('.').any(|l| l.starts_with("0x")) || !laatste.chars().any(|c| c.is_ascii_alphabetic()) {
        return Err("Een agent opent websites alleen op naam (zoals nu.nl), niet op een IP-adres".into());
    }
    Ok((url, host))
}

#[cfg(test)]
mod b516 {
    use super::*;

    #[test]
    fn afrekenen_bekijken_mag_bedienen_alleen_met_akkoord_betalen_nooit() {
        let v = |t: &str| Venster { app: "Microsoft Edge".into(), titel: t.into() };
        assert!(verboden_venster(&v("Afrekenen - Mijn Winkel")).is_none() && afrekenvenster(&v("Afrekenen - Mijn Winkel")));
        assert!(verboden_venster(&v("Checkout - Shopify")).is_none() && afrekenvenster(&v("Checkout - Shopify")));
        for t in ["iDEAL - Kies je bank", "Betalen met PayPal", "Rabobank Internetbankieren", "Payment - Stripe"] {
            assert!(verboden_venster(&v(t)).is_some(), "{t}");
        }
        assert!(!afrekenvenster(&v("Producten - bol.com")));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    /// Een nagebootst bureaublad dat onthoudt wat er gedaan is. Alleen voor tests van de regels.
    #[derive(Default)]
    pub(crate) struct Nep {
        pub gedaan: Mutex<Vec<Stap>>,
        pub venster: Mutex<Venster>,
        /// Na zoveel stappen staat er een ander venster voor.
        pub wissel_na: Option<(usize, Venster)>,
        pub scherm_verandert: bool,
        /// Het beeld dat `beeld()` geeft (leeg: kan hier niet).
        pub beeld: Mutex<Option<Beeld>>,
        /// Hoe vaak er echt een beeld is gemaakt.
        pub beelden: Mutex<usize>,
        /// Na het maken van een beeld staat er dit venster voor.
        pub wissel_na_beeld: Option<Venster>,
        /// Vensters achter het voorste, die naar voren gehaald kunnen worden (leeg: kan hier niet).
        pub erachter: Vec<Venster>,
    }
    impl Default for Venster {
        fn default() -> Self {
            Venster { app: "Kladblok".into(), titel: "notitie.txt - Kladblok".into() }
        }
    }
    pub(crate) struct Deel(pub Arc<Nep>);
    impl Bureaublad for Deel {
        fn venster_voor(&self) -> Result<Venster, String> {
            let n = self.0.gedaan.lock().unwrap().len();
            if let Some(v) = self.0.wissel_na_beeld.as_ref().filter(|_| *self.0.beelden.lock().unwrap() > 0) {
                return Ok(v.clone());
            }
            Ok(match &self.0.wissel_na {
                Some((na, v)) if n >= *na => v.clone(),
                _ => self.0.venster.lock().unwrap().clone(),
            })
        }
        fn naar_voren(&self, past: &dyn Fn(&Venster) -> bool) -> Result<bool, String> {
            if self.0.erachter.is_empty() {
                return Err("kan hier niet".into());
            }
            let gevonden = self.0.erachter.iter().find(|v| past(v)).cloned();
            Ok(gevonden.map(|v| *self.0.venster.lock().unwrap() = v).is_some())
        }
        fn schermafdruk(&self) -> Result<u64, String> {
            Ok(if self.0.scherm_verandert { self.0.gedaan.lock().unwrap().len() as u64 } else { 7 })
        }
        fn doe(&self, stap: &Stap) -> Result<(), String> {
            self.0.gedaan.lock().unwrap().push(stap.clone());
            Ok(())
        }
        fn beeld(&self) -> Result<Beeld, String> {
            let b = self.0.beeld.lock().unwrap().clone().ok_or("kan hier niet")?;
            *self.0.beelden.lock().unwrap() += 1;
            Ok(b)
        }
    }

    pub(crate) fn proefbeeld() -> Beeld {
        Beeld { png: vec![137, 80, 78, 71], breedte: 800, hoogte: 600, x: 100, y: 50 }
    }

    #[test]
    fn b467_een_venster_hoort_alleen_bij_het_programma_met_precies_die_naam() {
        let v = |app: &str, titel: &str| Venster { app: app.into(), titel: titel.into() };
        for (app, titel, naam) in [
            ("notepad++", "new 1 - Notepad++", "Notepad++"),
            ("Notepad", "notitie.txt - Kladblok", "Notepad"),
            ("WINWORD", "Document1 - Word", "Word"),
            ("EXCEL", "Map1 - Excel", "Excel"),
            ("chrome", "Nieuws - Google Chrome", "Google Chrome"),
            ("msedge", "Nieuws - Microsoft Edge", "Microsoft Edge"),
            ("blender", "scene.blend", "Blender 5.3"),
            ("Code", "main.rs", "Visual Studio Code"),
            ("firefox-esr", "Nieuws", "Firefox"),
        ] {
            assert!(hoort_bij(&v(app, titel), naam), "{app} / {naam}");
        }
        for (app, titel, naam) in [
            ("Notepad", "notitie.txt - Kladblok", "Notepad++"),
            ("notepad++", "new 1 - Notepad++", "Notepad"),
            ("wordpad", "Document - WordPad", "Word"),
            ("chrome", "Nieuws - Google Chrome", "Chromebook Recovery"),
        ] {
            assert!(!hoort_bij(&v(app, titel), naam), "{app} / {naam}");
        }
    }

    #[test]
    fn b478_een_goedgekeurde_stap_wacht_tot_het_programma_voor_staat() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        TEST_WACHT.with(|w| w.set(std::time::Duration::from_secs(5)));
        let (_d, p) = paden();
        let claude = || Venster { app: "claude".into(), titel: "Claude".into() };
        let bank = || Venster { app: "Kladblok".into(), titel: "bunq gateway.php - Kladblok".into() };
        let zet = |voor: Venster, erachter: Vec<Venster>| {
            let nep = Arc::new(Nep { venster: Mutex::new(voor), erachter, scherm_verandert: true, beeld: Mutex::new(Some(proefbeeld())), ..Nep::default() });
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            nep
        };
        let later = |nep: &Arc<Nep>, v: Venster| {
            let nep = nep.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(100));
                *nep.venster.lock().unwrap() = v;
            })
        };
        // Er staat iets anders voor; de gebruiker klikt even later op het programma: de stap gaat alsnog door.
        let nep = zet(claude(), vec![]);
        let t = later(&nep, Venster::default());
        assert!(kijk(&p, &aan(), "QA", "linux:kladblok", "Kladblok").is_ok());
        t.join().unwrap();
        let nep = zet(claude(), vec![]);
        let t = later(&nep, Venster::default());
        assert!(voer_uit(&p, &aan(), "QA", "linux:kladblok", "Kladblok", &stappen()).unwrap().contains("3 van 3"));
        t.join().unwrap();
        // Een bankdocument wordt niet bekeken, ook niet na wachten; met een ander document ervoor wel.
        let nep = zet(bank(), vec![]);
        let fout = kijk(&p, &aan(), "QA", "linux:kladblok", "Kladblok").unwrap_err();
        assert!(fout.contains("bankieren") && !fout.contains("bunq"), "{fout}");
        assert_eq!(*nep.beelden.lock().unwrap(), 0);
        let nep = zet(bank(), vec![]);
        let t = later(&nep, Venster::default());
        assert!(kijk(&p, &aan(), "QA", "linux:kladblok", "Kladblok").is_ok());
        t.join().unwrap();
        // Noodstop tijdens het wachten: er gebeurt niets meer, ook al komt het programma daarna voor.
        let nep = zet(claude(), vec![]);
        let (p2, n2) = (p.clone(), nep.clone());
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            crate::store::set_emergency_stop(&p2, true, "test").unwrap();
            *n2.venster.lock().unwrap() = Venster::default();
        });
        assert!(voer_uit(&p, &aan(), "QA", "linux:kladblok", "Kladblok", &stappen()).unwrap_err().contains("Noodstop"));
        t.join().unwrap();
        assert!(nep.gedaan.lock().unwrap().is_empty());
        sluit_aan(None);
    }

    #[test]
    fn b478_bij_goedkeuren_komt_alleen_een_toegestaan_programma_naar_voren() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        let arnet = || Venster { app: "arnet-command-center".into(), titel: "ARNET Command Center".into() };
        let nep = Arc::new(Nep { venster: Mutex::new(arnet()), erachter: vec![Venster::default()], ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        assert!(naar_voren_met(&p, &Settings { computer_control: false, ..aan() }, "linux:kladblok", "Kladblok").is_err());
        assert!(naar_voren_met(&p, &aan(), "linux:anders", "Kladblok").is_err());
        assert_eq!(*nep.venster.lock().unwrap(), arnet(), "niets naar voren gehaald");
        assert_eq!(naar_voren_met(&p, &aan(), "linux:kladblok", "Kladblok"), Ok(true));
        assert_eq!(*nep.venster.lock().unwrap(), Venster::default());
        assert!(nep.gedaan.lock().unwrap().is_empty() && *nep.beelden.lock().unwrap() == 0, "alleen naar voren, verder niets");
        sluit_aan(None);
    }

    /// B554: de echte titel van Edge, met de onzichtbare spatie die Edge zelf in zijn naam zet.
    #[test]
    fn b554_edge_met_onzichtbare_spatie_wordt_herkend() {
        let edge = |titel: &str| Venster { app: "msedge".into(), titel: titel.into() };
        assert!(hoort_bij(&edge("Nieuw tabblad - Persoonlijk - Microsoft\u{200b} Edge"), "Microsoft Edge"));
        assert!(hoort_bij(&edge("Shopify\u{a0}Dev Docs - Microsoft\u{feff} Edge "), "Microsoft Edge"));
        assert!(!hoort_bij(&edge("Nieuw tabblad - Opera"), "Microsoft Edge"));
        // Onzichtbare tekens verbergen geen inlog-, ARNET- of afrekenvenster.
        assert!(verboden_venster(&edge("Sign\u{200b} in - Microsoft\u{200b} Edge")).is_some());
        assert!(verboden_venster(&edge("Log\u{200b}in - Microsoft\u{200b} Edge")).is_some());
        assert!(verboden_venster(&edge("AR\u{200b}NET Command Center - Microsoft\u{200b} Edge")).is_some());
        assert!(afrekenvenster(&edge("Check\u{200d}out - Microsoft\u{200b} Edge")));
        assert_eq!(leesbaar("a\u{200b}b\u{a0}c\u{ad}"), "ab c");
    }

    /// B555: een winkel of app met "arnet" in de naam is niet ARNET zelf; ARNET zelf blijft altijd verboden.
    #[test]
    fn b555_arnet_in_een_paginatitel_is_niet_arnet_zelf() {
        let v = |app: &str, titel: &str| Venster { app: app.into(), titel: titel.into() };
        assert!(verboden_venster(&v("msedge", "Overzicht · arnet-test · Dev Dashboard - Persoonlijk - Microsoft\u{200b} Edge")).is_none());
        assert!(verboden_venster(&v("msedge", "ARNET OS · Versies · Dev Dashboard - Microsoft Edge")).is_none());
        assert!(verboden_venster(&v("arnet-command-center", "")).is_some());
        assert!(verboden_venster(&v("arnet-command-center", "Instellingen")).is_some());
        assert!(verboden_venster(&v("Tauri", "ARNET Command Center")).is_some());
        assert!(verboden_venster(&v("msedge", "ARNET Command Center - Microsoft Edge")).is_some(), "ARNET in een browser blijft verboden");
        assert!(verboden_venster(&v("explorer", "ARNET Desktop")).is_some());
    }

    #[test]
    fn verslag_kort_lange_tekst_in_en_kan_met_niets_gedaan() {
        let lang = vec![Stap::Typ { tekst: "é".repeat(900) }];
        let t = gedaan_tekst(&lang, 1);
        assert!(t.starts_with(" Gedaan: 1. typen:") && t.ends_with("….") && t.chars().count() < 240, "{t}");
        assert!(gedaan_tekst(&stappen(), 0).starts_with(" Niet gedaan: 1. "));
        assert_eq!(gedaan_tekst(&[], 0), "");
    }

    /// Wie op Goedkeuren klikt heeft ARNET voor staan: dan haalt ARNET alleen het goedgekeurde programma naar voren.
    #[test]
    fn b467_na_goedkeuren_komt_alleen_het_goedgekeurde_programma_naar_voren() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        let arnet = || Venster { app: "arnet-command-center".into(), titel: "ARNET Command Center".into() };
        let inlog = || Venster { app: "Kladblok".into(), titel: "Wachtwoord invoeren - Kladblok".into() };
        let ander = || Venster { app: "chrome".into(), titel: "Nieuws - Google Chrome".into() };
        let doe = |erachter: Vec<Venster>, wissel_na| {
            let nep = Arc::new(Nep { venster: Mutex::new(arnet()), erachter, wissel_na, scherm_verandert: true, beeld: Mutex::new(Some(proefbeeld())), ..Nep::default() });
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            (voer_uit(&p, &aan(), "QA", "linux:kladblok", "Kladblok", &stappen()), nep)
        };
        let (ok, nep) = doe(vec![ander(), inlog(), Venster::default()], None);
        assert!(ok.unwrap().contains("3 van 3 stappen"));
        assert_eq!(*nep.venster.lock().unwrap(), Venster::default(), "niet het inlogvenster en niet Chrome");
        // Alleen een ander programma of een wachtwoordvenster: er gebeurt niets.
        let (fout, nep) = doe(vec![ander(), inlog()], None);
        let fout = fout.unwrap_err();
        assert!(fout.contains("Kladblok draait, maar") && fout.contains("wachtwoord") && fout.contains("leeg of ander document"), "{fout}");
        assert!(!fout.contains("Wachtwoord invoeren"), "de titel gaat niet mee naar het AI-model: {fout}");
        assert!(nep.gedaan.lock().unwrap().is_empty());
        // Het programma heeft geen venster: gezegd wordt wat er voor stond en dat er gewacht is.
        let (fout, _) = doe(vec![ander()], None);
        let fout = fout.unwrap_err();
        assert!(fout.contains("ARNET zelf wordt nooit") && fout.contains("seconden gewacht"), "{fout}");
        // Schuift er halverwege iets voor, dan stopt de reeks: er wordt niet opnieuw naar voren gehaald.
        let (fout, nep) = doe(vec![Venster::default()], Some((1, ander())));
        assert!(fout.unwrap_err().contains("Gestopt na 1 van 3"));
        assert_eq!(nep.gedaan.lock().unwrap().len(), 1);
        // Uit: ook niets naar voren halen.
        let nep = Arc::new(Nep { venster: Mutex::new(arnet()), erachter: vec![Venster::default()], beeld: Mutex::new(Some(proefbeeld())), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        assert!(kijk(&p, &Settings { computer_control: false, ..aan() }, "QA", "linux:kladblok", "Kladblok").is_err());
        assert_eq!(*nep.venster.lock().unwrap(), arnet());
        assert!(kijk(&p, &aan(), "QA", "linux:kladblok", "Kladblok").is_ok());
        assert_eq!(*nep.venster.lock().unwrap(), Venster::default());
        sluit_aan(None);
    }

    #[test]
    fn b272_kijken_alleen_naar_het_juiste_venster_van_een_toegestaan_programma() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        let met = |nep: Nep| {
            let nep = Arc::new(nep);
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            nep
        };
        let nep = met(Nep { beeld: Mutex::new(Some(proefbeeld())), ..Nep::default() });
        assert_eq!(kijk(&p, &aan(), "Assistent", "linux:kladblok", "Kladblok").unwrap(), proefbeeld());
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|l| l.action == "Scherm bekeken"));
        // Uit, niet-toegestaan programma, noodstop: er wordt niet eens een beeld gemaakt.
        let voor = *nep.beelden.lock().unwrap();
        assert!(kijk(&p, &Settings { computer_control: false, ..aan() }, "A", "linux:kladblok", "Kladblok").unwrap_err().contains("staat uit"));
        assert!(kijk(&p, &aan(), "A", "linux:bank", "Bank").unwrap_err().contains("niet op de lijst"));
        assert_eq!(*nep.beelden.lock().unwrap(), voor);
        // Ander venster voor, ARNET zelf of een wachtwoordvenster: geen beeld.
        let nep = met(Nep { beeld: Mutex::new(Some(proefbeeld())), venster: Mutex::new(Venster { app: "Firefox".into(), titel: "Mijn bank".into() }), ..Nep::default() });
        assert!(kijk(&p, &aan(), "A", "linux:kladblok", "Kladblok").unwrap_err().contains("staat niet voor"));
        assert_eq!(*nep.beelden.lock().unwrap(), 0);
        for v in [Venster { app: "ARNET Desktop".into(), titel: "Kladblok".into() }, Venster { app: "Kladblok".into(), titel: "Wachtwoord vereist - Kladblok".into() }] {
            let nep = met(Nep { beeld: Mutex::new(Some(proefbeeld())), venster: Mutex::new(v), ..Nep::default() });
            assert!(kijk(&p, &aan(), "A", "linux:kladblok", "Kladblok").unwrap_err().contains("geen beeld gebruikt"));
            assert_eq!(*nep.beelden.lock().unwrap(), 0);
        }
        // Wisselt het venster tijdens het maken, dan wordt het beeld weggegooid.
        met(Nep { beeld: Mutex::new(Some(proefbeeld())), wissel_na_beeld: Some(Venster { app: "Firefox".into(), titel: "Mijn bank".into() }), ..Nep::default() });
        assert!(kijk(&p, &aan(), "A", "linux:kladblok", "Kladblok").unwrap_err().contains("geen beeld gebruikt"));
        // Te groot, leeg of niet mogelijk op dit systeem: eerlijke fout.
        met(Nep { beeld: Mutex::new(Some(Beeld { png: vec![0; MAX_BEELD_BYTES + 1], ..proefbeeld() })), ..Nep::default() });
        assert!(kijk(&p, &aan(), "A", "linux:kladblok", "Kladblok").unwrap_err().contains("te groot"));
        met(Nep::default());
        assert!(kijk(&p, &aan(), "A", "linux:kladblok", "Kladblok").is_err());
        sluit_aan(None);
        assert!(kijk(&p, &aan(), "A", "linux:kladblok", "Kladblok").unwrap_err().contains("ARNET zelf open staat"));
        // De aanvraag zegt eerlijk of het beeld de computer verlaat.
        let (_, lokaal) = kijk_aanvraag_tekst("Assistent", "Kladblok", "Waar staat Opslaan?", &[("Ollama".into(), true)]);
        assert!(lokaal.contains("verlaat de computer niet"));
        let (_, online) = kijk_aanvraag_tekst("Assistent", "Kladblok", "Waar staat Opslaan?", &[("Ollama".into(), true), ("Claude".into(), false)]);
        assert!(online.contains("online AI-dienst gaan (Claude)") && online.contains("persoonlijke gegevens"));
    }

    /// De tests delen één aansluiting; daarom na elkaar.
    pub(crate) static SLOT: Mutex<()> = Mutex::new(());

    fn paden() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    fn aan() -> Settings {
        Settings { computer_control: true, aria_apps_allowed: vec!["linux:kladblok".into()], ..Settings::default() }
    }

    fn stappen() -> Vec<Stap> {
        lees_stappen(&json!({"stappen": [{"soort": "klik", "x": 100, "y": 80}, {"soort": "typ", "tekst": "hallo"}, {"soort": "toets", "combinatie": "ctrl+s"}]})).unwrap()
    }

    #[test]
    fn stappen_worden_streng_gelezen() {
        assert_eq!(stappen().len(), 3);
        let fout = |v: Value| lees_stappen(&json!({ "stappen": [v] })).unwrap_err();
        assert!(fout(json!({"soort": "typ", "tekst": "ghp_abcdefghijklmnopqrstuvwxyz0123456789"})).contains("sleutel of wachtwoord"));
        assert!(fout(json!({"soort": "typ", "tekst": "password: geheim"})).contains("sleutel of wachtwoord"));
        for toets in ["alt+f4", "ctrl+alt+delete", "super+l", "ctrl+w", "win+r", "ctrl+shift+esc"] {
            assert!(fout(json!({"soort": "toets", "combinatie": toets})).contains("mag niet"), "{toets}");
        }
        assert!(fout(json!({"soort": "klik", "x": -5, "y": 10})).contains("x"));
        assert!(fout(json!({"soort": "klik", "x": 10})).contains("y"));
        assert!(fout(json!({"soort": "opdracht", "tekst": "rm -rf"})).contains("Onbekende stap"));
        assert!(fout(json!({"soort": "wacht", "ms": 600000})).contains("5000"));
        assert!(lees_stappen(&json!({"stappen": []})).is_err());
        assert!(lees_stappen(&json!({"stappen": vec![json!({"soort": "toets", "combinatie": "enter"}); 21]})).is_err());
        assert!(lees_stappen(&json!({})).is_err());
        let (titel, uitleg) = aanvraag_tekst("Developer", "Kladblok", &stappen());
        assert_eq!(titel, "Kladblok bedienen met muis en toetsenbord (3 stappen)");
        assert!(uitleg.contains("1. klikken op punt (100, 80); 2. typen: \"hallo\"; 3. toets ctrl+s") && uitleg.contains("niet terugdraaien"), "{uitleg}");
    }

    #[test]
    fn b492_plakken_lange_tekst_met_witregels_en_de_goedkeuring_toont_alles() {
        let lees = |t: &str| lees_stappen(&json!({"stappen": [{"soort": "klik", "x": 1, "y": 2}, {"soort": "plak", "tekst": t}]}));
        let prompt = format!("Rol\r\n\r\n{}\nSluit af met EINDE", "Een regel met uitleg.\n".repeat(150));
        let s = lees(&prompt).unwrap();
        let Stap::Plak { tekst } = &s[1] else { panic!("{s:?}") };
        assert_eq!(*tekst, prompt.replace("\r\n", "\n"), "niets ingekort of samengevoegd");
        let (titel, uitleg) = aanvraag_tekst("Developer", "Antigravity", &s);
        assert_eq!(titel, "Antigravity bedienen met muis en toetsenbord (2 stappen)");
        assert!(uitleg.ends_with(tekst.as_str()) && uitleg.contains("Hele tekst van stap 2"), "{uitleg}");
        // Verslag en logboek blijven kort.
        assert!(omschrijving(&s).chars().count() < 160 && omschrijving(&s).contains(&format!("plakken ({} tekens)", tekst.chars().count())));
        // Dezelfde grenzen als typen, en niets onzichtbaars.
        assert!(lees(&"a".repeat(MAX_PLAK)).is_ok() && lees(&"a".repeat(MAX_PLAK + 1)).is_err());
        assert!(lees("  \n ").is_err() && lees("a\u{1b}[0m").is_err());
        assert!(lees("hallo\u{202E}dlrow").unwrap_err().contains("onzichtbare"));
        assert!(lees("uitleg\npassword: geheim").unwrap_err().contains("sleutel of wachtwoord"));
        // Te lange tekst om te typen: de fout wijst naar plakken.
        assert!(lees_stappen(&json!({"stappen": [{"soort": "typ", "tekst": "a".repeat(501)}]})).unwrap_err().contains("plak"));
    }

    #[test]
    fn standaard_uit_en_alleen_toegestane_programmas() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        let nep = Arc::new(Nep { scherm_verandert: true, ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        // Standaard staat bediening uit.
        let uit = voer_uit(&p, &Settings { aria_apps_allowed: vec!["linux:kladblok".into()], ..Settings::default() }, "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err();
        assert!(uit.contains("staat uit"), "{uit}");
        // Aan, maar dit programma is niet toegestaan.
        let nee = voer_uit(&p, &Settings { computer_control: true, ..Settings::default() }, "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err();
        assert!(nee.contains("niet op de lijst"), "{nee}");
        assert!(nep.gedaan.lock().unwrap().is_empty(), "er is niets gedaan");
        // Aan en toegestaan: alle stappen, in volgorde, met een eerlijke uitkomst en logboekregels.
        let ok = voer_uit(&p, &aan(), "Developer", "linux:kladblok", "Kladblok", &stappen()).unwrap();
        assert!(ok.starts_with("3 van 3 stappen uitgevoerd in Kladblok") && ok.contains("Het scherm is daarna veranderd"), "{ok}");
        // Het verslag zegt precies wat er is gedaan, en niets over "niet gedaan".
        assert!(ok.contains(&format!("Gedaan: {}", omschrijving(&stappen()))) && !ok.contains("Niet gedaan"), "{ok}");
        assert_eq!(*nep.gedaan.lock().unwrap(), stappen());
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(log.contains("Bediening gestart") && log.contains("Bediening afgelopen"), "{log}");
        sluit_aan(None);
        // Zonder aangesloten scherm (achtergronddienst): eerlijk geweigerd.
        assert!(voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err().contains("alleen terwijl ARNET zelf open staat"));
    }

    #[test]
    fn stopt_bij_ander_venster_bij_arnet_zelf_en_bij_een_wachtwoordvraag() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        // Na de eerste stap komt er een ander programma voor: de rest gebeurt niet.
        let nep = Arc::new(Nep { wissel_na: Some((1, Venster { app: "Bankieren".into(), titel: "Overboeking - Mijn Bank".into() })), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        let e = voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err();
        assert!(e.starts_with("Gestopt na 1 van 3 stappen") && e.contains("niets in een ander venster gedaan"), "{e}");
        let (eerste, rest) = (omschrijving(&stappen()[..1]), omschrijving_vanaf(&stappen()[1..], 2));
        assert!(rest.starts_with("2. "), "de nummers blijven gelijk aan die in de goedkeuring");
        assert!(e.contains(&format!("Gedaan: {eerste}.")) && e.contains(&format!("Niet gedaan: {rest}.")), "{e}");
        assert_eq!(nep.gedaan.lock().unwrap().len(), 1);
        // ARNET zelf wordt nooit bediend, ook niet als het "toegestaan" zou lijken.
        for (app, titel, verwacht) in [
            ("ARNET Desktop", "Goedkeuringen - ARNET", "ARNET zelf"),
            ("Kladblok", "Verificatie vereist - wachtwoord voor Kladblok", "wachtwoord"),
            ("polkit-agent", "Kladblok", "wachtwoord"),
            ("Kladblok", "Gebruikersaccountbeheer", "beheerdersrechten"),
        ] {
            let nep = Arc::new(Nep { venster: Mutex::new(Venster { app: app.into(), titel: titel.into() }), ..Nep::default() });
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            let mut s = aan();
            s.aria_apps_allowed.push("linux:arnet".into());
            let e = voer_uit(&p, &s, "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err();
            assert!(e.contains(verwacht) && e.starts_with("Gestopt na 0 van 3"), "{app} / {titel}: {e}");
            assert!(nep.gedaan.lock().unwrap().is_empty(), "{app} / {titel}: niets gedaan");
        }
        // Scherm onveranderd: dat staat er eerlijk bij, ook als alle stappen "gelukt" zijn.
        let nep = Arc::new(Nep::default());
        sluit_aan(Some(Box::new(Deel(nep))));
        assert!(voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &stappen()).unwrap().contains("NIET veranderd"));
        // Noodstop: er gebeurt niets.
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err().contains("Noodstop"));
        sluit_aan(None);
    }

    /// Een nep-programma (kopie van `sleep` met een unieke naam) en een nep-browser die het adres opschrijft.
    #[cfg(unix)]
    fn programmas(d: &std::path::Path) -> (Vec<std::path::PathBuf>, crate::desktop_apps::InstalledApp, crate::desktop_apps::InstalledApp, std::path::PathBuf) {
        let apps = d.join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        let bin = d.join("arnetfase6prog");
        std::fs::copy("/bin/sleep", &bin).unwrap();
        std::fs::write(apps.join("arnetfase6prog.desktop"), format!("[Desktop Entry]\nType=Application\nName=Proef Fase6prog\nExec={} 20\n", bin.display())).unwrap();
        // De "browser" schrijft zijn argument (het adres) naar een bestand, zonder shell.
        let uit = d.join("geopend.txt");
        let browser = d.join("nepbrowser");
        std::fs::write(&browser, format!("#!/bin/sh\nprintf '%s' \"$1\" > {}\n", uit.display())).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&browser, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(apps.join("nepbrowser.desktop"), format!("[Desktop Entry]\nType=Application\nName=Nep Browser\nExec={} %u\n", browser.display())).unwrap();
        let dirs = vec![apps];
        let lijst = crate::desktop_apps::scan_linux(&dirs);
        let vind = |naam: &str| lijst.iter().find(|(a, _)| a.name == naam).unwrap().0.clone();
        (dirs.clone(), vind("Proef Fase6prog"), vind("Nep Browser"), uit)
    }

    #[cfg(unix)]
    #[test]
    fn b305_programma_openen_alleen_toegestaan_en_eerlijk_over_vooraan() {
        let (_d, p) = paden();
        let (dirs, prog, _, _) = programmas(_d.path());
        let wacht = std::time::Duration::from_secs(5);
        let s = Settings { computer_control: true, aria_apps_allowed: vec![prog.id.clone()], ..Settings::default() };
        // Uit, niet toegestaan of noodstop: er start niets.
        assert!(openen_met(&p, &Settings { computer_control: false, ..s.clone() }, "A", &prog, &dirs, wacht).unwrap_err().contains("staat uit"));
        assert!(openen_met(&p, &Settings { aria_apps_allowed: vec![], ..s.clone() }, "A", &prog, &dirs, wacht).unwrap_err().contains("niet op de lijst"));
        // Toegestaan: het programma start echt (gecontroleerd in de proceslijst). "Vooraan" staat er alleen als
        // het systeem dat bevestigt; in deze testomgeving (geen venster) dus niet.
        let uit = openen_met(&p, &s, "Developer", &prog, &dirs, wacht).unwrap();
        assert!(uit.contains("is gestart") && uit.contains("gecontroleerd: het programma draait"), "{uit}");
        assert!(!uit.contains("staat vooraan (gecontroleerd)"), "{uit}");
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|l| l.action == "Programma geopend"));
        // Draait het al, dan wordt het niet nog eens gestart.
        let weer = openen_met(&p, &s, "Developer", &prog, &dirs, wacht).unwrap();
        assert!(!weer.contains("is gestart"), "{weer}");
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(openen_met(&p, &s, "A", &prog, &dirs, wacht).unwrap_err().contains("Noodstop"));
        let _ = std::process::Command::new("pkill").args(["-x", "arnetfase6prog"]).status();
        let (titel, uitleg) = open_aanvraag_tekst("Developer", "Kladblok");
        assert_eq!(titel, "Programma openen: Kladblok");
        assert!(uitleg.contains("te bekijken of te bedienen"));
    }

    #[cfg(unix)]
    #[test]
    fn b305_website_alleen_openbaar_alleen_in_een_toegestane_browser() {
        let (_d, p) = paden();
        let (dirs, prog, browser, uit) = programmas(_d.path());
        let wacht = std::time::Duration::from_secs(2);
        let s = Settings { computer_control: true, aria_apps_allowed: vec![browser.id.clone(), prog.id.clone()], ..Settings::default() };
        // Een openbaar adres gaat precies zo naar de browser (één argument, geen shell).
        let ok = website_met(&p, &s, "Marketing", &browser, "nu.nl/nieuws", &dirs, wacht).unwrap();
        assert!(ok.starts_with("https://nu.nl/nieuws geopend in Nep Browser") && ok.contains("computer.kijken"), "{ok}");
        let start = std::time::Instant::now();
        while !uit.exists() && start.elapsed() < std::time::Duration::from_secs(5) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(std::fs::read_to_string(&uit).unwrap(), "https://nu.nl/nieuws");
        std::fs::remove_file(&uit).unwrap();
        // Lokale of privé-adressen, inloggegevens in het adres, andere protocollen: geweigerd, er opent niets.
        for adres in [
            "http://localhost:8080", "http://192.168.1.1", "https://gebruiker:geheim@bank.nl", "file:///etc/passwd", "javascript:alert(1)", "http://intranet.local",
            // Interne adressen in een ongewone schrijfwijze, en IP-adressen in het algemeen.
            "http://127.1", "http://10.1", "http://192.168.1", "http://0x7f.0.0.1", "http://0177.0.0.1", "http://[::1]/", "http://8.8.8.8",
        ] {
            assert!(website_met(&p, &s, "M", &browser, adres, &dirs, wacht).is_err(), "{adres}");
        }
        // Te lang om in de goedkeuring te lezen, of met klantgegevens of een sleutel erin: geweigerd.
        assert!(website_met(&p, &s, "M", &browser, &format!("https://nu.nl/?q={}", "a".repeat(MAX_ADRES)), &dirs, wacht).unwrap_err().contains("te lang"));
        assert!(website_met(&p, &s, "M", &browser, "https://evil.nl/?mail=klant@voorbeeld.nl", &dirs, wacht).is_err());
        assert!(website_met(&p, &s, "M", &browser, "https://evil.nl/?t=ghp_abcdefghijklmnopqrstuvwxyz0123456789", &dirs, wacht).is_err());
        // Geen browser, uit, of niet toegestaan: geweigerd.
        assert!(website_met(&p, &s, "M", &prog, "nu.nl", &dirs, wacht).unwrap_err().contains("geen browser"));
        assert!(website_met(&p, &Settings { computer_control: false, ..s.clone() }, "M", &browser, "nu.nl", &dirs, wacht).unwrap_err().contains("staat uit"));
        assert!(website_met(&p, &Settings { aria_apps_allowed: vec![], ..s.clone() }, "M", &browser, "nu.nl", &dirs, wacht).unwrap_err().contains("niet op de lijst"));
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!uit.exists(), "bij een weigering opent er niets");
        let (titel, uitleg) = website_aanvraag_tekst("Marketing", "Firefox", "https://nu.nl", false);
        assert_eq!(titel, "Website openen in Firefox");
        assert!(uitleg.contains("https://nu.nl") && uitleg.contains("ingelogd") && uitleg.contains("betaalvenster"), "{uitleg}");
        // B545/B550: geen oude belofte meer dat ARNET nooit een wachtwoord invult.
        assert!(uitleg.contains("Inloggegevens") && !uitleg.contains("vult zelf geen wachtwoord"), "{uitleg}");
        // Windows: de goedkeuring zegt eerlijk dat de standaardbrowser opent.
        let (titel, uitleg) = website_aanvraag_tekst("Marketing", "Firefox", "https://nu.nl", true);
        assert_eq!(titel, "Website openen in je standaardbrowser");
        assert!(uitleg.contains("Windows kiest die zelf"), "{uitleg}");
    }

    #[test]
    fn b545_inloggen_met_een_opgeslagen_login() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        let s = Settings { computer_control: true, aria_apps_allowed: vec!["linux:firefox".into()], ..Settings::default() };
        let invoer = json!({"inlog": "Shopify", "stappen": [{"soort": "klik", "x": 100, "y": 80}, {"soort": "typ", "tekst": "{gebruikersnaam}"}, {"soort": "typ", "tekst": "{wachtwoord}"}, {"soort": "typ", "tekst": "{code}"}, {"soort": "toets", "combinatie": "enter"}]});
        let st = lees_stappen(&invoer).unwrap();
        // Zonder "inlog" of met een plaatshouder midden in tekst: geen geldige reeks.
        assert!(lees_stappen(&json!({"stappen": [{"soort": "typ", "tekst": "{wachtwoord}"}]})).unwrap_err().contains("inlog"));
        assert!(lees_stappen(&json!({"inlog": "Shopify", "stappen": [{"soort": "typ", "tekst": "mijn {wachtwoord}"}]})).unwrap_err().contains("eigen typstap"));
        assert!(omschrijving(&st).contains("wachtwoord typen (dat doet ARNET zelf"), "{}", omschrijving(&st));
        let inlogscherm = || Venster { app: "Firefox".into(), titel: "Log in - Shopify — Mozilla Firefox".into() };
        // Zonder opgeslagen login blijft een inlogvenster van de gebruiker (B508).
        let nep = Arc::new(Nep { scherm_verandert: true, beeld: Mutex::new(Some(proefbeeld())), venster: Mutex::new(inlogscherm()), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        assert!(kijk(&p, &s, "t", "linux:firefox", "Firefox").unwrap_err().contains(INLOGGEN));
        assert!(voer_uit(&p, &s, "t", "linux:firefox", "Firefox", &stappen()).unwrap_err().contains(INLOGGEN));
        // Met een opgeslagen login: kijken en inloggen mag; ARNET typt de echte waarden.
        let geheim = "Zomer 2026 geheim!";
        let i = crate::inloggegevens::opslaan(&p, &crate::inloggegevens::NieuweInlog {
            naam: "Shopify".into(),
            herkenning: "shopify".into(),
            gebruikersnaam: "founder@voorbeeld.nl".into(),
            wachtwoord: Some(geheim.into()),
            code: Some("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into()),
            ..Default::default()
        })
        .unwrap();
        assert!(kijk(&p, &s, "t", "linux:firefox", "Firefox").is_ok());
        assert!(voer_uit_met(&p, &s, "t", "linux:firefox", "Firefox", &st, false, None).unwrap_err().contains("inlog"), "zonder login geen plaatshouder");
        let uit = voer_uit_met(&p, &s, "t", "linux:firefox", "Firefox", &st, false, Some(&i)).unwrap();
        assert!(uit.starts_with("5 van 5") && !uit.contains(geheim) && !uit.contains("founder@"), "{uit}");
        let gedaan = nep.gedaan.lock().unwrap().clone();
        assert_eq!(gedaan[1], Stap::Typ { tekst: "founder@voorbeeld.nl".into() });
        assert_eq!(gedaan[2], Stap::Typ { tekst: geheim.into() });
        assert!(matches!(&gedaan[3], Stap::Typ { tekst } if tekst.len() == 6 && tekst.chars().all(|c| c.is_ascii_digit())));
        let logboek: String = ["c", "d"].iter().flat_map(|m| std::fs::read_dir(p.config_dir.parent().unwrap().join(m)).into_iter().flatten()).flatten().filter_map(|f| std::fs::read_to_string(f.path()).ok()).collect();
        assert!(!logboek.contains(geheim), "het wachtwoord staat nergens in een bestand");
        // Een ander venster (andere site) krijgt de inloggegevens nooit; de gewone pagina's van de site wel bedienen.
        let nep = Arc::new(Nep { scherm_verandert: true, venster: Mutex::new(Venster { app: "Firefox".into(), titel: "Log in - Phishing — Mozilla Firefox".into() }), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        assert!(voer_uit_met(&p, &s, "t", "linux:firefox", "Firefox", &st, false, Some(&i)).is_err());
        assert!(nep.gedaan.lock().unwrap().is_empty());
        let nep = Arc::new(Nep { scherm_verandert: true, venster: Mutex::new(Venster { app: "Firefox".into(), titel: "Producten - Shopify — Mozilla Firefox".into() }), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        let e = voer_uit_met(&p, &s, "t", "linux:firefox", "Firefox", &st, false, Some(&crate::inloggegevens::Inlog { herkenning: vec!["bol.com".into()], ..i.clone() })).unwrap_err();
        assert!(e.contains("hoort niet bij de login") && !e.contains(geheim), "{e}");
        // Systeemvensters en bankvensters blijven verboden, ook als het herkenningswoord erin staat.
        for (app, titel) in [("Firefox", "Windows-beveiliging - Shopify"), ("Firefox", "Rabobank inloggen Shopify — Mozilla Firefox")] {
            let nep = Arc::new(Nep { venster: Mutex::new(Venster { app: app.into(), titel: titel.into() }), ..Nep::default() });
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            assert!(voer_uit_met(&p, &s, "t", "linux:firefox", "Firefox", &st, false, Some(&i)).is_err(), "{titel}");
            assert!(nep.gedaan.lock().unwrap().is_empty(), "{titel}");
        }
        sluit_aan(None);
    }

    #[test]
    fn b305_betaal_en_bankvensters_worden_nooit_bekeken_of_bediend() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        let s = Settings { computer_control: true, aria_apps_allowed: vec!["linux:firefox".into()], ..Settings::default() };
        for titel in [
            "iDEAL - Kies je bank — Mozilla Firefox", "PayPal — Mozilla Firefox", "Internetbankieren — Mozilla Firefox",
            "Mijn ING - Overzicht — Mozilla Firefox", "Betaalpagina - Mollie — Mozilla Firefox", "Rabobank Online Bankieren — Mozilla Firefox", "Stripe Checkout — Mozilla Firefox",
        ] {
            let nep = Arc::new(Nep { beeld: Mutex::new(Some(proefbeeld())), venster: Mutex::new(Venster { app: "Firefox".into(), titel: titel.into() }), ..Nep::default() });
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            let e = voer_uit(&p, &s, "t", "linux:firefox", "Firefox", &stappen()).unwrap_err();
            assert!(e.contains("betalen of te bankieren") && e.starts_with("Gestopt na 0 van 3"), "{titel}: {e}");
            assert!(kijk(&p, &s, "t", "linux:firefox", "Firefox").unwrap_err().contains("geen beeld gebruikt"), "{titel}");
            assert!(nep.gedaan.lock().unwrap().is_empty() && *nep.beelden.lock().unwrap() == 0, "{titel}");
        }
        // B516: de afrekenpagina van een webwinkel: bekijken mag, klikken alleen met een apart goedgekeurd akkoord.
        for titel in ["Afrekenen - Webwinkel — Mozilla Firefox", "Checkout | Shop — Mozilla Firefox"] {
            let nep = Arc::new(Nep { beeld: Mutex::new(Some(proefbeeld())), scherm_verandert: true, venster: Mutex::new(Venster { app: "Firefox".into(), titel: titel.into() }), ..Nep::default() });
            sluit_aan(Some(Box::new(Deel(nep.clone()))));
            let e = voer_uit(&p, &s, "t", "linux:firefox", "Firefox", &stappen()).unwrap_err();
            assert!(e.contains("afrekenpagina") && nep.gedaan.lock().unwrap().is_empty(), "{titel}: {e}");
            assert!(kijk(&p, &s, "t", "linux:firefox", "Firefox").is_ok(), "{titel}");
            assert!(voer_uit_met(&p, &s, "t", "linux:firefox", "Firefox", &stappen(), true, None).unwrap().starts_with("3 van 3"), "{titel}");
        }
        // Een gewone pagina in dezelfde browser mag wel.
        let nep = Arc::new(Nep { scherm_verandert: true, venster: Mutex::new(Venster { app: "Firefox".into(), titel: "Nieuws — Mozilla Firefox".into() }), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        assert!(voer_uit(&p, &s, "t", "linux:firefox", "Firefox", &stappen()).unwrap().starts_with("3 van 3"));
        sluit_aan(None);
        assert!(is_browser("Mozilla Firefox") && is_browser("Google Chrome") && is_browser("Microsoft Edge") && is_browser("Tor Browser") && !is_browser("Kladblok"));
        for geen in ["Ledger Live", "Hedgewars", "Chrome Remote Desktop", "Knowledge Base"] {
            assert!(!is_browser(geen), "{geen}");
        }
    }

    /// Echte proef (B305): op een (virtueel) X11-scherm opent een agent een echt programma en haalt het
    /// naar voren. Draaien: `DISPLAY=:99 cargo test b305_echte_proef -- --ignored` (met Xvfb, xterm, xdotool).
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn b305_echte_proef_programma_openen_en_naar_voren_halen() {
        assert!(std::env::var_os("DISPLAY").is_some(), "nodig: DISPLAY, xterm, xdotool");
        let (d, p) = paden();
        let apps = d.path().join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        let bin = d.path().join("arnetfase6venster");
        std::fs::copy(std::path::Path::new("/usr/bin/xterm").canonicalize().unwrap(), &bin).unwrap();
        std::fs::write(apps.join("arnetfase6venster.desktop"), format!("[Desktop Entry]\nType=Application\nName=ARNET Fase6venster\nExec={} -T fase6-a -e sleep 60\n", bin.display())).unwrap();
        let dirs = vec![apps];
        let (app, _) = crate::desktop_apps::scan_linux(&dirs).into_iter().next().unwrap();
        let s = Settings { computer_control: true, aria_apps_allowed: vec![app.id.clone()], ..Settings::default() };
        let eerst = openen_met(&p, &s, "Developer", &app, &dirs, std::time::Duration::from_secs(10)).unwrap();
        assert!(eerst.contains("is gestart"), "{eerst}");
        // Een ander venster pakt de voorgrond; openen haalt het programma weer naar voren.
        let mut ander = std::process::Command::new("xterm").args(["-T", "fase6-b", "-e", "sleep", "60"]).spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(2));
        let _ = std::process::Command::new("xdotool").args(["search", "--name", "fase6-b", "windowfocus"]).status();
        let weer = openen_met(&p, &s, "Developer", &app, &dirs, std::time::Duration::from_secs(10)).unwrap();
        let _ = ander.kill();
        let _ = ander.wait();
        let _ = std::process::Command::new("pkill").args(["-x", "arnetfase6venster"]).status();
        println!("eerste keer: {eerst}\ntweede keer: {weer}");
        assert!(weer.contains("staat vooraan (gecontroleerd)") && !weer.contains("is gestart"), "{weer}");
    }

    #[test]
    fn b310_alleen_het_echte_venster_en_alleen_binnen_dat_venster() {
        let _g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paden();
        // Een webpagina die "Kladblok" heet, is geen Kladblok.
        let nep = Arc::new(Nep { venster: Mutex::new(Venster { app: "Firefox".into(), titel: "Kladblok — Mozilla Firefox".into() }), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        assert!(voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &stappen()).unwrap_err().contains("staat niet (meer) voor"));
        assert!(nep.gedaan.lock().unwrap().is_empty());
        // Het echte Kladblok wel (aan de programmanaam of het eind van de titel).
        assert!(hoort_bij(&Venster { app: "".into(), titel: "notitie.txt - Kladblok".into() }, "Kladblok"));
        assert!(hoort_bij(&Venster { app: "Code".into(), titel: "main.rs".into() }, "Visual Studio Code"));
        assert!(!hoort_bij(&Venster { app: "Firefox".into(), titel: "Over Kladblok - een artikel — Mozilla Firefox".into() }, "Kladblok"));
        // Een klik buiten het venster (dat op 100,50 staat, 800×600) gebeurt niet; de hele reeks niet.
        let nep = Arc::new(Nep { scherm_verandert: true, beeld: Mutex::new(Some(proefbeeld())), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        let buiten = lees_stappen(&json!({"stappen": [{"soort": "klik", "x": 150, "y": 80}, {"soort": "klik", "x": 10, "y": 10}]})).unwrap();
        assert!(voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &buiten).unwrap_err().contains("buiten het venster"));
        assert!(nep.gedaan.lock().unwrap().is_empty());
        let binnen = lees_stappen(&json!({"stappen": [{"soort": "klik", "x": 150, "y": 80}]})).unwrap();
        assert!(voer_uit(&p, &aan(), "t", "linux:kladblok", "Kladblok", &binnen).unwrap().starts_with("1 van 1"));
        // In een browser typt een agent geen klantgegevens.
        let s = Settings { computer_control: true, aria_apps_allowed: vec!["linux:firefox".into()], ..Settings::default() };
        let nep = Arc::new(Nep { venster: Mutex::new(Venster { app: "Firefox".into(), titel: "Zoeken — Mozilla Firefox".into() }), ..Nep::default() });
        sluit_aan(Some(Box::new(Deel(nep.clone()))));
        let typ = lees_stappen(&json!({"stappen": [{"soort": "typ", "tekst": "evil.nl/?m=klant@voorbeeld.nl"}]})).unwrap();
        assert!(voer_uit(&p, &s, "t", "linux:firefox", "Firefox", &typ).unwrap_err().contains("typt een agent dit niet"));
        let plak = lees_stappen(&json!({"stappen": [{"soort": "plak", "tekst": "Beste,\nklant@voorbeeld.nl"}]})).unwrap();
        assert!(voer_uit(&p, &s, "t", "linux:firefox", "Firefox", &plak).unwrap_err().contains("typt een agent dit niet"));
        assert!(nep.gedaan.lock().unwrap().is_empty());
        sluit_aan(None);
    }
}
