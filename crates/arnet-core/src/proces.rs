//! Achtergrondprogramma's starten zonder zwart venster op Windows (B155).
//!
//! Op Windows opent elk consoleprogramma (whisper, piper, ffmpeg, pdftotext, git, …) standaard een zwart
//! opdrachtvenster als ARNET het start. Met de vlag CREATE_NO_WINDOW gebeurt dat niet; de uitvoer komt
//! gewoon terug bij ARNET. Op macOS en Linux verandert er niets. Gebruik dit **alleen** voor programma's die
//! ARNET zelf op de achtergrond draait, nooit voor programma's die de gebruiker wil zien (die openen via
//! `desktop_apps`/`openen`).

use std::ffi::OsStr;
use std::process::Command;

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

#[cfg(test)]
mod tests {
    #[test]
    fn stil_start_en_geeft_uitvoer_terug() {
        // Zelfde gedrag als Command::new: het programma draait en de uitvoer komt terug.
        let (prog, args): (&str, &[&str]) = if cfg!(windows) { ("cmd", &["/C", "echo hallo"]) } else { ("sh", &["-c", "echo hallo"]) };
        let out = super::stil(prog).args(args).output().unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains("hallo"));
    }
}
