//! B483: volledige toegang voor ARIA, tot ARNET afsluit.
//!
//! De founder keurt één keer goed (in de chat, met een getypte zin of de knop). Daarna mag ARIA elk
//! geïnstalleerd programma starten en bedienen en elk bestand openen, zonder elk programma apart toe te staan.
//!
//! - **Alleen in het geheugen**: de schakelaar staat nergens op schijf. Sluit ARNET af, dan is hij weg.
//! - **Noodstop wint**: met de noodstop aan telt volledige toegang niet (en `set_emergency_stop` zet hem uit).
//! - **Blijft dicht**: systeemmappen (Windows, Program Files, ProgramData), AppData en wachtwoord- en
//!   sleutelbestanden. Programma's die nooit bediend worden (terminals, ARNET zelf) blijven uitgesloten.
//! - **Vraagt toch een klik**: installers en scripts (.exe, .msi, .bat, .ps1, .py, …): een gedownload bestand kan
//!   schadelijk zijn. Versturen, betalen en verwijderen blijven via goedkeuring, zoals altijd.
//! - **Alleen de gebruiker**: de AI kan hem niet aanzetten; dat kan alleen een bericht van de gebruiker zelf
//!   (de app) of de knop. Elke wijziging komt in het actielogboek.

use std::path::{Path, PathBuf};
use crate::store::Paths;

// In de app één schakelaar voor het hele proces; in tests per thread (tests draaien naast elkaar).
#[cfg(not(test))]
static AAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(not(test))]
fn lees() -> bool {
    AAN.load(std::sync::atomic::Ordering::SeqCst)
}
#[cfg(not(test))]
fn schrijf(v: bool) {
    AAN.store(v, std::sync::atomic::Ordering::SeqCst)
}
#[cfg(test)]
thread_local!(static AAN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
#[cfg(test)]
fn lees() -> bool {
    AAN.with(|a| a.get())
}
#[cfg(test)]
fn schrijf(v: bool) {
    AAN.with(|a| a.set(v))
}

/// Staat volledige toegang aan (en is de noodstop uit)?
pub fn actief(paths: &Paths) -> bool {
    lees() && !crate::store::emergency_active(paths)
}

/// Alleen de schakelaar zelf, zonder noodstop (voor plekken zonder `Paths`; de kluisdeur controleert de noodstop al).
pub fn aan() -> bool {
    lees()
}

/// De noodstop zet volledige toegang meteen uit (zonder logregel: de noodstop logt zelf).
pub fn noodstop() {
    schrijf(false)
}

/// Aan- of uitzetten. `bron` komt in het logboek ("chat: getypt", "chat: knop", "noodstop").
pub fn zet(paths: &Paths, aan: bool, bron: &str) -> Result<bool, String> {
    if aan && crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan. Zet die eerst uit; daarna kun je volledige toegang geven.".into());
    }
    schrijf(aan);
    let titel = if aan { "Volledige toegang aan (tot ARNET afsluit)" } else { "Volledige toegang uit" };
    let _ = crate::store::append_log(paths, "ARIA", titel, bron);
    Ok(aan)
}

/// Mag bediening met muis en toetsenbord? De schakelaar bij Computertoegang, of volledige toegang.
pub fn bedienen_mag(settings: &crate::store::Settings) -> bool {
    settings.computer_control || aan()
}

/// Mag ARIA dit programma starten en bedienen? De eigen lijst, of volledige toegang.
pub fn app_mag(allowed: &[String], app_id: &str) -> bool {
    allowed.iter().any(|a| a == app_id) || aan()
}

/// Soorten bestanden die ook met volledige toegang eerst een klik vragen: installers en scripts, en (B488) alles wat
/// een ander programma of script kan starten: snelkoppelingen (een `.lnk` kan naar PowerShell wijzen), Office-bestanden
/// met macro's, schijfkopieën en instellingenbestanden.
const VRAAG_EERST: &[&str] = &[
    "lnk", "url", "pif", "scf", "desktop", "webloc", "appref-ms", "application", "gadget", "inf", "ins", "isp", "chm", "hlp", "settingcontent-ms",
    "library-ms", "search-ms", "msp", "mst", "msu", "msixbundle", "appxbundle", "appinstaller", "ps1xml", "ps2", "psc1", "psd1", "wsc", "sct", "shb", "shs", "vb", "pyz",
    "pyzw", "pyc", "rb", "pl", "php", "lua", "ahk", "au3", "jnlp", "docm", "dotm", "xlsm", "xltm", "xlam", "xll", "pptm", "potm", "ppsm", "ppam", "sldm", "mde", "ade", "accde",
    "iso", "img", "vhd", "vhdx", "dmg", "pkg", "bash", "zsh", "fish", "csh", "dll", "sys", "ocx", "rdp", "theme", "themepack", "diagcab",
    "exe", "msi", "msix", "appx", "bat", "cmd", "com", "scr", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "py", "pyw", "jar",
    "sh", "reg", "cpl", "msc", "app", "appimage", "deb", "rpm", "run", "command",
];

/// Namen van bestanden met wachtwoorden of sleutels: nooit.
const GEHEIM: &[&str] = &[
    "id_rsa", "id_ed25519", "id_ecdsa", "id_dsa", ".env", "credentials", "credentials.json", "login data", "cookies", "key4.db", "logins.json",
    "wallet.dat", "secrets.json",
];
const GEHEIM_EXT: &[&str] = &["kdbx", "kdb", "pem", "pfx", "p12", "key", "ppk", "gpg", "asc"];

#[derive(Debug, PartialEq, Eq)]
pub enum Bestand {
    /// Mag open.
    Open(PathBuf),
    /// Een installer of script: pas na een klik van de gebruiker.
    Bevestigen(PathBuf),
}

/// Systeemmappen die dicht blijven (ook met volledige toegang).
pub fn systeemmappen() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    for k in ["SystemRoot", "windir", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData", "APPDATA", "LOCALAPPDATA"] {
        if let Some(p) = std::env::var_os(k) {
            v.push(PathBuf::from(p));
        }
    }
    if let Some(home) = dirs_home() {
        for sub in ["AppData", ".ssh", ".gnupg", ".aws", ".azure", ".kube", ".docker", ".config", "Library"] {
            v.push(home.join(sub));
        }
    }
    for p in ["/etc", "/bin", "/sbin", "/usr", "/boot", "/sys", "/proc", "/System", "/private", "/var", "/root"] {
        v.push(PathBuf::from(p));
    }
    // Zowel zoals geschreven (bij het doorlopen van mappen) als opgelost (Windows: `\\?\C:\…`, bij het openen).
    let mut alle = Vec::new();
    for p in v {
        if let Ok(c) = p.canonicalize() {
            if c != p {
                alle.push(c);
            }
        }
        alle.push(p);
    }
    alle
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

/// Controleert een bestand onder volledige toegang. `dicht`: de mappen die dicht blijven (zie [`systeemmappen`]).
pub fn bestand_met(path: &str, dicht: &[PathBuf]) -> Result<Bestand, String> {
    let real = Path::new(path).canonicalize().map_err(|_| "Dit bestand bestaat niet (meer)".to_string())?;
    if !real.is_file() {
        return Err("Dit is geen bestand".into());
    }
    if dicht.iter().any(|d| real.starts_with(d)) {
        return Err("Dit bestand staat in een systeemmap of map met instellingen en wachtwoorden; die blijft ook met volledige toegang dicht".into());
    }
    let naam = real.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ext = real.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if GEHEIM.contains(&naam.as_str()) || naam.starts_with(".env.") || GEHEIM_EXT.contains(&ext.as_str()) {
        return Err("Dit is een bestand met wachtwoorden of sleutels; dat opent ARIA nooit".into());
    }
    if VRAAG_EERST.contains(&ext.as_str()) {
        return Ok(Bestand::Bevestigen(real));
    }
    Ok(Bestand::Open(real))
}

pub fn bestand(path: &str) -> Result<Bestand, String> {
    bestand_met(path, &systeemmappen())
}

/// Waar ARIA zoekt met volledige toegang: je hele gebruikersmap (zonder AppData en verborgen mappen) en de
/// hoofdmappen van andere schijven (D:\, E:\, …).
pub fn zoekmappen() -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    if let Some(home) = dirs_home().filter(|h| h.is_dir()) {
        v.push(("thuis".to_string(), home));
    }
    #[cfg(windows)]
    {
        let systeem = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()).to_uppercase();
        for l in b'D'..=b'Z' {
            let d = format!("{}:", l as char);
            if d == systeem {
                continue;
            }
            let p = PathBuf::from(format!("{d}\\"));
            if p.is_dir() {
                v.push((format!("schijf {}", l as char), p));
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bestanden_onder_volledige_toegang() {
        let d = tempfile::tempdir().unwrap();
        let open = d.path().join("open");
        let dicht = d.path().join("dicht");
        std::fs::create_dir_all(&open).unwrap();
        std::fs::create_dir_all(&dicht).unwrap();
        let w = |p: &Path, n: &str| {
            let f = p.join(n);
            std::fs::write(&f, "x").unwrap();
            f.to_string_lossy().to_string()
        };
        let dichte = vec![dicht.canonicalize().unwrap()];
        assert!(matches!(bestand_met(&w(&open, "verhaal.txt"), &dichte), Ok(Bestand::Open(_))));
        assert!(matches!(bestand_met(&w(&open, "onbekend.xyz"), &dichte), Ok(Bestand::Open(_))));
        // B488: een snelkoppeling of macrobestand kan een script starten: eerst een klik. (Meshy starten gaat via "open Meshy".)
        for n in ["Meshy.lnk", "Factuur.PDF.LNK", "site.url", "brief.docm", "schijf.iso", "stuur.inf"] {
            assert!(matches!(bestand_met(&w(&open, n), &dichte), Ok(Bestand::Bevestigen(_))), "{n}");
        }
        assert!(bestand_met(&w(&open, ".env.local"), &dichte).unwrap_err().contains("wachtwoorden"));
        assert!(matches!(bestand_met(&w(&open, "setup.exe"), &dichte), Ok(Bestand::Bevestigen(_))));
        assert!(matches!(bestand_met(&w(&open, "test_meshy.py"), &dichte), Ok(Bestand::Bevestigen(_))));
        assert!(bestand_met(&w(&open, "kluis.kdbx"), &dichte).unwrap_err().contains("wachtwoorden"));
        assert!(bestand_met(&w(&open, ".env"), &dichte).unwrap_err().contains("wachtwoorden"));
        assert!(bestand_met(&w(&dicht, "system.ini"), &dichte).unwrap_err().contains("systeemmap"));
        assert!(bestand_met(&open.join("weg.txt").to_string_lossy(), &dichte).is_err());
    }

    #[test]
    fn schakelaar_alleen_in_het_geheugen_en_noodstop_wint() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("config"), data_dir: d.path().join("data") };
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        zet(&p, true, "test").unwrap();
        assert!(actief(&p) && app_mag(&[], "win:wordpad"));
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(!aan(), "de noodstop zet volledige toegang uit");
        assert!(zet(&p, true, "test").is_err(), "met de noodstop aan kan hij niet aan");
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        assert!(!aan(), "na de noodstop blijft hij uit tot de gebruiker hem opnieuw geeft");
        assert!(app_mag(&["a".into()], "a") && !app_mag(&[], "b"));
    }
}
