//! B404: ARIA kan een opdracht in de terminal van de computer laten uitvoeren (PowerShell op Windows, `sh` op
//! macOS/Linux). Alleen na een klik van de gebruiker op "Uitvoeren" (de interface toont eerst de exacte opdracht);
//! bij de noodstop gebeurt niets, en elke opdracht staat met uitkomst in het actielogboek.
//!
//! De uitvoer (stdout + stderr, ingekort) gaat terug naar ARIA, zodat ze erop kan verder denken.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::store::Paths;

/// Langste opdracht die ARIA mag voorstellen (tekens).
pub const MAX_OPDRACHT: usize = 2000;
/// Zoveel tekens uitvoer gaan hooguit terug naar ARIA en de chat.
pub const MAX_UITVOER: usize = 8000;
/// Langer dan dit mag een opdracht niet lopen; daarna wordt hij gestopt.
pub const MAX_DUUR: Duration = Duration::from_secs(120);

/// De uitkomst van één opdracht.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Uitkomst {
    pub opdracht: String,
    /// `None` als de opdracht werd gestopt (te lang) of geen code teruggaf.
    pub code: Option<i32>,
    pub uitvoer: String,
    pub ingekort: bool,
    pub te_lang: bool,
    pub map: String,
}

impl Uitkomst {
    pub fn gelukt(&self) -> bool {
        self.code == Some(0) && !self.te_lang
    }

    /// Tekst voor de chat en voor ARIA's vervolgbeurt.
    pub fn tekst(&self) -> String {
        let kop = if self.te_lang {
            format!("Terminal: gestopt na {} seconden (duurde te lang).", MAX_DUUR.as_secs())
        } else {
            match self.code {
                Some(0) => "Terminal: klaar (code 0).".to_string(),
                Some(c) => format!("Terminal: mislukt (code {c})."),
                None => "Terminal: gestopt zonder code.".to_string(),
            }
        };
        let body = if self.uitvoer.trim().is_empty() { "(geen uitvoer)".to_string() } else { self.uitvoer.trim_end().to_string() };
        let mut t = format!("{kop}\nMap: {}\n> {}\n{body}", self.map, self.opdracht);
        if self.ingekort {
            t.push_str(&format!("\n… (ingekort tot {MAX_UITVOER} tekens)"));
        }
        t
    }
}

/// Controleert de opdrachttekst zelf (niet wat hij doet: daarvoor klikt de gebruiker).
pub fn controleer(opdracht: &str) -> Result<String, String> {
    let o = opdracht.trim();
    if o.is_empty() {
        return Err("Lege opdracht".into());
    }
    if o.chars().count() > MAX_OPDRACHT {
        return Err(format!("Opdracht is langer dan {MAX_OPDRACHT} tekens"));
    }
    if o.chars().any(|c| c == '\0') {
        return Err("Opdracht bevat een ongeldig teken".into());
    }
    Ok(o.to_string())
}

/// De map waarin de opdracht draait: de opgegeven map als die bestaat, anders de thuismap.
pub fn werkmap(gevraagd: Option<&str>) -> PathBuf {
    gevraagd
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(PathBuf::from)
        .filter(|m| m.is_dir())
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
}

fn shell(opdracht: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("powershell.exe");
        c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", opdracht]);
        // CREATE_NO_WINDOW: geen zwart venster dat even opflitst.
        c.creation_flags(0x0800_0000);
        c
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("sh");
        c.args(["-c", opdracht]);
        c
    }
}

fn inkorten(s: &str) -> (String, bool) {
    if s.chars().count() <= MAX_UITVOER {
        return (s.to_string(), false);
    }
    // Begin en eind bewaren: daar staan meestal de opdracht en de fout.
    let helft = MAX_UITVOER / 2;
    let chars: Vec<char> = s.chars().collect();
    let begin: String = chars[..helft].iter().collect();
    let eind: String = chars[chars.len() - helft..].iter().collect();
    (format!("{begin}\n…\n{eind}"), true)
}

/// Voert de opdracht uit in `map`, met een tijdslimiet. Controleert de noodstop niet: zie [`uitvoeren`].
pub fn draai(opdracht: &str, map: &Path, limiet: Duration) -> Result<Uitkomst, String> {
    let opdracht = controleer(opdracht)?;
    let mut kind = shell(&opdracht)
        .current_dir(map)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Terminal kon niet starten: {e}"))?;
    let lees = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = r.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out = lees(Box::new(kind.stdout.take().ok_or("geen uitvoer")?));
    let err = lees(Box::new(kind.stderr.take().ok_or("geen foutuitvoer")?));
    let start = Instant::now();
    let mut te_lang = false;
    let status = loop {
        if let Some(s) = kind.try_wait().map_err(|e| e.to_string())? {
            break Some(s);
        }
        if start.elapsed() > limiet {
            te_lang = true;
            let _ = kind.kill();
            let _ = kind.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut alles = out.join().unwrap_or_default();
    let fout = err.join().unwrap_or_default();
    if !fout.trim().is_empty() {
        if !alles.is_empty() && !alles.ends_with('\n') {
            alles.push('\n');
        }
        alles.push_str(&fout);
    }
    let (uitvoer, ingekort) = inkorten(&alles);
    Ok(Uitkomst { opdracht, code: status.and_then(|s| s.code()), uitvoer, ingekort, te_lang, map: map.display().to_string() })
}

/// De ingang voor de app: noodstop en ARIA-rechten (niveau "beheren") eerst, daarna uitvoeren en loggen.
/// Wordt alleen aangeroepen nadat de gebruiker op "Uitvoeren" klikte.
pub fn uitvoeren(paths: &Paths, settings: &crate::store::Settings, opdracht: &str, map: Option<&str>) -> Result<Uitkomst, String> {
    crate::aria_acties::check(paths, settings, "beheren")?;
    let dir = werkmap(map);
    let r = draai(opdracht, &dir, MAX_DUUR);
    let (uitkomst, detail) = match &r {
        Ok(u) => (if u.gelukt() { "gelukt" } else { "mislukt" }, format!("code {:?}{}", u.code, if u.te_lang { ", te lang" } else { "" })),
        Err(e) => ("mislukt", e.clone()),
    };
    let _ = crate::aria_acties::record(paths, "app", &format!("terminal: {}", opdracht.trim()), uitkomst, &detail);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controleer_weigert_leeg_en_te_lang() {
        assert!(controleer("   ").is_err());
        assert!(controleer(&"a".repeat(MAX_OPDRACHT + 1)).is_err());
        assert_eq!(controleer("  echo hoi  ").unwrap(), "echo hoi");
    }

    #[test]
    fn draait_een_opdracht_en_geeft_de_uitvoer_terug() {
        let d = tempfile::tempdir().unwrap();
        let u = draai("echo aria-hallo", d.path(), Duration::from_secs(30)).unwrap();
        assert!(u.gelukt(), "{u:?}");
        assert!(u.uitvoer.contains("aria-hallo"), "{u:?}");
        assert!(u.tekst().contains("klaar (code 0)"));
    }

    #[test]
    fn foutcode_en_foutuitvoer_komen_mee() {
        let d = tempfile::tempdir().unwrap();
        let cmd = if cfg!(windows) { "[Console]::Error.WriteLine('kapot'); exit 3" } else { "echo kapot 1>&2; exit 3" };
        let u = draai(cmd, d.path(), Duration::from_secs(30)).unwrap();
        assert_eq!(u.code, Some(3), "{u:?}");
        assert!(!u.gelukt());
        assert!(u.uitvoer.contains("kapot"), "{u:?}");
    }

    #[test]
    fn te_lange_opdracht_wordt_gestopt() {
        let d = tempfile::tempdir().unwrap();
        let cmd = if cfg!(windows) { "Start-Sleep -Seconds 20" } else { "sleep 20" };
        let u = draai(cmd, d.path(), Duration::from_secs(2)).unwrap();
        assert!(u.te_lang && !u.gelukt(), "{u:?}");
    }

    #[test]
    fn lange_uitvoer_wordt_ingekort_met_begin_en_eind() {
        let (t, ingekort) = inkorten(&format!("BEGIN{}EIND", "x".repeat(MAX_UITVOER * 2)));
        assert!(ingekort && t.starts_with("BEGIN") && t.ends_with("EIND"));
        assert!(t.chars().count() <= MAX_UITVOER + 3);
    }

    #[test]
    fn noodstop_houdt_alles_tegen() {
        let d = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: d.path().join("cfg"), data_dir: d.path().join("data") };
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        crate::store::set_emergency_stop(&paths, true, "test").unwrap();
        let mut s = crate::store::Settings::default();
        s.aria_beheren = true;
        let e = uitvoeren(&paths, &s, "echo mag-niet", None).unwrap_err();
        assert!(e.contains("noodstop"), "{e}");
    }
}
