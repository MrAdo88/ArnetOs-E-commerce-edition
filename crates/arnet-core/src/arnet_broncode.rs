//! ArnetOS eigen broncode (B245): geeft ARIA en het team echt bewustzijn van de eigen software
//! en laat aanpassingen direct (na expliciete goedkeuring van de gebruiker) uitvoeren in de lokale
//! ArnetOS-broncodemap — altijd met automatische back-up, exacte diff en 1-klik herstel.
//!
//! Veiligheidsregels (CLAUDE.md §3):
//! - Lezen (overzicht, bestanden, code lezen, zoeken, git-diff): altijd veilig en zonder sleutels.
//! - Schrijven/aanpassen: **nooit** zonder expliciete goedkeuring (`confirmed = true` of via
//!   Goedkeuringen in de takenmotor), **nooit** als de noodstop aan staat, **nooit** buiten de
//!   broncodemap (geen `..`, geen symlinks), **nooit** sleutels of `.github/workflows`.
//! - Vóór elke directe schrijfactie wordt automatisch een tijdgestempelde back-up opgeslagen in
//!   `<data_dir>/arnet-code-backups/<backup_id>/` die direct terug te zetten is.
//! - Alles staat in het actielogboek.

use crate::engineering::{check_within, is_secret_file, MAX_FILE, SKIP_DIRS};
use crate::geheugen::looks_secret;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_LIST: usize = 300;
const MAX_HITS: usize = 50;
// Live test 18-12: 256 KB sloot precies de bestanden uit waar ARIA het vaakst moet zijn (assistent.rs 538 KB, werk.rs
// 471 KB, mock.ts 737 KB): elk voorstel daarin gaf "Resultaat te groot". 1 MB dekt ze met ruimte.
const MAX_WRITE: usize = 1024 * 1024;

static BACKUP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SourceStatus {
    pub found: bool,
    pub root: String,
    pub version: String,
    pub branch: String,
    pub core_modules: usize,
    pub ui_pages: usize,
    pub dirty_files: usize,
    pub summary: String,
    pub error: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EditReport {
    pub task_id: String,
    pub path: String,
    /// "toegestaan", "bevestigen", "noodstop" of "geblokkeerd"
    pub permission: String,
    /// "klaar", "niet_uitgevoerd" of "mislukt"
    pub state: String,
    pub verified: bool,
    pub sensitive_warning: String,
    pub diff: String,
    pub backup_id: String,
    pub message: String,
    pub error: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BackupEntry {
    pub backup_id: String,
    pub path: String,
    pub existed: bool,
    pub reason: String,
    pub created_at: String,
    /// B420: de werkmap van een lokale sessie waar dit bestand in staat; leeg = de ArnetOS-broncode.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub map: String,
}

/// B420: waar een wijziging plaatsvindt: in de eigen ArnetOS-broncode of in de werkmap van een lokale sessie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doel {
    ArnetOs,
    Werkmap,
}

/// Toonbaar pad (zonder het Windows-voorvoegsel `\\?\`), zoals het in een back-up wordt bewaard.
pub fn toonpad(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

/// Herkent of `dir` de hoofdmap van de ArnetOS-broncode is.
pub fn is_arnet_repo(dir: &Path) -> bool {
    dir.join("crates").join("arnet-core").join("Cargo.toml").is_file()
        && dir.join("apps").join("command-center").join("package.json").is_file()
}

fn find_upward(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    for _ in 0..7 {
        let p = cur?;
        if is_arnet_repo(p) {
            return p.canonicalize().ok();
        }
        cur = p.parent();
    }
    None
}

/// B456: een gekozen of gesleepte map omzetten naar de echte ArnetOS-broncodemap. Werkt ook als je een map
/// erboven sleept (bijv. de uitgepakte ZIP met één submap erin) of een map erin (bijv. `crates/arnet-core`).
/// Leest alleen; wijzigt niets.
pub fn locate(dir: &Path) -> Result<PathBuf, String> {
    let shown = dir.display().to_string();
    if !dir.is_dir() {
        return Err(format!("{shown} is geen map (sleep of kies de map met de broncode, niet een los bestand)"));
    }
    if let Some(found) = find_upward(dir) {
        return Ok(found);
    }
    // Zelfde regel als bij het automatisch zoeken (B380, `nested_repo`): precies één submap met de broncode.
    if let Some(inner) = nested_repo(dir) {
        return Ok(inner);
    }
    let n = std::fs::read_dir(dir)
        .map_err(|e| format!("Map {shown} niet leesbaar: {e}"))?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && is_arnet_repo(&e.path()))
        .count();
    if n > 1 {
        return Err(format!("In {shown} staan {n} ArnetOS-broncodemappen; kies de juiste zelf"));
    }
    Err(format!("In {shown} staat geen ArnetOS-broncode (verwacht crates/arnet-core en apps/command-center)"))
}

/// B456: de gekozen of gesleepte map instellen als ArnetOS-broncodemap (alleen als het echt de broncode is) en de
/// stand teruggeven. In het logboek staat welke map de gebruiker koos. Geeft ARIA geen extra rechten: aanpassen
/// blijft niveau 4 met goedkeuring, back-up en diff.
pub fn set_root(paths: &crate::store::Paths, dir: &str) -> Result<SourceStatus, String> {
    let root = locate(Path::new(dir.trim()))?;
    let text = root.to_string_lossy().into_owned();
    let mut patch = serde_json::Map::new();
    patch.insert("arnet_source_dir".into(), serde_json::Value::String(text.clone()));
    crate::store::patch_settings(paths, &patch)?;
    crate::store::append_log(paths, crate::agentconfig::USER, "ArnetOS-broncodemap ingesteld", &text)?;
    Ok(status_at(&root))
}

/// Zoekt de lokale ArnetOS-broncodemap:
/// 1. Ingesteld in `Settings.arnet_source_dir`
/// 2. Omgevingsvariabele `ARNET_SOURCE_DIR`
/// 3. Automatisch vanuit de huidige map / het programma
/// 4. Een submap in `projects_dir` (`~/Projecten`) die ArnetOS bevat
pub fn resolve_root(settings: &Settings) -> Result<PathBuf, String> {
    let configured = settings.arnet_source_dir.trim();
    if !configured.is_empty() {
        let p = PathBuf::from(configured);
        if is_arnet_repo(&p) {
            return p.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"));
        }
        // B380: een uitgepakte zip heeft vaak een binnenmap ("Arnetos/ArnetOs-E-commerce-edition-main"): precies één
        // submap met de broncode = die gebruiken (het overzicht meldt dat).
        if let Some(inner) = nested_repo(&p) {
            return Ok(inner);
        }
        return Err(format!(
            "De ingestelde ArnetOS-broncodemap ({configured}) bevat geen crates/arnet-core/Cargo.toml en apps/command-center/package.json"
        ));
    }
    if let Ok(env_dir) = std::env::var("ARNET_SOURCE_DIR") {
        let p = PathBuf::from(env_dir.trim());
        if !env_dir.trim().is_empty() && is_arnet_repo(&p) {
            return p.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if let Some(found) = find_upward(&cwd) {
            return Ok(found);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(found) = find_upward(&exe) {
            return Ok(found);
        }
    }
    let proj_base = crate::engineering::projects_dir(settings);
    if let Ok(entries) = std::fs::read_dir(&proj_base) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && is_arnet_repo(&p) {
                if let Ok(real) = p.canonicalize() {
                    return Ok(real);
                }
            }
        }
    }
    Err(NIET_GEVONDEN.into())
}

/// Precies één directe submap die de ArnetOS-broncode is (zip met een binnenmap)?
fn nested_repo(dir: &Path) -> Option<PathBuf> {
    let mut found = std::fs::read_dir(dir).ok()?.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && is_arnet_repo(&e.path()));
    let one = found.next()?;
    if found.next().is_some() {
        return None;
    }
    one.path().canonicalize().ok()
}

/// Melding als de ingestelde map niet zelf de broncode is maar één submap ervan (B380).
fn nested_note(settings: &Settings, root: &Path) -> String {
    let configured = settings.arnet_source_dir.trim();
    if configured.is_empty() || is_arnet_repo(Path::new(configured)) {
        return String::new();
    }
    format!("Let op: de ingestelde map ({configured}) bevat de broncode in een submap; ARNET gebruikt {}. Je kunt dat pad zelf instellen bij {INSTELLING}.\n", root.display())
}

/// Hooguit zoveel tekens diff in het bericht; de volledige diff staat in `EditReport.diff` (uitklapbaar op de kaart).
const DIFF_IN_BERICHT: usize = 4_000;

/// De diff voor in het bericht: hele regels tot DIFF_IN_BERICHT tekens, en eerlijk hoeveel regels er niet bij staan.
pub(crate) fn diff_kort(diff: &str) -> String {
    if diff.chars().count() <= DIFF_IN_BERICHT {
        return diff.to_string();
    }
    let mut out = String::new();
    let mut shown = 0;
    let lines: Vec<&str> = diff.lines().collect();
    for l in &lines {
        if out.chars().count() + l.chars().count() + 1 > DIFF_IN_BERICHT {
            break;
        }
        out.push_str(l);
        out.push('\n');
        shown += 1;
    }
    format!("{out}(… diff afgekapt, {} regels niet getoond; open \"Volledige diff\" op de kaart)", lines.len() - shown)
}

/// B382: een wijziging in de broncode verandert de geïnstalleerde app niet vanzelf.
pub const OPNIEUW_BOUWEN: &str = "Let op: dit verandert de broncode in je map, niet de app die nu draait; je ziet het pas na opnieuw bouwen (een eigen build of een nieuwe release).";

/// Waar de instelling staat, met de naam op het scherm (B380): nooit de interne naam `arnet_source_dir`.
pub const INSTELLING: &str = "Instellingen → AI & Agents → ARIA-acties → \"ArnetOS-broncodemap\"";

const NIET_GEVONDEN: &str = "Er is op deze computer geen lokale ArnetOS-broncodemap gevonden (de geïnstalleerde app bevat de broncode niet). \
Kies bij Instellingen → AI & Agents → ARIA-acties → \"ArnetOS-broncodemap\" een map met de ARNET-broncode (een git-kopie), of zet die in ~/Projecten.";

/// Waar ARIA de broncode leest: een lokale map (lezen én, na goedkeuring, aanpassen) of GitHub (alleen lezen, B381).
#[derive(Clone, Debug, PartialEq)]
pub enum Bron {
    Lokaal(PathBuf),
    GitHub(crate::broncode_github::Bron),
}

/// Eerst de lokale map; is die er niet, dan GitHub als dat aan staat.
pub fn resolve(settings: &Settings) -> Result<Bron, String> {
    match resolve_root(settings) {
        Ok(root) => Ok(Bron::Lokaal(root)),
        Err(e) => crate::broncode_github::from_settings(settings).map(Bron::GitHub).ok_or(e),
    }
}

/// Feit voor ARIA als er geen lokale broncodemap is (B380): eerlijk wat wel en niet kan, met de schermnaam.
pub fn niet_lokaal_feit(settings: &Settings) -> String {
    match crate::broncode_github::from_settings(settings) {
        Some(b) => format!(
            "- ArnetOS-broncode: geen lokale broncodemap op deze computer (de geïnstalleerde app bevat de broncode niet). ARNET kan de \
broncode wel ALLEEN LEZEN via GitHub (repository {}, tak {}): een overzicht met de handeling arnet_code_status en zoeken met \
arnet_code_zoeken. ARNET toont dan zelf de echte uitkomst (lukt het niet, bijvoorbeeld door de limiet van GitHub, dan meldt ARNET \
dat). Aanpassen of tests draaien kan alleen met een lokale map: bij {INSTELLING} moet dan een map met de ARNET-broncode (een \
git-kopie) staan. Die instelling bestaat in elke versie; zeg nooit dat ze niet beschikbaar is.",
            b.name(),
            b.branch
        ),
        None => format!(
            "- ArnetOS-broncode: NIET beschikbaar op deze computer. Er is geen lokale broncodemap ingesteld of gevonden (de geïnstalleerde \
app bevat de broncode niet) en lezen via GitHub staat uit. Zeg dus niet dat je de code kunt lezen, doorzoeken of aanpassen, en \
beloof niet dat je gaat zoeken. Zeg wat de gebruiker kan doen: bij {INSTELLING} een map met de ARNET-broncode (een git-kopie) \
kiezen, of in hetzelfde blok lezen via GitHub weer aanzetten. Die instelling bestaat in deze versie; zeg nooit dat ze niet \
beschikbaar is."
        ),
    }
}

fn gh(paths: &Paths, endpoints: &crate::ai::Endpoints) -> crate::broncode_github::Ctx {
    crate::broncode_github::Ctx::new(paths, endpoints)
}

/// Overzicht: lokaal, of via GitHub (alleen lezen).
pub fn status_any(paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints) -> SourceStatus {
    match resolve(settings) {
        Ok(Bron::Lokaal(_)) => status(settings),
        Ok(Bron::GitHub(b)) => crate::broncode_github::status(&gh(paths, endpoints), &b),
        Err(_) => status(settings),
    }
}

pub fn list_any(paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, sub: &str) -> Result<String, String> {
    match resolve(settings)? {
        Bron::Lokaal(root) => list_files(&root, sub),
        Bron::GitHub(b) => crate::broncode_github::list_files(&gh(paths, endpoints), &b, sub),
    }
}

pub fn read_any(paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, rel: &str) -> Result<String, String> {
    match resolve(settings)? {
        Bron::Lokaal(root) => read_file(&root, rel),
        Bron::GitHub(b) => crate::broncode_github::read_file(&gh(paths, endpoints), &b, rel),
    }
}

pub fn search_any(paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, needle: &str) -> Result<String, String> {
    match resolve(settings)? {
        Bron::Lokaal(root) => search(&root, needle),
        Bron::GitHub(b) => crate::broncode_github::search(&gh(paths, endpoints), &b, needle),
    }
}

/// Voor aanpassen, diff, back-up terugzetten en tests: alleen een lokale map (via GitHub kan ARNET alleen lezen).
pub fn resolve_local_for_edit(settings: &Settings) -> Result<PathBuf, String> {
    resolve_root(settings).map_err(|e| {
        if crate::broncode_github::from_settings(settings).is_some() {
            format!("{e} Via GitHub kan ARNET de broncode alleen lezen; aanpassen en tests draaien kan alleen in een lokale map.")
        } else {
            e
        }
    })
}

fn clean_rel(rel: &str) -> Result<PathBuf, String> {
    let trimmed = rel.trim().replace('\\', "/");
    let trimmed = trimmed.trim_start_matches("./");
    if trimmed.is_empty() {
        return Err("Geef een bestandspad binnen de ArnetOS-broncode (bijv. crates/arnet-core/src/assistent.rs)".into());
    }
    let p = Path::new(trimmed);
    if p.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err("Alleen relatieve paden binnen de ArnetOS-broncode (geen .. of absolute paden)".into());
    }
    if is_secret_file(p) {
        return Err("Sleutel- en git-bestanden worden nooit gelezen of gewijzigd".into());
    }
    Ok(p.to_path_buf())
}

/// Bestanden die ARIA nooit automatisch mag wijzigen (CI/workflows en sleutelbestanden).
pub fn is_blocked_for_edit(rel: &Path) -> bool {
    if is_secret_file(rel) {
        return true;
    }
    let norm = rel.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    norm.starts_with(".github/workflows/") || norm == ".github/workflows"
}

/// Gevoelige beveiligings- of kernbestanden: mogen alleen met duidelijke extra waarschuwing.
pub fn sensitive_warning(rel: &Path) -> String {
    let norm = rel.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    if norm.ends_with("/secrets.rs")
        || norm.ends_with("/approvals.rs")
        || norm.ends_with("/updates.rs")
        || norm.ends_with("/arnet_broncode.rs")
        || norm.contains("keyring")
        || norm.contains("emergency")
    {
        "Let op: dit is een beveiligingsgevoelig kernbestand (sleutels, goedkeuringen, updates of noodstop). Controleer de diff extra zorgvuldig vóór je goedkeurt.".into()
    } else {
        String::new()
    }
}

fn read_version(root: &Path) -> String {
    let pkg = root.join("apps").join("command-center").join("package.json");
    if let Ok(text) = std::fs::read_to_string(&pkg) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(ver) = v["version"].as_str() {
                return ver.to_string();
            }
        }
    }
    "onbekend".into()
}

fn count_files(dir: &Path, ext: &str) -> usize {
    std::fs::read_dir(dir)
        .ok()
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some(ext))
                .count()
        })
        .unwrap_or(0)
}

fn git_info(root: &Path) -> (String, usize) {
    let Ok(hooks) = tempfile::tempdir() else { return (String::new(), 0) };
    let branch = crate::werkkopie::git(root, hooks.path(), &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let dirty = crate::werkkopie::git(root, hooks.path(), &["status", "--porcelain"])
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0);
    (branch, dirty)
}

/// Actuele status en architectuuroverzicht van de lokale ArnetOS-broncode (software-awareness).
pub fn status_at(root: &Path) -> SourceStatus {
    let version = read_version(root);
    let core_modules = count_files(&root.join("crates").join("arnet-core").join("src"), "rs");
    let ui_pages = count_files(&root.join("apps").join("command-center").join("src").join("pages"), "tsx");
    let (branch, dirty_files) = git_info(root);
    let branch_txt = if branch.is_empty() { "geen git-branch".into() } else { branch.clone() };
    let dirty_txt = if dirty_files == 0 { "schoon (geen open wijzigingen)".into() } else { format!("{dirty_files} gewijzigde/nieuwe bestanden") };
    let summary = format!(
        "ArnetOS broncode gevonden (v{version}, branch: {branch_txt})\nPad: {}\nRust-kern: {core_modules} modules in crates/arnet-core/src\nInterface: {ui_pages} pagina's in apps/command-center/src/pages\nGit-status: {dirty_txt}",
        root.display()
    );
    SourceStatus {
        found: true,
        root: root.to_string_lossy().to_string(),
        version,
        branch,
        core_modules,
        ui_pages,
        dirty_files,
        summary,
        error: String::new(),
    }
}

pub fn status(settings: &Settings) -> SourceStatus {
    match resolve_root(settings) {
        Ok(root) => {
            let mut st = status_at(&root);
            st.summary = format!("{}{}", nested_note(settings, &root), st.summary);
            st
        }
        Err(e) => SourceStatus {
            found: false,
            root: String::new(),
            version: String::new(),
            branch: String::new(),
            core_modules: 0,
            ui_pages: 0,
            dirty_files: 0,
            summary: e.clone(),
            error: e,
        },
    }
}

/// Beknopte architectuurcontext voor ARIA wanneer het gesprek over ArnetOS zelf of code-aanpassingen gaat.
pub fn architecture_context(settings: &Settings) -> Option<String> {
    let root = resolve_root(settings).ok()?;
    let st = status_at(&root);
    let pages: Vec<String> = std::fs::read_dir(root.join("apps").join("command-center").join("src").join("pages"))
        .ok()
        .map(|rd| {
            let mut v: Vec<String> = rd
                .flatten()
                .filter_map(|e| e.file_name().to_str().map(str::to_string))
                .filter(|n| n.ends_with(".tsx") && !n.ends_with(".test.tsx"))
                .collect();
            v.sort();
            v.truncate(25);
            v
        })
        .unwrap_or_default();
    Some(format!(
        "ArnetOS eigen broncode (lokaal beschikbaar):\n- Versie: {} | Branch: {} | Pad: {}\n- Structuur: crates/arnet-core/src ({} Rust-modules), apps/command-center/src-tauri/src (Tauri-opdrachten), apps/command-center/src (React/TypeScript interface met {} pagina's: {})\n- Belangrijke kernbestanden: assistent.rs (ARIA gesprek), aria_acties.rs & aria_beheer.rs (ARIA computer/bestandsacties), werk.rs (takenmotor & agent-tools), arnet_broncode.rs (eigen broncode), studio_engine.rs (hardware), bedrijfsacties.rs/shopify.rs/woo.rs/bol.rs (webshop).",
        st.version,
        if st.branch.is_empty() { "onbekend" } else { &st.branch },
        st.root,
        st.core_modules,
        st.ui_pages,
        pages.join(", "),
    ))
}

fn walk_repo(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() >= MAX_LIST {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let rel = e.path().strip_prefix(root).map(Path::to_path_buf).unwrap_or_default();
        if ft.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk_repo(root, &e.path(), out);
            }
        } else if !is_secret_file(&rel) {
            out.push(rel);
        }
    }
}

pub fn list_files(root: &Path, sub: &str) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let dir = if sub.trim().is_empty() || sub.trim() == "." {
        real_root.clone()
    } else {
        let rel = clean_rel(sub)?;
        check_within(&real_root, &real_root.join(rel))?
    };
    if !dir.is_dir() {
        return Err("Dit is geen map binnen de ArnetOS-broncode".into());
    }
    let mut files = Vec::new();
    walk_repo(&real_root, &dir, &mut files);
    let more = if files.len() >= MAX_LIST { format!("\n(… meer dan {MAX_LIST} bestanden; geef een submap op zoals crates/arnet-core/src)") } else { String::new() };
    Ok(format!("{}{more}", files.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect::<Vec<_>>().join("\n")))
}

pub fn read_file(root: &Path, rel: &str) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let relp = clean_rel(rel)?;
    let real = check_within(&real_root, &real_root.join(&relp))?;
    let meta = std::fs::metadata(&real).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("Dit is geen bestand".into());
    }
    if meta.len() > MAX_FILE {
        return Err(format!("Bestand is groter dan {} KB; gebruik arnet.zoeken om het juiste deel te vinden", MAX_FILE / 1024));
    }
    let text = std::fs::read_to_string(&real).map_err(|_| "Geen tekstbestand (of geen UTF-8)".to_string())?;
    if looks_secret(&text) {
        return Err("Dit bestand lijkt een sleutel of wachtwoord te bevatten en wordt niet getoond".into());
    }
    Ok(text)
}

pub fn search(root: &Path, needle: &str) -> Result<String, String> {
    let words = zoekwoorden(needle)?;
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let search_roots = [
        real_root.join("crates").join("arnet-core").join("src"),
        real_root.join("apps").join("command-center").join("src"),
        real_root.join("apps").join("command-center").join("src-tauri").join("src"),
        real_root.join("runtime").join("src"),
    ];
    let mut files = Vec::new();
    for sr in &search_roots {
        if sr.is_dir() {
            walk_repo(&real_root, sr, &mut files);
        }
    }
    if files.is_empty() {
        walk_repo(&real_root, &real_root, &mut files);
    }
    let texts = files.into_iter().filter_map(|rel| {
        let path = real_root.join(&rel);
        if std::fs::metadata(&path).map(|m| m.len() > MAX_SEARCH_FILE).unwrap_or(true) {
            return None;
        }
        Some((rel.to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&path).ok()?))
    });
    Ok(rank_hits(texts, needle, &words))
}

/// Hooguit zoveel regels per keer lezen (B382, handeling `arnet_code_lezen`).
pub const MAX_FRAGMENT: usize = 300;
/// Grootste bestand waaruit een stuk gelezen mag worden.
const MAX_RANGE_FILE: u64 = 2 * 1024 * 1024;

/// Regels `van` t/m `tot` (1-geteld) met regelnummers, hooguit MAX_FRAGMENT; regels die op een sleutel lijken niet.
pub(crate) fn fragment(rel: &str, text: &str, van: usize, tot: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let n = lines.len();
    let van = van.max(1);
    let tot = if tot < van { van + MAX_FRAGMENT - 1 } else { tot }.min(van + MAX_FRAGMENT - 1).min(n);
    if van > n {
        return format!("{rel} heeft maar {n} regels.");
    }
    let body: Vec<String> = (van..=tot)
        .map(|i| {
            let l = lines[i - 1];
            if looks_secret(l) {
                format!("{i}: (regel niet getoond: lijkt een sleutel of wachtwoord)")
            } else {
                format!("{i}: {l}")
            }
        })
        .collect();
    let more = if tot < n { format!("\n(… het bestand heeft {n} regels; lees verder vanaf regel {})", tot + 1) } else { String::new() };
    format!("{rel}, regels {van}-{tot} van {n}:\n{}{more}", body.join("\n"))
}

/// Een stuk van een bestand in de lokale broncodemap (ook uit een groot bestand, max. 2 MB).
pub fn read_range(root: &Path, rel: &str, van: usize, tot: usize) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let relp = clean_rel(rel)?;
    let real = check_within(&real_root, &real_root.join(&relp))?;
    let meta = std::fs::metadata(&real).map_err(|_| format!("Bestand {rel} niet gevonden in de ArnetOS-broncode"))?;
    if !meta.is_file() {
        return Err("Dit is geen bestand".into());
    }
    if meta.len() > MAX_RANGE_FILE {
        return Err(format!("Bestand is groter dan {} MB", MAX_RANGE_FILE / 1024 / 1024));
    }
    let text = std::fs::read_to_string(&real).map_err(|_| "Geen tekstbestand (of geen UTF-8)".to_string())?;
    Ok(fragment(&relp.to_string_lossy().replace('\\', "/"), &text, van, tot))
}

pub fn read_range_any(paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints, rel: &str, van: usize, tot: usize) -> Result<String, String> {
    match resolve(settings)? {
        Bron::Lokaal(root) => read_range(&root, rel, van, tot),
        Bron::GitHub(b) => crate::broncode_github::read_range(&gh(paths, endpoints), &b, rel, van, tot),
    }
}

/// Grootste bestand dat zoeken nog doorleest (zoals vroeger: 4× de leesgrens).
pub(crate) const MAX_SEARCH_FILE: u64 = MAX_FILE * 4;

/// Woorden die niets zeggen over code ("waar de noodstop wordt gecontroleerd" → noodstop, gecontroleerd).
const STOPWOORDEN: [&str; 40] = [
    "de", "het", "een", "en", "of", "in", "op", "naar", "van", "voor", "met", "waar", "wordt", "worden", "is", "zijn", "die", "dat",
    "deze", "dit", "er", "hoe", "wat", "welke", "je", "jouw", "mijn", "the", "a", "an", "and", "or", "to", "of", "for", "where", "is", "how",
    "zoek", "code",
];

/// Zoekwoorden (B380): losse woorden, zonder stopwoorden, hooguit 8. Minstens 2 tekens in totaal.
pub(crate) fn zoekwoorden(needle: &str) -> Result<Vec<String>, String> {
    let n = needle.trim().to_lowercase();
    if n.chars().count() < 2 {
        return Err("Zoek op minstens 2 tekens".into());
    }
    let mut words: Vec<String> = Vec::new();
    for w in n.split(|c: char| c.is_whitespace() || ",;\"'()".contains(c)) {
        let w = w.trim_matches(|c: char| ".?!:".contains(c));
        if w.chars().count() >= 2 && !STOPWOORDEN.contains(&w) && !words.iter().any(|x| x == w) {
            words.push(w.to_string());
        }
    }
    if words.is_empty() {
        words.push(n);
    }
    words.truncate(8);
    Ok(words)
}

/// Treffers rangschikken (B380): de exacte zin eerst; daarna bestanden met de meeste verschillende zoekwoorden,
/// per bestand de regels met de meeste woorden; hooguit MAX_HITS regels en 6 per bestand.
pub(crate) fn rank_hits(files: impl Iterator<Item = (String, String)>, needle: &str, words: &[String]) -> String {
    let phrase = needle.trim().to_lowercase();
    struct File {
        path: String,
        phrase: bool,
        distinct: usize,
        lines: Vec<(usize, usize, String)>,
    }
    let mut found: Vec<File> = Vec::new();
    for (path, text) in files {
        let mut seen = vec![false; words.len()];
        let mut has_phrase = false;
        let mut lines = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let l = line.to_lowercase();
            let exact = l.contains(&phrase);
            let mut count = 0;
            for (k, w) in words.iter().enumerate() {
                if l.contains(w.as_str()) {
                    seen[k] = true;
                    count += 1;
                }
            }
            if (exact || count > 0) && !looks_secret(line) {
                has_phrase |= exact;
                let score = if exact { words.len() + 1 } else { count };
                lines.push((score, n + 1, line.trim().chars().take(200).collect::<String>()));
            }
        }
        if !lines.is_empty() {
            lines.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            found.push(File { path, phrase: has_phrase, distinct: seen.iter().filter(|x| **x).count(), lines });
        }
    }
    if found.is_empty() {
        return "Niets gevonden in de ArnetOS-broncode".into();
    }
    found.sort_by(|a, b| b.phrase.cmp(&a.phrase).then(b.distinct.cmp(&a.distinct)).then(b.lines.len().cmp(&a.lines.len())).then(a.path.cmp(&b.path)));
    let mut out = Vec::new();
    if words.len() > 1 {
        out.push(format!("Gezocht op de woorden: {} (bestanden met de meeste verschillende woorden eerst)", words.join(", ")));
    }
    let mut hits = 0;
    let total = found.len();
    for f in &found {
        if hits >= MAX_HITS {
            break;
        }
        let per_file = if words.len() > 1 { 6 } else { MAX_HITS };
        let mut shown: Vec<&(usize, usize, String)> = f.lines.iter().take(per_file.min(MAX_HITS - hits)).collect();
        shown.sort_by_key(|x| x.1);
        for (_, n, line) in shown {
            out.push(format!("{}:{n}: {line}", f.path));
            hits += 1;
        }
    }
    let lines_total: usize = found.iter().map(|f| f.lines.len()).sum();
    if lines_total > hits {
        out.push(format!("(… meer dan {hits} treffers in {total} bestand(en); zoek specifieker)"));
    }
    out.join("\n")
}

pub fn git_diff(root: &Path) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let hooks = tempfile::tempdir().map_err(|e| e.to_string())?;
    let status = crate::werkkopie::git(&real_root, hooks.path(), &["status", "--short"]).unwrap_or_default();
    let diff = crate::werkkopie::git(&real_root, hooks.path(), &["diff", "--stat"]).unwrap_or_default();
    let full = crate::werkkopie::git(&real_root, hooks.path(), &["diff"]).unwrap_or_default();
    if status.trim().is_empty() && full.trim().is_empty() {
        return Ok("Geen openstaande wijzigingen in de lokale ArnetOS-broncode".into());
    }
    let clipped: String = full.chars().take(12_000).collect();
    let more = if full.chars().count() > 12_000 { "\n(… diff afgekapt)" } else { "" };
    Ok(format!("Status:\n{status}\n\nOverzicht:\n{diff}\n\nDiff:\n```diff\n{clipped}{more}\n```"))
}

pub fn backups_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("arnet-code-backups")
}

fn new_backup_id() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("arnet-bak-{ms}-{}", BACKUP_SEQ.fetch_add(1, Ordering::Relaxed))
}

fn valid_backup_id(id: &str) -> bool {
    let t = id.trim();
    !t.is_empty() && t.len() <= 80 && t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

fn create_backup(paths: &Paths, rel: &str, existed: bool, original: Option<&[u8]>, reason: &str, map: &str) -> Result<String, String> {
    let id = new_backup_id();
    let dir = backups_dir(paths).join(&id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Kan back-upmap niet aanmaken: {e}"))?;
    if let Some(bytes) = original {
        std::fs::write(dir.join("original"), bytes).map_err(|e| format!("Kan origineel niet back-uppen: {e}"))?;
    }
    let meta = BackupEntry {
        backup_id: id.clone(),
        path: rel.to_string(),
        existed,
        reason: reason.chars().take(240).collect(),
        created_at: now(),
        map: map.to_string(),
    };
    let json = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("meta.json"), json).map_err(|e| format!("Kan back-upmetadata niet opslaan: {e}"))?;
    Ok(id)
}

/// Wijzigt een bestand in de lokale ArnetOS-broncode.
/// - Zonder `confirmed`: schrijft NIETS, geeft de exacte diff en vraagt bevestiging.
/// - Met `confirmed`: maakt eerst automatisch een back-up, schrijft het bestand direct, controleert op
///   schijf en zet alles met back-up-ID in het actielogboek.
pub fn edit_file(
    paths: &Paths,
    root: &Path,
    rel: &str,
    old_text: Option<&str>,
    new_text: &str,
    reason: &str,
    confirmed: bool,
) -> EditReport {
    edit_file_in(paths, root, rel, old_text, new_text, reason, confirmed, Doel::ArnetOs)
}

/// B420: zoals `edit_file`, maar ook voor de werkmap van een lokale sessie (zelfde controles, back-up en diff; de
/// meldingen noemen dan "je werkmap" en niet "opnieuw bouwen", en de back-up onthoudt de map).
#[allow(clippy::too_many_arguments)]
pub fn edit_file_in(
    paths: &Paths,
    root: &Path,
    rel: &str,
    old_text: Option<&str>,
    new_text: &str,
    reason: &str,
    confirmed: bool,
    doel: Doel,
) -> EditReport {
    let task_id = crate::aria_beheer::new_task_id();
    let mut rep = EditReport {
        task_id: task_id.clone(),
        path: rel.trim().replace('\\', "/"),
        permission: "toegestaan".into(),
        state: "niet_uitgevoerd".into(),
        verified: false,
        sensitive_warning: String::new(),
        diff: String::new(),
        backup_id: String::new(),
        message: String::new(),
        error: String::new(),
    };
    if emergency_active(paths) {
        rep.permission = "noodstop".into();
        rep.error = "De noodstop staat aan: ARIA wijzigt nu geen broncode".into();
        rep.message = rep.error.clone();
        return rep;
    }
    if new_text.len() > MAX_WRITE {
        rep.state = "mislukt".into();
        rep.error = format!("Inhoud te groot (max. {} KB)", MAX_WRITE / 1024);
        rep.message = rep.error.clone();
        return rep;
    }
    if looks_secret(new_text) {
        rep.permission = "geblokkeerd".into();
        rep.state = "mislukt".into();
        rep.error = "De nieuwe code lijkt een sleutel of wachtwoord te bevatten; niet geschreven".into();
        rep.message = rep.error.clone();
        return rep;
    }
    let relp = match clean_rel(rel) {
        Ok(p) => p,
        Err(e) => {
            rep.permission = "geblokkeerd".into();
            rep.state = "mislukt".into();
            rep.error = e.clone();
            rep.message = e;
            return rep;
        }
    };
    if is_blocked_for_edit(&relp) {
        rep.permission = "geblokkeerd".into();
        rep.state = "mislukt".into();
        rep.error = "GitHub Workflows en sleutelbestanden mogen niet automatisch door ARIA worden gewijzigd".into();
        rep.message = rep.error.clone();
        return rep;
    }
    rep.path = relp.to_string_lossy().replace('\\', "/");
    rep.sensitive_warning = sensitive_warning(&relp);

    let real_root = match root.canonicalize() {
        Ok(r) => r,
        Err(e) => {
            rep.state = "mislukt".into();
            rep.error = format!("ArnetOS-broncodemap niet bereikbaar: {e}");
            rep.message = rep.error.clone();
            return rep;
        }
    };
    let target = real_root.join(&relp);
    if let Some(parent) = target.parent() {
        let mut existing = parent;
        while !existing.exists() {
            match existing.parent() {
                Some(p) => existing = p,
                None => {
                    rep.state = "mislukt".into();
                    rep.error = "Ongeldig bestandspad".into();
                    rep.message = rep.error.clone();
                    return rep;
                }
            }
        }
        if let Err(e) = check_within(&real_root, existing) {
            rep.permission = "geblokkeerd".into();
            rep.state = "mislukt".into();
            rep.error = e.clone();
            rep.message = e;
            return rep;
        }
    }
    if target.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink() || m.is_dir()) {
        rep.permission = "geblokkeerd".into();
        rep.state = "mislukt".into();
        rep.error = "Hier staat een map of snelkoppeling; ARIA overschrijft die niet".into();
        rep.message = rep.error.clone();
        return rep;
    }

    let existed = target.is_file();
    let before = if existed {
        match std::fs::read_to_string(&target) {
            Ok(s) => s,
            Err(_) => {
                rep.state = "mislukt".into();
                rep.error = "Het doelbestand is geen UTF-8 tekstbestand".into();
                rep.message = rep.error.clone();
                return rep;
            }
        }
    } else {
        String::new()
    };

    let after = match old_text.filter(|s| !s.is_empty()) {
        Some(old) => {
            if !existed {
                rep.state = "mislukt".into();
                rep.error = format!("Bestand \"{}\" bestaat nog niet; laat `oud` leeg om een nieuw bestand te maken", rep.path);
                rep.message = rep.error.clone();
                return rep;
            }
            // Live test 18-12: op Windows staan de bestanden met CRLF op schijf, terwijl ARIA de tekst met losse \n
            // aanlevert (zo leest ze hem ook). Elk voorstel van meer dan één regel mislukte daardoor met "staat niet
            // (precies zo) in het bestand". Heeft het bestand CRLF en het voorstel niet, dan krijgen `oud` en `nieuw`
            // dezelfde regeleinden als het bestand; zo blijft het bestand ook na de wijziging in één stijl.
            let (old_crlf, new_crlf);
            let (old, new_text) = if before.contains("\r\n") && !old.contains('\r') {
                old_crlf = old.replace('\n', "\r\n");
                new_crlf = new_text.replace("\r\n", "\n").replace('\n', "\r\n");
                (old_crlf.as_str(), new_crlf.as_str())
            } else {
                (old, new_text)
            };
            // Ook overlappende plekken tellen ("aa" komt in "aaa" twee keer voor): anders lijkt een plek uniek die het niet is.
            match (0..before.len()).filter(|&i| before.is_char_boundary(i) && before[i..].starts_with(old)).count() {
                0 => {
                    rep.state = "mislukt".into();
                    rep.error = "De te vervangen code staat niet (precies zo) in het bestand; lees het bestand opnieuw".into();
                    rep.message = rep.error.clone();
                    return rep;
                }
                1 => before.replacen(old, new_text, 1),
                n => {
                    rep.state = "mislukt".into();
                    rep.error = format!("De te vervangen code komt {n} keer voor; geef meer omliggende regels mee zodat de plek uniek is");
                    rep.message = rep.error.clone();
                    return rep;
                }
            }
        }
        None => new_text.to_string(),
    };

    if after.len() > MAX_WRITE {
        rep.state = "mislukt".into();
        rep.error = format!("Resultaat te groot (max. {} KB)", MAX_WRITE / 1024);
        rep.message = rep.error.clone();
        return rep;
    }
    if existed && before == after {
        rep.state = "mislukt".into();
        rep.error = "Geen verschil met het huidige bestand; niets gewijzigd".into();
        rep.message = rep.error.clone();
        return rep;
    }

    let diff_body = crate::werkkopie::line_diff(&before, &after);
    rep.diff = format!("--- a/{}\n+++ b/{}\n{diff_body}", rep.path, rep.path);

    if !confirmed {
        rep.permission = "bevestigen".into();
        let warn = if rep.sensitive_warning.is_empty() { String::new() } else { format!("\n{}", rep.sensitive_warning) };
        rep.message = match doel {
            Doel::ArnetOs => format!(
                "Klaar om \"{}\" in ArnetOS aan te passen (met automatische back-up vóór schrijven). Bevestig dit eerst.{warn} {OPNIEUW_BOUWEN}\n```diff\n{}\n```",
                rep.path,
                diff_kort(&rep.diff)
            ),
            Doel::Werkmap => format!(
                "Klaar om \"{}\" in je werkmap {} (met automatische back-up vóór schrijven). Bevestig dit eerst.{warn}\n```diff\n{}\n```",
                rep.path,
                if existed { "aan te passen" } else { "te maken" },
                diff_kort(&rep.diff)
            ),
        };
        return rep;
    }

    let map = if doel == Doel::Werkmap { toonpad(&real_root) } else { String::new() };
    let backup_id = match create_backup(paths, &rep.path, existed, existed.then_some(before.as_bytes()), reason, &map) {
        Ok(id) => id,
        Err(e) => {
            rep.state = "mislukt".into();
            rep.error = e.clone();
            rep.message = e;
            return rep;
        }
    };
    if let Some(parent) = target.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            rep.state = "mislukt".into();
            rep.error = format!("Kan submap niet aanmaken: {e}");
            rep.message = rep.error.clone();
            return rep;
        }
        if let Err(e) = check_within(&real_root, parent) {
            rep.permission = "geblokkeerd".into();
            rep.state = "mislukt".into();
            rep.error = e.clone();
            rep.message = e;
            return rep;
        }
    }
    if let Err(e) = std::fs::write(&target, after.as_bytes()) {
        rep.state = "mislukt".into();
        rep.error = format!("Schrijven mislukt: {e}");
        rep.message = rep.error.clone();
        return rep;
    }
    let ok = check_within(&real_root, &target).is_ok() && std::fs::read_to_string(&target).ok().as_deref() == Some(after.as_str());
    rep.backup_id = backup_id.clone();
    rep.verified = ok;
    rep.state = if ok { "klaar".into() } else { "mislukt".into() };
    rep.message = if ok && doel == Doel::Werkmap {
        format!(
            "Bestand \"{}\" in je werkmap {} (gecontroleerd op schijf). Automatische back-up: {backup_id}.\n```diff\n{}\n```",
            rep.path,
            if existed { "bijgewerkt" } else { "gemaakt" },
            diff_kort(&rep.diff)
        )
    } else if ok {
        format!(
            "ArnetOS-bestand \"{}\" bijgewerkt (gecontroleerd op schijf). Automatische back-up: {backup_id}. {OPNIEUW_BOUWEN}\n```diff\n{}\n```",
            rep.path,
            diff_kort(&rep.diff)
        )
    } else {
        format!("Schrijven kon niet worden geverifieerd; zet eventueel back-up {backup_id} terug.")
    };
    let _ = append_log(
        paths,
        "ARIA",
        if doel == Doel::Werkmap { "Bestand in werkmap gewijzigd" } else { "ArnetOS broncode gewijzigd" },
        &format!("[{}] {} · back-up: {} · reden: {}", rep.task_id, rep.path, backup_id, reason.trim().chars().take(180).collect::<String>()),
    );
    rep
}

/// Zet een automatische back-up van een ArnetOS-codewijziging weer terug en controleert op schijf.
pub fn restore_backup(paths: &Paths, root: &Path, backup_id: &str) -> Result<String, String> {
    restore_backup_in(paths, root, backup_id, Doel::ArnetOs)
}

/// B420: terugzetten in de juiste map: een back-up uit een werkmap gaat alleen terug in díe werkmap, en een back-up van
/// de ArnetOS-broncode nooit in een werkmap (of andersom).
pub fn restore_backup_in(paths: &Paths, root: &Path, backup_id: &str, doel: Doel) -> Result<String, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: terugzetten is gepauzeerd".into());
    }
    let id = backup_id.trim();
    if !valid_backup_id(id) {
        return Err("Ongeldig back-up-ID".into());
    }
    let dir = backups_dir(paths).join(id);
    let meta_text = std::fs::read_to_string(dir.join("meta.json")).map_err(|_| format!("Back-up \"{id}\" niet gevonden"))?;
    let meta: BackupEntry = serde_json::from_str(&meta_text).map_err(|e| format!("Back-upmetadata onleesbaar: {e}"))?;
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let verwacht = if doel == Doel::Werkmap { toonpad(&real_root) } else { String::new() };
    if meta.map != verwacht {
        return Err("Deze back-up hoort bij een andere map; hier wordt hij niet teruggezet".into());
    }
    let relp = clean_rel(&meta.path)?;
    let target = real_root.join(&relp);
    if target.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink() || m.is_dir()) {
        return Err("Doelpad is een map of snelkoppeling; terugzetten geweigerd".into());
    }
    if meta.existed {
        let orig = std::fs::read(dir.join("original")).map_err(|e| format!("Origineel bestand in back-up ontbreekt: {e}"))?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            check_within(&real_root, parent)?;
        }
        std::fs::write(&target, &orig).map_err(|e| format!("Terugzetten mislukt: {e}"))?;
        let ok = std::fs::read(&target).ok().as_deref() == Some(orig.as_slice());
        if !ok {
            return Err("Na terugzetten klopte de bestandsinhoud niet".into());
        }
    } else if target.is_file() {
        check_within(&real_root, &target)?;
        std::fs::remove_file(&target).map_err(|e| format!("Nieuw bestand verwijderen mislukt: {e}"))?;
    }
    let wat = if doel == Doel::Werkmap { "Bestand in werkmap" } else { "ArnetOS-bestand" };
    let _ = append_log(paths, "ARIA", if doel == Doel::Werkmap { "Bestand in werkmap teruggezet" } else { "ArnetOS broncode teruggezet" }, &format!("{} ← back-up {id}", meta.path));
    Ok(format!("{wat} \"{}\" is teruggezet vanuit back-up {id} (gecontroleerd op schijf).", meta.path))
}

/// Recente automatische back-ups (nieuwste eerst, max 30).
pub fn list_backups(paths: &Paths) -> Vec<BackupEntry> {
    let dir = backups_dir(paths);
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out: Vec<BackupEntry> = rd
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("meta.json")).ok())
        .filter_map(|s| serde_json::from_str::<BackupEntry>(&s).ok())
        // B420: back-ups uit de werkmap van een lokale sessie horen niet in de lijst van de ArnetOS-broncode.
        .filter(|b| b.map.is_empty())
        .collect();
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.backup_id.cmp(&a.backup_id)));
    out.truncate(30);
    out
}

/// Vaste tests op de lokale ArnetOS-broncode (alleen na goedkeuring via `werk.rs`).
pub fn run_tests(root: &Path, target: &str) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let dir = match target.trim().to_ascii_lowercase().as_str() {
        "" | "core" | "kern" | "rust" => real_root.join("crates").join("arnet-core"),
        "ui" | "frontend" | "command-center" => real_root.join("apps").join("command-center"),
        "tauri" => real_root.join("apps").join("command-center").join("src-tauri"),
        _ => return Err("Kies onderdeel: core, ui of tauri".into()),
    };
    if !dir.is_dir() {
        return Err(format!("Onderdeel niet gevonden: {}", dir.display()));
    }
    crate::engineering::run_checks_at(&dir, false)
}

#[cfg(test)]
mod tests_locate {
    use super::*;

    fn repo(at: &Path) {
        std::fs::create_dir_all(at.join("crates/arnet-core/src")).unwrap();
        std::fs::create_dir_all(at.join("apps/command-center")).unwrap();
        std::fs::write(at.join("crates/arnet-core/Cargo.toml"), "[package]\nname = \"arnet-core\"\n").unwrap();
        std::fs::write(at.join("apps/command-center/package.json"), "{}").unwrap();
    }

    #[test]
    fn b456_gesleepte_map_wordt_de_broncodemap() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("ArnetOs-main");
        repo(&root);
        let real = root.canonicalize().unwrap();
        assert_eq!(locate(&root).unwrap(), real, "de map zelf");
        assert_eq!(locate(&root.join("crates/arnet-core")).unwrap(), real, "een map erin");
        assert_eq!(locate(d.path()).unwrap(), real, "de map erboven met één broncodemap");
        repo(&d.path().join("tweede"));
        assert!(locate(d.path()).unwrap_err().contains("2 ArnetOS-broncodemappen"));
        let leeg = tempfile::tempdir().unwrap();
        assert!(locate(leeg.path()).unwrap_err().contains("geen ArnetOS-broncode"));
        // Instellen: opgeslagen als de echte broncodemap, met logboekregel; een verkeerde map verandert niets.
        let p = crate::store::Paths { config_dir: d.path().join("c"), data_dir: d.path().join("dd") };
        assert!(set_root(&p, leeg.path().to_str().unwrap()).is_err());
        assert_eq!(crate::store::load_settings(&p).unwrap().arnet_source_dir, "");
        let st = set_root(&p, root.join("apps").to_str().unwrap()).unwrap();
        assert!(st.found && st.root == real.to_string_lossy());
        assert_eq!(crate::store::load_settings(&p).unwrap().arnet_source_dir, real.to_string_lossy());
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|e| e.action == "ArnetOS-broncodemap ingesteld"));
        let f = leeg.path().join("a.txt");
        std::fs::write(&f, "x").unwrap();
        assert!(locate(&f).unwrap_err().contains("geen map"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_repo() -> (tempfile::TempDir, Paths, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: d.path().join("cfg"), data_dir: d.path().join("data") };
        let repo = d.path().join("ArnetOS");
        std::fs::create_dir_all(repo.join("crates/arnet-core/src")).unwrap();
        std::fs::create_dir_all(repo.join("apps/command-center/src/pages")).unwrap();
        std::fs::create_dir_all(repo.join(".github/workflows")).unwrap();
        std::fs::write(repo.join("crates/arnet-core/Cargo.toml"), "[package]\nname = \"arnet-core\"\n").unwrap();
        std::fs::write(repo.join("crates/arnet-core/src/demo_mod.rs"), "pub fn groet() -> &'static str {\n    \"Hallo\"\n}\n").unwrap();
        std::fs::write(repo.join("crates/arnet-core/src/approvals.rs"), "pub fn check() {}\n").unwrap();
        std::fs::write(repo.join("crates/arnet-core/src/secrets.rs"), "pub fn key() {}\n").unwrap();
        std::fs::write(repo.join("apps/command-center/package.json"), r#"{"name":"command-center","version":"0.24.27"}"#).unwrap();
        std::fs::write(repo.join("apps/command-center/src/pages/Home.tsx"), "export function Home() { return null; }\n").unwrap();
        std::fs::write(repo.join(".github/workflows/ci.yml"), "name: CI\n").unwrap();
        (d, paths, repo)
    }

    #[test]
    fn status_lezen_zoeken_en_direct_wijzigen_met_backup_en_herstel() {
        let (_d, paths, repo) = fake_repo();
        assert!(is_arnet_repo(&repo));

        let st = status_at(&repo);
        assert!(st.found);
        assert_eq!(st.version, "0.24.27");
        assert_eq!(st.core_modules, 3);
        assert_eq!(st.ui_pages, 1);

        let hits = search(&repo, "groet").unwrap();
        assert!(hits.contains("crates/arnet-core/src/demo_mod.rs:1"), "{hits}");
        assert!(read_file(&repo, "crates/arnet-core/src/demo_mod.rs").unwrap().contains("Hallo"));

        // Zonder bevestiging: schrijft niets, geeft diff + bevestigen
        let preview = edit_file(&paths, &repo, "crates/arnet-core/src/demo_mod.rs", Some("\"Hallo\""), "\"Welkom\"", "Begroeting aanpassen", false);
        assert_eq!((preview.permission.as_str(), preview.state.as_str()), ("bevestigen", "niet_uitgevoerd"));
        assert!(preview.diff.contains("-\"Hallo\"") || preview.diff.contains("-    \"Hallo\""));
        assert!(read_file(&repo, "crates/arnet-core/src/demo_mod.rs").unwrap().contains("Hallo"));

        // Met bevestiging: maakt back-up, schrijft direct, verifieert op schijf
        let done = edit_file(&paths, &repo, "crates/arnet-core/src/demo_mod.rs", Some("\"Hallo\""), "\"Welkom\"", "Begroeting aanpassen", true);
        assert_eq!((done.state.as_str(), done.verified), ("klaar", true), "{done:?}");
        assert!(!done.backup_id.is_empty());
        assert!(read_file(&repo, "crates/arnet-core/src/demo_mod.rs").unwrap().contains("Welkom"));
        assert_eq!(list_backups(&paths).len(), 1);

        // Terugzetten herstelt het origineel exact
        let restored = restore_backup(&paths, &repo, &done.backup_id).unwrap();
        assert!(restored.contains("teruggezet"), "{restored}");
        assert!(read_file(&repo, "crates/arnet-core/src/demo_mod.rs").unwrap().contains("Hallo"));

        // Veiligheidsgrenzen: workflows geblokkeerd, secrets gemarkeerd als gevoelig, noodstop blokkeert
        let wf = edit_file(&paths, &repo, ".github/workflows/ci.yml", None, "x", "test", true);
        assert_eq!(wf.permission, "geblokkeerd");

        let sec = edit_file(&paths, &repo, "crates/arnet-core/src/secrets.rs", Some("key()"), "key2()", "test", false);
        assert_eq!(sec.permission, "geblokkeerd");

        let appr = edit_file(&paths, &repo, "crates/arnet-core/src/approvals.rs", Some("check()"), "check2()", "test", false);
        assert_eq!(appr.permission, "bevestigen");
        assert!(!appr.sensitive_warning.is_empty());

        let leak = edit_file(&paths, &repo, "crates/arnet-core/src/demo_mod.rs", None, "const K = \"sk-1234567890abcdefghijklmnop\";", "test", true);
        assert_eq!(leak.permission, "geblokkeerd");

        crate::store::set_emergency_stop(&paths, true, "test").unwrap();
        let stop = edit_file(&paths, &repo, "crates/arnet-core/src/demo_mod.rs", Some("\"Hallo\""), "\"X\"", "test", true);
        assert_eq!(stop.permission, "noodstop");
    }

    #[test]
    fn b380_binnenmap_van_een_zip_wordt_gevonden_met_melding() {
        let (d, _paths, _repo) = fake_repo();
        // De ingestelde map is de map boven "ArnetOS" (zoals een uitgepakte zip met binnenmap).
        let s = Settings { arnet_source_dir: d.path().to_string_lossy().into(), ..Settings::default() };
        let root = resolve_root(&s).unwrap();
        assert!(root.ends_with("ArnetOS"));
        let st = status(&s);
        assert!(st.found && st.summary.starts_with("Let op: de ingestelde map") && st.summary.contains("ArnetOS-broncodemap"), "{}", st.summary);
        // Twee submappen met broncode: niet raden.
        let tweede = d.path().join("Kopie");
        std::fs::create_dir_all(tweede.join("crates/arnet-core")).unwrap();
        std::fs::create_dir_all(tweede.join("apps/command-center")).unwrap();
        std::fs::write(tweede.join("crates/arnet-core/Cargo.toml"), "").unwrap();
        std::fs::write(tweede.join("apps/command-center/package.json"), "{}").unwrap();
        let e = resolve_root(&s).unwrap_err();
        assert!(e.contains("bevat geen"), "{e}");
        // Geen lokale map: de melding noemt de schermnaam, niet de interne naam.
        assert!(NIET_GEVONDEN.contains("ARIA-acties") && !NIET_GEVONDEN.contains("arnet_source_dir"));
    }

    #[test]
    fn b380_zoeken_met_meer_woorden_en_een_stuk_lezen() {
        let (_d, _paths, repo) = fake_repo();
        std::fs::write(repo.join("crates/arnet-core/src/runtime.rs"), "// noodstop\nfn stap() {\n    guard::check_noodstop()?; // todo\n    x.unwrap();\n}\n").unwrap();
        std::fs::write(repo.join("apps/command-center/src/pages/Voice.tsx"), "// microfoon knop onder de avatar\nexport const AriaAvatar = 1;\n").unwrap();
        // Vroeger één letterlijke zin: "Niets gevonden". Nu losse woorden, bestand met de meeste woorden eerst.
        let out = search(&repo, "unwrap panic todo fixme").unwrap();
        assert!(out.starts_with("Gezocht op de woorden: unwrap, panic, todo, fixme"), "{out}");
        assert!(out.contains("crates/arnet-core/src/runtime.rs:3:") && out.contains("crates/arnet-core/src/runtime.rs:4:"), "{out}");
        let out = search(&repo, "microfoon knop aria avatar").unwrap();
        let first = out.lines().nth(1).unwrap();
        assert!(first.starts_with("apps/command-center/src/pages/Voice.tsx:1:"), "{out}");
        // Stopwoorden tellen niet: "waar de noodstop wordt gecontroleerd".
        let out = search(&repo, "waar de noodstop wordt gecontroleerd").unwrap();
        assert!(out.contains("runtime.rs:1: // noodstop") && !out.contains("Home.tsx"), "{out}");
        // De exacte zin staat bovenaan.
        let out = search(&repo, "check_noodstop").unwrap();
        assert!(out.starts_with("crates/arnet-core/src/runtime.rs:3:"), "{out}");
        assert_eq!(search(&repo, "bestaatnergens").unwrap(), "Niets gevonden in de ArnetOS-broncode");
        // Een stuk lezen, met regelnummers en hooguit MAX_FRAGMENT regels.
        let stuk = read_range(&repo, "crates/arnet-core/src/runtime.rs", 3, 4).unwrap();
        assert!(stuk.starts_with("crates/arnet-core/src/runtime.rs, regels 3-4 van 5:\n3:     guard::check_noodstop()?;"), "{stuk}");
        assert!(read_range(&repo, "../x", 1, 2).is_err());
        let groot: String = (1..=1000).map(|i| format!("regel {i}\n")).collect();
        std::fs::write(repo.join("crates/arnet-core/src/groot.rs"), groot).unwrap();
        let stuk = read_range(&repo, "crates/arnet-core/src/groot.rs", 10, 0).unwrap();
        assert!(stuk.contains("regels 10-309 van 1000") && stuk.contains("lees verder vanaf regel 310"), "{}", stuk.lines().next().unwrap());
    }

    #[test]
    fn review_b382_overlappende_plekken_en_afgekapte_diff() {
        let (_d, paths, repo) = fake_repo();
        std::fs::write(repo.join("crates/arnet-core/src/x.rs"), "aaa\n").unwrap();
        // "aa" staat op twee (overlappende) plekken: niet uniek, dus niet vervangen.
        let rep = edit_file(&paths, &repo, "crates/arnet-core/src/x.rs", Some("aa"), "b", "test", false);
        assert!(rep.error.contains("2 keer"), "{rep:?}");
        // Een lange diff: hele regels, en eerlijk hoeveel er niet getoond zijn; de volledige diff blijft in `diff`.
        let lang: String = (0..400).map(|i| format!("regel nummer {i} met wat tekst\n")).collect();
        let rep = edit_file(&paths, &repo, "crates/arnet-core/src/lang.rs", None, &lang, "test", false);
        assert!(rep.message.contains("diff afgekapt") && rep.message.contains("regels niet getoond"), "{}", rep.message.lines().last().unwrap_or(""));
        assert!(rep.diff.contains("regel nummer 399"));
        assert_eq!(diff_kort("kort"), "kort");
    }

    /// Live test 18-12: een voorstel van meer dan één regel (met \n) moet ook passen op een bestand met
    /// Windows-regeleinden, en het bestand houdt daarna overal CRLF.
    #[test]
    fn voorstel_van_meer_regels_past_op_een_bestand_met_windows_regeleinden() {
        let (_d, paths, repo) = fake_repo();
        let pad = repo.join("crates/arnet-core/src/win.rs");
        std::fs::write(&pad, "const LIJST: [&str; 2] = [\r\n    \"een\",\r\n    \"twee\",\r\n];\r\n").unwrap();
        let oud = "const LIJST: [&str; 2] = [\n    \"een\",\n";
        let nieuw = "const LIJST: [&str; 3] = [\n    \"een\",\n    \"nieuw\",\n";
        let rep = edit_file(&paths, &repo, "crates/arnet-core/src/win.rs", Some(oud), nieuw, "test", true);
        assert!(rep.error.is_empty(), "{rep:?}");
        let na = std::fs::read_to_string(&pad).unwrap();
        assert_eq!(na, "const LIJST: [&str; 3] = [\r\n    \"een\",\r\n    \"nieuw\",\r\n    \"twee\",\r\n];\r\n");
        // Een bestand met alleen \n blijft precies zo werken als voorheen.
        let lf = repo.join("crates/arnet-core/src/lf.rs");
        std::fs::write(&lf, "a\nb\nc\n").unwrap();
        let rep = edit_file(&paths, &repo, "crates/arnet-core/src/lf.rs", Some("a\nb\n"), "a\nx\n", "test", true);
        assert!(rep.error.is_empty(), "{rep:?}");
        assert_eq!(std::fs::read_to_string(&lf).unwrap(), "a\nx\nc\n");
    }
}
