//! Achtergrondwerking (B91): eerlijk laten zien óf en hóe ARNET nu werk kan doen, en de keuzes
//! "doorwerken als het venster dicht is" en "starten bij inloggen" (beide standaard uit).
//!
//! Lokaal geldt altijd: er draait niets als de computer uit staat of slaapt. Er is geen
//! (betaalde) server nodig; een cloudrunner is hooguit een latere, optionele uitbreiding.

use crate::runtime::{is_alive, read_status};
use crate::store::{read_json, write_json, Paths};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Keuzes {
    /// Venster sluiten = ARNET blijft op de achtergrond (icoon bij de klok) en werkt door.
    pub doorwerken: bool,
    /// ARNET start (op de achtergrond) als je inlogt op de computer.
    pub starten_bij_inloggen: bool,
}

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.global_config_dir().join("achtergrond.json")
}

pub fn load(paths: &Paths) -> Keuzes {
    read_json(&file(paths)).unwrap_or_default()
}

pub fn save(paths: &Paths, k: &Keuzes) -> Result<(), String> {
    write_json(&file(paths), k)?;
    crate::store::append_log(
        paths,
        "gebruiker",
        "Achtergrond",
        &format!("doorwerken {}, starten bij inloggen {}", if k.doorwerken { "aan" } else { "uit" }, if k.starten_bij_inloggen { "aan" } else { "uit" }),
    )
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Status {
    /// "app" (in dit venster/proces), "dienst" (aparte achtergronddienst) of "geen".
    pub runtime: String,
    pub noodstop: bool,
    pub keuzes: Keuzes,
    /// Laatste periode zonder ARNET (UTC), als die er was.
    pub last_gap_from: Option<String>,
    pub last_gap_to: Option<String>,
    /// Uitleg in gewone taal: wanneer automatiseringen wel en niet draaien.
    pub uitleg: String,
}

/// De eerlijke stand. `this_pid`: het proces dat vraagt (de app), om "app" van "dienst" te onderscheiden.
pub fn status(paths: &Paths, this_pid: u32) -> Status {
    let keuzes = load(paths);
    let rt = read_status(paths);
    let runtime = match &rt {
        Some(s) if is_alive(s) && s.pid == this_pid => "app",
        Some(s) if is_alive(s) => "dienst",
        _ => "geen",
    };
    let noodstop = crate::store::emergency_active(paths);
    let uitleg = if noodstop {
        "De noodstop staat aan: er start niets, ook niet op de achtergrond.".to_string()
    } else {
        match (runtime, keuzes.doorwerken) {
            ("dienst", _) => "Een achtergronddienst werkt door, ook als dit venster dicht is. Niet als de computer uit staat of slaapt.".into(),
            ("app", true) => "ARNET werkt door zolang de app draait, ook met het venster dicht (icoon bij de klok). Niet als je de app afsluit, of als de computer uit staat of slaapt.".into(),
            ("app", false) => "ARNET werkt alleen zolang dit venster open is. Zet \"Doorwerken op de achtergrond\" aan om ook met het venster dicht door te werken.".into(),
            _ => "ARNET werkt nu niet: de agent-runtime draait niet. Geplande taken wachten tot ARNET weer draait en volgen dan het inhaalbeleid.".into(),
        }
    };
    Status {
        runtime: runtime.into(),
        noodstop,
        keuzes,
        last_gap_from: rt.as_ref().and_then(|s| s.last_gap_from.clone()),
        last_gap_to: rt.as_ref().and_then(|s| s.last_gap_to.clone()),
        uitleg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{write_status, RuntimeStatus};

    #[test]
    fn status_tells_app_service_none_and_emergency_apart() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        assert_eq!(status(&p, 1).runtime, "geen");
        assert!(status(&p, 1).uitleg.contains("werkt nu niet"));
        assert_eq!(load(&p), Keuzes::default(), "standaard alles uit");
        let me = RuntimeStatus { pid: 42, tick_seconds: 15, last_tick: crate::store::now(), last_gap_from: Some("2026-11-06T01:00:00Z".into()), last_gap_to: Some("2026-11-06T07:00:00Z".into()), ..Default::default() };
        write_status(&p, &me).unwrap();
        let s = status(&p, 42);
        assert_eq!((s.runtime.as_str(), s.last_gap_to.as_deref()), ("app", Some("2026-11-06T07:00:00Z")));
        assert!(s.uitleg.contains("alleen zolang dit venster open"));
        save(&p, &Keuzes { doorwerken: true, starten_bij_inloggen: false }).unwrap();
        assert!(status(&p, 42).uitleg.contains("venster dicht"));
        assert_eq!(status(&p, 7).runtime, "dienst");
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(status(&p, 42).uitleg.contains("noodstop"));
    }

    #[test]
    fn a_long_pause_between_heartbeats_is_a_gap() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-11-06T07:00:00Z").unwrap().with_timezone(&chrono::Utc);
        assert_eq!(crate::runtime::gap_since("2026-11-06T06:59:00Z", now, 15), None, "gewone ronde");
        assert_eq!(
            crate::runtime::gap_since("2026-11-06T01:00:00Z", now, 15),
            Some(("2026-11-06T01:00:00Z".into(), "2026-11-06T07:00:00Z".into())),
            "slaapstand of computer uit"
        );
    }
}
