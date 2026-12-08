//! Lokale AI sneller (Neural FastPath fase 4). Geen nieuwe weg naar het model: chat en agents blijven via `ai.rs` en
//! `agentconfig.rs` gaan; hier staan alleen de keuzes die ze daarbij maken. Drie schakelaars, standaard uit:
//!
//! - `fastpath_context`: het model geladen houden. Een ander contextvenster of een ander model laat Ollama opnieuw
//!   laden (10 tot 47 s in de nulmeting). Daarom blijft het venster per model gelijk zolang het past, telt de laadtijd
//!   mee bij modelkeuze "auto" en wordt de modellenlijst kort bewaard.
//! - `fastpath_prompt`: wat per vraag verschilt (feiten, kennis) gaat achter het gesprek, zodat Ollama het gelijke
//!   begin niet opnieuw hoeft te lezen.
//! - `fastpath_wachtrij`: achtergrondwerk slaat rondes over zolang de gebruiker op een lokaal antwoord wacht.

use crate::contextvenster::venster_voor;
use crate::ollama_beheer::Model;
use crate::store::Settings;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Wat ARNET bij één aanroep aan Ollama meegeeft. `default()` = alles zoals zonder FastPath.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sturing {
    pub num_gpu: Option<u32>,
    pub vast_venster: bool,
    pub vast_begin: bool,
}

impl Sturing {
    pub fn van(settings: &Settings) -> Self {
        Self {
            num_gpu: crate::resourcemonitor::gpu_lagen(settings),
            // Bij weinig geheugen gaat een zo klein mogelijk venster voor.
            vast_venster: settings.fastpath_context && !crate::resourcemonitor::krap(settings),
            vast_begin: settings.fastpath_prompt,
        }
    }
}

fn slot<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// --- Vast contextvenster per model ---

/// Zo lang houdt Ollama een model warm (`keep_alive` in `ai.rs`); daarna laadt het toch opnieuw.
const WARM: Duration = Duration::from_secs(30 * 60);
/// Groter dan dit houden we niet vast: één heel lange vraag mag het geheugen niet een half uur bezet houden.
const VAST_MAX: u64 = 8192;

static VENSTERS: Mutex<BTreeMap<(String, String), (u64, Instant)>> = Mutex::new(BTreeMap::new());

/// Het venster voor deze vraag: altijd uitgesproken (anders kiest Ollama zelf, in de nulmeting 32768) en niet kleiner
/// dan wat dit model nu al heeft.
pub(crate) fn venster(base: &str, model: &str, nodig: u64) -> u64 {
    venster_op(base, model, nodig, Instant::now())
}

fn venster_op(base: &str, model: &str, nodig: u64, nu: Instant) -> u64 {
    let past = venster_voor(nodig).unwrap_or(crate::contextvenster::STAPPEN[0]);
    let mut alle = slot(&VENSTERS);
    alle.retain(|_, (_, t)| nu.saturating_duration_since(*t) < WARM);
    let sleutel = (base.to_string(), model.to_string());
    let vorig = alle.get(&sleutel).map_or(0, |(n, _)| *n);
    let n = past.max(vorig);
    if n <= VAST_MAX {
        alle.insert(sleutel, (n, nu));
    } else {
        alle.remove(&sleutel);
    }
    n
}

/// Na een fout of uitladen: misschien paste het venster niet in het geheugen, dus de volgende vraag begint weer klein.
pub(crate) fn vergeet_vensters(url: &str) {
    let base = url.trim_end_matches('/');
    slot(&VENSTERS).retain(|(b, _), _| b != base);
}

// --- Laadtijd per model ---

/// Korter dan dit is geen echte laadbeurt: Ollama meldt ook bij een geladen model een paar tiende seconden.
const ECHT_LADEN_MS: u64 = 1000;

static LAADTIJDEN: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

pub(crate) fn onthoud_laden(model: &str, laden_ms: u64) {
    if laden_ms >= ECHT_LADEN_MS {
        slot(&LAADTIJDEN).insert(model.to_string(), laden_ms);
    }
}

pub(crate) fn laadtijden() -> BTreeMap<String, u64> {
    slot(&LAADTIJDEN).clone()
}

// --- Modellenlijst kort bewaren ---

const LIJST_GELDIG: Duration = Duration::from_secs(60);

type Lijst = Option<(String, Instant, Vec<Model>)>;

#[cfg(not(test))]
fn met_lijst<R>(f: impl FnOnce(&mut Lijst) -> R) -> R {
    static LIJST: Mutex<Lijst> = Mutex::new(None);
    f(&mut slot(&LIJST))
}

/// Tests draaien naast elkaar: daar heeft elke draad zijn eigen lijst.
#[cfg(test)]
fn met_lijst<R>(f: impl FnOnce(&mut Lijst) -> R) -> R {
    thread_local!(static LIJST: std::cell::RefCell<Lijst> = const { std::cell::RefCell::new(None) });
    LIJST.with(|l| f(&mut l.borrow_mut()))
}

pub(crate) fn lijst(url: &str) -> Option<Vec<Model>> {
    met_lijst(|l| l.as_ref().filter(|(u, t, _)| u == url && t.elapsed() < LIJST_GELDIG).map(|(_, _, m)| m.clone()))
}

/// Een lege lijst (ook: geen antwoord op tijd) wordt nooit bewaard.
pub(crate) fn onthoud_lijst(url: &str, modellen: &[Model]) {
    met_lijst(|l| *l = (!modellen.is_empty()).then(|| (url.to_string(), Instant::now(), modellen.to_vec())));
}

/// Na toevoegen of verwijderen van een model, en als Ollama een vraag weigert.
pub(crate) fn vergeet_lijst() {
    met_lijst(|l| *l = None);
}

// --- Vast begin van de opdracht ---

thread_local! {
    static KENNIS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static ACHTERGROND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `f` uitvoeren terwijl bekend is welk stuk aan het einde van de instructies per vraag verschilt.
pub(crate) fn met_kennis<T>(kennis: &str, f: impl FnOnce() -> T) -> T {
    struct Terug(String);
    impl Drop for Terug {
        fn drop(&mut self) {
            KENNIS.with(|k| *k.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let _terug = Terug(KENNIS.with(|k| k.replace(kennis.to_string())));
    f()
}

const KENNIS_KOP: &str = "--- Kennis uit ARNET bij deze vraag ---";
const KENNIS_EINDE: &str = "--- einde kennis ---";

/// De instructies en de opdracht in de volgorde die Ollama het meest laat hergebruiken: vaste instructies, het gesprek,
/// en pas dan wat per vraag verschilt (feiten, bijlagen, kennis) en de vraag zelf.
///
/// `None` = de gewone volgorde houden:
/// - geen chatvraag (werk van agents, een vervolgstap), of de markering staat er vaker in: dan kan een bijlage bepalen
///   waar de kennis terechtkomt;
/// - een vraag over regels die veranderen: die aanwijzing verwijst naar de regels die er direct boven staan.
pub(crate) fn vast_begin(system: &str, prompt: &str) -> Option<(String, String)> {
    let mut plekken = prompt.match_indices(crate::ai::NEW_MESSAGE_MARK);
    let (Some((i, _)), None) = (plekken.next(), plekken.next()) else { return None };
    if system.contains(crate::geheugen::RULE_GUIDE) {
        return None;
    }
    let (wisselend, vraag) = prompt.split_at(i);
    let kennis = KENNIS.with(|k| k.borrow().clone());
    let (vast, kennis) = match system.strip_suffix(kennis.as_str()).filter(|_| !kennis.is_empty()) {
        Some(v) => (v.trim_end().to_string(), format!("{KENNIS_KOP}\n{kennis}\n{KENNIS_EINDE}\n\n")),
        None => (system.to_string(), String::new()),
    };
    Some((vast, format!("{}{wisselend}{kennis}{vraag}", crate::ai::history_block())))
}

// --- Voorrang voor de gebruiker ---

/// Hooguit zo lang slaat achtergrondwerk rondes over; daarna gaat er één door.
const WACHT_MAX: Duration = Duration::from_secs(120);
/// Na een antwoord volgt vaak meteen een vervolgvraag: zo lang telt de gebruiker nog als bezig.
const NA_ANTWOORD: Duration = Duration::from_secs(10);

struct Rij {
    /// Lokale vragen van de gebruiker die nu lopen.
    gebruiker: usize,
    laatst: Option<Instant>,
    wacht_sinds: Option<Instant>,
}

static RIJ: Mutex<Rij> = Mutex::new(Rij { gebruiker: 0, laatst: None, wacht_sinds: None });

impl Rij {
    fn sla_over(&mut self, nu: Instant) -> bool {
        let sinds = |t: Instant| nu.saturating_duration_since(t);
        if self.gebruiker == 0 && self.laatst.is_none_or(|t| sinds(t) >= NA_ANTWOORD) {
            self.wacht_sinds = None;
            return false;
        }
        if sinds(*self.wacht_sinds.get_or_insert(nu)) < WACHT_MAX {
            return true;
        }
        self.wacht_sinds = None;
        false
    }
}

/// Moet achtergrondwerk met AI deze ronde overslaan? Werk blijft dan in de wachtrij en verbruikt geen poging, net als
/// bij `resourcemonitor::achtergrond_wacht`. Wat al loopt gaat door, en een vraag van de gebruiker wacht hier nooit op.
pub(crate) fn gebruiker_gaat_voor(settings: &Settings) -> bool {
    settings.fastpath_wachtrij && settings.ai_provider == "ollama" && slot(&RIJ).sla_over(Instant::now())
}

/// `f` telt als achtergrondwerk (een ronde van de runtime). Al het andere is van de gebruiker.
pub(crate) fn als_achtergrond<T>(f: impl FnOnce() -> T) -> T {
    struct Terug(bool);
    impl Drop for Terug {
        fn drop(&mut self) {
            ACHTERGROND.with(|a| a.set(self.0));
        }
    }
    let _terug = Terug(ACHTERGROND.with(|a| a.replace(true)));
    f()
}

/// Bestaat zolang een lokale vraag loopt.
pub(crate) struct Beurt {
    gebruiker: bool,
}

impl Drop for Beurt {
    fn drop(&mut self) {
        if self.gebruiker {
            let mut r = slot(&RIJ);
            r.gebruiker = r.gebruiker.saturating_sub(1);
            r.laatst = Some(Instant::now());
        }
    }
}

/// Vlak voor een lokale AI-vraag: telt alleen, wacht nooit.
pub(crate) fn beurt() -> Beurt {
    let gebruiker = !ACHTERGROND.with(|a| a.get());
    if gebruiker {
        slot(&RIJ).gebruiker += 1;
    }
    Beurt { gebruiker }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{Beurt as Bericht, NEW_MESSAGE_MARK};

    /// De testserver bewaart de hele aanvraag, met kopregels.
    fn inhoud(aanvraag: &str) -> serde_json::Value {
        serde_json::from_str(&aanvraag[aanvraag.find('{').unwrap()..]).unwrap()
    }

    #[test]
    fn venster_blijft_gelijk_zolang_het_past() {
        let (b, m, t) = ("http://venster-test", "mule", Instant::now());
        assert_eq!(venster_op(b, m, 500, t), 4096, "nooit het standaardvenster van Ollama");
        assert_eq!(venster_op(b, m, 6000, t), 8192);
        assert_eq!(venster_op(b, m, 500, t), 8192, "terug naar klein zou herladen kosten");
        assert_eq!(venster_op(b, "ander", 500, t), 4096, "per model");
        assert_eq!(venster_op("http://venster-ander", m, 500, t), 4096, "per adres");
        assert_eq!(venster_op(b, m, 12_000, t), 16384);
        assert_eq!(venster_op(b, m, 500, t), 4096, "het grootste venster wordt niet vastgehouden");
        venster_op(b, m, 6000, t);
        assert_eq!(venster_op(b, m, 500, t + WARM), 4096, "na een half uur laadt Ollama toch opnieuw");
        venster_op(b, m, 6000, t);
        vergeet_vensters(&format!("{b}/"));
        assert_eq!(venster_op(b, m, 500, t), 4096, "na een fout weer klein beginnen");
    }

    #[test]
    fn wisselende_kennis_en_feiten_komen_achter_het_gesprek() {
        let kennis = "Bekende kennis:\n- retour binnen 30 dagen";
        let system = format!("Je bent ARIA.\n\n{kennis}");
        let prompt = format!("--- Feiten ---\nomzet 10\n\n{NEW_MESSAGE_MARK} ---\nEn retour?");
        let gesprek = || vec![Bericht { gebruiker: true, tekst: "Hoi".into(), opdracht: false }];
        let (s, p) = crate::ai::with_history("ARIA", gesprek(), true, || met_kennis(kennis, || vast_begin(&system, &prompt))).unwrap();
        assert_eq!(s, "Je bent ARIA.");
        let plek = |x: &str| p.find(x).unwrap_or_else(|| panic!("{x} ontbreekt: {p}"));
        assert!(plek("Gebruiker: Hoi") < plek("omzet 10") && plek("omzet 10") < plek(KENNIS_KOP) && plek("retour binnen 30 dagen") < plek(NEW_MESSAGE_MARK), "{p}");
        // Andere feiten en kennis: het begin tot en met het gesprek blijft letter voor letter gelijk.
        let ander = "Bekende kennis:\n- levertijd 2 dagen";
        let (s2, p2) = crate::ai::with_history("ARIA", gesprek(), true, || {
            met_kennis(ander, || vast_begin(&format!("Je bent ARIA.\n\n{ander}"), &prompt.replace("omzet 10", "omzet 99")))
        }).unwrap();
        assert_eq!((s, &p[..plek("--- Feiten")]), (s2, &p2[..p2.find("--- Feiten").unwrap()]));
        // Buiten `met_kennis` weet ARNET niet wat wisselt: de instructies blijven dan heel.
        assert_eq!(vast_begin(&system, &prompt).unwrap().0, system);
        assert!(vast_begin(&system, "Taak van een agent").is_none());
        assert!(vast_begin(&system, &format!("bijlage: {NEW_MESSAGE_MARK}\n{prompt}")).is_none(), "een bijlage mag de plek niet bepalen");
        assert!(vast_begin(&format!("Vast.\n{}", crate::geheugen::RULE_GUIDE), &prompt).is_none(), "regels die veranderen: gewone volgorde");
    }

    #[test]
    fn achtergrond_slaat_rondes_over_maar_nooit_eindeloos() {
        let t = Instant::now();
        let sec = Duration::from_secs;
        let mut r = Rij { gebruiker: 0, laatst: None, wacht_sinds: None };
        assert!(!r.sla_over(t), "niemand wacht");
        r.gebruiker = 1;
        assert!(r.sla_over(t) && r.sla_over(t + sec(119)));
        assert!(!r.sla_over(t + sec(120)), "na twee minuten mag er een ronde door");
        assert!(r.sla_over(t + sec(121)), "daarna gaat de gebruiker weer voor");
        (r.gebruiker, r.laatst) = (0, Some(t + sec(125)));
        assert!(r.sla_over(t + sec(130)), "vlak na een antwoord nog even");
        assert!(!r.sla_over(t + sec(135)));
        assert!(!gebruiker_gaat_voor(&Settings::default()), "standaard uit");
    }

    /// De keuzes komen echt in de aanvraag aan Ollama; met de schakelaars uit is de aanvraag zoals vroeger.
    #[test]
    fn schakelaars_veranderen_de_aanvraag_aan_ollama() {
        let antwoord = || ("200 OK", vec![], r#"{"response":"ok","done":true,"eval_duration":1000000}"#.to_string());
        let (url, seen) = crate::youtube::tests::server(vec![antwoord(), antwoord()]);
        let uit = Settings { ollama_url: url, ..Settings::default() };
        let aan = Settings { fastpath_context: true, fastpath_prompt: true, ..uit.clone() };
        let prompt = format!("--- Feiten ---\nomzet\n\n{NEW_MESSAGE_MARK} ---\nHoi");
        let req = crate::ai::Request { model: "m", system: "Vast.\n\nWissel.", prompt: &prompt, ..Default::default() };
        for s in [&uit, &aan] {
            met_kennis("Wissel.", || crate::ai::complete(s, &Default::default(), &req)).unwrap();
        }
        let b: Vec<serde_json::Value> = seen.lock().unwrap().iter().map(|r| inhoud(&r.2)).collect();
        assert!(b[0]["options"].get("num_ctx").is_none());
        assert_eq!((b[0]["system"].as_str(), b[0]["prompt"].as_str()), (Some("Vast.\n\nWissel."), Some(prompt.as_str())));
        assert_eq!((b[1]["options"]["num_ctx"].as_u64(), b[1]["system"].as_str()), (Some(4096), Some("Vast.")));
        assert!(b[1]["prompt"].as_str().unwrap().contains(&format!("{KENNIS_KOP}\nWissel.\n{KENNIS_EINDE}\n\n{NEW_MESSAGE_MARK}")));
    }

    /// Past het niet, dan kort ARNET het midden in. Dan moeten de feiten aan het begin staan, zoals altijd.
    #[test]
    fn een_te_lange_opdracht_houdt_de_gewone_volgorde() {
        let (url, seen) = crate::youtube::tests::server(vec![("200 OK", vec![], r#"{"response":"ok","done":true}"#.to_string())]);
        let s = Settings { ollama_url: url, fastpath_prompt: true, ..Settings::default() };
        let prompt = format!("--- Feiten ---\nomzet 10\n{}\n{NEW_MESSAGE_MARK} ---\nHoi", "bijlage ".repeat(9000));
        let lang = vec![Bericht { gebruiker: true, tekst: "oud ".repeat(5000), opdracht: false }];
        crate::ai::with_history("ARIA", lang, true, || crate::ai::complete(&s, &Default::default(), &crate::ai::Request { model: "m", prompt: &prompt, ..Default::default() })).unwrap();
        let b = inhoud(&seen.lock().unwrap()[0].2);
        assert!(b["prompt"].as_str().unwrap().starts_with("--- Feiten ---\nomzet 10"));
    }

    #[test]
    fn modellenlijst_wordt_kort_bewaard_en_na_een_fout_vergeten() {
        let ok = |v: serde_json::Value| ("200 OK", vec![], v.to_string());
        let versie = || ok(serde_json::json!({"version": "0.40"}));
        let tags = || ok(serde_json::json!({"models": [{"name": "m", "details": {"parameter_size": "7B"}}]}));
        let ps = || ok(serde_json::json!({"models": []}));
        let fout = ("404 Not Found", vec![], r#"{"error":"model not found"}"#.to_string());
        let (url, seen) = crate::youtube::tests::server(vec![versie(), tags(), ps(), versie(), ps(), fout, versie(), tags(), ps()]);
        let kijk = || crate::ollama_beheer::status_voor_keuze(&url, true).models.len();
        assert_eq!((kijk(), kijk()), (1, 1));
        let s = Settings { ollama_url: url.clone(), ..Settings::default() };
        assert!(crate::ai::complete(&s, &Default::default(), &crate::ai::Request { model: "m", prompt: "x", ..Default::default() }).is_err());
        assert_eq!(kijk(), 1);
        let paden: Vec<String> = seen.lock().unwrap().iter().map(|r| r.1.clone()).collect();
        assert_eq!(paden, ["/api/version", "/api/tags", "/api/ps", "/api/version", "/api/ps", "/api/generate", "/api/version", "/api/tags", "/api/ps"]);
    }

    #[test]
    fn alleen_een_ronde_van_de_runtime_is_achtergrond() {
        assert!(beurt().gebruiker);
        als_achtergrond(|| assert!(!beurt().gebruiker));
        assert!(beurt().gebruiker, "na de ronde weer gewoon");
    }

    /// Meting met een echt lokaal model, met de hand (tijdelijke database, korte vragen):
    /// `ARNET_MEET_MODEL=mule:v0.3 cargo test --lib meet_gesprek_met_echt_model -- --ignored --nocapture`
    #[test]
    #[ignore = "vraagt een lokale Ollama en ARNET_MEET_MODEL"]
    fn meet_gesprek_met_echt_model() {
        let Ok(model) = std::env::var("ARNET_MEET_MODEL") else { return };
        let rondes: usize = std::env::var("ARNET_MEET_RONDES").ok().and_then(|n| n.parse().ok()).unwrap_or(1);
        let vragen = [
            "Noem twee manieren om meer te verkopen in mijn webshop.",
            "Leg de eerste in twee zinnen uit.",
            "Hoe ging de verkoop deze maand, en past die tip daarbij?",
            "Welke koppelingen heeft ARNET daarvoor?",
            "Vat ons gesprek samen in één zin.",
        ];
        for ronde in 0..rondes {
            for aan in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let paths = crate::store::Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
                let conn = crate::db::open(&paths).unwrap();
                let s = Settings { ai_provider: "ollama".into(), ai_model: model.clone(), fastpath_context: aan, fastpath_prompt: aan, gpu_beveiliging: true, ..Settings::default() };
                // Elke reeks begint gelijk: model uit het geheugen.
                let _ = crate::ollama_beheer::unload(&s.ollama_url, &model);
                let mut gesprek = None;
                for (i, v) in vragen.iter().enumerate() {
                    crate::resourcemonitor::vergeet_tijden();
                    let t = Instant::now();
                    let uit = crate::assistent::ask(&conn, &paths, &s, &crate::ai::Endpoints::default(), gesprek, v).unwrap();
                    gesprek = Some(uit.conversation.id);
                    println!("ronde {ronde} fastpath {aan} vraag {} totaal {} ms: {:?}", i + 1, t.elapsed().as_millis(), crate::resourcemonitor::laatste_tijden());
                }
            }
        }
    }
}
