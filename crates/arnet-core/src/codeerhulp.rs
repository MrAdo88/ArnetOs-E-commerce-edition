//! AI-codeerhulp met één klik (Developer-takenlijst, B180): Aider, Continue, Cline, Roo Code en OpenHands.
//!
//! - **Alleen de gebruiker** start een installatie (knop met bevestiging in Dashboard → Jouw werkplek); er is
//!   geen agent-gereedschap voor. ARNET installeert niets op de achtergrond.
//! - **Vaste opdrachten**, geen shell: Aider via `pipx install aider-chat` of `uv tool install aider-chat`;
//!   Continue, Cline en Roo Code als extensie van VSCodium (`codium`, extensies van Open VSX) of VS Code (`code`).
//! - **OpenHands** draait in Docker en is een grote download: geen knop, alleen een link naar de officiële
//!   installatie (grote downloads vraagt ARNET altijd apart).
//! - **Eerlijk**: na het installeren wordt opnieuw gecontroleerd of het er echt is; "opdracht geslaagd" is niet
//!   genoeg. Ontbreekt iets dat nodig is (pipx/uv, VSCodium/VS Code), dan zegt de lijst dat vooraf.
//! - Sleutels voor de AI-diensten van deze hulpen stelt de gebruiker zelf in, in die hulp; ARNET geeft ze niet door.

use serde::Serialize;
use std::process::Stdio;
use std::time::{Duration, Instant};

const CHECK: Duration = Duration::from_secs(10);
const INSTALL: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Soort {
    /// Programma voor de terminal, via pipx of uv.
    Python { package: &'static str, program: &'static str },
    /// Extensie voor VSCodium/VS Code.
    Extensie { id: &'static str },
    /// Alleen handleiding (groot of met Docker).
    Handleiding { url: &'static str },
}

struct Hulp {
    id: &'static str,
    naam: &'static str,
    wat: &'static str,
    licentie: &'static str,
    soort: Soort,
}

const HULPEN: [Hulp; 5] = [
    Hulp { id: "aider", naam: "Aider", wat: "AI-pair-programmer in de terminal; werkt met git", licentie: "Apache-2.0", soort: Soort::Python { package: "aider-chat", program: "aider" } },
    Hulp { id: "continue", naam: "Continue", wat: "AI-assistent in de editor (chat, aanvullen, bewerken)", licentie: "Apache-2.0", soort: Soort::Extensie { id: "Continue.continue" } },
    Hulp { id: "cline", naam: "Cline", wat: "AI-agent in de editor die bestanden en terminal gebruikt (met jouw toestemming per stap)", licentie: "Apache-2.0", soort: Soort::Extensie { id: "saoudrizwan.claude-dev" } },
    Hulp { id: "roo-code", naam: "Roo Code", wat: "AI-agent in de editor met verschillende modi", licentie: "Apache-2.0", soort: Soort::Extensie { id: "RooVeterinaryInc.roo-cline" } },
    Hulp { id: "openhands", naam: "OpenHands", wat: "Zelfstandige AI-ontwikkelaar in Docker (grote download)", licentie: "MIT", soort: Soort::Handleiding { url: "https://docs.all-hands.dev/" } },
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    pub id: String,
    pub naam: String,
    pub wat: String,
    pub licentie: String,
    /// "terminal", "extensie" of "handleiding"
    pub soort: String,
    pub geinstalleerd: bool,
    /// Versie (terminal) of "aanwezig in <editor>".
    pub detail: String,
    /// Kan met één klik; anders staat in `nodig` wat ontbreekt.
    pub kan_installeren: bool,
    pub nodig: String,
    /// De vaste opdracht die de knop uitvoert (zichtbaar voor de gebruiker), of de link.
    pub opdracht: String,
}

/// Uitvoerder: (programma, argumenten, tijdslimiet) → (geslaagd, uitvoer). In tests nagebootst.
pub type Runner<'a> = &'a dyn Fn(&str, &[&str], Duration) -> Result<(bool, String), String>;

/// Echt uitvoeren, zonder shell, met tijdslimiet; uitvoer begrensd.
pub fn real_run(program: &str, args: &[&str], timeout: Duration) -> Result<(bool, String), String> {
    let mut child = crate::proces::stil(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{program} niet gevonden: {e}"))?;
    let (mut o, mut e) = (child.stdout.take(), child.stderr.take());
    let t_out = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(p) = o.as_mut() {
            let _ = std::io::Read::read_to_string(&mut std::io::Read::take(p, 1_000_000), &mut s);
        }
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(p) = e.as_mut() {
            let _ = std::io::Read::read_to_string(&mut std::io::Read::take(p, 1_000_000), &mut s);
        }
        s
    });
    let end = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let out = format!("{}{}", t_out.join().unwrap_or_default(), t_err.join().unwrap_or_default());
    match status {
        None => Err(format!("{program}: afgebroken na {} s (te lang)", timeout.as_secs())),
        Some(s) => Ok((s.success(), out)),
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) && matches!(name, "codium" | "code") { format!("{name}.cmd") } else { name.to_string() }
}

/// Welke editor is er (VSCodium eerst), en welke extensies heeft die?
fn editor(run: Runner) -> Option<(String, Vec<String>)> {
    ["codium", "code"].iter().find_map(|e| {
        let prog = exe(e);
        match run(&prog, &["--list-extensions"], CHECK) {
            Ok((true, out)) => Some((prog, out.lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect())),
            _ => None,
        }
    })
}

/// Welke installer voor Python-programma's is er (pipx eerst, dan uv)?
fn python_installer(run: Runner) -> Option<&'static str> {
    ["pipx", "uv"].into_iter().find(|p| matches!(run(p, &["--version"], CHECK), Ok((true, _))))
}

pub fn overzicht(run: Runner) -> Vec<Status> {
    let ed = editor(run);
    let py = python_installer(run);
    HULPEN
        .iter()
        .map(|h| {
            let base = |soort: &str| Status { id: h.id.into(), naam: h.naam.into(), wat: h.wat.into(), licentie: h.licentie.into(), soort: soort.into(), geinstalleerd: false, detail: String::new(), kan_installeren: false, nodig: String::new(), opdracht: String::new() };
            match h.soort {
                Soort::Python { package, program } => {
                    let mut s = base("terminal");
                    if let Ok((true, out)) = run(program, &["--version"], CHECK) {
                        s.geinstalleerd = true;
                        s.detail = crate::devtools::parse_version(&out).unwrap_or_else(|| "geïnstalleerd".into());
                    }
                    match py {
                        Some(p) => {
                            s.kan_installeren = !s.geinstalleerd;
                            s.opdracht = if p == "pipx" { format!("pipx install {package}") } else { format!("uv tool install {package}") };
                        }
                        None => s.nodig = "pipx of uv (installeer eerst één van beide)".into(),
                    }
                    s
                }
                Soort::Extensie { id } => {
                    let mut s = base("extensie");
                    match &ed {
                        Some((prog, list)) => {
                            s.geinstalleerd = list.contains(&id.to_lowercase());
                            if s.geinstalleerd {
                                s.detail = format!("aanwezig in {}", prog.trim_end_matches(".cmd"));
                            }
                            s.kan_installeren = !s.geinstalleerd;
                            s.opdracht = format!("{} --install-extension {id}", prog.trim_end_matches(".cmd"));
                        }
                        None => s.nodig = "VSCodium of VS Code".into(),
                    }
                    s
                }
                Soort::Handleiding { url } => {
                    let mut s = base("handleiding");
                    s.nodig = "Docker en een grote download; volg de officiële installatie".into();
                    s.opdracht = url.into();
                    s
                }
            }
        })
        .collect()
}

/// Eén hulp installeren met de vaste opdracht; daarna opnieuw controleren. Alleen op verzoek van de gebruiker.
pub fn installeren(run: Runner, id: &str) -> Result<String, String> {
    let h = HULPEN.iter().find(|h| h.id == id).ok_or("Onbekende codeerhulp")?;
    let before = overzicht(run).into_iter().find(|s| s.id == id).ok_or("Onbekende codeerhulp")?;
    if before.geinstalleerd {
        return Ok(format!("{} is al geïnstalleerd ({})", h.naam, before.detail));
    }
    if !before.kan_installeren {
        return Err(format!("{} kan niet met één klik: {}{}", h.naam, before.nodig, if before.soort == "handleiding" { format!(" ({})", before.opdracht) } else { String::new() }));
    }
    let parts: Vec<&str> = before.opdracht.split_whitespace().collect();
    let prog = if parts[0] == "codium" || parts[0] == "code" { exe(parts[0]) } else { parts[0].to_string() };
    let (ok, out) = run(&prog, &parts[1..], INSTALL)?;
    let tail: String = {
        let lines: Vec<&str> = out.lines().filter(|l| !l.trim().is_empty()).collect();
        lines[lines.len().saturating_sub(3)..].join(" / ")
    };
    let tail = if crate::geheugen::looks_secret(&tail) { "(uitvoer niet getoond)".to_string() } else { tail.chars().take(400).collect() };
    let after = overzicht(run).into_iter().find(|s| s.id == id).map(|s| s.geinstalleerd).unwrap_or(false);
    match (ok, after) {
        (_, true) => Ok(format!("{} geïnstalleerd en gecontroleerd ({})", h.naam, before.opdracht)),
        (true, false) => Err(format!("{}: de opdracht meldde geen fout, maar {} is daarna niet te vinden. Mogelijk moet je ARNET of je terminal opnieuw starten. Uitvoer: {tail}", h.naam, h.naam)),
        (false, false) => Err(format!("{} installeren mislukt ({}). Uitvoer: {tail}", h.naam, before.opdracht)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Nagebootst systeem: welke programma's bestaan, welke extensies er zijn, en wat installeren doet.
    struct Fake {
        programs: Vec<&'static str>,
        extensions: RefCell<Vec<String>>,
        aider: RefCell<bool>,
        calls: RefCell<Vec<String>>,
        install_works: bool,
    }

    impl Fake {
        fn run(&self, p: &str, a: &[&str], _t: Duration) -> Result<(bool, String), String> {
            self.calls.borrow_mut().push(format!("{p} {}", a.join(" ")));
            let base = p.trim_end_matches(".cmd");
            if base == "aider" {
                return if *self.aider.borrow() { Ok((true, "aider 0.86.1".into())) } else { Err("niet gevonden".into()) };
            }
            if !self.programs.contains(&base) {
                return Err("niet gevonden".into());
            }
            match (base, a) {
                ("codium" | "code", ["--list-extensions"]) => Ok((true, self.extensions.borrow().join("\n"))),
                ("codium" | "code", ["--install-extension", id]) => {
                    if self.install_works {
                        self.extensions.borrow_mut().push(id.to_string());
                    }
                    Ok((true, format!("Extension '{id}' was successfully installed.")))
                }
                ("pipx", ["install", "aider-chat"]) => {
                    *self.aider.borrow_mut() = self.install_works;
                    Ok((self.install_works, if self.install_works { "installed package aider-chat".into() } else { "error: no matching distribution".into() }))
                }
                (_, ["--version"]) => Ok((true, "1.0.0".into())),
                _ => Ok((false, String::new())),
            }
        }
    }

    fn fake(programs: Vec<&'static str>, works: bool) -> Fake {
        Fake { programs, extensions: RefCell::new(vec!["continue.continue".into()]), aider: RefCell::new(false), calls: RefCell::new(vec![]), install_works: works }
    }

    #[test]
    fn overzicht_eerlijk_over_wat_er_is_en_wat_nodig_is() {
        let f = fake(vec!["codium", "pipx"], true);
        let run = |p: &str, a: &[&str], t| f.run(p, a, t);
        let o = overzicht(&run);
        let by = |id: &str| o.iter().find(|s| s.id == id).unwrap().clone();
        assert!(by("continue").geinstalleerd && by("continue").detail == "aanwezig in codium");
        assert!(!by("cline").geinstalleerd && by("cline").kan_installeren && by("cline").opdracht == "codium --install-extension saoudrizwan.claude-dev");
        assert_eq!(by("aider").opdracht, "pipx install aider-chat");
        assert!(!by("openhands").kan_installeren && by("openhands").opdracht.starts_with("https://"));
        // Zonder editor en zonder pipx/uv: zeggen wat nodig is, geen knop
        let leeg = fake(vec![], true);
        let run = |p: &str, a: &[&str], t| leeg.run(p, a, t);
        let o = overzicht(&run);
        assert!(o.iter().filter(|s| s.soort == "extensie").all(|s| !s.kan_installeren && s.nodig == "VSCodium of VS Code"));
        assert!(o.iter().find(|s| s.id == "aider").unwrap().nodig.contains("pipx of uv"));
        // Met alleen VS Code en uv
        let vs = fake(vec!["code", "uv"], true);
        let run = |p: &str, a: &[&str], t| vs.run(p, a, t);
        let o = overzicht(&run);
        assert_eq!(o.iter().find(|s| s.id == "aider").unwrap().opdracht, "uv tool install aider-chat");
        assert!(o.iter().find(|s| s.id == "roo-code").unwrap().opdracht.starts_with("code --install-extension"));
    }

    #[test]
    fn installeren_met_vaste_opdracht_en_controle_achteraf() {
        let f = fake(vec!["codium", "pipx"], true);
        let run = |p: &str, a: &[&str], t| f.run(p, a, t);
        assert!(installeren(&run, "cline").unwrap().contains("geïnstalleerd en gecontroleerd"));
        assert!(f.calls.borrow().iter().any(|c| c.ends_with("--install-extension saoudrizwan.claude-dev")));
        assert!(installeren(&run, "cline").unwrap().contains("al geïnstalleerd"));
        assert!(installeren(&run, "aider").unwrap().contains("Aider geïnstalleerd"));
        assert!(installeren(&run, "openhands").unwrap_err().contains("kan niet met één klik"));
        assert!(installeren(&run, "rm -rf /").unwrap_err().contains("Onbekende"));
        // Opdracht "geslaagd" maar daarna niet te vinden: eerlijk geen succes
        let stil = fake(vec!["codium", "pipx"], false);
        let run = |p: &str, a: &[&str], t| stil.run(p, a, t);
        assert!(installeren(&run, "roo-code").unwrap_err().contains("daarna niet te vinden"));
        assert!(installeren(&run, "aider").unwrap_err().contains("installeren mislukt"));
    }

    /// Echt, alleen lezen (niet in CI): het overzicht van deze computer, zonder iets te installeren.
    /// Draaien met `cargo test --lib codeerhulp::tests::echt -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn echt_overzicht_zonder_installeren() {
        let o = overzicht(&real_run);
        for s in &o {
            println!("{:<10} geïnstalleerd={} kan={} nodig='{}' opdracht='{}' {}", s.id, s.geinstalleerd, s.kan_installeren, s.nodig, s.opdracht, s.detail);
        }
        assert_eq!(o.len(), 5);
    }
}
