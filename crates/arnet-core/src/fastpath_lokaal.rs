//! Lokale AI sneller (Neural FastPath fase 4). Geen tweede weg naar het model: `ai.rs` en `agentconfig.rs` blijven de
//! enige aanroepers van Ollama; hier staan alleen de keuzes die ze daarbij maken. Drie schakelaars, standaard uit:
//!
//! - `fastpath_context`: het model geladen houden. Een ander contextvenster of een ander model laat Ollama opnieuw
//!   laden (10 tot 47 s in de nulmeting). Daarom blijft het venster per model gelijk zolang het past, telt de laadtijd
//!   mee bij modelkeuze "auto" en wordt de modellenlijst kort bewaard.
//! - `fastpath_prompt`: wat per vraag verschilt (feiten, kennis) gaat achter het gesprek, zodat Ollama het gelijke
//!   begin niet opnieuw hoeft te lezen.
//! - `fastpath_wachtrij`: achtergrondwerk wacht even zolang de gebruiker op een lokaal antwoord wacht.

use crate::contextvenster::venster_voor;
use crate::ollama_beheer::Model;
use crate::store::Settings;
use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex, MutexGuard};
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

const KENNIS_KOP: &str = "--- Goedgekeurde kennis en regels uit ARNET (horen bij je instructies en gelden net zo) ---";

/// De instructies en de opdracht in de volgorde die Ollama het meest laat hergebruiken: vaste instructies, het gesprek,
/// en pas dan wat per vraag verschilt (feiten, bijlagen, kennis) en de vraag zelf. Er verdwijnt niets en er komt alleen
/// een kopje bij. Zonder de vaste markering van een chatvraag (werk van agents, een vervolgstap) blijft alles staan.
pub(crate) fn vast_begin(system: &str, prompt: &str) -> Option<(String, String)> {
    let i = prompt.find(crate::ai::NEW_MESSAGE_MARK)?;
    let (wisselend, vraag) = prompt.split_at(i);
    let kennis = KENNIS.with(|k| k.borrow().clone());
    let (vast, kennis) = match system.strip_suffix(kennis.as_str()).filter(|_| !kennis.is_empty()) {
        Some(v) => (v.trim_end().to_string(), format!("{KENNIS_KOP}\n{kennis}\n\n")),
        None => (system.to_string(), String::new()),
    };
    Some((vast, format!("{}{wisselend}{kennis}{vraag}", crate::ai::history_block())))
}

// --- Voorrang voor de gebruiker ---

/// Achtergrondwerk wacht hooguit zo lang; daarna gaat het gewoon door (werk heeft een tijdslot van 15 minuten).
const WACHT_MAX: Duration = Duration::from_secs(120);
/// Na een antwoord volgt vaak meteen een vervolgstap: zo lang blijft het achtergrondwerk nog wachten.
const NA_ANTWOORD: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Rij {
    gebruiker: usize,
    laatst: Option<Instant>,
}

static RIJ: (Mutex<Rij>, Condvar) = (Mutex::new(Rij { gebruiker: 0, laatst: None }), Condvar::new());

/// `f` telt als achtergrondwerk (een ronde van de runtime). Al het andere is van de gebruiker.
pub fn als_achtergrond<T>(f: impl FnOnce() -> T) -> T {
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
            let mut r = slot(&RIJ.0);
            r.gebruiker = r.gebruiker.saturating_sub(1);
            r.laatst = Some(Instant::now());
            RIJ.1.notify_all();
        }
    }
}

/// Vlak voor een lokale AI-vraag. Een vraag van de gebruiker gaat altijd meteen door; een vraag die al loopt, wordt
/// nooit afgebroken.
pub(crate) fn beurt(settings: &Settings) -> Beurt {
    if !ACHTERGROND.with(|a| a.get()) {
        slot(&RIJ.0).gebruiker += 1;
        return Beurt { gebruiker: true };
    }
    if settings.fastpath_wachtrij {
        wacht(&RIJ, WACHT_MAX, NA_ANTWOORD);
    }
    Beurt { gebruiker: false }
}

fn wacht(rij: &(Mutex<Rij>, Condvar), max: Duration, na: Duration) {
    let begin = Instant::now();
    let mut r = slot(&rij.0);
    while begin.elapsed() < max {
        let rust = r.laatst.map_or(Duration::ZERO, |t| na.saturating_sub(t.elapsed()));
        if r.gebruiker == 0 && rust.is_zero() {
            return;
        }
        let over = max.saturating_sub(begin.elapsed());
        let pauze = if r.gebruiker > 0 { over } else { rust.min(over) }.max(Duration::from_millis(1));
        r = rij.1.wait_timeout(r, pauze).unwrap_or_else(|e| e.into_inner()).0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{Beurt as Bericht, NEW_MESSAGE_MARK};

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
    }

    #[test]
    fn achtergrond_wacht_op_de_gebruiker_maar_nooit_eindeloos() {
        let rij: &'static (Mutex<Rij>, Condvar) = Box::leak(Box::new((Mutex::new(Rij { gebruiker: 1, laatst: None }), Condvar::new())));
        let t = Instant::now();
        wacht(rij, Duration::from_millis(80), Duration::ZERO);
        assert!(t.elapsed() >= Duration::from_millis(80), "de gebruiker is bezig");
        let klaar = std::thread::spawn(move || {
            wacht(rij, Duration::from_secs(60), Duration::from_millis(50));
            Instant::now()
        });
        std::thread::sleep(Duration::from_millis(60));
        let einde = Instant::now();
        {
            let mut r = slot(&rij.0);
            (r.gebruiker, r.laatst) = (0, Some(einde));
        }
        rij.1.notify_all();
        let door = klaar.join().unwrap();
        assert!(door >= einde + Duration::from_millis(50) && door < einde + Duration::from_secs(30), "kort na het antwoord door");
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
        let b: Vec<serde_json::Value> = seen.lock().unwrap().iter().map(|r| serde_json::from_str(&r.2).unwrap()).collect();
        assert!(b[0]["options"].get("num_ctx").is_none());
        assert_eq!((b[0]["system"].as_str(), b[0]["prompt"].as_str()), (Some("Vast.\n\nWissel."), Some(prompt.as_str())));
        assert_eq!((b[1]["options"]["num_ctx"].as_u64(), b[1]["system"].as_str()), (Some(4096), Some("Vast.")));
        assert!(b[1]["prompt"].as_str().unwrap().contains(&format!("{KENNIS_KOP}\nWissel.\n\n{NEW_MESSAGE_MARK}")));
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
        let s = Settings::default();
        assert!(beurt(&s).gebruiker);
        als_achtergrond(|| assert!(!beurt(&s).gebruiker));
        assert!(beurt(&s).gebruiker, "na de ronde weer gewoon");
    }
}
