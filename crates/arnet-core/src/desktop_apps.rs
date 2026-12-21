//! ARIA Computer Control, fase A1 (B123): geïnstalleerde programma's starten, met toestemming per
//! programma, en daarna controleren of het echt draait.
//!
//! Veiligheid (bewust streng):
//! - **Alleen geïnstalleerde programma's** die het systeem zelf aanbiedt: Linux `.desktop`-bestanden
//!   (zoals in het menu), macOS `.app`-bundels in de programmamappen, Windows snelkoppelingen in het
//!   Startmenu. Nooit een pad, opdracht of argument uit de zin van de gebruiker of uit een AI.
//! - **Toestemming per programma**: ARIA start alleen wat in `aria_apps_allowed` staat. De eerste
//!   keer vraagt ARIA "Toestaan?"; dat kan alleen de gebruiker in ARNET.
//! - **Geen shell**: starten gaat met een vaste lijst argumenten (Linux: de Exec-regel van het
//!   systeem zonder shell; macOS: `open -a <bundel>`; Windows: `explorer.exe
//!   <snelkoppeling>`). Exec-regels met shell-tekens of `sh -c` worden geweigerd.
//! - **Eerlijk resultaat**: "gestart" alleen als er binnen de tijd een nieuw proces van dat programma
//!   draait; draaide het al, dan "draaide al"; zien we niets, dan "doorgegeven" (nooit "gelukt").
//! - Noodstop en de schakelaar "navigeren" gelden (`aria_acties::check`), alles in het logboek.

use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct InstalledApp {
    /// Vaste id: "linux:<desktop-id>", "mac:<pad>", "win:<pad>".
    pub id: String,
    pub name: String,
    /// Woorden waarmee ARIA hem herkent (kleine letters): de naam, en de naam zonder versienummer.
    pub aliases: Vec<String>,
    /// Soorten projectbestanden (extensies) die dit programma opent, bijv. ["blend"] (B124).
    pub project: Vec<String>,
}

const MAX_APPS: usize = 2_000;

fn clean_name(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(80).collect::<String>().trim().to_string()
}

/// "Blender 4.2" → ["blender 4.2", "blender"]; "Visual Studio Code" → ["visual studio code"].
pub fn aliases_for(name: &str) -> Vec<String> {
    let lower = name.to_lowercase();
    let mut out = vec![lower.clone()];
    let words: Vec<&str> = lower.split_whitespace().collect();
    let mut cut = words.clone();
    while cut.len() > 1 && cut.last().is_some_and(|w| w.chars().all(|c| c.is_ascii_digit() || c == '.' || c == 'x' || c == '-') || matches!(*w, "(64-bit)" | "(x64)" | "x64" | "64-bit" | "lts")) {
        cut.pop();
    }
    let short = cut.join(" ");
    if short != lower && !short.is_empty() {
        out.push(short);
    }
    out
}

// ---------------------------------------------------------------- Linux

#[derive(Debug, Clone, PartialEq)]
pub struct DesktopEntry {
    pub name: String,
    pub exec: String,
    pub hidden: bool,
}

/// De [Desktop Entry]-groep lezen (alleen wat we nodig hebben).
pub fn parse_desktop_entry(text: &str) -> Option<DesktopEntry> {
    let mut in_main = false;
    let (mut name, mut exec, mut hidden, mut is_app) = (None::<String>, None::<String>, false, false);
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k.trim() {
            "Name" => name = Some(clean_name(v)),
            "Exec" => exec = Some(v.trim().to_string()),
            "NoDisplay" | "Hidden" if v.trim().eq_ignore_ascii_case("true") => hidden = true,
            "Type" => is_app = v.trim() == "Application",
            _ => {}
        }
    }
    let (name, exec) = (name?, exec?);
    (is_app && !name.is_empty()).then_some(DesktopEntry { name, exec, hidden })
}

/// Een Exec-regel omzetten in programma + argumenten, zonder shell. Veldcodes (%f, %U, …) vallen
/// weg (ARIA geeft geen bestanden mee via deze weg). Weigert alles wat een shell nodig zou hebben.
pub fn exec_argv(exec: &str) -> Result<Vec<String>, String> {
    exec_argv_with(exec, None)
}

/// Zoals `exec_argv`, maar met een bestand op de plek van %f/%F/%u/%U (of achteraan als die er niet
/// zijn). Het bestand is één argument; er komt nooit een shell aan te pas.
pub fn exec_argv_with(exec: &str, file: Option<&str>) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has = false;
    let mut chars = exec.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                has = true;
            }
            '\\' if in_quotes => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            ' ' | '\t' if !in_quotes => {
                if has || !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => cur.push(c),
        }
    }
    if in_quotes {
        return Err("Exec-regel met open aanhalingsteken".into());
    }
    if has || !cur.is_empty() {
        args.push(cur);
    }
    // Alleen de bekende veldcodes van de specificatie vallen weg; een onbekende code = weigeren.
    const CODES: [&str; 13] = ["%f", "%F", "%u", "%U", "%i", "%c", "%k", "%d", "%D", "%n", "%N", "%v", "%m"];
    const FILE_CODES: [&str; 4] = ["%f", "%F", "%u", "%U"];
    let mut placed = false;
    let mut args: Vec<String> = args
        .into_iter()
        .filter_map(|a| {
            if FILE_CODES.contains(&a.as_str()) {
                if let Some(f) = file.filter(|_| !placed) {
                    placed = true;
                    return Some(format!("\u{0}FILE\u{0}{f}"));
                }
                return None;
            }
            (!CODES.contains(&a.as_str())).then_some(a)
        })
        .collect();
    if let (Some(f), false) = (file, placed) {
        args.push(format!("\u{0}FILE\u{0}{f}"));
    }
    if args.is_empty() {
        return Err("Lege Exec-regel".into());
    }
    let shell_chars = ['|', '&', ';', '<', '>', '`', '$', '(', ')'];
    let first = Path::new(&args[0]).file_name().and_then(|f| f.to_str()).unwrap_or("");
    let is_file = |a: &String| a.starts_with("\u{0}FILE\u{0}");
    if args.iter().filter(|a| !is_file(a)).any(|a| a.contains(shell_chars)) || matches!(first, "sh" | "bash" | "zsh" | "dash" | "fish") {
        return Err("Dit programma start via een shell; dat doet ARIA niet".into());
    }
    if args.iter().filter(|a| !is_file(a)).any(|a| a.replace("%%", "").contains('%')) {
        return Err("Onbekende veldcode in de Exec-regel".into());
    }
    Ok(args.into_iter().map(|a| if let Some(f) = a.strip_prefix("\u{0}FILE\u{0}") { f.to_string() } else { a.replace("%%", "%") }).collect())
}

#[cfg(test)]
thread_local! {
    /// Tests van andere modules (bijv. de takenmotor) kunnen hier eigen nep-programma's laten vinden.
    pub(crate) static TEST_DIRS: std::cell::RefCell<Option<Vec<PathBuf>>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn linux_dirs() -> Vec<PathBuf> {
    #[cfg(test)]
    if let Some(d) = TEST_DIRS.with(|t| t.borrow().clone()) {
        return d;
    }
    let mut v: Vec<PathBuf> = ["/usr/share/applications", "/usr/local/share/applications", "/var/lib/flatpak/exports/share/applications", "/var/lib/snapd/desktop/applications"].iter().map(PathBuf::from).collect();
    if let Some(h) = dirs::home_dir() {
        v.push(h.join(".local/share/applications"));
        v.push(h.join(".local/share/flatpak/exports/share/applications"));
    }
    v
}

pub fn scan_linux(dirs: &[PathBuf]) -> Vec<(InstalledApp, DesktopEntry)> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    // Gebruikersmap gaat voor (zoals het menu): later gevonden id's met dezelfde naam overslaan.
    for d in dirs.iter().rev() {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        for e in rd.flatten().take(MAX_APPS) {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("desktop") {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            if !seen.insert(stem.clone()) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            let Some(entry) = parse_desktop_entry(&text) else { continue };
            if entry.hidden {
                continue;
            }
            out.push((InstalledApp { id: format!("linux:{stem}"), aliases: aliases_for(&entry.name), name: entry.name.clone(), project: vec![] }, entry));
        }
    }
    out
}

// ---------------------------------------------------------------- macOS

fn mac_dirs() -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from("/Applications"), PathBuf::from("/Applications/Utilities"), PathBuf::from("/System/Applications"), PathBuf::from("/System/Applications/Utilities")];
    if let Some(h) = dirs::home_dir() {
        v.push(h.join("Applications"));
    }
    v
}

pub fn scan_mac(dirs: &[PathBuf]) -> Vec<InstalledApp> {
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        for e in rd.flatten().take(MAX_APPS) {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("app") || !p.is_dir() {
                continue;
            }
            let Some(name) = p.file_stem().and_then(|s| s.to_str()).map(clean_name) else { continue };
            out.push(InstalledApp { id: format!("mac:{}", p.display()), aliases: aliases_for(&name), name, project: vec![] });
        }
    }
    out
}

// ---------------------------------------------------------------- Windows

fn windows_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    for var in ["ProgramData", "APPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            v.push(PathBuf::from(base).join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
        }
    }
    v
}

/// B572: ook losse snelkoppelingen op het bureaublad (alleen bovenste laag, nooit in submappen).
/// Veel stille winget-installaties (zoals SumatraPDF) zetten daar hun snelkoppeling in plaats van in het Startmenu.
fn windows_desktop_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    for var in ["PUBLIC", "USERPROFILE"] {
        if let Some(base) = std::env::var_os(var) {
            v.push(PathBuf::from(base).join("Desktop"));
        }
    }
    v
}

fn scan_windows_depth(dirs: &[PathBuf], max_depth: usize, out: &mut Vec<InstalledApp>) {
    fn walk(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<InstalledApp>) {
        if depth > max_depth || out.len() >= MAX_APPS {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if depth < max_depth {
                    walk(&p, depth + 1, max_depth, out);
                }
            } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                let Some(name) = p.file_stem().and_then(|s| s.to_str()).map(clean_name) else { continue };
                let lower = name.to_lowercase();
                // Verwijderprogramma's en handleidingen zijn geen programma's om te starten.
                if ["uninstall", "verwijder", "deinstall", "readme", "help", "documentation"].iter().any(|w| lower.contains(w)) {
                    continue;
                }
                out.push(InstalledApp { id: format!("win:{}", p.display()), aliases: aliases_for(&name), name, project: vec![] });
            }
        }
    }
    for d in dirs {
        walk(d, 0, max_depth, out);
    }
}

pub fn scan_windows(dirs: &[PathBuf]) -> Vec<InstalledApp> {
    let mut out = Vec::new();
    scan_windows_depth(dirs, 3, &mut out);
    out
}

/// B572: Startmenu eerst (tot 3 diep), daarna losse snelkoppelingen op het bureaublad (alleen diepte 0).
/// Door stabiel sorteren + `dedup_by` wint het Startmenu altijd bij dubbele namen.
pub fn scan_windows_with_desktop(start_menu: &[PathBuf], desktop: &[PathBuf]) -> Vec<InstalledApp> {
    let mut out = Vec::new();
    scan_windows_depth(start_menu, 3, &mut out);
    scan_windows_depth(desktop, 0, &mut out);
    out
}

// ---------------------------------------------------------------- overzicht en starten

/// Alle geïnstalleerde programma's op deze computer (gesorteerd op naam, zonder dubbele namen).
pub fn installed() -> Vec<InstalledApp> {
    let mut list = if cfg!(target_os = "windows") {
        scan_windows_with_desktop(&windows_dirs(), &windows_desktop_dirs())
    } else if cfg!(target_os = "macos") {
        scan_mac(&mac_dirs())
    } else {
        scan_linux(&linux_dirs()).into_iter().map(|(a, _)| a).collect()
    };
    for a in &mut list {
        a.project = project_kinds(a);
    }
    list.sort_by_key(|a| a.name.to_lowercase());
    list.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    list
}

/// Een programma uit de lijst halen op id (nooit een pad dat niet uit de scan komt).
pub fn find(id: &str) -> Option<InstalledApp> {
    installed().into_iter().find(|a| a.id == id)
}

/// Het woord waaraan we het draaiende proces herkennen (kleine letters).
fn process_hint(app: &InstalledApp, dirs: &[PathBuf]) -> Vec<String> {
    let entry = if app.id.starts_with("linux:") { scan_linux(dirs).into_iter().find(|(a, _)| a.id == app.id).map(|(_, e)| e) } else { None };
    process_hint_with(app, entry.as_ref())
}

/// Zoals `process_hint`, met het al gelezen desktopbestand (één keer scannen voor een hele lijst).
fn process_hint_with(app: &InstalledApp, entry: Option<&DesktopEntry>) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(stem) = app.id.strip_prefix("linux:") {
        if let Some(e) = entry {
            if let Ok(argv) = exec_argv(&e.exec) {
                // "env FOO=1 blender" of "flatpak run org.x.Y": het echte programma zoeken.
                let prog = argv.iter().find(|a| !a.contains('=') && *a != "env").cloned().unwrap_or_default();
                if let Some(n) = Path::new(&prog).file_name().and_then(|f| f.to_str()) {
                    v.push(n.to_lowercase());
                }
            }
        }
        v.push(stem.rsplit('.').next().unwrap_or(stem).to_lowercase());
    }
    if let Some(p) = app.id.strip_prefix("mac:") {
        // Het programma in Contents/MacOS (meestal één bestand met de naam van de app).
        if let Ok(rd) = std::fs::read_dir(Path::new(p).join("Contents/MacOS")) {
            for e in rd.flatten() {
                if let Some(n) = e.file_name().to_str() {
                    v.push(n.to_lowercase());
                }
            }
        }
    }
    if let Some(first) = app.aliases.last().and_then(|a| a.split_whitespace().next()) {
        v.push(first.to_string());
    }
    v.retain(|h| h.len() >= 3);
    v.dedup();
    v
}

/// Linux: staat het proces op "Z" (beëindigd, wacht op opruimen)?
fn is_zombie(proc_dir: &Path) -> bool {
    std::fs::read_to_string(proc_dir.join("stat")).ok().and_then(|s| s.rsplit_once(')').map(|(_, r)| r.trim_start().starts_with('Z'))).unwrap_or(false)
}

/// Namen van draaiende processen (kleine letters, alleen de programmanaam).
pub fn running_processes() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if cfg!(target_os = "linux") {
        if let Ok(rd) = std::fs::read_dir("/proc") {
            for e in rd.flatten() {
                if !e.file_name().to_str().is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) {
                    continue;
                }
                // Een beëindigd proces dat nog niet is opgeruimd (zombie) draait niet meer.
                if is_zombie(&e.path()) {
                    continue;
                }
                if let Ok(c) = std::fs::read_to_string(e.path().join("comm")) {
                    out.insert(c.trim().to_lowercase());
                }
                if let Ok(cmd) = std::fs::read(e.path().join("cmdline")) {
                    if let Some(first) = cmd.split(|b| *b == 0).next() {
                        if let Some(n) = Path::new(&String::from_utf8_lossy(first).to_string()).file_name().and_then(|f| f.to_str()) {
                            out.insert(n.to_lowercase());
                        }
                    }
                }
            }
        }
    } else {
        let (prog, args): (&str, &[&str]) = if cfg!(target_os = "windows") { ("tasklist", &["/FO", "CSV", "/NH"]) } else { ("ps", &["-axo", "comm="]) };
        if let Ok(o) = Command::new(prog).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output() {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let first = line.split("\",\"").next().unwrap_or(line).trim_matches('"').trim();
                if let Some(n) = Path::new(first).file_name().and_then(|f| f.to_str()) {
                    let n = n.to_lowercase();
                    out.insert(n.trim_end_matches(".exe").to_string());
                    out.insert(n);
                }
            }
        }
    }
    out
}

/// Draait een proces dat bij deze hints past? (Linux kort `comm` af op 15 tekens.)
pub fn matches(hints: &[String], procs: &BTreeSet<String>) -> bool {
    procs.iter().any(|p| hints.iter().any(|h| p == h || p.trim_end_matches(".exe") == h || (h.len() > 15 && p.len() == 15 && h.starts_with(p.as_str())) || (h.len() >= 4 && p.starts_with(h.as_str()) && p.len() <= h.len() + 6)))
}

/// Programma + argumenten om te starten (vast, zonder shell).
fn launch_command(app: &InstalledApp, dirs: &[PathBuf], file: Option<&Path>) -> Result<(String, Vec<String>), String> {
    let file_s = file.map(|f| f.to_string_lossy().to_string());
    if app.id.starts_with("linux:") {
        // De Exec-regel van het systeem, zonder shell (zie exec_argv).
        let (_, e) = scan_linux(dirs).into_iter().find(|(a, _)| a.id == app.id).ok_or("Programma niet (meer) gevonden")?;
        let argv = exec_argv_with(&e.exec, file_s.as_deref())?;
        return Ok((argv[0].clone(), argv[1..].to_vec()));
    }
    if let Some(p) = app.id.strip_prefix("mac:") {
        let mut args = vec!["-a".to_string(), p.to_string()];
        args.extend(file_s);
        return Ok(("open".into(), args));
    }
    if let Some(p) = app.id.strip_prefix("win:") {
        let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\Windows"));
        // Windows: een snelkoppeling krijgt geen bestand mee; dan opent het bestand met het
        // standaardprogramma (dat zeggen we er eerlijk bij).
        return Ok((windir.join("explorer.exe").to_string_lossy().to_string(), vec![file_s.unwrap_or_else(|| p.to_string())]));
    }
    Err("Onbekend soort programma".into())
}

/// Welke bestanden een bekend programma als "project" opent (B124): "open Blender en laad mijn laatste
/// avatar-project" zoekt dan .blend-bestanden. Onbekende programma's: geen standaardsoort.
pub fn project_kinds(app: &InstalledApp) -> Vec<String> {
    let n = app.name.to_lowercase();
    let kinds: &[&str] = if n.contains("blender") {
        &["blend"]
    } else if n.contains("gimp") {
        &["xcf"]
    } else if n.contains("inkscape") {
        &["svg"]
    } else if n.contains("krita") {
        &["kra"]
    } else if n.contains("photoshop") {
        &["psd"]
    } else {
        &[]
    };
    kinds.iter().map(|k| k.to_string()).collect()
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LaunchResult {
    /// "gestart" (gezien), "draaide_al", "doorgegeven" (niet te zien) of "toestemming" (eerst toestaan).
    pub status: String,
    pub name: String,
    pub message: String,
}

/// Starten en controleren. `allowed`: de lijst die de gebruiker zelf heeft goedgekeurd.
pub fn launch(app: &InstalledApp, allowed: &[String], timeout: Duration) -> Result<LaunchResult, String> {
    launch_with(app, allowed, timeout, &linux_dirs())
}

/// Zoals `launch`, met de mappen waarin Linux-programma's staan (voor tests).
pub fn launch_with(app: &InstalledApp, allowed: &[String], timeout: Duration, dirs: &[PathBuf]) -> Result<LaunchResult, String> {
    launch_file_with(app, allowed, timeout, dirs, None)
}

/// Een bestand openen in een toegestaan programma (B124). Het bestand moet al gecontroleerd zijn
/// (`aria_acties::openable`: in een bekende map, geen programma of script).
pub fn open_file(app: &InstalledApp, allowed: &[String], file: &Path, timeout: Duration) -> Result<LaunchResult, String> {
    launch_file_with(app, allowed, timeout, &linux_dirs(), Some(file))
}

pub fn launch_file_with(app: &InstalledApp, allowed: &[String], timeout: Duration, dirs: &[PathBuf], file: Option<&Path>) -> Result<LaunchResult, String> {
    launch_met(app, allowed, timeout, dirs, file, None)
}

/// B550: een webadres rechtstreeks in deze browser openen (Windows: het programma achter de snelkoppeling,
/// `exe`, krijgt het adres mee). Zo opent het adres in de browser die op de lijst staat, en niet in de
/// standaardbrowser van Windows (die er misschien niet op staat). Geen shell: het adres is één argument.
pub fn launch_url_with(app: &InstalledApp, allowed: &[String], timeout: Duration, dirs: &[PathBuf], exe: &Path, url: &str) -> Result<LaunchResult, String> {
    if !browser_exe(exe) {
        return Err(format!("{} wijst niet naar een browserprogramma", app.name));
    }
    launch_met(app, allowed, timeout, dirs, None, Some((exe.to_string_lossy().to_string(), vec![url.to_string()])))
}

/// B550: kan dit programma een browser zijn die een adres als argument krijgt? Alleen een bestaand .exe, en
/// nooit een programma dat opdrachten of scripts uitvoert.
pub fn browser_exe(exe: &Path) -> bool {
    let naam = exe.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    const NOOIT: [&str; 10] = ["explorer.exe", "cmd.exe", "powershell.exe", "pwsh.exe", "wscript.exe", "cscript.exe", "rundll32.exe", "mshta.exe", "conhost.exe", "wt.exe"];
    exe.is_absolute() && naam.ends_with(".exe") && !NOOIT.contains(&naam.as_str()) && exe.is_file()
}

/// B550: het programma achter een Windows-snelkoppeling (`win:` id), als dat een bestaand .exe is.
pub fn snelkoppeling_doel(app: &InstalledApp) -> Option<PathBuf> {
    let lnk = app.id.strip_prefix("win:")?;
    if !cfg!(windows) || !lnk.to_lowercase().ends_with(".lnk") {
        return None;
    }
    // Het pad gaat via een omgevingsvariabele mee: geen aanhalingstekens of tekens die PowerShell zou lezen.
    let mut child = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", "(New-Object -ComObject WScript.Shell).CreateShortcut($env:ARNET_SNELKOPPELING).TargetPath"])
        .env("ARNET_SNELKOPPELING", lnk)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        use std::io::Read;
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        let _ = tx.send(s);
    });
    let tekst = match rx.recv_timeout(Duration::from_secs(8)) {
        Ok(t) => {
            let _ = child.wait();
            t
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
    };
    let doel = PathBuf::from(tekst.trim());
    browser_exe(&doel).then_some(doel)
}

fn launch_met(app: &InstalledApp, allowed: &[String], timeout: Duration, dirs: &[PathBuf], file: Option<&Path>, eigen: Option<(String, Vec<String>)>) -> Result<LaunchResult, String> {
    if !crate::volledige_toegang::app_mag(allowed, &app.id) || (crate::volledige_toegang::aan() && !allowed.iter().any(|a| a == &app.id) && nooit_bedienen(&app.name).is_some()) {
        return Ok(LaunchResult { status: "toestemming".into(), name: app.name.clone(), message: format!("{} staat nog niet op de lijst van programma's die ARIA mag starten. Klik op Toestaan als je dat wilt.", app.name) });
    }
    let mut hints = process_hint(app, dirs);
    if let Some(n) = eigen.as_ref().and_then(|(p, _)| Path::new(p).file_name().and_then(|n| n.to_str()).map(str::to_lowercase)) {
        hints.push(n);
    }
    let before = running_processes();
    let was_running = matches(&hints, &before);
    let rechtstreeks = eigen.is_some();
    let (prog, args) = match eigen {
        Some(c) => c,
        None => launch_command(app, dirs, file)?,
    };
    let mut child = Command::new(&prog).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("{} starten lukte niet: {e}", app.name))?;
    // Opruimen als het programma later stopt (anders blijft het als "zombie" in de proceslijst staan).
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    let what = file.and_then(|f| f.file_name()).map(|n| format!(" met {}", n.to_string_lossy())).unwrap_or_default();
    let what = if rechtstreeks { " met het adres".to_string() } else { what };
    let win_note = if file.is_some() && app.id.starts_with("win:") && !rechtstreeks { " (op Windows met het standaardprogramma voor dit soort bestand)" } else { "" };
    if was_running {
        return Ok(LaunchResult { status: "draaide_al".into(), name: app.name.clone(), message: format!("{} draaide al; ik heb hem{what} opnieuw aangeroepen{win_note}.", app.name) });
    }
    let start = Instant::now();
    while start.elapsed() < timeout {
        std::thread::sleep(Duration::from_millis(400));
        if matches(&hints, &running_processes()) {
            return Ok(LaunchResult { status: "gestart".into(), name: app.name.clone(), message: format!("{} is gestart{what}{win_note} (gecontroleerd: het programma draait).", app.name) });
        }
    }
    Ok(LaunchResult { status: "doorgegeven".into(), name: app.name.clone(), message: format!("{} is doorgegeven aan het systeem, maar ik zie hem (nog) niet draaien. Kijk even of hij opent.", app.name) })
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CloseResult {
    /// "gesloten" (gecontroleerd weg), "draait_nog" (bijv. vraagt om op te slaan), "draaide_niet" of "toestemming".
    pub status: String,
    pub name: String,
    pub message: String,
}

/// Proces-id's van dit programma (alleen processen van de huidige gebruiker, niet ARNET zelf). Linux/macOS.
fn matching_pids(hints: &[String]) -> Vec<u32> {
    let me = std::process::id();
    let mut out = Vec::new();
    if cfg!(target_os = "linux") {
        let uid = |pid: &str| std::fs::read_to_string(format!("/proc/{pid}/status")).ok().and_then(|s| s.lines().find(|l| l.starts_with("Uid:")).and_then(|l| l.split_whitespace().nth(1).map(str::to_string)));
        let my_uid = uid("self");
        let Ok(rd) = std::fs::read_dir("/proc") else { return out };
        for e in rd.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
            if pid == me || uid(&pid.to_string()) != my_uid || is_zombie(&e.path()) {
                continue;
            }
            let mut names = BTreeSet::new();
            if let Ok(c) = std::fs::read_to_string(e.path().join("comm")) {
                names.insert(c.trim().to_lowercase());
            }
            if let Ok(cmd) = std::fs::read(e.path().join("cmdline")) {
                if let Some(n) = cmd.split(|b| *b == 0).next().and_then(|f| Path::new(&String::from_utf8_lossy(f).to_string()).file_name().and_then(|x| x.to_str()).map(str::to_lowercase)) {
                    names.insert(n);
                }
            }
            if matches(hints, &names) {
                out.push(pid);
            }
        }
    } else if cfg!(windows) {
        if let Ok(o) = Command::new("tasklist").args(["/FO", "CSV", "/NH"]).stdin(Stdio::null()).stderr(Stdio::null()).output() {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let cols: Vec<&str> = line.split("\",\"").map(|c| c.trim_matches('"')).collect();
                let (Some(name), Some(pid)) = (cols.first(), cols.get(1).and_then(|p| p.parse::<u32>().ok())) else { continue };
                if pid != me && matches(hints, &BTreeSet::from([name.to_lowercase()])) {
                    out.push(pid);
                }
            }
        }
    } else if let Ok(o) = Command::new("ps").args(["-xo", "pid=,comm="]).stdin(Stdio::null()).stderr(Stdio::null()).output() {
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            let mut it = line.trim().splitn(2, ' ');
            let (Some(pid), Some(cmd)) = (it.next().and_then(|p| p.parse::<u32>().ok()), it.next()) else { continue };
            let name = Path::new(cmd.trim()).file_name().and_then(|f| f.to_str()).unwrap_or("").to_lowercase();
            if pid != me && matches(hints, &BTreeSet::from([name])) {
                out.push(pid);
            }
        }
    }
    out
}

/// Mag deze Windows-procesnaam als los argument naar taskkill (/IM)? taskkill draait zonder shell,
/// dus alleen letters, cijfers, spatie, punt, underscore, streepje en '+' (bijv. notepad++.exe).
/// Aanhalingstekens, schuine strepen, jokertekens en shell-tekens blijven geweigerd.
fn veilige_windows_exe(exe: &str) -> bool {
    exe.chars().all(|c| c.is_alphanumeric() || " ._-+".contains(c))
}

/// B573: nette sluitopdracht voor Windows via het hoofdvenster (`CloseMainWindow`, nooit geforceerd).
/// Alleen numerieke proces-id's (geen vrije tekst).
fn windows_close_main_window_cmd(pids: &[u32]) -> Option<String> {
    if pids.is_empty() {
        return None;
    }
    let lijst = pids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    Some(format!("Get-Process -Id {lijst} -ErrorAction SilentlyContinue | ForEach-Object {{ [void]$_.CloseMainWindow() }}"))
}

/// Een programma netjes laten afsluiten (fase A, v4) en controleren dat het echt weg is. Alleen
/// programma's die de gebruiker voor ARIA heeft toegestaan; de app vraagt vooraf om bevestiging
/// (niet-opgeslagen werk). Nooit geforceerd: Windows krijgt een gewone sluitopdracht (`taskkill`
/// zonder /F), macOS "quit" (het programma kan vragen om op te slaan), Linux het nette signaal TERM.
pub fn close(app: &InstalledApp, allowed: &[String], timeout: Duration) -> Result<CloseResult, String> {
    close_with(app, allowed, timeout, &linux_dirs())
}

pub fn close_with(app: &InstalledApp, allowed: &[String], timeout: Duration, dirs: &[PathBuf]) -> Result<CloseResult, String> {
    if !crate::volledige_toegang::app_mag(allowed, &app.id) || (crate::volledige_toegang::aan() && !allowed.iter().any(|a| a == &app.id) && nooit_bedienen(&app.name).is_some()) {
        return Ok(CloseResult { status: "toestemming".into(), name: app.name.clone(), message: format!("{} staat niet op de lijst van programma's die ARIA mag bedienen.", app.name) });
    }
    let hints = process_hint(app, dirs);
    if !matches(&hints, &running_processes()) {
        return Ok(CloseResult { status: "draaide_niet".into(), name: app.name.clone(), message: format!("{} draaide niet; er is niets gesloten.", app.name) });
    }
    if let Some(p) = app.id.strip_prefix("mac:") {
        let stem = Path::new(p).file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem.is_empty() || stem.chars().any(|c| c == '"' || c == '\\' || c.is_control()) {
            return Err("Deze programmanaam kan ARIA niet veilig doorgeven".into());
        }
        Command::new("osascript").args(["-e", &format!("quit app \"{stem}\"")]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map_err(|e| format!("Sluiten lukte niet: {e}"))?;
    } else if app.id.starts_with("win:") {
        for h in &hints {
            let exe = if h.ends_with(".exe") { h.clone() } else { format!("{h}.exe") };
            if veilige_windows_exe(&exe) {
                let _ = Command::new("taskkill").args(["/IM", &exe]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
            }
        }
    } else {
        for pid in matching_pids(&hints) {
            let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        }
    }
    let start = Instant::now();
    let mut win_venster_geprobeerd = false;
    while start.elapsed() < timeout {
        std::thread::sleep(Duration::from_millis(300));
        if !matches(&hints, &running_processes()) {
            return Ok(CloseResult { status: "gesloten".into(), name: app.name.clone(), message: format!("{} is gesloten (gecontroleerd: het programma draait niet meer).", app.name) });
        }
        // B573: sommige Windows-programma's (zoals SumatraPDF) reageren niet op `taskkill /IM` zonder /F,
        // maar sluiten wel direct en netjes op `CloseMainWindow()` (nog steeds zonder forceren).
        if cfg!(windows) && app.id.starts_with("win:") && !win_venster_geprobeerd && start.elapsed() >= Duration::from_millis(600) {
            win_venster_geprobeerd = true;
            let pids = matching_pids(&hints);
            if let Some(cmd) = windows_close_main_window_cmd(&pids) {
                let _ = crate::proces::stil("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &cmd])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }
    Ok(CloseResult { status: "draait_nog".into(), name: app.name.clone(), message: format!("{} draait nog. Misschien vraagt het of je wilt opslaan: kijk even in het programma.", app.name) })
}

/// Een opdracht met tijdslimiet (vaste programma's, geen shell); `None` als het programma er niet is of hangt.
fn run_capture(prog: &str, args: &[&str], timeout: Duration) -> Option<(bool, String)> {
    let mut child = Command::new(prog).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        use std::io::Read;
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        let _ = tx.send(s);
    });
    match rx.recv_timeout(timeout) {
        Ok(text) => Some((child.wait().map(|s| s.success()).unwrap_or(false), text)),
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FocusResult {
    /// "voorgrond" (gecontroleerd), "doorgegeven" (gevraagd, niet te controleren), "draaide_niet",
    /// "toestemming" of "niet_mogelijk" (bijv. Wayland zonder hulpmiddel).
    pub status: String,
    pub name: String,
    pub message: String,
}

fn parse_hex_or_dec(s: &str) -> Option<u64> {
    let s = s.trim();
    s.strip_prefix("0x").map_or_else(|| s.parse().ok(), |h| u64::from_str_radix(h, 16).ok())
}

/// Linux (X11): vensters van deze processen; (venster-id's, gebruikt hulpmiddel).
fn linux_windows(pids: &[u32]) -> (Vec<u64>, &'static str) {
    if which("xdotool") {
        let mut ids = Vec::new();
        for pid in pids {
            if let Some((_, text)) = run_capture("xdotool", &["search", "--onlyvisible", "--pid", &pid.to_string()], Duration::from_secs(3)) {
                ids.extend(text.lines().filter_map(parse_hex_or_dec));
            }
        }
        return (ids, "xdotool");
    }
    if which("wmctrl") {
        let ids = run_capture("wmctrl", &["-lp"], Duration::from_secs(3))
            .map(|(_, t)| t.lines().filter_map(|l| {
                let mut it = l.split_whitespace();
                let id = it.next().and_then(parse_hex_or_dec)?;
                let pid = it.nth(1).and_then(|p| p.parse::<u32>().ok())?;
                pids.contains(&pid).then_some(id)
            }).collect())
            .unwrap_or_default();
        return (ids, "wmctrl");
    }
    (Vec::new(), "")
}

/// Welk venster heeft nu de voorgrond (X11)? Via _NET_ACTIVE_WINDOW, anders de toetsenbordfocus.
fn linux_active() -> Option<u64> {
    if let Some((true, t)) = run_capture("xprop", &["-root", "_NET_ACTIVE_WINDOW"], Duration::from_secs(2)) {
        if let Some(id) = t.rsplit(' ').next().and_then(parse_hex_or_dec).filter(|i| *i != 0) {
            return Some(id);
        }
    }
    run_capture("xdotool", &["getwindowfocus"], Duration::from_secs(2)).and_then(|(ok, t)| if ok { parse_hex_or_dec(&t) } else { None })
}

fn which(prog: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(prog).is_file()))
}

/// Het venster van een toegestaan programma naar voren halen (fase A, v4) en controleren of het
/// echt vooraan staat. Geen muis- of toetsenbordnabootsing: alleen de vensteropdracht van het systeem.
pub fn focus(app: &InstalledApp, allowed: &[String]) -> Result<FocusResult, String> {
    focus_with(app, allowed, &linux_dirs())
}

pub fn focus_with(app: &InstalledApp, allowed: &[String], dirs: &[PathBuf]) -> Result<FocusResult, String> {
    let r = |status: &str, message: String| Ok(FocusResult { status: status.into(), name: app.name.clone(), message });
    if !crate::volledige_toegang::app_mag(allowed, &app.id) || (crate::volledige_toegang::aan() && !allowed.iter().any(|a| a == &app.id) && nooit_bedienen(&app.name).is_some()) {
        return r("toestemming", format!("{} staat niet op de lijst van programma's die ARIA mag bedienen.", app.name));
    }
    let hints = process_hint(app, dirs);
    let pids = matching_pids(&hints);
    if pids.is_empty() {
        return r("draaide_niet", format!("{} draait niet. Zeg \"open {}\" om hem te starten.", app.name, app.name));
    }
    if cfg!(target_os = "linux") {
        if std::env::var_os("DISPLAY").is_none() {
            return r("niet_mogelijk", "Op dit bureaublad (Wayland) kan ARNET vensters niet naar voren halen. Klik zelf op het venster of gebruik Alt+Tab.".into());
        }
        let (ids, tool) = linux_windows(&pids);
        let Some(&id) = ids.last() else {
            return r("niet_mogelijk", if tool.is_empty() { format!("{} draait, maar om vensters te wisselen heeft ARNET het gratis hulpprogramma xdotool of wmctrl nodig.", app.name) } else { format!("{} draait, maar ik zie geen venster van dit programma.", app.name) });
        };
        let ids_s = format!("{id}");
        let hex = format!("0x{id:x}");
        let _ = if tool == "xdotool" { run_capture("xdotool", &["windowactivate", &ids_s], Duration::from_secs(3)) } else { run_capture("wmctrl", &["-ia", &hex], Duration::from_secs(3)) };
        // Zonder vensterbeheerder kan "activeren" niet; dan in elk geval de toetsenbordfocus.
        if tool == "xdotool" && linux_active() != Some(id) {
            let _ = run_capture("xdotool", &["windowfocus", &ids_s], Duration::from_secs(3));
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            if linux_active().is_some_and(|a| ids.contains(&a)) {
                return r("voorgrond", format!("{} staat nu vooraan (gecontroleerd).", app.name));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        return r("doorgegeven", format!("Ik heb gevraagd {} naar voren te halen, maar kon niet bevestigen dat het lukte.", app.name));
    }
    if let Some(p) = app.id.strip_prefix("mac:") {
        let stem = Path::new(p).file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem.is_empty() || stem.chars().any(|c| c == '"' || c == '\\' || c.is_control()) {
            return Err("Deze programmanaam kan ARIA niet veilig doorgeven".into());
        }
        let _ = run_capture("osascript", &["-e", &format!("tell application \"{stem}\" to activate")], Duration::from_secs(5));
        let front = run_capture("osascript", &["-e", "tell application \"System Events\" to get name of first application process whose frontmost is true"], Duration::from_secs(5));
        return match front {
            Some((true, n)) if n.trim().eq_ignore_ascii_case(stem) => r("voorgrond", format!("{} staat nu vooraan (gecontroleerd).", app.name)),
            Some((true, _)) => r("doorgegeven", format!("Ik heb gevraagd {} naar voren te halen, maar een ander programma staat vooraan.", app.name)),
            _ => r("doorgegeven", format!("{} is gevraagd naar voren te komen. Controleren kan pas als je ARNET toestemming geeft bij Systeeminstellingen → Privacy → Automatisering.", app.name)),
        };
    }
    // Windows: AppActivate met het proces-id (alleen een getal, geen vrije tekst).
    for pid in &pids {
        if let Some((_, out)) = run_capture("powershell", &["-NoProfile", "-NonInteractive", "-Command", &format!("(New-Object -ComObject WScript.Shell).AppActivate({pid})")], Duration::from_secs(8)) {
            if out.trim().eq_ignore_ascii_case("true") {
                return r("voorgrond", format!("{} staat nu vooraan (Windows bevestigt het).", app.name));
            }
        }
    }
    r("doorgegeven", format!("Ik heb gevraagd {} naar voren te halen, maar Windows bevestigde het niet.", app.name))
}

/// Welke geïnstalleerde programma's draaien nu (één keer scannen). Alleen namen.
pub fn running_installed() -> Vec<InstalledApp> {
    running_installed_with(&linux_dirs())
}

fn running_installed_with(dirs: &[PathBuf]) -> Vec<InstalledApp> {
    let procs = running_processes();
    let scanned = if cfg!(target_os = "linux") { scan_linux(dirs) } else { Vec::new() };
    let entries: std::collections::HashMap<String, DesktopEntry> = scanned.iter().map(|(a, e)| (a.id.clone(), e.clone())).collect();
    let apps = if cfg!(target_os = "linux") { scanned.into_iter().map(|(a, _)| a).collect() } else { installed() };
    apps.into_iter().filter(|a| matches(&process_hint_with(a, entries.get(&a.id)), &procs)).collect()
}

/// Toestaan of intrekken door de gebruiker (alleen vanuit ARNET zelf). Alleen bestaande programma's.
/// Programma's die nooit toegestaan worden, ook niet op verzoek (B467). In een terminal kan een agent met typen
/// opdrachten geven, buiten de regels voor opdrachten uitvoeren om; ARNET zelf bedient zichzelf nooit; in de
/// register-editor zijn de gevolgen niet te overzien. Herkend aan de naam: een vangnet, geen garantie.
pub fn nooit_bedienen(naam: &str) -> Option<&'static str> {
    let n = naam.to_lowercase();
    let woorden: Vec<&str> = n.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let heeft = |w: &str| woorden.contains(&w);
    if heeft("arnet") {
        return Some("ARNET bedient zichzelf nooit");
    }
    let terminal = ["command prompt", "opdrachtprompt", "powershell", "terminal", "git bash", "console"].iter().any(|t| n.contains(t))
        || ["cmd", "wsl", "bash", "zsh", "xterm", "konsole", "iterm", "iterm2", "alacritty", "kitty", "wezterm", "ubuntu", "debian"].iter().any(|w| heeft(w));
    if terminal {
        return Some("Een terminal wordt nooit met muis en toetsenbord bediend: daarin zou een agent opdrachten kunnen typen. Opdrachten lopen via Opdrachten uitvoeren, met goedkeuring per opdracht");
    }
    if n.contains("regedit") || n.contains("registry editor") || n.contains("register-editor") || n.contains("registereditor") {
        return Some("De register-editor wordt nooit toegestaan");
    }
    None
}

pub fn set_allowed(paths: &crate::store::Paths, id: &str, allow: bool) -> Result<Vec<String>, String> {
    let mut s = crate::store::load_settings(paths)?;
    let name = if allow { find(id).ok_or("Dit programma staat niet (meer) op deze computer")?.name } else { id.to_string() };
    if let Some(e) = nooit_bedienen(&name).filter(|_| allow) {
        return Err(format!("{name} kan niet worden toegestaan. {e}."));
    }
    s.aria_apps_allowed.retain(|x| x != id);
    if allow {
        s.aria_apps_allowed.push(id.to_string());
    }
    crate::store::save_settings(paths, &s)?;
    crate::store::append_log(paths, "gebruiker", if allow { "ARIA mag programma starten" } else { "ARIA mag programma niet meer starten" }, &name)?;
    Ok(s.aria_apps_allowed)
}

/// De lijst met toegestane programma's netjes houden (alleen id's van bestaande soorten, max 200).
pub fn valid_allowed(list: &[String]) -> bool {
    list.len() <= 200 && list.iter().all(|i| i.len() <= 400 && (i.starts_with("linux:") || i.starts_with("mac:") || i.starts_with("win:")) && !i.chars().any(|c| c.is_control()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b467_terminals_en_arnet_worden_nooit_toegestaan() {
        for n in ["Command Prompt", "Developer Command Prompt for VS 2022", "Windows PowerShell", "Developer PowerShell for VS 2022", "Windows Terminal",
            "Terminal", "Git Bash", "cmd", "Ubuntu", "WSL", "ARNET Desktop", "Register-editor", "Registry Editor", "xterm", "Konsole", "GNOME Terminal"] {
            assert!(nooit_bedienen(n).is_some(), "{n}");
        }
        for n in ["Notepad++", "Word", "Google Chrome", "Blender 5.3", "Visual Studio Code", "Excel", "Meshy", "Kladblok", "Steam", "Garnet", "Kittyhawk"] {
            assert_eq!(nooit_bedienen(n), None, "{n}");
        }
    }

    #[test]
    fn plus_mag_in_windows_procesnaam() {
        for ok in ["notepad++.exe", "Notepad++.exe", "7zFM.exe", "My App.exe", "code-insiders.exe", "mijn_app.exe"] {
            assert!(veilige_windows_exe(ok), "{ok}");
        }
        for bad in ["a\"b.exe", "..\\x.exe", "a/b.exe", "*.exe", "a?.exe", "a;b.exe", "a&b.exe", "a|b.exe", "%x%.exe", "a>b.exe", "$(id).exe", "`id`.exe", "a^b.exe"] {
            assert!(!veilige_windows_exe(bad), "{bad}");
        }
    }

    #[test]
    fn b573_windows_close_main_window_cmd_alleen_getallen() {
        assert_eq!(windows_close_main_window_cmd(&[]), None);
        let cmd = windows_close_main_window_cmd(&[42, 1337]).unwrap();
        assert!(cmd.contains("Get-Process -Id 42,1337") && cmd.contains("CloseMainWindow()"), "{cmd}");
        assert!(!cmd.contains("/F") && !cmd.contains("Stop-Process"), "nooit forceren: {cmd}");
    }

    #[test]
    fn desktopbestand_wordt_streng_gelezen() {
        let e = parse_desktop_entry("[Desktop Entry]\nType=Application\nName=Blender 4.2\nExec=blender %f\n[Desktop Action new]\nName=Nieuw\nExec=evil\n").unwrap();
        assert_eq!((e.name.as_str(), e.exec.as_str(), e.hidden), ("Blender 4.2", "blender %f", false));
        assert!(parse_desktop_entry("[Desktop Entry]\nType=Link\nName=X\nExec=x\n").is_none(), "geen programma");
        assert!(parse_desktop_entry("[Desktop Entry]\nType=Application\nName=X\nExec=x\nNoDisplay=true\n").unwrap().hidden);
    }

    #[test]
    fn exec_regel_zonder_shell_en_zonder_veldcodes() {
        assert_eq!(exec_argv("blender %f").unwrap(), vec!["blender"]);
        assert_eq!(exec_argv("\"/opt/My App/app\" --new-window %U").unwrap(), vec!["/opt/My App/app", "--new-window"]);
        assert_eq!(exec_argv("env GDK_BACKEND=x11 code --unity-launch %F").unwrap(), vec!["env", "GDK_BACKEND=x11", "code", "--unity-launch"]);
        for bad in ["sh -c \"rm -rf ~\"", "bash -c x", "app; rm x", "app && y", "app `id`", "app $(id)", "app > /tmp/x", "\"open", "app %z"] {
            assert!(exec_argv(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn bestand_als_een_argument_op_de_plek_van_de_veldcode() {
        assert_eq!(exec_argv_with("blender %f", Some("/home/a/avatar v2.blend")).unwrap(), vec!["blender", "/home/a/avatar v2.blend"]);
        assert_eq!(exec_argv_with("gimp-2.10 %U --new", Some("/x/a.xcf")).unwrap(), vec!["gimp-2.10", "/x/a.xcf", "--new"]);
        assert_eq!(exec_argv_with("app", Some("/x/a;rm -rf ~.blend")).unwrap(), vec!["app", "/x/a;rm -rf ~.blend"], "bestandsnaam met rare tekens blijft één argument, zonder shell");
        assert_eq!(exec_argv_with("app %f %F", Some("/x/a")).unwrap(), vec!["app", "/x/a"], "maar één keer");
        let blender = InstalledApp { id: "linux:blender".into(), name: "Blender 4.2".into(), aliases: vec![], project: vec![] };
        assert_eq!(project_kinds(&blender), vec!["blend"]);
    }

    #[test]
    fn namen_en_herkenning() {
        assert_eq!(aliases_for("Blender 4.2"), vec!["blender 4.2", "blender"]);
        assert_eq!(aliases_for("Visual Studio Code"), vec!["visual studio code"]);
        assert_eq!(aliases_for("7-Zip"), vec!["7-zip"]);
        let procs: BTreeSet<String> = ["blender".to_string(), "gnome-text-edit".to_string(), "code.exe".to_string(), "code".to_string()].into();
        assert!(matches(&["blender".into()], &procs));
        assert!(matches(&["gnome-text-editor".into()], &procs), "Linux kort af op 15 tekens");
        assert!(matches(&["code".into()], &procs));
        assert!(!matches(&["gimp".into()], &procs));
    }

    #[test]
    fn scannen_per_systeem_met_testmappen() {
        let d = tempfile::tempdir().unwrap();
        let lin = d.path().join("apps");
        std::fs::create_dir_all(&lin).unwrap();
        std::fs::write(lin.join("blender.desktop"), "[Desktop Entry]\nType=Application\nName=Blender\nExec=blender %f\n").unwrap();
        std::fs::write(lin.join("verborgen.desktop"), "[Desktop Entry]\nType=Application\nName=Verborgen\nExec=x\nNoDisplay=true\n").unwrap();
        std::fs::write(lin.join("geen.txt"), "x").unwrap();
        let found = scan_linux(std::slice::from_ref(&lin));
        assert_eq!(found.iter().map(|(a, _)| a.id.as_str()).collect::<Vec<_>>(), vec!["linux:blender"]);
        let mac = d.path().join("Applications");
        std::fs::create_dir_all(mac.join("Blender.app/Contents/MacOS")).unwrap();
        std::fs::write(mac.join("los.app"), "geen map").unwrap();
        let m = scan_mac(std::slice::from_ref(&mac));
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].name, "Blender");
        let win = d.path().join("Programs");
        std::fs::create_dir_all(win.join("Blender Foundation")).unwrap();
        std::fs::write(win.join("Blender Foundation/Blender 4.2.lnk"), "").unwrap();
        std::fs::write(win.join("Blender Foundation/Uninstall Blender.lnk"), "").unwrap();
        let w = scan_windows(&[win]);
        assert_eq!(w.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), vec!["Blender 4.2"]);
        assert!(w[0].aliases.contains(&"blender".to_string()));
    }

    #[test]
    fn b572_windows_vindt_bureaublad_snelkoppeling_zonder_startmenu_te_overschrijven() {
        let d = tempfile::tempdir().unwrap();
        let start = d.path().join("StartMenu");
        let desk = d.path().join("Desktop");
        std::fs::create_dir_all(&start).unwrap();
        std::fs::create_dir_all(desk.join("ProjectSubmap")).unwrap();
        std::fs::write(start.join("Blender 5.3.lnk"), "").unwrap();
        std::fs::write(desk.join("Blender 5.3.lnk"), "").unwrap();
        std::fs::write(desk.join("SumatraPDF.lnk"), "").unwrap();
        std::fs::write(desk.join("ProjectSubmap/Verstopt.lnk"), "").unwrap();
        let mut list = scan_windows_with_desktop(std::slice::from_ref(&start), std::slice::from_ref(&desk));
        list.sort_by_key(|a| a.name.to_lowercase());
        list.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
        let namen: Vec<&str> = list.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(namen, vec!["Blender 5.3", "SumatraPDF"]);
        let blender = list.iter().find(|a| a.name == "Blender 5.3").unwrap();
        assert!(blender.id.contains("StartMenu"), "Startmenu moet voorrang houden: {}", blender.id);
        let sumatra = list.iter().find(|a| a.name == "SumatraPDF").unwrap();
        assert!(sumatra.id.contains("Desktop"), "Bureaublad-snelkoppeling gevonden: {}", sumatra.id);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn echt_starten_en_zien_dat_het_draait_of_al_draaide() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        // Een echt programma met een unieke naam (kopie van `sleep`), zodat we het proces herkennen.
        let bin = d.path().join("arnettestprog");
        std::fs::copy("/bin/sleep", &bin).unwrap();
        std::fs::write(apps.join("arnettestprog.desktop"), format!("[Desktop Entry]\nType=Application\nName=ARNET Testprog\nExec={} 20 %f\n", bin.display())).unwrap();
        let dirs = vec![apps];
        let (app, _) = scan_linux(&dirs).into_iter().next().unwrap();
        let allowed = vec![app.id.clone()];
        let r = launch_with(&app, &allowed, Duration::from_secs(5), &dirs).unwrap();
        assert_eq!(r.status, "gestart", "{r:?}");
        let again = launch_with(&app, &allowed, Duration::from_secs(1), &dirs).unwrap();
        assert_eq!(again.status, "draaide_al", "{again:?}");
        let _ = Command::new("pkill").arg("-x").arg("arnettestprog").status();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn echt_een_bestand_openen_in_een_programma() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        // `tail -f <bestand>` blijft draaien zolang het bestand bestaat: zo zien we dat het bestand echt meeging.
        let bin = d.path().join("arnettestview");
        std::fs::copy("/usr/bin/tail", &bin).unwrap();
        std::fs::write(apps.join("arnettestview.desktop"), format!("[Desktop Entry]\nType=Application\nName=ARNET Testview\nExec={} -f %f\n", bin.display())).unwrap();
        let file = d.path().join("mijn avatar.blend");
        std::fs::write(&file, "x").unwrap();
        let dirs = vec![apps];
        let (app, _) = scan_linux(&dirs).into_iter().next().unwrap();
        let r = launch_file_with(&app, std::slice::from_ref(&app.id), Duration::from_secs(5), &dirs, Some(&file)).unwrap();
        assert_eq!(r.status, "gestart", "{r:?}");
        assert!(r.message.contains("mijn avatar.blend"));
        // Het proces kreeg precies dit bestand als argument.
        let seen = std::fs::read_dir("/proc").unwrap().flatten().any(|e| std::fs::read(e.path().join("cmdline")).is_ok_and(|c| String::from_utf8_lossy(&c).contains("mijn avatar.blend") && String::from_utf8_lossy(&c).contains("arnettestview")));
        assert!(seen, "bestand als argument meegegeven");
        let _ = Command::new("pkill").arg("-x").arg("arnettestview").status();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn echt_sluiten_en_controleren_dat_het_weg_is() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        let bin = d.path().join("arnettestsluit");
        std::fs::copy("/bin/sleep", &bin).unwrap();
        std::fs::write(apps.join("arnettestsluit.desktop"), format!("[Desktop Entry]\nType=Application\nName=ARNET Testsluit\nExec={} 30\n", bin.display())).unwrap();
        let dirs = vec![apps];
        let (app, _) = scan_linux(&dirs).into_iter().next().unwrap();
        let allowed = vec![app.id.clone()];
        assert_eq!(close_with(&app, &[], Duration::from_secs(1), &dirs).unwrap().status, "toestemming");
        assert_eq!(close_with(&app, &allowed, Duration::from_secs(1), &dirs).unwrap().status, "draaide_niet");
        assert_eq!(launch_with(&app, &allowed, Duration::from_secs(5), &dirs).unwrap().status, "gestart");
        let r = close_with(&app, &allowed, Duration::from_secs(5), &dirs).unwrap();
        assert_eq!(r.status, "gesloten", "{r:?}");
        assert!(!matches(&process_hint(&app, &dirs), &running_processes()), "echt weg");
    }

    /// Echt venster wisselen op een X-scherm. Draait alleen met een scherm en xdotool:
    /// `DISPLAY=:99 cargo test --lib venster_echt -- --ignored` (met Xvfb, eventueel openbox).
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn venster_echt_naar_voren_halen() {
        assert!(std::env::var_os("DISPLAY").is_some() && which("xdotool") && which("xterm"), "nodig: DISPLAY, xdotool, xterm");
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        let bin = d.path().join("arnettestvenster");
        std::fs::copy(std::path::Path::new("/usr/bin/xterm").canonicalize().unwrap(), &bin).unwrap();
        std::fs::write(apps.join("arnettestvenster.desktop"), format!("[Desktop Entry]\nType=Application\nName=ARNET Testvenster\nExec={} -T arnet-a -e sleep 60\n", bin.display())).unwrap();
        let dirs = vec![apps];
        let (app, _) = scan_linux(&dirs).into_iter().next().unwrap();
        let allowed = vec![app.id.clone()];
        assert_eq!(focus_with(&app, &allowed, &dirs).unwrap().status, "draaide_niet");
        let window = |title: &str| {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(15) {
                if let Some(id) = run_capture("xdotool", &["search", "--onlyvisible", "--name", title], Duration::from_secs(3)).and_then(|(_, t)| t.lines().next().and_then(parse_hex_or_dec)) {
                    return id;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            panic!("venster {title} verscheen niet");
        };
        assert_eq!(launch_with(&app, &allowed, Duration::from_secs(5), &dirs).unwrap().status, "gestart");
        let a = window("arnet-a");
        // Een ander venster pakt de voorgrond.
        let mut other = Command::new("xterm").args(["-T", "arnet-b", "-e", "sleep", "60"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let b = window("arnet-b");
        let _ = run_capture("xdotool", &["windowactivate", &b.to_string()], Duration::from_secs(3));
        let _ = run_capture("xdotool", &["windowfocus", &b.to_string()], Duration::from_secs(3));
        assert_eq!(linux_active(), Some(b), "eerst staat het andere venster vooraan");
        let r = focus_with(&app, &allowed, &dirs).unwrap();
        assert_eq!(r.status, "voorgrond", "{r:?}");
        assert_eq!(linux_active(), Some(a), "nu staat het venster van het programma vooraan");
        assert!(running_installed_with(&dirs).iter().any(|a| a.id == app.id));
        let _ = other.kill();
        let _ = other.wait();
        let _ = close_with(&app, &allowed, Duration::from_secs(5), &dirs);
    }

    #[test]
    fn zonder_toestemming_wordt_niets_gestart() {
        let app = InstalledApp { id: "linux:bestaat-niet-xyz".into(), name: "Testprogramma".into(), aliases: vec!["testprogramma".into()], project: vec![] };
        let r = launch(&app, &[], Duration::from_millis(10)).unwrap();
        assert_eq!(r.status, "toestemming");
        assert!(valid_allowed(&["linux:blender".into(), "win:C:\\x.lnk".into()]));
        assert!(!valid_allowed(&["/usr/bin/rm".into()]));
        assert!(!valid_allowed(&["linux:a\nb".into()]));
    }

    #[test]
    fn b550_website_gaat_naar_het_programma_achter_de_snelkoppeling() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("msedge.exe");
        std::fs::write(&exe, b"").unwrap();
        assert!(browser_exe(&exe));
        assert!(!browser_exe(Path::new("msedge.exe")), "alleen een volledig pad");
        assert!(!browser_exe(&d.path().join("bestaat-niet.exe")));
        let cmd = d.path().join("cmd.exe");
        std::fs::write(&cmd, b"").unwrap();
        assert!(!browser_exe(&cmd), "nooit een programma dat opdrachten uitvoert");
        let lnk_tekst = d.path().join("Edge.txt");
        std::fs::write(&lnk_tekst, b"").unwrap();
        assert!(!browser_exe(&lnk_tekst));
        // Geen snelkoppeling: niets rechtstreeks.
        let app = |id: String| InstalledApp { id, name: "Microsoft Edge".into(), aliases: vec![], project: vec![] };
        assert!(snelkoppeling_doel(&app("linux:microsoft-edge".into())).is_none());
        assert!(launch_url_with(&app("win:x.lnk".into()), &[], Duration::from_millis(10), &[], &cmd, "https://nu.nl").is_err());
        if cfg!(windows) {
            // Een echte snelkoppeling naar het nep-programma: ARNET vindt het programma erachter.
            let lnk = d.path().join("Microsoft Edge.lnk");
            let ok = Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:L); $s.TargetPath=$env:T; $s.Save()"])
                .env("L", &lnk)
                .env("T", &exe)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok && lnk.exists() {
                let doel = snelkoppeling_doel(&app(format!("win:{}", lnk.display()))).expect("programma achter de snelkoppeling");
                assert_eq!(doel.file_name().unwrap().to_ascii_lowercase(), "msedge.exe");
            }
        }
    }
}
