//! Achtergrondprogramma's starten zonder zwart venster op Windows (B155).
//!
//! Op Windows opent elk consoleprogramma (whisper, piper, ffmpeg, pdftotext, git, …) standaard een zwart
//! opdrachtvenster als ARNET het start. Met de vlag CREATE_NO_WINDOW gebeurt dat niet; de uitvoer komt
//! gewoon terug bij ARNET. Op macOS en Linux verandert er niets. Gebruik dit **alleen** voor programma's die
//! ARNET zelf op de achtergrond draait, nooit voor programma's die de gebruiker wil zien (die openen via
//! `desktop_apps`/`openen`).

use std::ffi::OsStr;
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Zoals `Command::new`, maar zonder zichtbaar venster op Windows.
pub fn stil(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// B238 (Harness 2.0): een achtergrondprogramma draaien met een harde tijdgrens. De uitvoer wordt in aparte
/// threads gelezen (een volle pijp kan het programma dus niet laten vastlopen); duurt het langer dan
/// `timeout`, dan wordt het gestopt en komt er een duidelijke fout terug in plaats van eindeloos wachten.
pub fn output_binnen(cmd: &mut Command, timeout: Duration) -> Result<Output, String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let lees = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut buf);
            }
            buf
        })
    };
    let out = lees(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = lees(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let end = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(25)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("duurde langer dan {} seconden en is gestopt", timeout.as_secs()));
            }
            Err(e) => return Err(e.to_string()),
        }
    };
    Ok(Output { status, stdout: out.join().unwrap_or_default(), stderr: err.join().unwrap_or_default() })
}

#[cfg(test)]
mod tests {
    #[test]
    fn b238_tijdgrens_stopt_een_hangend_programma_en_laat_gewone_uitvoer_door() {
        use std::time::{Duration, Instant};
        let (prog, args): (&str, &[&str]) = if cfg!(windows) { ("cmd", &["/C", "echo hallo"]) } else { ("sh", &["-c", "echo hallo; echo fout 1>&2"]) };
        let out = super::output_binnen(super::stil(prog).args(args), Duration::from_secs(10)).unwrap();
        assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("hallo"));
        // Veel uitvoer (meer dan een pijp aankan) loopt niet vast
        if !cfg!(windows) {
            let big = super::output_binnen(super::stil("sh").args(["-c", "head -c 300000 /dev/zero | tr '\\0' 'x'"]), Duration::from_secs(10)).unwrap();
            assert_eq!(big.stdout.len(), 300_000);
        }
        let (prog, args): (&str, &[&str]) = if cfg!(windows) { ("ping", &["-n", "30", "127.0.0.1"]) } else { ("sleep", &["30"]) };
        let start = Instant::now();
        let e = super::output_binnen(super::stil(prog).args(args), Duration::from_millis(300)).unwrap_err();
        assert!(e.contains("langer dan") && start.elapsed() < Duration::from_secs(10), "{e}");
    }

    #[test]
    fn b238_git_van_agents_altijd_met_tijdgrens() {
        // Bewaking: in de code die git voor agents draait (buiten de tests) staat geen kale `.output()`
        // meer; alles gaat via `output_binnen` met een tijdgrens.
        for (naam, bron) in [("werkkopie.rs", include_str!("werkkopie.rs")), ("gitwerk.rs", include_str!("gitwerk.rs"))] {
            let code = bron.split("#[cfg(test)]").next().unwrap();
            assert!(!code.contains(".output()"), "{naam} start een programma zonder tijdgrens");
            assert!(code.contains("output_binnen"), "{naam}");
        }
    }

    #[test]
    fn stil_start_en_geeft_uitvoer_terug() {
        // Zelfde gedrag als Command::new: het programma draait en de uitvoer komt terug.
        let (prog, args): (&str, &[&str]) = if cfg!(windows) { ("cmd", &["/C", "echo hallo"]) } else { ("sh", &["-c", "echo hallo"]) };
        let out = super::stil(prog).args(args).output().unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains("hallo"));
    }
}
