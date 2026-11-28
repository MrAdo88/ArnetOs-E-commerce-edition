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
const MAX_WRITE: usize = 256 * 1024;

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

/// B379: een gekozen of gesleepte map omzetten naar de echte ArnetOS-broncodemap. Werkt ook als je een map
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
    let mut hits: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("Map {shown} niet leesbaar: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && is_arnet_repo(p))
        .filter_map(|p| p.canonicalize().ok())
        .collect();
    match hits.len() {
        1 => Ok(hits.remove(0)),
        0 => Err(format!("In {shown} staat geen ArnetOS-broncode (verwacht crates/arnet-core en apps/command-center)")),
        n => Err(format!("In {shown} staan {n} ArnetOS-broncodemappen; kies de juiste zelf")),
    }
}

/// B379: de gekozen of gesleepte map instellen als ArnetOS-broncodemap (alleen als het echt de broncode is) en de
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
    Err("De lokale ArnetOS-broncodemap is niet automatisch gevonden. Stel het pad in bij Instellingen (arnet_source_dir) of plaats de repository in ~/Projecten.".into())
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
        Ok(root) => status_at(&root),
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
    let needle = needle.trim().to_lowercase();
    if needle.chars().count() < 2 {
        return Err("Zoek op minstens 2 tekens".into());
    }
    let real_root = root.canonicalize().map_err(|e| format!("Broncodemap niet bereikbaar: {e}"))?;
    let mut hits = Vec::new();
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
    for rel in files {
        let path = real_root.join(&rel);
        if std::fs::metadata(&path).map(|m| m.len() > MAX_FILE * 4).unwrap_or(true) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        for (n, line) in text.lines().enumerate() {
            if line.to_lowercase().contains(&needle) && !looks_secret(line) {
                hits.push(format!("{}:{}: {}", rel.to_string_lossy().replace('\\', "/"), n + 1, line.trim().chars().take(200).collect::<String>()));
                if hits.len() >= MAX_HITS {
                    return Ok(format!("{}\n(… meer dan {MAX_HITS} treffers)", hits.join("\n")));
                }
            }
        }
    }
    Ok(if hits.is_empty() { "Niets gevonden in de ArnetOS-broncode".into() } else { hits.join("\n") })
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

fn create_backup(paths: &Paths, rel: &str, existed: bool, original: Option<&[u8]>, reason: &str) -> Result<String, String> {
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
            match before.matches(old).count() {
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
        rep.message = format!(
            "Klaar om \"{}\" in ArnetOS aan te passen (met automatische back-up vóór schrijven). Bevestig dit eerst.{warn}\n```diff\n{}\n```",
            rep.path,
            rep.diff.chars().take(4_000).collect::<String>()
        );
        return rep;
    }

    let backup_id = match create_backup(paths, &rep.path, existed, existed.then_some(before.as_bytes()), reason) {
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
    rep.message = if ok {
        format!(
            "ArnetOS-bestand \"{}\" bijgewerkt (gecontroleerd op schijf). Automatische back-up: {backup_id}.\n```diff\n{}\n```",
            rep.path,
            rep.diff.chars().take(4_000).collect::<String>()
        )
    } else {
        format!("Schrijven kon niet worden geverifieerd; zet eventueel back-up {backup_id} terug.")
    };
    let _ = append_log(
        paths,
        "ARIA",
        "ArnetOS broncode gewijzigd",
        &format!("[{}] {} · back-up: {} · reden: {}", rep.task_id, rep.path, backup_id, reason.trim().chars().take(180).collect::<String>()),
    );
    rep
}

/// Zet een automatische back-up van een ArnetOS-codewijziging weer terug en controleert op schijf.
pub fn restore_backup(paths: &Paths, root: &Path, backup_id: &str) -> Result<String, String> {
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
    let _ = append_log(paths, "ARIA", "ArnetOS broncode teruggezet", &format!("{} ← back-up {id}", meta.path));
    Ok(format!("ArnetOS-bestand \"{}\" is teruggezet vanuit back-up {id} (gecontroleerd op schijf).", meta.path))
}

/// Recente automatische back-ups (nieuwste eerst, max 30).
pub fn list_backups(paths: &Paths) -> Vec<BackupEntry> {
    let dir = backups_dir(paths);
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out: Vec<BackupEntry> = rd
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("meta.json")).ok())
        .filter_map(|s| serde_json::from_str::<BackupEntry>(&s).ok())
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
    fn b379_gesleepte_map_wordt_de_broncodemap() {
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
}
