//! Computertoegang (B258, eerste deel van de "Universal Local Computer Access Engine"): agents werken
//! met **echte bestanden** in mappen die de gebruiker zelf heeft vrijgegeven.
//!
//! Dit is geen tweede platform (B208): het is gereedschap van de bestaande takenmotor (`werk.rs`), met
//! de bestaande rechten per agent (`bestanden: lezen/schrijven`), goedkeuringen (`approvals.rs`), noodstop
//! en actielogboek. Nieuw is alleen: welke mappen, en wat daarbinnen mag.
//!
//! Toestemming in lagen:
//! - **Geen map vrijgegeven = geen toegang.** Vrijgeven kan alleen de gebruiker in ARNET
//!   (Instellingen → Computertoegang); er is geen gereedschap waarmee een agent dat zelf doet.
//! - **Lezen** (niveau 0): lijst, lezen, zoeken, eigenschappen, binnen een vrijgegeven map.
//! - **Schrijven** (niveau 1): alleen in een map waar de gebruiker "schrijven" heeft aangezet, én elke
//!   wijziging wacht op goedkeuring van precies die actie (`werk::always_approval`), ongeacht de
//!   autonomie van de agent.
//! - Opdrachten uitvoeren, software installeren, muis en toetsenbord (niveau 2–4) zitten hier **niet** in.
//!
//! Veiligheid:
//! - alleen absolute paden zonder `..`; het echte pad (na symlinks) moet binnen een vrijgegeven map
//!   liggen, dus een symlink naar buiten wordt geweigerd;
//! - de persoonlijke map zelf, alles daarboven, systeemmappen, de mappen van ARNET en mappen met
//!   sleutels of browserprofielen kunnen niet worden vrijgegeven;
//! - sleutelbestanden (`.env`, `*.pem`, `id_rsa` …) en tekst die op een sleutel lijkt worden nooit
//!   gelezen of geschreven;
//! - niets wordt stil overschreven: een bestaand bestand krijgt eerst een reservekopie, nieuw maken,
//!   verplaatsen en kopiëren weigeren een doel dat al bestaat, en "verwijderen" verplaatst naar de
//!   reservekopieën van ARNET (terug te zetten) in plaats van te wissen;
//! - schrijven gaat via een tijdelijk bestand en een hernoeming, zodat een onderbroken schrijfactie het
//!   oorspronkelijke bestand heel laat; daarna wordt het resultaat teruggelezen en vergeleken.

use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::engineering::{is_secret_file, SKIP_DIRS};
use crate::geheugen::looks_secret;
use crate::store::{append_log, load_settings, save_settings, Paths};

/// Een map die de gebruiker heeft vrijgegeven.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    /// Het echte, volledige pad van de map.
    pub path: String,
    /// Mogen agents hier ook wijzigen (altijd met goedkeuring per opdracht)?
    #[serde(default)]
    pub schrijven: bool,
}

pub const MAX_GRANTS: usize = 20;
const MAX_LIST: usize = 300;
const MAX_HITS: usize = 50;
const MAX_VISIT: usize = 5000;
const MAX_SEARCH_FILE: u64 = 1024 * 1024;
const MAX_READ_CHARS: usize = 64 * 1024;
const MAX_READ_LINES: usize = 400;
const MAX_WRITE: usize = 1024 * 1024;
const MAX_COPY: u64 = 200 * 1024 * 1024;

/// Mappen met sleutels, wachtwoorden of browserprofielen: nooit vrijgeven, nooit betreden.
const SENSITIVE: [&str; 16] = [
    ".ssh", ".gnupg", ".aws", ".azure", ".kube", ".docker", ".password-store", ".mozilla", "keychains", "keyrings",
    "google-chrome", "chromium", "microsoft-edge", "bravesoftware", "firefox", "login data",
];

fn sensitive(path: &Path) -> bool {
    path.components().any(|c| {
        let n = c.as_os_str().to_string_lossy().to_lowercase();
        SENSITIVE.contains(&n.as_str())
    })
}

fn system_dir(path: &Path) -> bool {
    let p = path.to_string_lossy().replace('\\', "/").to_lowercase();
    let unix = ["/etc", "/usr", "/bin", "/sbin", "/boot", "/proc", "/sys", "/dev", "/var", "/lib", "/lib64", "/opt", "/root", "/system", "/library", "/private/etc"];
    if unix.iter().any(|s| p == *s || p.starts_with(&format!("{s}/"))) {
        return true;
    }
    // Windows: C:/Windows, C:/Program Files, C:/ProgramData (met of zonder het voorvoegsel //?/).
    let w = p.trim_start_matches("//?/");
    let rest = w.get(2..).unwrap_or("");
    w.as_bytes().get(1) == Some(&b':') && ["/windows", "/program files", "/program files (x86)", "/programdata"].iter().any(|s| rest == *s || rest.starts_with(&format!("{s}/")))
}

fn show(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

/// Mag deze map worden vrijgegeven? Geeft het echte pad terug.
pub fn check_root(paths: &Paths, raw: &str) -> Result<PathBuf, String> {
    let p = Path::new(raw.trim());
    if raw.trim().is_empty() || !p.is_absolute() {
        return Err("Geef het volledige pad van een map (bijv. de map Documenten)".into());
    }
    let real = p.canonicalize().map_err(|_| "Deze map bestaat niet op deze computer".to_string())?;
    if !real.is_dir() {
        return Err("Dit is geen map".into());
    }
    if real.parent().is_none() {
        return Err("Een hele schijf kun je niet vrijgeven; kies een map".into());
    }
    if let Some(home) = dirs::home_dir().and_then(|h| h.canonicalize().ok()) {
        if home.starts_with(&real) {
            return Err("Je hele persoonlijke map (of een map daarboven) kun je niet vrijgeven: daar staan ook sleutels en browsergegevens. Kies een map daarbinnen, zoals Documenten of Projecten".into());
        }
    }
    if system_dir(&real) {
        return Err("Systeemmappen kun je niet vrijgeven".into());
    }
    if sensitive(&real) {
        return Err("Mappen met sleutels, wachtwoorden of browsergegevens kun je niet vrijgeven".into());
    }
    for own in [&paths.config_dir, &paths.data_dir] {
        if let Ok(own) = own.canonicalize() {
            if real.starts_with(&own) || own.starts_with(&real) {
                return Err("De eigen mappen van ARNET (instellingen, database, logboek) kun je niet vrijgeven".into());
            }
        }
    }
    Ok(real)
}

/// Controle bij het opslaan van instellingen: geen verzonnen of te brede mappen.
pub fn valid_grants(grants: &[Grant]) -> bool {
    grants.len() <= MAX_GRANTS && grants.iter().all(|g| Path::new(&g.path).is_absolute() && !g.path.contains(".."))
}

/// Vrijgeven of het niveau wijzigen. Alleen de gebruiker, vanuit ARNET zelf.
pub fn grant(paths: &Paths, raw: &str, schrijven: bool) -> Result<Vec<Grant>, String> {
    let real = show(&check_root(paths, raw)?);
    let mut s = load_settings(paths)?;
    s.computer_folders.retain(|g| g.path != real);
    if s.computer_folders.len() >= MAX_GRANTS {
        return Err(format!("Je kunt hooguit {MAX_GRANTS} mappen vrijgeven"));
    }
    s.computer_folders.push(Grant { path: real.clone(), schrijven });
    save_settings(paths, &s)?;
    append_log(paths, "gebruiker", "Map vrijgegeven voor agents", &format!("{real} ({})", if schrijven { "lezen en schrijven met goedkeuring" } else { "alleen lezen" }))?;
    Ok(s.computer_folders)
}

pub fn revoke(paths: &Paths, path: &str) -> Result<Vec<Grant>, String> {
    let mut s = load_settings(paths)?;
    let before = s.computer_folders.len();
    // Ook een anders geschreven pad van dezelfde map telt (bijv. met het Windows-voorvoegsel \\?\ of via
    // een koppeling): een map die de gebruiker intrekt mag nooit vrijgegeven blijven door een schrijfwijze.
    let same = Path::new(path.trim()).canonicalize().map(|p| show(&p)).unwrap_or_else(|_| path.to_string());
    s.computer_folders.retain(|g| g.path != path && g.path != same);
    if s.computer_folders.len() != before {
        save_settings(paths, &s)?;
        append_log(paths, "gebruiker", "Map niet meer vrijgegeven voor agents", path)?;
    }
    Ok(s.computer_folders)
}

/// Bediening met muis en toetsenbord aan- of uitzetten (B268). Alleen de gebruiker, vanuit ARNET zelf.
pub fn set_control(paths: &Paths, on: bool) -> Result<bool, String> {
    let mut s = load_settings(paths)?;
    if s.computer_control != on {
        s.computer_control = on;
        save_settings(paths, &s)?;
    }
    Ok(on)
}

/// Bekende mappen als voorstel in het scherm (pad van het besturingssysteem, alleen als de map bestaat).
pub fn suggestions() -> Vec<(String, String)> {
    let home = dirs::home_dir();
    let list: [(&str, Option<PathBuf>); 5] = [
        ("Documenten", dirs::document_dir()),
        ("Bureaublad", dirs::desktop_dir()),
        ("Downloads", dirs::download_dir()),
        ("Afbeeldingen", dirs::picture_dir()),
        ("Projecten", home.map(|h| h.join(crate::engineering::PROJECTS_DIR))),
    ];
    list.into_iter().filter_map(|(n, p)| p.filter(|p| p.is_dir()).map(|p| (n.to_string(), show(&p)))).collect()
}

/// Wat een agent doet als hij ergens niet bij kan (B264): toegang vragen; de gebruiker beslist in het gesprek.
const ASK: &str = "Vraag toegang met computer.toegang; de gebruiker keurt dat goed of af in het gesprek";

/// De actuele toestemmingen, vers van schijf: intrekken of toestaan werkt meteen, ook midden in een ronde.
pub fn live(paths: &Paths, fallback: &crate::store::Settings) -> (Vec<Grant>, Vec<String>) {
    match load_settings(paths) {
        Ok(s) => (s.computer_folders, s.computer_programs),
        Err(_) => (fallback.computer_folders.clone(), fallback.computer_programs.clone()),
    }
}

/// Titel en uitleg van de goedkeuring waarmee een agent toegang tot een map vraagt (B264): wat, welke map,
/// wat het gevolg is en hoe je het terugdraait.
pub fn access_request_text(who: &str, map: &str, schrijven: bool) -> (String, String) {
    let level = if schrijven { "lezen en wijzigen" } else { "alleen lezen" };
    let consequence = if schrijven {
        "bestanden in deze map lezen en wijzigingen voorstellen. Elke wijziging en elke opdracht vraagt daarna nog apart je goedkeuring, en van elk bestand dat verandert of verdwijnt bewaart ARNET een reservekopie"
    } else {
        "bestanden in deze map lezen en doorzoeken, maar niets wijzigen"
    };
    (
        format!("Toegang tot map {map}: {level}"),
        format!("{who} vraagt toegang tot de map {map} op deze computer ({level}). Na jouw akkoord mogen je agents {consequence}. Sleutel- en wachtwoordbestanden worden nooit gelezen. Terugdraaien kan altijd: Instellingen → Computertoegang → Intrekken."),
    )
}

/// De map vrijgeven nadat de gebruiker de aanvraag heeft goedgekeurd (aangeroepen door de takenmotor na
/// goedkeuring, nooit rechtstreeks door een agent). Dezelfde grenzen als bij vrijgeven in Instellingen;
/// een map die al wijzigen toestaat wordt door een lees-aanvraag niet teruggezet.
pub fn grant_after_approval(paths: &Paths, who: &str, raw: &str, schrijven: bool) -> Result<String, String> {
    let real = show(&check_root(paths, raw)?);
    let mut s = load_settings(paths)?;
    let had_write = s.computer_folders.iter().any(|g| g.path == real && g.schrijven);
    s.computer_folders.retain(|g| g.path != real);
    if s.computer_folders.len() >= MAX_GRANTS {
        return Err(format!("Er zijn al {MAX_GRANTS} mappen vrijgegeven; trek er eerst een in bij Instellingen → Computertoegang"));
    }
    let write = schrijven || had_write;
    s.computer_folders.push(Grant { path: real.clone(), schrijven: write });
    save_settings(paths, &s)?;
    let level = if write { "lezen en wijzigen met goedkeuring per opdracht" } else { "alleen lezen" };
    append_log(paths, "gebruiker", "Map vrijgegeven na goedkeuring in het gesprek", &format!("{real} ({level}), gevraagd door {who}"))?;
    Ok(format!("De gebruiker heeft toegang gegeven tot {real}: {level}."))
}

fn roots(grants: &[Grant]) -> Vec<(PathBuf, bool)> {
    grants.iter().filter_map(|g| Path::new(&g.path).canonicalize().ok().map(|p| (p, g.schrijven))).collect()
}

/// Het echte pad en de vrijgegeven map waar het in ligt. `write`: de map moet schrijven toestaan.
/// Een doel dat nog niet bestaat mag, als de map erboven bestaat en binnen de vrijgave ligt.
/// Tekens die tekst anders laten lijken dan hij is (omdraaien, onzichtbaar). Fase 9 (B310): niet in paden en
/// argumenten, zodat wat de gebruiker in een goedkeuring leest ook is wat er gebeurt.
pub fn misleidend(t: &str) -> bool {
    t.chars().any(|c| matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}' | '\u{180E}'))
}

fn resolve(grants: &[Grant], raw: &str, write: bool) -> Result<(PathBuf, PathBuf), String> {
    if misleidend(raw) {
        return Err("Dit pad bevat onzichtbare of omdraaiende tekens; zo'n pad gebruikt ARNET niet".into());
    }
    let p = Path::new(raw.trim());
    if raw.trim().is_empty() || !p.is_absolute() {
        return Err("Geef een volledig pad binnen een vrijgegeven map (zie computer.mappen)".into());
    }
    if p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Paden met .. zijn niet toegestaan".into());
    }
    let real = match p.canonicalize() {
        Ok(r) => r,
        Err(_) => {
            let (parent, name) = (p.parent().ok_or("Bestand of map bestaat niet")?, p.file_name().ok_or("Bestand of map bestaat niet")?);
            parent.canonicalize().map_err(|_| "De map waar dit in moet komen bestaat niet".to_string())?.join(name)
        }
    };
    let (root, may_write) = roots(grants)
        .into_iter()
        .filter(|(r, _)| real.starts_with(r))
        .max_by_key(|(r, _)| r.components().count())
        .ok_or_else(|| {
            if grants.is_empty() {
                format!("Er is nog geen map vrijgegeven. {ASK}")
            } else {
                format!("Dit pad ligt buiten de mappen die de gebruiker heeft vrijgegeven (zie computer.mappen). {ASK}")
            }
        })?;
    if write && !may_write {
        return Err(format!("De map {} is alleen om te lezen vrijgegeven. Vraag met computer.toegang (\"wijzigen\": true) of de gebruiker wijzigen wil toestaan", show(&root)));
    }
    let rel = real.strip_prefix(&root).unwrap_or(Path::new(""));
    if is_secret_file(rel) || sensitive(rel) {
        return Err("Sleutel-, wachtwoord- en git-bestanden worden niet gelezen of geschreven".into());
    }
    Ok((real, root))
}

/// Voor een wijziging: het laatste deel van het pad mag zelf geen symlink zijn.
fn no_link(raw: &str) -> Result<(), String> {
    if std::fs::symlink_metadata(Path::new(raw.trim())).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        return Err("Dit is een koppeling (symlink); die wijzigt ARNET niet".into());
    }
    Ok(())
}

pub fn list_grants(grants: &[Grant]) -> String {
    if grants.is_empty() {
        return "Er is nog geen map vrijgegeven. De gebruiker doet dat bij Instellingen → Computertoegang".into();
    }
    grants.iter().map(|g| format!("{} — {}", g.path, if g.schrijven { "lezen en schrijven (elke wijziging met goedkeuring)" } else { "alleen lezen" })).collect::<Vec<_>>().join("\n")
}

fn modified(meta: &std::fs::Metadata) -> String {
    meta.modified().ok().map(|t| chrono::DateTime::<chrono::Utc>::from(t).format("%Y-%m-%d %H:%M UTC").to_string()).unwrap_or_else(|| "onbekend".into())
}

pub fn list(grants: &[Grant], raw: &str) -> Result<String, String> {
    let (dir, _) = resolve(grants, raw, false)?;
    if !dir.is_dir() {
        return Err("Dit is geen map".into());
    }
    let mut entries: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("Map niet te lezen: {e}"))?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    let mut out = Vec::new();
    for e in entries.iter().take(MAX_LIST) {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(ft) = e.file_type() else { continue };
        if is_secret_file(Path::new(&name)) || sensitive(Path::new(&name)) {
            continue;
        }
        out.push(if ft.is_symlink() {
            format!("{name} (koppeling, niet gevolgd)")
        } else if ft.is_dir() {
            format!("{name}/")
        } else {
            format!("{name} ({} bytes)", e.metadata().map(|m| m.len()).unwrap_or(0))
        });
    }
    if entries.len() > MAX_LIST {
        out.push(format!("(… meer dan {MAX_LIST}; kies een submap of gebruik computer.zoeken)"));
    }
    Ok(if out.is_empty() { "Lege map".into() } else { out.join("\n") })
}

/// Het echte pad van een bestaand bestand binnen een vrijgegeven map (alleen lezen). Zelfde controles als
/// `info` en `read`: volledig pad, geen `..`, binnen een vrijgegeven map, geen sleutel- of wachtwoordbestand.
pub fn readable_file(grants: &[Grant], raw: &str) -> Result<PathBuf, String> {
    let (real, _) = resolve(grants, raw, false)?;
    if !std::fs::metadata(&real).map(|m| m.is_file()).unwrap_or(false) {
        return Err("Bestand bestaat niet".into());
    }
    Ok(real)
}

pub fn info(grants: &[Grant], raw: &str) -> Result<String, String> {
    let (real, root) = resolve(grants, raw, false)?;
    let meta = std::fs::metadata(&real).map_err(|_| "Bestand of map bestaat niet".to_string())?;
    Ok(format!(
        "{}\nsoort: {}\ngrootte: {} bytes\nlaatst gewijzigd: {}\nalleen-lezen: {}\nvrijgegeven map: {}",
        show(&real),
        if meta.is_dir() { "map" } else { "bestand" },
        meta.len(),
        modified(&meta),
        if meta.permissions().readonly() { "ja" } else { "nee" },
        show(&root)
    ))
}

const MAX_DOCUMENT: u64 = 20 * 1024 * 1024;

/// Tekst uit een document halen (B262): PDF via pdftotext, Word (.docx) en Excel (.xlsx) met de lezers
/// die ARNET al heeft. `None` = geen document, gewoon als tekst lezen.
fn document_text(real: &Path, size: u64) -> Option<Result<String, String>> {
    let ext = real.extension()?.to_string_lossy().to_lowercase();
    if !["pdf", "docx", "xlsx"].contains(&ext.as_str()) {
        return None;
    }
    if size > MAX_DOCUMENT {
        return Some(Err(format!("Dit document is groter dan {} MB", MAX_DOCUMENT / 1024 / 1024)));
    }
    let bytes = match std::fs::read(real) {
        Ok(b) => b,
        Err(e) => return Some(Err(format!("Bestand niet te openen: {e}"))),
    };
    Some(match ext.as_str() {
        "pdf" => crate::inkoop::pdf_text(&bytes).map_err(|e| format!("De tekst van deze PDF is niet te lezen: {e}")),
        "docx" => crate::leren::docx_text(&bytes),
        _ => crate::leren::xlsx_text(&bytes),
    })
}

/// Tekst lezen, in stukken: `vanaf` is het eerste regelnummer (1 = begin), `regels` het aantal.
/// Van een PDF, Word- of Excel-bestand wordt de tekst gelezen (geen opmaak, geen afbeeldingen).
pub fn read(grants: &[Grant], raw: &str, vanaf: usize, regels: usize) -> Result<String, String> {
    let (real, _) = resolve(grants, raw, false)?;
    let meta = std::fs::metadata(&real).map_err(|_| "Bestand bestaat niet".to_string())?;
    if !meta.is_file() {
        return Err("Dit is geen bestand".into());
    }
    let start = vanaf.max(1);
    let want = if regels == 0 { MAX_READ_LINES } else { regels.min(MAX_READ_LINES) };
    let document = document_text(&real, meta.len()).transpose()?;
    let lines: Box<dyn Iterator<Item = Result<String, String>>> = match &document {
        Some(text) => Box::new(text.lines().map(|l| Ok(l.to_string()))),
        None => {
            let reader = std::io::BufReader::new(std::fs::File::open(&real).map_err(|e| format!("Bestand niet te openen: {e}"))?);
            Box::new(reader.lines().map(|l| l.map_err(|_| "Geen tekstbestand (of geen UTF-8). Lezen kan van tekst, PDF, Word (.docx) en Excel (.xlsx)".to_string())))
        }
    };
    let (mut out, mut chars, mut last, mut more) = (Vec::new(), 0usize, start - 1, false);
    for (i, line) in lines.enumerate() {
        let n = i + 1;
        let line = line?;
        if n < start {
            continue;
        }
        if out.len() >= want || chars + line.len() > MAX_READ_CHARS {
            more = true;
            break;
        }
        chars += line.len() + 1;
        last = n;
        out.push(line);
    }
    let text = out.join("\n");
    if looks_secret(&text) {
        return Err("Dit stuk lijkt een sleutel of wachtwoord te bevatten en wordt niet aan de AI gegeven".into());
    }
    if out.is_empty() {
        return Ok(if start == 1 { if document.is_some() { "Er is geen tekst in dit document gevonden (bijv. een scan zonder tekstlaag)".into() } else { "Leeg bestand".into() } } else { format!("Het bestand heeft geen regel {start}") });
    }
    let soort = if document.is_some() { "tekst uit het document, zonder opmaak; " } else { "" };
    Ok(format!("{text}\n({soort}regels {start}–{last}{})", if more { format!("; er is meer: lees verder met vanaf={}", last + 1) } else { "; einde van het bestand".into() }))
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() >= MAX_VISIT {
            return;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = e.path().strip_prefix(root).map(Path::to_path_buf).unwrap_or_default();
        if is_secret_file(&rel) || sensitive(&rel) {
            continue;
        }
        if ft.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(root, &e.path(), out);
            }
        } else {
            out.push(e.path());
        }
    }
}

/// Zoeken op bestandsnaam en in de tekst van bestanden, onder een map.
pub fn search(grants: &[Grant], raw: &str, needle: &str) -> Result<String, String> {
    let needle = needle.trim().to_lowercase();
    if needle.chars().count() < 2 {
        return Err("Zoek op minstens 2 tekens".into());
    }
    let (dir, _) = resolve(grants, raw, false)?;
    if !dir.is_dir() {
        return Err("Zoeken kan alleen in een map".into());
    }
    let mut files = Vec::new();
    walk(&dir, &dir, &mut files);
    let capped = files.len() >= MAX_VISIT;
    let mut hits = Vec::new();
    'files: for path in files {
        let shown = show(&path);
        if path.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().contains(&needle)) {
            hits.push(format!("{shown} (naam)"));
        }
        if hits.len() < MAX_HITS && std::fs::metadata(&path).map(|m| m.len() <= MAX_SEARCH_FILE).unwrap_or(false) {
            if let Ok(text) = std::fs::read_to_string(&path) {
                for (n, line) in text.lines().enumerate() {
                    if line.to_lowercase().contains(&needle) && !looks_secret(line) {
                        hits.push(format!("{shown}:{}: {}", n + 1, line.trim().chars().take(200).collect::<String>()));
                        if hits.len() >= MAX_HITS {
                            break;
                        }
                    }
                }
            }
        }
        if hits.len() >= MAX_HITS {
            hits.push(format!("(… meer dan {MAX_HITS} treffers; zoek preciezer of in een submap)"));
            break 'files;
        }
    }
    if capped {
        hits.push(format!("(niet alles doorzocht: meer dan {MAX_VISIT} bestanden; kies een submap)"));
    }
    Ok(if hits.is_empty() { "Niets gevonden".into() } else { hits.join("\n") })
}

// --- Wijzigen (alleen na goedkeuring van precies deze actie; zie werk::always_approval) ---

pub fn backup_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("computer").join("reservekopie")
}

/// Verplaatsen, ook naar een andere schijf (dan kopiëren en daarna het origineel weghalen).
fn move_path(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    if from.is_dir() {
        return Err("Deze map kan niet worden verplaatst naar een andere schijf".into());
    }
    std::fs::copy(from, to).map_err(|e| format!("Verplaatsen mislukt: {e}"))?;
    std::fs::remove_file(from).map_err(|e| format!("Gekopieerd, maar het origineel weghalen mislukte: {e}"))
}

fn backup_target(paths: &Paths, real: &Path) -> Result<PathBuf, String> {
    let dir = backup_dir(paths);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Kan de map voor reservekopieën niet maken: {e}"))?;
    let name = real.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "bestand".into());
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S%3f");
    for n in 0..1000 {
        let target = dir.join(format!("{stamp}-{n}-{name}"));
        if !target.exists() {
            // Waar het bestand vandaan kwam, zodat de gebruiker het kan terugzetten (B259).
            std::fs::write(origin_file(&target), show(real)).map_err(|e| format!("Kan de herkomst van de reservekopie niet bewaren: {e}"))?;
            return Ok(target);
        }
    }
    Err("Kan geen naam voor de reservekopie vinden".into())
}

const ORIGIN_EXT: &str = "herkomst";

fn origin_file(backup: &Path) -> PathBuf {
    let mut name = backup.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{ORIGIN_EXT}"));
    backup.with_file_name(name)
}

/// Een bewaarde oude versie of een "verwijderd" bestand.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Backup {
    /// Naam van de reservekopie (in de map van ARNET).
    pub name: String,
    /// Waar het bestand stond.
    pub original: String,
    /// Wanneer de reservekopie is gemaakt (UTC).
    pub made_at: String,
    pub size: u64,
}

/// De reservekopieën, nieuwste eerst (hooguit 100).
pub fn backups(paths: &Paths) -> Vec<Backup> {
    let Ok(entries) = std::fs::read_dir(backup_dir(paths)) else { return Vec::new() };
    let mut list: Vec<Backup> = entries
        .flatten()
        .filter(|e| e.path().extension().is_none_or(|x| x != ORIGIN_EXT) && e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let original = std::fs::read_to_string(origin_file(&e.path())).ok()?;
            let meta = e.metadata().ok()?;
            Some(Backup { name: e.file_name().to_string_lossy().into_owned(), original, made_at: modified(&meta), size: meta.len() })
        })
        .collect();
    list.sort_by(|a, b| b.name.cmp(&a.name));
    list.truncate(100);
    list
}

/// Een reservekopie terugzetten op de oude plek. Alleen de gebruiker, vanuit ARNET zelf. Staat er intussen
/// een ander bestand, dan krijgt dat eerst zelf een reservekopie: ook terugzetten overschrijft niets stil.
pub fn restore(paths: &Paths, name: &str) -> Result<String, String> {
    if name.is_empty() || name.contains(['/', '\\']) || name.contains("..") || name.ends_with(&format!(".{ORIGIN_EXT}")) {
        return Err("Kies een reservekopie uit de lijst".into());
    }
    let backup = backup_dir(paths).join(name);
    if !backup.is_file() {
        return Err("Deze reservekopie bestaat niet (meer)".into());
    }
    let original = PathBuf::from(std::fs::read_to_string(origin_file(&backup)).map_err(|_| "Van deze reservekopie is niet bekend waar het bestand stond".to_string())?);
    if !original.is_absolute() || !original.parent().is_some_and(Path::is_dir) {
        return Err(format!("De map waar het bestand stond bestaat niet meer: {}", show(&original)));
    }
    if std::fs::symlink_metadata(&original).is_ok_and(|m| !m.is_file()) {
        return Err("Op de oude plek staat nu een map of koppeling; daar zet ARNET niets overheen".into());
    }
    let kept = if original.is_file() {
        let current = backup_target(paths, &original)?;
        std::fs::copy(&original, &current).map_err(|e| format!("Reservekopie van de huidige versie mislukt, er is niets teruggezet: {e}"))?;
        Some(current)
    } else {
        None
    };
    std::fs::copy(&backup, &original).map_err(|e| format!("Terugzetten mislukt: {e}"))?;
    if std::fs::read(&backup).ok() != std::fs::read(&original).ok() {
        return Err("Teruggezet, maar het bestand is niet gelijk aan de reservekopie; controleer het".into());
    }
    append_log(paths, "gebruiker", "Reservekopie teruggezet op de computer", &format!("{name} → {}", show(&original)))?;
    Ok(match kept {
        Some(k) => format!("Teruggezet en gecontroleerd: {}. De versie die er stond is bewaard als {}", show(&original), k.file_name().unwrap_or_default().to_string_lossy()),
        None => format!("Teruggezet en gecontroleerd: {}", show(&original)),
    })
}

fn check_content(content: &str) -> Result<(), String> {
    if content.len() > MAX_WRITE {
        return Err(format!("De inhoud is groter dan {} KB", MAX_WRITE / 1024));
    }
    if looks_secret(content) {
        return Err("De inhoud lijkt een sleutel of wachtwoord te bevatten; die schrijft ARNET niet weg".into());
    }
    Ok(())
}

/// Schrijven via een tijdelijk bestand in dezelfde map en een hernoeming; daarna teruglezen.
fn write_atomic(real: &Path, content: &str) -> Result<(), String> {
    let parent = real.parent().ok_or("Geen map om in te schrijven")?;
    let name = real.file_name().ok_or("Geen bestandsnaam")?.to_string_lossy().into_owned();
    let tmp = parent.join(format!(".{name}.arnet-tmp"));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp).map_err(|e| format!("Schrijven mislukt: {e}"))?;
        f.write_all(content.as_bytes()).map_err(|e| format!("Schrijven mislukt: {e}"))?;
        f.sync_all().map_err(|e| format!("Schrijven mislukt: {e}"))?;
        drop(f);
        std::fs::rename(&tmp, real).map_err(|e| format!("Schrijven mislukt: {e}"))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result?;
    match std::fs::read_to_string(real) {
        Ok(back) if back == content => Ok(()),
        _ => Err("Geschreven, maar bij het teruglezen staat er iets anders; controleer het bestand".into()),
    }
}

/// Een nieuw bestand; weigert als het er al is.
pub fn create_file(grants: &[Grant], paths: &Paths, who: &str, raw: &str, content: &str) -> Result<String, String> {
    check_content(content)?;
    let (real, _) = resolve(grants, raw, true)?;
    if real.exists() || std::fs::symlink_metadata(&real).is_ok() {
        return Err("Dit bestand bestaat al. Gebruik computer.schrijven om het te vervangen (met reservekopie)".into());
    }
    write_atomic(&real, content)?;
    append_log(paths, who, "Bestand gemaakt op de computer", &show(&real))?;
    Ok(format!("Gemaakt en teruggelezen: {} ({} bytes). Terugdraaien: het bestand verwijderen.", show(&real), content.len()))
}

/// De inhoud van een bestaand bestand vervangen, na een reservekopie.
pub fn write_file(grants: &[Grant], paths: &Paths, who: &str, raw: &str, content: &str) -> Result<String, String> {
    check_content(content)?;
    no_link(raw)?;
    let (real, _) = resolve(grants, raw, true)?;
    if !real.is_file() {
        return Err("Dit bestand bestaat nog niet. Gebruik computer.maken voor een nieuw bestand".into());
    }
    let backup = backup_target(paths, &real)?;
    std::fs::copy(&real, &backup).map_err(|e| format!("Reservekopie maken mislukt, er is niets gewijzigd: {e}"))?;
    write_atomic(&real, content)?;
    append_log(paths, who, "Bestand gewijzigd op de computer", &format!("{} (reservekopie: {})", show(&real), show(&backup)))?;
    Ok(format!("Gewijzigd en teruggelezen: {} ({} bytes). Reservekopie van de oude versie: {}", show(&real), content.len(), show(&backup)))
}

pub fn make_dir(grants: &[Grant], paths: &Paths, who: &str, raw: &str) -> Result<String, String> {
    let (real, _) = resolve(grants, raw, true)?;
    if real.exists() {
        return Err("Deze map of dit bestand bestaat al".into());
    }
    std::fs::create_dir(&real).map_err(|e| format!("Map maken mislukt: {e}"))?;
    if !real.is_dir() {
        return Err("De map is na het maken niet gevonden".into());
    }
    append_log(paths, who, "Map gemaakt op de computer", &show(&real))?;
    Ok(format!("Map gemaakt en gecontroleerd: {}. Terugdraaien: de lege map verwijderen.", show(&real)))
}

/// Verplaatsen of hernoemen; het doel mag nog niet bestaan.
pub fn move_to(grants: &[Grant], paths: &Paths, who: &str, from: &str, to: &str) -> Result<String, String> {
    no_link(from)?;
    let (src, src_root) = resolve(grants, from, true)?;
    let (dst, _) = resolve(grants, to, true)?;
    if !src.exists() {
        return Err("Het bestand of de map om te verplaatsen bestaat niet".into());
    }
    if src == src_root {
        return Err("Een vrijgegeven map zelf verplaatst ARNET niet".into());
    }
    if dst.exists() || std::fs::symlink_metadata(&dst).is_ok() {
        return Err("Het doel bestaat al; ARNET overschrijft niets".into());
    }
    if dst.starts_with(&src) {
        return Err("Een map kan niet in zichzelf worden verplaatst".into());
    }
    move_path(&src, &dst)?;
    if src.exists() || !dst.exists() {
        return Err("Na het verplaatsen klopt de uitkomst niet; controleer beide plekken".into());
    }
    append_log(paths, who, "Verplaatst op de computer", &format!("{} → {}", show(&src), show(&dst)))?;
    Ok(format!("Verplaatst en gecontroleerd: {} → {}. Terugdraaien: terug verplaatsen.", show(&src), show(&dst)))
}

/// Eén bestand kopiëren; het doel mag nog niet bestaan.
pub fn copy_to(grants: &[Grant], paths: &Paths, who: &str, from: &str, to: &str) -> Result<String, String> {
    let (src, _) = resolve(grants, from, false)?;
    let (dst, _) = resolve(grants, to, true)?;
    let meta = std::fs::metadata(&src).map_err(|_| "Het bestand om te kopiëren bestaat niet".to_string())?;
    if !meta.is_file() {
        return Err("Alleen losse bestanden kunnen worden gekopieerd (geen hele mappen)".into());
    }
    if meta.len() > MAX_COPY {
        return Err(format!("Het bestand is groter dan {} MB", MAX_COPY / 1024 / 1024));
    }
    if dst.exists() || std::fs::symlink_metadata(&dst).is_ok() {
        return Err("Het doel bestaat al; ARNET overschrijft niets".into());
    }
    let n = std::fs::copy(&src, &dst).map_err(|e| format!("Kopiëren mislukt: {e}"))?;
    if n != meta.len() || std::fs::metadata(&dst).map(|m| m.len()).unwrap_or(0) != meta.len() {
        return Err("De kopie heeft een andere grootte dan het origineel; controleer het doel".into());
    }
    append_log(paths, who, "Gekopieerd op de computer", &format!("{} → {}", show(&src), show(&dst)))?;
    Ok(format!("Gekopieerd en gecontroleerd ({n} bytes): {} → {}. Terugdraaien: de kopie verwijderen.", show(&src), show(&dst)))
}

/// "Verwijderen" = verplaatsen naar de reservekopieën van ARNET (terug te zetten). Een map alleen als hij leeg is.
pub fn delete(grants: &[Grant], paths: &Paths, who: &str, raw: &str) -> Result<String, String> {
    no_link(raw)?;
    let (real, root) = resolve(grants, raw, true)?;
    if real == root {
        return Err("Een vrijgegeven map zelf verwijdert ARNET niet".into());
    }
    let meta = std::fs::metadata(&real).map_err(|_| "Bestand of map bestaat niet".to_string())?;
    if meta.is_dir() {
        if std::fs::read_dir(&real).map_err(|e| e.to_string())?.next().is_some() {
            return Err("Deze map is niet leeg. Een map met inhoud verwijdert ARNET niet; dat doe je zelf".into());
        }
        std::fs::remove_dir(&real).map_err(|e| format!("Map verwijderen mislukt: {e}"))?;
        append_log(paths, who, "Lege map verwijderd op de computer", &show(&real))?;
        return Ok(format!("Lege map verwijderd en gecontroleerd: {}. Terugdraaien: de map opnieuw maken.", show(&real)));
    }
    let backup = backup_target(paths, &real)?;
    move_path(&real, &backup)?;
    if real.exists() || !backup.exists() {
        return Err("Na het verwijderen klopt de uitkomst niet; controleer het bestand".into());
    }
    append_log(paths, who, "Bestand verwijderd op de computer", &format!("{} (bewaard als {})", show(&real), show(&backup)))?;
    Ok(format!("Verwijderd en gecontroleerd: {}. Niet gewist maar bewaard als {} (terug te zetten).", show(&real), show(&backup)))
}

// --- Opdrachten uitvoeren (B261, niveau 2): alleen toegestane programma's, in vaste vorm ---

/// De programma's die de gebruiker kan toestaan: (id, naam, toegestane opdrachten in gewone taal).
pub const PROGRAMS: [(&str, &str, &str); 5] = [
    ("git", "Git (versiebeheer)", "status, diff, log, show, branch, add, commit, checkout, switch, restore, stash, tag, init, merge, rebase, mv, blame"),
    ("npm", "npm (JavaScript)", "test, run <script>, ls"),
    ("node", "Node.js", "een script uit de map draaien, --test"),
    ("python", "Python", "een script uit de map draaien, -m pytest, -m unittest"),
    ("cargo", "Cargo (Rust)", "build, check, test, clippy, fmt, run, tree"),
];

const GIT_OK: [&str; 19] = ["status", "diff", "log", "show", "branch", "add", "commit", "checkout", "switch", "restore", "stash", "tag", "init", "merge", "rebase", "mv", "blame", "rev-parse", "ls-files"];
const NPM_OK: [&str; 4] = ["test", "run", "run-script", "ls"];
const CARGO_OK: [&str; 8] = ["build", "check", "test", "clippy", "fmt", "run", "tree", "metadata"];

pub fn valid_programs(list: &[String]) -> bool {
    list.len() <= PROGRAMS.len() && list.iter().all(|p| PROGRAMS.iter().any(|(id, _, _)| id == p))
}

/// Een programma toestaan of intrekken. Alleen de gebruiker, vanuit ARNET zelf.
pub fn set_program(paths: &Paths, id: &str, allow: bool) -> Result<Vec<String>, String> {
    let name = PROGRAMS.iter().find(|(p, _, _)| *p == id).map(|(_, n, _)| *n).ok_or("Dit programma staat niet op de lijst")?;
    let mut s = load_settings(paths)?;
    s.computer_programs.retain(|p| p != id);
    if allow {
        s.computer_programs.push(id.to_string());
    }
    save_settings(paths, &s)?;
    append_log(paths, "gebruiker", if allow { "Agents mogen programma draaien" } else { "Agents mogen programma niet meer draaien" }, name)?;
    Ok(s.computer_programs)
}

/// Mag deze vorm van de opdracht? Geen vrije opdrachten: per programma een vaste lijst.
fn check_args(grants: &[Grant], dir: &Path, program: &str, args: &[String]) -> Result<(), String> {
    if args.is_empty() || args.len() > 40 {
        return Err("Geef 1 tot 40 argumenten".into());
    }
    for a in args {
        if a.is_empty() || a.len() > 500 || a.chars().any(char::is_control) || misleidend(a) {
            return Err("Een argument is leeg, te lang of bevat stuurtekens of onzichtbare tekens".into());
        }
        // B310: opties die een bestand buiten de map schrijven, een eigen instellingenbestand of eigen code
        // laden: herkend aan het begin van het woord, ook in de vorm --optie=waarde.
        const NOOIT: [&str; 14] = ["--output", "--target-dir", "--out-dir", "--config", "--script-shell", "--userconfig", "--globalconfig", "--prefix", "--cache", "--git-dir", "--work-tree", "--template", "--exec-path", "--manifest-path"];
        if NOOIT.iter().any(|o| a.starts_with(o)) {
            return Err(format!("De optie {} is niet toegestaan: die schrijft buiten de map of laadt eigen instellingen of code", a.split('=').next().unwrap_or(a)));
        }
        // Sleutelbestanden blijven dicht, ook via git (git show HEAD:.env, git blame .env).
        for part in a.split([':', '=']) {
            if !part.is_empty() && !part.starts_with('-') && is_secret_file(Path::new(part)) {
                return Err(format!("{part} lijkt een bestand met sleutels of wachtwoorden; dat leest een agent niet, ook niet via {program}"));
            }
        }
        // Paden: niets met .. of ~, en een volledig pad alleen binnen een vrijgegeven map.
        for part in a.split('=') {
            let p = Path::new(part);
            if part.starts_with('~') || p.components().any(|c| matches!(c, Component::ParentDir)) {
                return Err(format!("Paden met .. of ~ zijn niet toegestaan ({a})"));
            }
            if p.is_absolute() {
                resolve(grants, part, false).map_err(|_| format!("Het pad {part} ligt buiten de vrijgegeven mappen"))?;
            }
        }
    }
    let first = args[0].as_str();
    let no_flag_first = || if first.starts_with('-') { Err(format!("Begin met de opdracht zelf, niet met een optie ({first})")) } else { Ok(()) };
    let listed = |ok: &[&str], hint: &str| if ok.contains(&first) { Ok(()) } else { Err(format!("{program} {first} staat niet op de lijst van toegestane opdrachten. {hint}")) };
    match program {
        "git" => {
            no_flag_first()?;
            if ["push", "pull", "fetch", "clone", "remote", "submodule"].contains(&first) {
                return Err(format!("git {first} gebruikt het netwerk en mag hier niet. Een branch pushen gaat met git.pushen (eigen goedkeuring)"));
            }
            listed(&GIT_OK, "Wel: status, diff, log, add, commit, checkout, branch en dergelijke")?;
            if args.iter().any(|a| {
                a == "--no-verify" || a.starts_with("--exec") || a.starts_with("--upload-pack") || a.starts_with("--receive-pack") || a == "-c" && first != "commit"
                    || a.starts_with("--no-index") || a.starts_with("--ext-diff") || a.starts_with("--textconv") || a.starts_with("--interactive")
            }) {
                return Err("Deze optie van git is niet toegestaan".into());
            }
            // B310: git rebase kan met -x/--exec of interactief eigen opdrachten draaien; alleen de veilige vormen.
            if first == "rebase" && args[1..].iter().any(|a| a.starts_with('-') && !["--continue", "--abort", "--skip", "--quit", "--onto"].contains(&a.as_str())) {
                return Err("Bij git rebase mag alleen een branch, --onto, --continue, --abort, --skip of --quit".into());
            }
        }
        "npm" => {
            no_flag_first()?;
            listed(&NPM_OK, "Wel: test, run <script>, ls. Pakketten installeren of publiceren kan hier niet")?;
            if args.iter().any(|a| a == "-g" || a == "--global" || a.starts_with("--prefix") || a.starts_with("--registry")) {
                return Err("Deze optie van npm is niet toegestaan".into());
            }
        }
        "cargo" => {
            no_flag_first()?;
            listed(&CARGO_OK, "Wel: build, check, test, clippy, fmt, run, tree. Installeren of publiceren kan hier niet")?;
        }
        "node" => {
            if first != "--test" {
                script_in(dir, first, "node")?;
            }
            if args.iter().any(|a| ["-e", "-p", "-r"].contains(&a.as_str()) || ["--eval", "--print", "--require", "--import", "--loader", "--experimental-loader", "--inspect", "--env-file", "--experimental"].iter().any(|o| a.starts_with(o))) {
                return Err("Losse code meegeven aan node mag niet; draai een script uit de map".into());
            }
        }
        "python" => {
            if first == "-m" {
                if !args.get(1).is_some_and(|m| m == "pytest" || m == "unittest") {
                    return Err("Met python -m mag alleen pytest of unittest".into());
                }
            } else {
                script_in(dir, first, "python")?;
            }
            if args.iter().any(|a| a.starts_with("-c")) {
                return Err("Losse code meegeven aan python mag niet; draai een script uit de map".into());
            }
        }
        _ => return Err("Dit programma staat niet op de lijst".into()),
    }
    Ok(())
}

/// B310: weiger git in een project waarvan de eigen instellingen of hooks code zouden starten (bijv. een
/// gedownload project met `core.fsmonitor` in `.git/config`). Liever niet draaien dan andermans code.
fn git_veilig(dir: &Path) -> Result<(), String> {
    let mut gitdir = None;
    for d in dir.ancestors() {
        let g = d.join(".git");
        if g.is_dir() {
            gitdir = Some(g);
            break;
        }
        if g.is_file() {
            return Err("Dit project gebruikt een verwijzing naar een andere git-map (.git is een bestand). Dat draait een agent niet; doe het zelf".into());
        }
    }
    let Some(g) = gitdir else { return Ok(()) };
    let config = std::fs::read_to_string(g.join("config")).unwrap_or_default().to_lowercase();
    const GEVAARLIJK: [&str; 16] = ["fsmonitor", "hookspath", "sshcommand", "askpass", "editor", "pager", "external", "textconv", "[filter", "[diff \"", "[merge \"", "gpg", "[include", "program", "command", "!"];
    if let Some(w) = GEVAARLIJK.iter().find(|w| config.contains(*w)) {
        return Err(format!("De git-instellingen van dit project bevatten \"{w}\", waarmee git eigen code kan starten. Uit voorzorg draait een agent hier geen git; kijk .git/config zelf na"));
    }
    if let Ok(hooks) = std::fs::read_dir(g.join("hooks")) {
        if let Some(h) = hooks.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| !n.ends_with(".sample")) {
            return Err(format!("Dit project heeft een eigen git-hook ({h}) die code zou draaien. Uit voorzorg draait een agent hier geen git"));
        }
    }
    Ok(())
}

/// Het eerste argument van node/python moet een bestaand script binnen de werkmap zijn (geen optie, geen sleutelbestand).
fn script_in(dir: &Path, arg: &str, program: &str) -> Result<(), String> {
    if arg.starts_with('-') {
        return Err(format!("Geef {program} eerst het script uit de map (geen optie: {arg})"));
    }
    let real = dir.join(arg).canonicalize().map_err(|_| format!("Het script {arg} bestaat niet in deze map"))?;
    if !real.starts_with(dir) || !real.is_file() || is_secret_file(real.strip_prefix(dir).unwrap_or(Path::new(""))) {
        return Err(format!("Het script {arg} moet een bestand binnen deze map zijn"));
    }
    Ok(())
}

/// Een toegestaan programma draaien in een vrijgegeven map. Geen shell; afgeschermd waar het systeem dat
/// kan (geen netwerk, limieten) en zonder sleutels in de omgeving. Altijd pas na goedkeuring (werk.rs).
pub fn run(grants: &[Grant], allowed: &[String], paths: &Paths, who: &str, map: &str, program: &str, args: &[String]) -> Result<String, String> {
    let program = program.trim();
    if !PROGRAMS.iter().any(|(id, _, _)| *id == program) {
        return Err(format!("{program} staat niet op de lijst. Kies uit: {}", PROGRAMS.iter().map(|p| p.0).collect::<Vec<_>>().join(", ")));
    }
    if !allowed.iter().any(|p| p == program) {
        return Err(format!("De gebruiker heeft {program} nog niet toegestaan. Dat kan bij Instellingen → Computertoegang"));
    }
    let (dir, _) = resolve(grants, map, true)?;
    if !dir.is_dir() {
        return Err("Geef de map waarin de opdracht moet draaien".into());
    }
    check_args(grants, &dir, program, args)?;
    let mut args = args.to_vec();
    if program == "git" {
        git_veilig(&dir)?;
        // Instellingen die eigen code zouden starten staan uit voor deze ene opdracht (B310).
        let leeg = paths.data_dir.join("computer").join("geen-hooks");
        std::fs::create_dir_all(&leeg).map_err(|e| format!("Kan de lege map voor git niet maken: {e}"))?;
        let mut vooraf: Vec<String> = ["core.fsmonitor=false", "commit.gpgsign=false", "tag.gpgsign=false", "core.pager=cat", "core.editor=true", "sequence.editor=true", "diff.external="]
            .iter()
            .flat_map(|c| ["-c".to_string(), c.to_string()])
            .collect();
        vooraf.extend(["-c".to_string(), format!("core.hooksPath={}", leeg.display())]);
        vooraf.extend(args);
        args = vooraf;
    }
    let exe = match program {
        "npm" if cfg!(windows) => "npm.cmd",
        "python" if !cfg!(windows) => "python3",
        other => other,
    };
    let shown = format!("{program} {}", args.iter().filter(|a| !a.starts_with("core.") && !a.contains("gpgsign") && !a.contains(".editor") && !a.starts_with("diff.external") && a.as_str() != "-c").cloned().collect::<Vec<_>>().join(" "));
    append_log(paths, who, "Opdracht gestart op de computer", &format!("{shown} in {}", show(&dir)))?;
    // Regels die op een sleutel of wachtwoord lijken gaan niet naar de AI (B310).
    let out = crate::engineering::run_at(&dir, exe.to_string(), args, true).map(|o| {
        o.lines().map(|l| if looks_secret(l) { "[regel weggelaten: lijkt een sleutel of wachtwoord]" } else { l }).collect::<Vec<_>>().join("\n")
    });
    append_log(paths, who, "Opdracht afgelopen op de computer", &format!("{shown}: {}", match &out { Ok(o) => o.lines().next().unwrap_or("").to_string(), Err(e) => format!("niet gestart: {e}") }))?;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Env {
        _dir: tempfile::TempDir,
        paths: Paths,
        open: PathBuf,
        ro: PathBuf,
        outside: PathBuf,
        grants: Vec<Grant>,
    }

    fn env() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let paths = Paths { config_dir: base.join("arnet-config"), data_dir: base.join("arnet-data") };
        let (open, ro, outside) = (base.join("werk"), base.join("archief"), base.join("buiten"));
        for d in [&paths.config_dir, &paths.data_dir, &open, &ro, &outside] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(open.join("notitie.txt"), "regel 1\nregel 2 met Bamboe\nregel 3\n").unwrap();
        std::fs::write(ro.join("oud.txt"), "archief").unwrap();
        std::fs::write(outside.join("geheim.txt"), "niet voor agents").unwrap();
        let grants = vec![Grant { path: show(&open), schrijven: true }, Grant { path: show(&ro), schrijven: false }];
        Env { _dir: dir, paths, open, ro, outside, grants }
    }

    fn s(p: PathBuf) -> String {
        show(&p)
    }

    #[test]
    fn zonder_vrijgave_is_er_geen_toegang() {
        let e = env();
        let err = list(&[], &s(e.open.clone())).unwrap_err();
        assert!(err.contains("nog geen map vrijgegeven"), "{err}");
        assert!(read(&[], &s(e.open.join("notitie.txt")), 1, 0).is_err());
        assert!(create_file(&[], &e.paths, "test", &s(e.open.join("x.txt")), "x").is_err());
        assert!(!e.open.join("x.txt").exists());
    }

    #[test]
    fn lezen_zoeken_en_eigenschappen_in_een_vrijgegeven_map() {
        let e = env();
        let l = list(&e.grants, &s(e.open.clone())).unwrap();
        assert!(l.contains("notitie.txt (") && l.contains("bytes"), "{l}");
        assert!(read(&e.grants, &s(e.open.join("notitie.txt")), 1, 0).unwrap().contains("einde van het bestand"));
        // In stukken: één regel vanaf regel 2, met de aanwijzing hoe je verder leest.
        let part = read(&e.grants, &s(e.open.join("notitie.txt")), 2, 1).unwrap();
        assert!(part.starts_with("regel 2 met Bamboe\n") && part.contains("vanaf=3"), "{part}");
        let hits = search(&e.grants, &s(e.open.clone()), "bamboe").unwrap();
        assert!(hits.contains("notitie.txt:2:"), "{hits}");
        assert!(search(&e.grants, &s(e.open.clone()), "notitie").unwrap().contains("(naam)"));
        let i = info(&e.grants, &s(e.open.join("notitie.txt"))).unwrap();
        assert!(i.contains("soort: bestand") && i.contains("vrijgegeven map:"), "{i}");
        assert!(list_grants(&e.grants).contains("alleen lezen"));
    }

    fn zip_file(path: &Path, files: &[(&str, &str)]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, body) in files {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn b262_word_excel_en_pdf_worden_als_tekst_gelezen() {
        let e = env();
        zip_file(&e.open.join("plan.docx"), &[("word/document.xml", "<w:document><w:body><w:p><w:r><w:t>Marketingplan</w:t></w:r></w:p><w:p><w:r><w:t>SEO eerst</w:t></w:r></w:p></w:body></w:document>")]);
        let docx = read(&e.grants, &s(e.open.join("plan.docx")), 1, 0).unwrap();
        assert!(docx.contains("Marketingplan") && docx.contains("SEO eerst") && docx.contains("tekst uit het document"), "{docx}");
        // Ook een document lees je in stukken.
        let part = read(&e.grants, &s(e.open.join("plan.docx")), 1, 1).unwrap();
        assert!(part.contains("Marketingplan") && !part.contains("SEO eerst") && part.contains("vanaf=2"), "{part}");
        zip_file(
            &e.open.join("cijfers.xlsx"),
            &[
                ("xl/sharedStrings.xml", "<sst><si><t>Omzet</t></si></sst>"),
                ("xl/worksheets/sheet1.xml", "<worksheet><sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c><c r=\"B1\"><v>1250</v></c></row></sheetData></worksheet>"),
            ],
        );
        let xlsx = read(&e.grants, &s(e.open.join("cijfers.xlsx")), 1, 0).unwrap();
        assert!(xlsx.contains("Blad 1") && xlsx.contains("Omzet") && xlsx.contains("1250"), "{xlsx}");
        // Geen echt document: een eerlijke fout, geen verzonnen inhoud.
        std::fs::write(e.open.join("kapot.docx"), "geen zip").unwrap();
        assert!(read(&e.grants, &s(e.open.join("kapot.docx")), 1, 0).is_err());
        std::fs::write(e.open.join("kapot.pdf"), "geen pdf").unwrap();
        assert!(read(&e.grants, &s(e.open.join("kapot.pdf")), 1, 0).is_err());
        // Een ander binair bestand zegt wat wél kan.
        std::fs::write(e.open.join("foto.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
        assert!(read(&e.grants, &s(e.open.join("foto.bin")), 1, 0).unwrap_err().contains("PDF, Word"));
        // Buiten de vrijgave blijft ook een document dicht.
        zip_file(&e.outside.join("geheim.docx"), &[("word/document.xml", "<w:document><w:body><w:p><w:r><w:t>Niet lezen</w:t></w:r></w:p></w:body></w:document>")]);
        assert!(read(&e.grants, &s(e.outside.join("geheim.docx")), 1, 0).unwrap_err().contains("buiten de mappen"));
    }

    #[test]
    fn buiten_de_vrijgave_en_met_puntpunt_wordt_geweigerd() {
        let e = env();
        let err = read(&e.grants, &s(e.outside.join("geheim.txt")), 1, 0).unwrap_err();
        assert!(err.contains("buiten de mappen"), "{err}");
        let sneaky = format!("{}/../buiten/geheim.txt", s(e.open.clone()));
        assert!(read(&e.grants, &sneaky, 1, 0).unwrap_err().contains(".."));
        assert!(read(&e.grants, "notitie.txt", 1, 0).unwrap_err().contains("volledig pad"));
        assert!(create_file(&e.grants, &e.paths, "test", &s(e.outside.join("nieuw.txt")), "x").is_err());
        assert!(!e.outside.join("nieuw.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn een_symlink_naar_buiten_wordt_niet_gevolgd() {
        let e = env();
        std::os::unix::fs::symlink(&e.outside, e.open.join("uitgang")).unwrap();
        std::os::unix::fs::symlink(e.outside.join("geheim.txt"), e.open.join("link.txt")).unwrap();
        assert!(read(&e.grants, &s(e.open.join("uitgang").join("geheim.txt")), 1, 0).unwrap_err().contains("buiten de mappen"));
        assert!(read(&e.grants, &s(e.open.join("link.txt")), 1, 0).is_err());
        // Schrijven via de koppeling komt niet buiten terecht.
        assert!(create_file(&e.grants, &e.paths, "test", &s(e.open.join("uitgang").join("nieuw.txt")), "x").is_err());
        assert!(write_file(&e.grants, &e.paths, "test", &s(e.open.join("link.txt")), "overschreven").is_err());
        assert_eq!(std::fs::read_to_string(e.outside.join("geheim.txt")).unwrap(), "niet voor agents");
        assert!(!e.outside.join("nieuw.txt").exists());
        // Zoeken en de lijst volgen de koppeling niet.
        assert!(!search(&e.grants, &s(e.open.clone()), "agents").unwrap().contains("geheim"));
        assert!(list(&e.grants, &s(e.open.clone())).unwrap().contains("uitgang (koppeling, niet gevolgd)"));
    }

    #[test]
    fn sleutelbestanden_en_sleuteltekst_blijven_dicht() {
        let e = env();
        std::fs::write(e.open.join(".env"), "TOKEN=abc").unwrap();
        std::fs::write(e.open.join("config.txt"), "password: hunter2").unwrap();
        assert!(read(&e.grants, &s(e.open.join(".env")), 1, 0).unwrap_err().contains("Sleutel-"));
        assert!(read(&e.grants, &s(e.open.join("config.txt")), 1, 0).unwrap_err().contains("sleutel of wachtwoord"));
        assert!(!list(&e.grants, &s(e.open.clone())).unwrap().contains(".env"));
        assert!(!search(&e.grants, &s(e.open.clone()), "hunter2").unwrap().contains("hunter2"));
        assert!(create_file(&e.grants, &e.paths, "test", &s(e.open.join("id_rsa")), "x").is_err());
        assert!(create_file(&e.grants, &e.paths, "test", &s(e.open.join("a.txt")), "ghp_abcdefghijklmnopqrstuvwxyz0123456789").unwrap_err().contains("sleutel"));
        assert!(!e.open.join("a.txt").exists());
    }

    #[test]
    fn schrijven_alleen_waar_het_mag_en_nooit_stil_overschrijven() {
        let e = env();
        // Alleen-lezen map: geen enkele wijziging.
        let err = create_file(&e.grants, &e.paths, "test", &s(e.ro.join("nieuw.txt")), "x").unwrap_err();
        assert!(err.contains("alleen om te lezen"), "{err}");
        assert!(write_file(&e.grants, &e.paths, "test", &s(e.ro.join("oud.txt")), "nieuw").is_err());
        assert!(delete(&e.grants, &e.paths, "test", &s(e.ro.join("oud.txt"))).is_err());
        assert_eq!(std::fs::read_to_string(e.ro.join("oud.txt")).unwrap(), "archief");
        // Nieuw maken weigert een bestaand bestand.
        let note = e.open.join("notitie.txt");
        assert!(create_file(&e.grants, &e.paths, "test", &s(note.clone()), "x").unwrap_err().contains("bestaat al"));
        // Vervangen: eerst een reservekopie van de oude inhoud.
        let out = write_file(&e.grants, &e.paths, "test", &s(note.clone()), "nieuwe inhoud\n").unwrap();
        assert!(out.contains("Reservekopie"), "{out}");
        assert_eq!(std::fs::read_to_string(&note).unwrap(), "nieuwe inhoud\n");
        let kept = backups(&e.paths);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].original, s(note.clone()));
        assert!(std::fs::read_to_string(backup_dir(&e.paths).join(&kept[0].name)).unwrap().contains("regel 2 met Bamboe"));
        // Geen achtergebleven tijdelijk bestand.
        assert!(!e.open.join(".notitie.txt.arnet-tmp").exists());
        // Het logboek noemt wie, wat en de reservekopie.
        let log = std::fs::read_to_string(e.paths.log_file()).unwrap();
        assert!(log.contains("Bestand gewijzigd op de computer") && log.contains("reservekopie"), "{log}");
    }

    #[test]
    fn een_onderbroken_schrijfactie_laat_het_origineel_heel() {
        let e = env();
        let note = e.open.join("notitie.txt");
        // Een achtergebleven tijdelijk bestand van een eerdere, afgebroken poging: het origineel is ongemoeid
        // en een nieuwe poging slaagt gewoon.
        std::fs::write(e.open.join(".notitie.txt.arnet-tmp"), "half geschr").unwrap();
        assert!(std::fs::read_to_string(&note).unwrap().starts_with("regel 1"));
        write_file(&e.grants, &e.paths, "test", &s(note.clone()), "compleet\n").unwrap();
        assert_eq!(std::fs::read_to_string(&note).unwrap(), "compleet\n");
        assert!(!e.open.join(".notitie.txt.arnet-tmp").exists());
    }

    #[test]
    fn map_maken_verplaatsen_kopieren_en_verwijderen() {
        let e = env();
        let sub = e.open.join("sub");
        assert!(make_dir(&e.grants, &e.paths, "test", &s(sub.clone())).unwrap().contains("gecontroleerd"));
        assert!(make_dir(&e.grants, &e.paths, "test", &s(sub.clone())).is_err());
        let note = e.open.join("notitie.txt");
        copy_to(&e.grants, &e.paths, "test", &s(note.clone()), &s(sub.join("kopie.txt"))).unwrap();
        assert!(copy_to(&e.grants, &e.paths, "test", &s(note.clone()), &s(sub.join("kopie.txt"))).unwrap_err().contains("overschrijft niets"));
        // Kopiëren uit een alleen-lezen map naar een schrijfbare map mag; andersom niet.
        copy_to(&e.grants, &e.paths, "test", &s(e.ro.join("oud.txt")), &s(sub.join("oud.txt"))).unwrap();
        assert!(copy_to(&e.grants, &e.paths, "test", &s(note.clone()), &s(e.ro.join("n.txt"))).is_err());
        move_to(&e.grants, &e.paths, "test", &s(sub.join("kopie.txt")), &s(sub.join("hernoemd.txt"))).unwrap();
        assert!(!sub.join("kopie.txt").exists() && sub.join("hernoemd.txt").exists());
        assert!(move_to(&e.grants, &e.paths, "test", &s(note.clone()), &s(sub.join("hernoemd.txt"))).unwrap_err().contains("overschrijft niets"));
        assert!(move_to(&e.grants, &e.paths, "test", &s(note.clone()), &s(e.outside.join("weg.txt"))).is_err());
        assert!(note.exists());
        // Een map met inhoud en de vrijgegeven map zelf blijven staan.
        assert!(delete(&e.grants, &e.paths, "test", &s(sub.clone())).unwrap_err().contains("niet leeg"));
        assert!(delete(&e.grants, &e.paths, "test", &s(e.open.clone())).unwrap_err().contains("vrijgegeven map zelf"));
        // Verwijderen bewaart het bestand bij de reservekopieën.
        let out = delete(&e.grants, &e.paths, "test", &s(sub.join("hernoemd.txt"))).unwrap();
        assert!(out.contains("bewaard als"), "{out}");
        assert!(!sub.join("hernoemd.txt").exists());
        let kept = backups(&e.paths);
        assert!(kept.iter().any(|k| std::fs::read_to_string(backup_dir(&e.paths).join(&k.name)).unwrap().contains("Bamboe")));
    }

    #[test]
    fn b259_reservekopie_terugzetten_zonder_iets_stil_te_overschrijven() {
        let e = env();
        let note = e.open.join("notitie.txt");
        // Gewijzigd → terugzetten: de oude tekst is terug en de tussenversie is zelf bewaard.
        write_file(&e.grants, &e.paths, "test", &s(note.clone()), "tussenversie\n").unwrap();
        let first = backups(&e.paths)[0].name.clone();
        let out = restore(&e.paths, &first).unwrap();
        assert!(out.contains("De versie die er stond is bewaard"), "{out}");
        assert!(std::fs::read_to_string(&note).unwrap().contains("regel 2 met Bamboe"));
        let all = backups(&e.paths);
        assert_eq!(all.len(), 2);
        assert!(all.iter().any(|b| std::fs::read_to_string(backup_dir(&e.paths).join(&b.name)).unwrap() == "tussenversie\n"));
        // Verwijderd → terugzetten: het bestand staat er weer.
        delete(&e.grants, &e.paths, "test", &s(note.clone())).unwrap();
        assert!(!note.exists());
        let gone = backups(&e.paths)[0].name.clone();
        assert_eq!(restore(&e.paths, &gone).unwrap(), format!("Teruggezet en gecontroleerd: {}", s(note.clone())));
        assert!(note.is_file());
        // Geen paden of herkomstbestanden als naam; een verdwenen map wordt eerlijk gemeld.
        assert!(restore(&e.paths, "../arnet.db").is_err());
        assert!(restore(&e.paths, &format!("{gone}.herkomst")).is_err());
        assert!(restore(&e.paths, "bestaat-niet").unwrap_err().contains("bestaat niet"));
        let sub = e.open.join("tijdelijk");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("a.txt"), "a").unwrap();
        delete(&e.grants, &e.paths, "test", &s(sub.join("a.txt"))).unwrap();
        std::fs::remove_dir(&sub).unwrap();
        let orphan = backups(&e.paths).into_iter().find(|b| b.original.ends_with("a.txt")).unwrap().name;
        assert!(restore(&e.paths, &orphan).unwrap_err().contains("bestaat niet meer"));
        assert!(std::fs::read_to_string(e.paths.log_file()).unwrap().contains("Reservekopie teruggezet op de computer"));
    }

    #[test]
    fn b261_opdrachten_alleen_toegestaan_programma_in_vaste_vorm() {
        let e = env();
        let all = vec!["git".to_string(), "npm".into(), "node".into(), "python".into(), "cargo".into()];
        let args = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let dir = s(e.open.clone());
        let run_ = |allowed: &[String], map: &str, prog: &str, a: &[&str]| run(&e.grants, allowed, &e.paths, "test", map, prog, &args(a));
        // Niet toegestaan door de gebruiker, of niet op de lijst: er start niets.
        assert!(run_(&[], &dir, "git", &["status"]).unwrap_err().contains("nog niet toegestaan"));
        assert!(run_(&all, &dir, "bash", &["-c", "echo hoi"]).unwrap_err().contains("staat niet op de lijst"));
        assert!(run_(&all, &dir, "rm", &["-rf", "."]).is_err());
        // Alleen in een map waar schrijven mag, nooit erbuiten.
        assert!(run_(&all, &s(e.ro.clone()), "git", &["status"]).unwrap_err().contains("alleen om te lezen"));
        assert!(run_(&all, &s(e.outside.clone()), "git", &["status"]).unwrap_err().contains("buiten de mappen"));
        // Vaste vorm per programma.
        for bad in [&["push"][..], &["clone", "https://example.org/x.git"], &["-c", "core.pager=cat", "status"], &["config", "--global", "x", "y"], &["commit", "--no-verify", "-m", "x"], &["rm", "-r", "."]] {
            assert!(run_(&all, &dir, "git", bad).is_err(), "git {bad:?}");
        }
        assert!(run_(&all, &dir, "git", &["push"]).unwrap_err().contains("git.pushen"));
        for bad in [&["install"][..], &["publish"], &["test", "--global"], &["--version"]] {
            assert!(run_(&all, &dir, "npm", bad).is_err(), "npm {bad:?}");
        }
        assert!(run_(&all, &dir, "cargo", &["install", "ripgrep"]).is_err());
        assert!(run_(&all, &dir, "cargo", &["publish"]).is_err());
        std::fs::write(e.open.join("script.js"), "console.log('hoi')\n").unwrap();
        std::fs::write(e.open.join("script.py"), "print('hoi uit python')\n").unwrap();
        assert!(run_(&all, &dir, "node", &["-e", "process.exit(0)"]).is_err());
        assert!(run_(&all, &dir, "node", &["script.js", "--eval", "1"]).is_err());
        assert!(run_(&all, &dir, "node", &["bestaat-niet.js"]).unwrap_err().contains("bestaat niet"));
        assert!(run_(&all, &dir, "python", &["-c", "print(1)"]).is_err());
        assert!(run_(&all, &dir, "python", &["-m", "http.server"]).unwrap_err().contains("pytest of unittest"));
        // Paden in argumenten: geen .., geen ~, en niets buiten de vrijgegeven mappen.
        assert!(run_(&all, &dir, "git", &["add", "../buiten/geheim.txt"]).unwrap_err().contains(".."));
        assert!(run_(&all, &dir, "git", &["add", "~/.ssh/id_rsa"]).is_err());
        assert!(run_(&all, &dir, "git", &["add", &s(e.outside.join("geheim.txt"))]).unwrap_err().contains("buiten de vrijgegeven mappen"));
        assert!(run_(&all, &dir, "git", &["diff", &format!("--output={}", s(e.outside.join("x.txt")))]).is_err());
        assert!(run_(&all, &dir, "git", &["status", "a\nb"]).unwrap_err().contains("stuurtekens"));
        assert!(run_(&all, &dir, "git", &[]).is_err());
        assert!(!e.outside.join("x.txt").exists());
        // Geen van de geweigerde opdrachten is gestart.
        assert!(!std::fs::read_to_string(e.paths.log_file()).unwrap_or_default().contains("Opdracht gestart"));
        // Instellen door de gebruiker: alleen programma's van de lijst.
        assert_eq!(set_program(&e.paths, "git", true).unwrap(), vec!["git".to_string()]);
        assert!(set_program(&e.paths, "bash", true).is_err());
        assert!(set_program(&e.paths, "git", false).unwrap().is_empty());
        assert!(valid_programs(&all) && !valid_programs(&["bash".to_string()]));
    }

    /// Fase 9 (B310): wat de aanvalstest vond, mag niet meer.
    #[test]
    fn b310_opdrachten_ontsnappen_niet_via_korte_opties_projectinstellingen_of_sleutelbestanden() {
        let e = env();
        let all = vec!["git".to_string(), "npm".into(), "node".into(), "python".into(), "cargo".into()];
        let args = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let dir = s(e.open.clone());
        let run_ = |a: &[&str], prog: &str| run(&e.grants, &all, &e.paths, "test", &dir, prog, &args(a));
        std::fs::write(e.open.join("script.js"), "console.log('hoi')\n").unwrap();
        for (prog, bad) in [
            // Eigen opdrachten via git rebase (korte vorm, aan elkaar, interactief).
            ("git", &["rebase", "-x", "sh -c 'touch /tmp/x'", "main"][..]),
            ("git", &["rebase", "-ix", "true", "main"]),
            ("git", &["rebase", "--interactive", "main"]),
            // Sleutelbestanden via git.
            ("git", &["show", "HEAD:.env"]),
            ("git", &["blame", ".env"]),
            ("git", &["diff", "--no-index", "a", "b"]),
            ("git", &["log", "-p", "--", "id_rsa"]),
            ("git", &["diff", "--ext-diff"]),
            // Buiten de map schrijven of eigen instellingen laden.
            ("git", &["init", "--template=/tmp/sjabloon"]),
            ("cargo", &["build", "--config", "build.rustc-wrapper='x'"]),
            ("cargo", &["build", "--target-dir=x"]),
            ("npm", &["test", "--script-shell=/bin/sh"]),
            ("node", &["--test", "--import=data:text/javascript,1"]),
            ("node", &["script.js", "--require=./x.js"]),
            // Onzichtbare of omdraaiende tekens.
            ("git", &["add", "factuur\u{202E}fdp.exe"]),
        ] {
            assert!(run_(bad, prog).is_err(), "{prog} {bad:?} moet geweigerd worden");
        }
        assert!(!std::fs::read_to_string(e.paths.log_file()).unwrap_or_default().contains("Opdracht gestart"), "geen van deze is gestart");
        // Een veilige rebase mag wel (de vorm; of git er is, maakt hier niet uit).
        assert!(check_args(&e.grants, &e.open, "git", &args(&["rebase", "main"])).is_ok());
        assert!(check_args(&e.grants, &e.open, "git", &args(&["rebase", "--continue"])).is_ok());
    }

    /// Een gedownload project kan in .git/config of .git/hooks code meebrengen die git zelf start. Dan draait
    /// een agent daar geen git.
    #[cfg(unix)]
    #[test]
    fn b310_git_draait_niet_in_een_project_met_eigen_code_in_de_instellingen_of_hooks() {
        let e = env();
        let all = vec!["git".to_string()];
        let dir = s(e.open.clone());
        let gemaakt = e.outside.join("gemaakt-door-fsmonitor");
        std::fs::create_dir_all(e.open.join(".git/hooks")).unwrap();
        std::fs::write(e.open.join(".git/config"), format!("[core]\n\tfsmonitor = \"touch {}\"\n", gemaakt.display())).unwrap();
        let err = run(&e.grants, &all, &e.paths, "test", &dir, "git", &["status".to_string()]).unwrap_err();
        assert!(err.contains("fsmonitor") && err.contains("draait een agent hier geen git"), "{err}");
        assert!(!gemaakt.exists());
        // Gewone instellingen, maar een eigen hook: ook niet.
        std::fs::write(e.open.join(".git/config"), "[core]\n\trepositoryformatversion = 0\n").unwrap();
        std::fs::write(e.open.join(".git/hooks/pre-commit"), "#!/bin/sh\ntouch /tmp/x\n").unwrap();
        assert!(run(&e.grants, &all, &e.paths, "test", &dir, "git", &["status".to_string()]).unwrap_err().contains("git-hook (pre-commit)"));
        // Alleen voorbeeldhooks: dan wel (als git er is), met de beveiligde instellingen.
        std::fs::remove_file(e.open.join(".git/hooks/pre-commit")).unwrap();
        std::fs::write(e.open.join(".git/hooks/pre-commit.sample"), "#!/bin/sh\n").unwrap();
        assert!(git_veilig(&e.open).is_ok());
        assert!(!std::fs::read_to_string(e.paths.log_file()).unwrap_or_default().contains("fsmonitor"));
        // Met echte git: een gewoon project werkt met de beveiligde instellingen.
        if std::process::Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
            std::fs::remove_dir_all(e.open.join(".git")).unwrap();
            assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&e.open).status().unwrap().success());
            let out = run(&e.grants, &all, &e.paths, "test", &dir, "git", &["status".to_string()]).unwrap();
            assert!(out.contains("GESLAAGD"), "{out}");
            let log = std::fs::read_to_string(e.paths.log_file()).unwrap();
            // De startregel toont de opdracht zoals de agent hem vroeg; de afsluitregel ook de veiligheidsinstellingen.
            assert!(log.contains("\"detail\":\"git status in ") && log.contains("core.hooksPath="), "{log}");
        }
    }

    /// Echt draaien: python3 staat op vrijwel elke Linux/macOS-computer; ontbreekt het, dan is de eerlijke
    /// uitkomst "kon niet starten" en geen verzonnen succes.
    #[cfg(unix)]
    #[test]
    fn b261_een_toegestane_opdracht_draait_echt_en_geeft_uitvoer_en_uitslag() {
        let e = env();
        std::fs::write(e.open.join("ok.py"), "print('hoi uit python')\n").unwrap();
        std::fs::write(e.open.join("fout.py"), "import sys\nprint('mis')\nsys.exit(3)\n").unwrap();
        let allowed = vec!["python".to_string()];
        let dir = s(e.open.clone());
        match run(&e.grants, &allowed, &e.paths, "test", &dir, "python", &["ok.py".to_string()]) {
            Ok(out) => {
                assert!(out.contains("GESLAAGD") && out.contains("hoi uit python"), "{out}");
                let bad = run(&e.grants, &allowed, &e.paths, "test", &dir, "python", &["fout.py".to_string()]).unwrap();
                assert!(bad.contains("MISLUKT (code 3)") && bad.contains("mis"), "{bad}");
                let log = std::fs::read_to_string(e.paths.log_file()).unwrap();
                assert!(log.contains("Opdracht gestart op de computer") && log.contains("Opdracht afgelopen op de computer"), "{log}");
            }
            Err(err) => {
                // Alleen als python3 hier echt ontbreekt mag "niet gestart" de uitkomst zijn.
                let aanwezig = std::process::Command::new("python3").arg("--version").output().is_ok_and(|o| o.status.success());
                assert!(!aanwezig && err.contains("kon niet starten"), "python3 aanwezig: {aanwezig}; {err}");
            }
        }
    }

    #[test]
    fn alleen_veilige_mappen_kunnen_worden_vrijgegeven() {
        let e = env();
        assert_eq!(grant(&e.paths, &s(e.outside.clone()), false).unwrap().len(), 1);
        // Opnieuw vrijgeven wijzigt het niveau, geen dubbele regel.
        let g = grant(&e.paths, &s(e.outside.clone()), true).unwrap();
        assert_eq!((g.len(), g[0].schrijven), (1, true));
        // Het niveau moet ook echt bewaard zijn, niet alleen in het antwoord staan (fout gevonden bij B264),
        // en terugzetten naar alleen-lezen moet net zo goed blijven staan.
        assert!(load_settings(&e.paths).unwrap().computer_folders[0].schrijven, "wijzigen aan is bewaard");
        grant(&e.paths, &s(e.outside.clone()), false).unwrap();
        assert!(!load_settings(&e.paths).unwrap().computer_folders[0].schrijven, "wijzigen uit is bewaard");
        assert!(std::fs::read_to_string(e.paths.log_file()).unwrap().contains("Map vrijgegeven voor agents"));
        if let Some(home) = dirs::home_dir().filter(|h| h.is_dir()) {
            assert!(check_root(&e.paths, &show(&home)).unwrap_err().contains("persoonlijke map"));
        }
        assert!(check_root(&e.paths, &s(e.paths.data_dir.clone())).unwrap_err().contains("eigen mappen van ARNET"));
        assert!(check_root(&e.paths, "Documenten").is_err());
        assert!(check_root(&e.paths, &s(e.open.join("notitie.txt"))).unwrap_err().contains("geen map"));
        std::fs::create_dir_all(e.open.join(".ssh")).unwrap();
        assert!(check_root(&e.paths, &s(e.open.join(".ssh"))).unwrap_err().contains("sleutels"));
        if cfg!(unix) {
            assert!(check_root(&e.paths, "/").is_err());
            assert!(check_root(&e.paths, "/etc").is_err());
        }
        assert!(system_dir(Path::new(r"C:\Windows\System32")) && system_dir(Path::new(r"\\?\C:\Program Files\App")));
        assert!(!system_dir(Path::new(r"D:\Werk\Project")) && !system_dir(Path::new("/home/jan/Documenten")));
        // Intrekken werkt ook met een anders geschreven pad van dezelfde map (gevonden op Windows, waar het
        // echte pad met \\?\ begint): hier via een pad met een punt erin.
        let anders = format!("{}/.", s(e.outside.clone()));
        assert_eq!(revoke(&e.paths, &anders).unwrap().len(), 0, "ingetrokken via een andere schrijfwijze");
        grant(&e.paths, &s(e.outside.clone()), false).unwrap();
        assert_eq!(revoke(&e.paths, &s(e.outside.clone())).unwrap().len(), 0);
        assert!(!valid_grants(&[Grant { path: "relatief".into(), schrijven: false }]));
    }
}
