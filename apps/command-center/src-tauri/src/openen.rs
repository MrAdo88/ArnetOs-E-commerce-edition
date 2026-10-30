//! Een bestand, map of webadres openen met het standaardprogramma van het besturingssysteem
//! (B52: Windows, macOS en Linux). Het gestarte programma wordt op de achtergrond opgeruimd.

use std::ffi::{OsStr, OsString};
use std::io;
use std::process::Command;

fn is_web(target: &OsStr) -> bool {
    let t = target.to_string_lossy().to_ascii_lowercase();
    t.starts_with("https://") || t.starts_with("http://") || t.starts_with("mailto:")
}

/// Programma en argumenten op Windows. Verkenner opent bestanden en mappen, maar een lang
/// webadres met `?` en `&` (zoals het inlogadres van Google) begrijpt hij niet: dan opent hij
/// de map Documenten. Webadressen gaan daarom via `url.dll` naar de standaardbrowser; het adres
/// gaat als één argument mee (geen `cmd /C start`, dat tekens als & zelf zou uitleggen).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn windows_command(target: &OsStr) -> (&'static str, Vec<OsString>) {
    if is_web(target) {
        ("rundll32", vec!["url.dll,FileProtocolHandler".into(), target.to_os_string()])
    } else {
        ("explorer", vec![target.to_os_string()])
    }
}

#[cfg(target_os = "windows")]
fn opener(target: &OsStr) -> Command {
    let (program, args) = windows_command(target);
    let mut c = Command::new(program);
    c.args(args);
    c
}

#[cfg(target_os = "macos")]
fn opener(target: &OsStr) -> Command {
    let mut c = Command::new("open");
    c.arg(target);
    c
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn opener(target: &OsStr) -> Command {
    let mut c = Command::new("xdg-open");
    c.arg(target);
    c
}

pub fn open(target: impl AsRef<OsStr>) -> io::Result<()> {
    let mut child = opener(target.as_ref()).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webadressen_gaan_op_windows_naar_de_browser_en_bestanden_naar_verkenner() {
        let google = "https://accounts.google.com/o/oauth2/v2/auth?client_id=1.apps.googleusercontent.com&redirect_uri=http%3A%2F%2F127.0.0.1%3A5000&scope=a%20b&state=x";
        let (p, a) = windows_command(OsStr::new(google));
        assert_eq!(p, "rundll32");
        assert_eq!(a, vec![OsString::from("url.dll,FileProtocolHandler"), OsString::from(google)]);
        assert_eq!(windows_command(OsStr::new("HTTP://x.nl")).0, "rundll32");
        assert_eq!(windows_command(OsStr::new("mailto:info@x.nl")).0, "rundll32");
        let pdf = r"C:\Users\Jan\Documents\ARNET\facturen\factuur-1.pdf";
        assert_eq!(windows_command(OsStr::new(pdf)), ("explorer", vec![OsString::from(pdf)]));
    }

    /// Echte test (workflow "Echt testen"): opent `ARNET_TEST_OPEN` met precies dezelfde code als
    /// de app. De workflow controleert daarna of het PDF-programma van het systeem echt draait.
    #[test]
    #[ignore]
    fn echt_openen_met_het_standaardprogramma() {
        let target = std::env::var_os("ARNET_TEST_OPEN").expect("ARNET_TEST_OPEN ontbreekt");
        open(&target).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}
