//! Een bestand, map of webadres openen met het standaardprogramma van het besturingssysteem
//! (B52: Windows, macOS en Linux). Het gestarte programma wordt op de achtergrond opgeruimd.

use std::ffi::OsStr;
use std::io;
use std::process::Command;

#[cfg(target_os = "windows")]
fn opener() -> Command {
    // Verkenner opent zowel bestanden als webadressen; het adres gaat als één argument mee
    // (geen `cmd /C start`, dat tekens als & zelf zou uitleggen).
    Command::new("explorer")
}

#[cfg(target_os = "macos")]
fn opener() -> Command {
    Command::new("open")
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn opener() -> Command {
    Command::new("xdg-open")
}

pub fn open(target: impl AsRef<OsStr>) -> io::Result<()> {
    let mut child = opener().arg(target).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
