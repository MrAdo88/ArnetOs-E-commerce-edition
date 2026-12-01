//! Brain Core, fase 1 (ontwerp: `docs/BRAIN-CORE.md`): de bank achter ARIA.
//!
//! ARIA is het loket: zij praat met de gebruiker en begrijpt wat die wil. Alles wat ARNET **weet**
//! (kennis, eigen cijfers, lopend werk, geheugen) of **doet** (werk aanmaken, plannen, onthouden),
//! vraagt ARIA hier aan, via één ingang: [`verzoek`].
//!
//! Geen nieuw platform (B208): elk verzoek gaat naar de bestaande module (`werk`, `planner`,
//! `geheugen`, `opdracht`, `brain`) met precies dezelfde regels, rechten, goedkeuringen en
//! logboekregels als voorheen. Brain Core voegt alleen één ding toe: bij de noodstop wordt niets
//! **veranderd**, ook niet als een aanroeper vergeet dat zelf te controleren. Lezen mag wel, zodat
//! ARIA kan uitleggen wat er stilstaat.
//!
//! Fase 1 verandert niets aan wat de gebruiker ziet. De feiten die ARIA voor haar antwoord verzamelt
//! (winkelcijfers, koppelingen) gaan in fase 3 hierheen.

use crate::ai::Endpoints;
use crate::geheugen::{Memory, NewMemory};
use crate::planner::{Automation, NewAutomation};
use crate::store::{emergency_active, Paths, Settings};
use crate::werk::{NewWork, WorkItem};
use rusqlite::Connection;

/// Melding als de noodstop een verandering tegenhoudt.
pub const NOODSTOP: &str = "De noodstop staat aan: Brain Core verandert nu niets. Zet de noodstop uit en probeer het opnieuw.";

/// Wat ARIA (of een ander loket) aan Brain Core vraagt. Een vaste lijst, nooit vrije tekst.
pub enum Verzoek<'a> {
    // --- Vraag: weten ---
    /// `/brain`: algemene kennisvraag (openbare, ondertekende kennis; `brain::answer`).
    Kennisvraag { settings: &'a Settings, endpoints: &'a Endpoints, agent_id: &'a str, vraag: &'a str },
    /// Een vraag over de eigen gegevens; ARNET rekent het antwoord zelf uit (`opdracht::answer_question`).
    DataVraag { settings: &'a Settings, onderwerp: &'a str, periode: &'a str },

    // --- Stand: lezen ---
    /// Eén werkstroom.
    Werk { id: i64 },
    /// De laatste werkstromen (hooguit `max`).
    Werklijst { max: usize },
    /// Alle herinneringen, of die van één agent.
    Herinneringen { agent_id: Option<&'a str> },

    // --- Doen: veranderen ---
    /// Een specialist aan het werk zetten (`werk::create_by`).
    Opdracht { werk: &'a NewWork, door: &'a str },
    /// Een terugkerende taak plannen (`planner::create`).
    Plannen { automatisering: &'a NewAutomation },
    /// Iets onthouden wat de gebruiker zelf vroeg (`geheugen::add`).
    Onthoud { herinnering: &'a NewMemory },
    /// Een herinnering voorstellen; wacht op goedkeuring van de gebruiker (`geheugen::propose`).
    StelHerinneringVoor { herinnering: &'a NewMemory, door: &'a str },
}

/// Wat Brain Core teruggeeft; de soort past altijd bij het verzoek.
#[derive(Debug)]
pub enum Antwoord {
    Tekst(String),
    Werk(WorkItem),
    Werklijst(Vec<WorkItem>),
    Automatisering(Automation),
    Herinnering(Memory),
    Herinneringen(Vec<Memory>),
}

impl Verzoek<'_> {
    /// Verandert dit iets in ARNET? Dan houdt de noodstop het tegen.
    pub fn verandert(&self) -> bool {
        matches!(self, Verzoek::Opdracht { .. } | Verzoek::Plannen { .. } | Verzoek::Onthoud { .. } | Verzoek::StelHerinneringVoor { .. })
    }
}

/// De ene ingang van de bank.
pub fn verzoek(conn: &Connection, paths: &Paths, v: Verzoek) -> Result<Antwoord, String> {
    // Kluisdeur: bij de noodstop verandert er niets. (Rechten, budget en goedkeuringen controleren
    // de modules zelf, zoals altijd.)
    if v.verandert() && emergency_active(paths) {
        return Err(NOODSTOP.into());
    }
    match v {
        Verzoek::Kennisvraag { settings, endpoints, agent_id, vraag } =>
            crate::brain::answer(conn, paths, settings, endpoints, agent_id, vraag).map(Antwoord::Tekst),
        Verzoek::DataVraag { settings, onderwerp, periode } =>
            crate::opdracht::answer_question(conn, paths, settings, onderwerp, periode).map(Antwoord::Tekst),
        Verzoek::Opdracht { werk, door } => crate::werk::create_by(conn, paths, werk, door).map(Antwoord::Werk),
        Verzoek::Plannen { automatisering } =>
            crate::planner::create(conn, paths, automatisering, None, chrono::Utc::now()).map(Antwoord::Automatisering),
        Verzoek::Onthoud { herinnering } => crate::geheugen::add(conn, paths, herinnering).map(Antwoord::Herinnering),
        Verzoek::StelHerinneringVoor { herinnering, door } =>
            crate::geheugen::propose(conn, paths, herinnering, door).map(Antwoord::Herinnering),
        stand @ (Verzoek::Werk { .. } | Verzoek::Werklijst { .. } | Verzoek::Herinneringen { .. }) => lees(conn, stand),
    }
}

/// Alleen de stand lezen (werk, geheugen). Verandert niets en heeft dus geen kluisdeur nodig; zo kan
/// ook een plek zonder `Paths` (bijv. "wie doet wat" vanuit de opdrachtbalk) via Brain Core lezen.
pub fn lees(conn: &Connection, v: Verzoek) -> Result<Antwoord, String> {
    match v {
        Verzoek::Werk { id } => crate::werk::get(conn, id).map(Antwoord::Werk),
        Verzoek::Werklijst { max } => crate::werk::list(conn, max).map(Antwoord::Werklijst),
        Verzoek::Herinneringen { agent_id } => crate::geheugen::list(conn, agent_id).map(Antwoord::Herinneringen),
        _ => Err("Dit verzoek is meer dan lezen; gebruik brain_core::verzoek".into()),
    }
}

// --- Kortere vormen voor het loket. Ze gaan allemaal door `verzoek` of `lees`. ---

fn onverwacht(a: Antwoord) -> String {
    format!("Brain Core gaf een onverwacht soort antwoord: {a:?}")
}

pub fn tekst(conn: &Connection, paths: &Paths, v: Verzoek) -> Result<String, String> {
    match verzoek(conn, paths, v)? { Antwoord::Tekst(t) => Ok(t), a => Err(onverwacht(a)) }
}

/// Een specialist aan het werk zetten.
pub fn opdracht(conn: &Connection, paths: &Paths, werk: &NewWork, door: &str) -> Result<WorkItem, String> {
    match verzoek(conn, paths, Verzoek::Opdracht { werk, door })? { Antwoord::Werk(w) => Ok(w), a => Err(onverwacht(a)) }
}

pub fn automatisering(conn: &Connection, paths: &Paths, n: &NewAutomation) -> Result<Automation, String> {
    match verzoek(conn, paths, Verzoek::Plannen { automatisering: n })? { Antwoord::Automatisering(x) => Ok(x), a => Err(onverwacht(a)) }
}

pub fn herinnering(conn: &Connection, paths: &Paths, v: Verzoek) -> Result<Memory, String> {
    match verzoek(conn, paths, v)? { Antwoord::Herinnering(m) => Ok(m), a => Err(onverwacht(a)) }
}

pub fn werk(conn: &Connection, id: i64) -> Result<WorkItem, String> {
    match lees(conn, Verzoek::Werk { id })? { Antwoord::Werk(w) => Ok(w), a => Err(onverwacht(a)) }
}

pub fn werklijst(conn: &Connection, max: usize) -> Result<Vec<WorkItem>, String> {
    match lees(conn, Verzoek::Werklijst { max })? { Antwoord::Werklijst(l) => Ok(l), a => Err(onverwacht(a)) }
}

pub fn herinneringen(conn: &Connection, agent_id: Option<&str>) -> Result<Vec<Memory>, String> {
    match lees(conn, Verzoek::Herinneringen { agent_id })? { Antwoord::Herinneringen(l) => Ok(l), a => Err(onverwacht(a)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        (dir, paths, crate::db::open_in_memory().unwrap())
    }

    fn noodstop_aan(paths: &Paths) {
        crate::store::set_emergency_stop(paths, true, "test").unwrap();
        assert!(emergency_active(paths));
    }

    fn voorbeeld() -> NewMemory {
        NewMemory {
            agent_id: None, kind: "voorkeur".into(), project: String::new(), title: "Retour".into(),
            content: "Mijn retourtermijn is 30 dagen".into(), source: "test".into(), checked_at: None,
        }
    }

    fn opdracht() -> NewWork {
        NewWork {
            agent_id: "marketing".into(), title: "Zomeractie plannen".into(), description: "Plan de zomeractie".into(),
            required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2,
        }
    }

    #[test]
    fn opdracht_en_stand_gaan_door_de_bank_naar_werk() {
        let (_d, paths, conn) = setup();
        let item = super::opdracht(&conn, &paths, &opdracht(), "assistent").unwrap();
        assert_eq!(item.agent_id, "marketing");
        assert_eq!(werk(&conn, item.id).unwrap().id, item.id);
        assert!(werklijst(&conn, 10).unwrap().iter().any(|w| w.id == item.id));
    }

    #[test]
    fn onthouden_en_voorstellen_komen_in_het_geheugen() {
        let (_d, paths, conn) = setup();
        herinnering(&conn, &paths, Verzoek::Onthoud { herinnering: &voorbeeld() }).unwrap();
        let voorstel = NewMemory { content: "Ik verstuur op werkdagen".into(), ..voorbeeld() };
        herinnering(&conn, &paths, Verzoek::StelHerinneringVoor { herinnering: &voorstel, door: "ARIA" }).unwrap();
        let lijst = herinneringen(&conn, None).unwrap();
        assert!(lijst.iter().any(|m| m.content == "Mijn retourtermijn is 30 dagen"));
        assert!(lijst.iter().any(|m| m.content == "Ik verstuur op werkdagen"));
        assert!(lees(&conn, Verzoek::Onthoud { herinnering: &voorbeeld() }).is_err(), "lezen mag nooit iets veranderen");
    }

    #[test]
    fn noodstop_houdt_elke_verandering_tegen_maar_lezen_mag() {
        let (_d, paths, conn) = setup();
        let bestaand = super::opdracht(&conn, &paths, &opdracht(), "assistent").unwrap();
        noodstop_aan(&paths);
        let n = voorbeeld();
        for v in [
            Verzoek::Opdracht { werk: &opdracht(), door: "assistent" },
            Verzoek::Onthoud { herinnering: &n },
            Verzoek::StelHerinneringVoor { herinnering: &n, door: "ARIA" },
        ] {
            assert!(v.verandert());
            assert_eq!(verzoek(&conn, &paths, v).unwrap_err(), NOODSTOP);
        }
        // Niets aangemaakt, en lezen werkt nog: ARIA kan uitleggen wat er stilstaat.
        assert_eq!(werklijst(&conn, 10).unwrap().len(), 1);
        assert_eq!(werk(&conn, bestaand.id).unwrap().id, bestaand.id);
        assert!(herinneringen(&conn, None).unwrap().iter().all(|m| m.content != n.content));
    }

    #[test]
    fn kennisvraag_gaat_naar_brain_met_dezelfde_regels() {
        let (_d, paths, conn) = setup();
        let demo = Settings { demo_mode: true, ..Settings::default() };
        let fout = tekst(&conn, &paths, Verzoek::Kennisvraag {
            settings: &demo, endpoints: &Endpoints::default(), agent_id: "ceo", vraag: "Wat is een percentage?",
        }).unwrap_err();
        assert!(fout.contains("demomodus"), "{fout}");
    }

    /// Fase 1 (docs/BRAIN-CORE.md): het loket loopt niet meer zelf de kluis in. ARIA maakt geen werk,
    /// planning of herinneringen aan en leest geen werk of geheugen buiten Brain Core om.
    #[test]
    fn aria_gaat_alleen_via_brain_core_de_kluis_in() {
        let bron = include_str!("assistent.rs");
        let loket = bron.split("#[cfg(test)]").next().unwrap();
        for verboden in [
            "werk::create", "werk::get(", "werk::list(", "planner::create(",
            "geheugen::add(", "geheugen::propose(", "geheugen::list(",
            "brain::answer(", "opdracht::answer_question(",
        ] {
            assert!(!loket.contains(verboden), "assistent.rs roept {verboden} rechtstreeks aan; dat moet via brain_core::verzoek");
        }
    }
}
