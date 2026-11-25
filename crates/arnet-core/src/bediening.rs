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
//! Grenzen (bewust streng):
//! - **Standaard uit**: de gebruiker zet "Bediening" zelf aan, en alleen programma's die hij voor ARIA
//!   heeft toegestaan (`aria_apps_allowed`) mogen bediend worden.
//! - **Nooit ARNET zelf**: anders zou een agent op "Goedkeuren" kunnen klikken en zo zijn eigen
//!   toestemming geven. Ook nooit een venster dat om een wachtwoord of beheerdersrechten vraagt.
//! - **Geen sleutels typen**: tekst die op een sleutel of wachtwoord lijkt wordt geweigerd.
//! - **Alleen bekende toetscombinaties**; niets dat het systeem vergrendelt, afsluit of een venster sluit.
//! - Hooguit 20 stappen per goedkeuring; staat er een ander venster voor, dan stopt de reeks meteen.

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

use crate::geheugen::looks_secret;
use crate::store::{append_log, emergency_active, Paths, Settings};

pub const MAX_STAPPEN: usize = 20;
const MAX_TEKST: usize = 500;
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
    /// Een PNG van alleen het venster dat voor staat. Standaard: kan hier (nog) niet.
    fn beeld(&self) -> Result<Beeld, String> {
        Err("Een beeld van een venster maken kan op dit systeem nog niet".into())
    }
    /// Een vingerafdruk van wat er nu op het scherm staat (om "veranderd" te kunnen vaststellen).
    fn schermafdruk(&self) -> Result<u64, String>;
    fn doe(&self, stap: &Stap) -> Result<(), String>;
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
                    if t.is_empty() || t.chars().count() > MAX_TEKST || t.chars().any(|c| c.is_control() && c != '\n') {
                        return Err(format!("Typen: 1 tot {MAX_TEKST} tekens, zonder stuurtekens"));
                    }
                    if looks_secret(t) {
                        return Err("Dit lijkt een sleutel of wachtwoord; die typt ARNET nooit in een ander programma".into());
                    }
                    Ok(Stap::Typ { tekst: t.to_string() })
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
                anders => Err(format!("Onbekende stap \"{anders}\". Kies klik, typ, toets, scroll of wacht")),
            }
        })
        .collect()
}

/// De stappen in gewone taal, voor de goedkeuring.
pub fn omschrijving(stappen: &[Stap]) -> String {
    stappen
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let wat = match s {
                Stap::Klik { x, y, rechts } => format!("{} op punt ({x}, {y})", if *rechts { "rechts klikken" } else { "klikken" }),
                Stap::Typ { tekst } => format!("typen: \"{}\"", tekst.replace('\n', " ⏎ ")),
                Stap::Toets { combinatie } => format!("toets {combinatie}"),
                Stap::Scroll { regels } => format!("scrollen ({regels} regels)"),
                Stap::Wacht { ms } => format!("{ms} ms wachten"),
            };
            format!("{}. {wat}", i + 1)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Titel en uitleg van de goedkeuring: welk programma, welke stappen, wat het gevolg is.
pub fn aanvraag_tekst(wie: &str, app: &str, stappen: &[Stap]) -> (String, String) {
    (
        format!("{app} bedienen met muis en toetsenbord ({} stappen)", stappen.len()),
        format!(
            "{wie} wil het programma {app} bedienen. De stappen, in deze volgorde: {}. ARNET doet alleen deze stappen, alleen zolang {app} voor staat, en stopt meteen bij de noodstop. Wat een klik of toets in {app} verandert, kan ARNET niet terugdraaien; kijk dus of de stappen kloppen.",
            omschrijving(stappen)
        ),
    )
}

/// Vensters die een agent nooit bedient: ARNET zelf (anders keurt hij zichzelf goed) en vragen om een
/// wachtwoord of beheerdersrechten.
fn verboden_venster(v: &Venster) -> Option<&'static str> {
    let (app, titel) = (v.app.to_lowercase(), v.titel.to_lowercase());
    if app.contains("arnet") || titel.contains("arnet") {
        return Some("ARNET zelf wordt nooit door een agent bediend");
    }
    let gevoelig = ["wachtwoord", "password", "authenticat", "verificatie vereist", "polkit", "sudo", "beheerder", "administrator", "gebruikersaccountbeheer", "user account control", "windows-beveiliging", "windows security", "credential", "securityagent", "coreautha", "coreservicesuiagent", "sleutelhanger", "keychain", "keyring", "aanmelden", "sign in", "log in", "inloggen"];
    if gevoelig.iter().any(|w| app.contains(w) || titel.contains(w)) {
        return Some("Een venster dat om een wachtwoord, inlog of beheerdersrechten vraagt wordt nooit door een agent bediend");
    }
    None
}

fn hoort_bij(v: &Venster, app: &str) -> bool {
    let naam = app.to_lowercase();
    !naam.is_empty() && (v.app.to_lowercase().contains(&naam) || v.titel.to_lowercase().contains(&naam))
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
    if emergency_active(paths) {
        return Err("Noodstop actief: er wordt niet gekeken".into());
    }
    if !settings.computer_control {
        return Err("Bediening met muis en toetsenbord staat uit, en daarmee ook meekijken. De gebruiker zet dat aan bij Instellingen → Computertoegang".into());
    }
    if !settings.aria_apps_allowed.iter().any(|a| a == app_id) {
        return Err(format!("{app_naam} staat niet op de lijst van programma's die bediend mogen worden (Instellingen → ARIA-acties)"));
    }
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
    mag(&desk.venster_voor()?)?;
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
    if emergency_active(paths) {
        return Err("Noodstop actief: er wordt niets bediend".into());
    }
    if !settings.computer_control {
        return Err("Bediening met muis en toetsenbord staat uit. De gebruiker zet dat aan bij Instellingen → Computertoegang".into());
    }
    if !settings.aria_apps_allowed.iter().any(|a| a == app_id) {
        return Err(format!("{app_naam} staat niet op de lijst van programma's die bediend mogen worden (Instellingen → ARIA-acties)"));
    }
    let slot = BUREAUBLAD.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    let desk = slot.as_ref().ok_or("Bedienen kan alleen terwijl ARNET zelf open staat op een computer met een scherm (niet in de achtergronddienst)")?;
    let voor = desk.schermafdruk()?;
    append_log(paths, wie, "Bediening gestart", &format!("{app_naam}: {}", omschrijving(stappen)))?;
    let mut gedaan = 0;
    let uitkomst = (|| {
        for stap in stappen {
            if emergency_active(paths) {
                return Err("gestopt door de noodstop".to_string());
            }
            let v = desk.venster_voor()?;
            if let Some(waarom) = verboden_venster(&v) {
                return Err(format!("{waarom} (voor stond: {})", v.titel));
            }
            if !hoort_bij(&v, app_naam) {
                return Err(format!("{app_naam} staat niet (meer) voor; voor staat \"{}\". Er is niets in een ander venster gedaan", v.titel));
            }
            match stap {
                Stap::Wacht { ms } => std::thread::sleep(std::time::Duration::from_millis(*ms)),
                s => desk.doe(s)?,
            }
            gedaan += 1;
        }
        Ok(())
    })();
    let veranderd = desk.schermafdruk().map(|na| na != voor);
    let zichtbaar = match veranderd {
        Ok(true) => "Het scherm is daarna veranderd; of het resultaat klopt, moet je zelf of met een volgende controle nagaan.",
        Ok(false) => "Het scherm is daarna NIET veranderd: het is niet te zien dat de stappen iets hebben gedaan.",
        Err(_) => "Of het scherm veranderde kon niet worden vastgesteld.",
    };
    match uitkomst {
        Ok(()) => {
            append_log(paths, wie, "Bediening afgelopen", &format!("{app_naam}: {gedaan} van {} stappen", stappen.len()))?;
            Ok(format!("{gedaan} van {} stappen uitgevoerd in {app_naam}. {zichtbaar}", stappen.len()))
        }
        Err(e) => {
            append_log(paths, wie, "Bediening gestopt", &format!("{app_naam}: na {gedaan} van {} stappen: {e}", stappen.len()))?;
            Err(format!("Gestopt na {gedaan} van {} stappen: {e}. {zichtbaar}", stappen.len()))
        }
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
}
