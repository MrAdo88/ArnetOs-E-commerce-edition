//! ARIA bestandsbeheer (B129, ARIA Computer Control v4 fase A): een projectmap maken, bestanden
//! daarin kopiëren of verplaatsen, verplaatsen ongedaan maken en een bestand hernoemen.
//!
//! Grenzen (zelfde gedachte als `aria_acties`):
//! - Bronbestanden alleen uit de bekende mappen (Bureaublad, Documenten, Downloads, …, ARNET-map),
//!   na het oplossen van `..` en snelkoppelingen; geen verborgen bestanden, geen snelkoppelingen,
//!   geen mappen. Hooguit 50 bestanden per opdracht.
//! - Doelmap altijd binnen `<ARNET-map>/Projecten/<naam>`; de naam wordt streng gecontroleerd
//!   (geen `/`, `..`, gereserveerde Windows-namen). Nooit iets overschrijven: bij een bestaande naam
//!   komt er " (2)" achter.
//! - Kopiëren mag als "Bestanden beheren" aan staat. Verplaatsen en hernoemen veranderen waar je
//!   bestanden staan: die vragen per keer een bevestiging (`confirmed`) en verplaatsen kan
//!   ongedaan worden gemaakt. Verwijderen kan ARIA niet.
//! - Elke uitkomst wordt achteraf op schijf gecontroleerd (bestaat het doel, zelfde grootte, is de
//!   bron weg bij verplaatsen) en komt met een taaknummer in het actielogboek.

use crate::aria_acties::{self, FoundFile};
use crate::store::{append_log, Paths, Settings};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_FILES: usize = 50;

/// Gestructureerd resultaat van één ARIA-actie (v4: taak, gereedschap, toestemming, uitkomst, logboek).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ActionReport {
    pub task_id: String,
    /// Wat er gevraagd werd ("projectmap", "kopiëren", "verplaatsen", "ongedaan", "hernoemen", "sluiten").
    pub action: String,
    /// Welk onderdeel het deed (bijv. "aria_beheer::organize").
    pub tool: String,
    /// "toegestaan", "bevestigen" (nog niets gedaan), "uit" of "noodstop".
    pub permission: String,
    /// "klaar", "deels", "mislukt" of "niet_uitgevoerd".
    pub state: String,
    /// Alles achteraf op schijf (of in de proceslijst) gecontroleerd?
    pub verified: bool,
    pub message: String,
    pub error: String,
    /// Het taaknummer staat ook in het actielogboek: zo vind je de regel terug.
    pub audit_ref: String,
    /// Doelmap (bij projectmap/organiseren).
    pub folder: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub source: String,
    pub target: String,
    /// "gekopieerd", "verplaatst", "hernoemd", "teruggezet", "overgeslagen" of "mislukt".
    pub state: String,
    pub error: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Copy,
    Move,
}

static SEQ: AtomicU64 = AtomicU64::new(0);

pub fn new_task_id() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("aria-{ms}-{}", SEQ.fetch_add(1, Ordering::Relaxed))
}

/// `<ARNET-map>/Projecten`.
pub fn projects_root() -> PathBuf {
    crate::bestanden::root().join("Projecten")
}

/// Een veilige map- of bestandsnaam (één onderdeel, geen pad).
pub fn clean_name(name: &str) -> Result<String, String> {
    let n = name.trim().trim_end_matches(['.', ' ']).to_string();
    let len = n.chars().count();
    if !(1..=60).contains(&len) {
        return Err("Geef een naam van 1 tot 60 tekens".into());
    }
    if n.starts_with('.') || n.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)) {
        return Err("Een naam mag geen / \\ : * ? \" < > | bevatten en niet met een punt beginnen".into());
    }
    let stem = n.split('.').next().unwrap_or("").to_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        return Err("Deze naam is op Windows gereserveerd; kies een andere".into());
    }
    Ok(n)
}

/// Mag ARIA bestanden beheren? Noodstop en de schakelaar in Instellingen.
/// Brain Core fase 7a: gaat door de kluisdeur van Brain Core (`brain_core::aria_kluisdeur`, niveau "beheren").
pub fn permission(paths: &Paths, settings: &Settings) -> Result<(), (String, String)> {
    match crate::brain_core::aria_kluisdeur(paths, settings, "beheren") {
        Ok(()) => Ok(()),
        Err(e) if e == crate::brain_core::ARIA_NOODSTOP => Err(("noodstop".into(), e)),
        Err(_) => Err(("uit".into(), "Bestanden beheren staat uit bij Instellingen → AI & Agents → ARIA-acties".into())),
    }
}

/// Maakt (of hergebruikt) `<base>/<naam>`; geeft het pad en of hij nieuw is.
pub fn make_project_in(base: &Path, name: &str) -> Result<(PathBuf, bool), String> {
    let name = clean_name(name)?;
    std::fs::create_dir_all(base).map_err(|e| format!("Kan de map Projecten niet maken: {e}"))?;
    let dir = base.join(&name);
    if dir.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("Op die plek staat een snelkoppeling; kies een andere naam".into());
    }
    let created = !dir.exists();
    if dir.exists() && !dir.is_dir() {
        return Err("Er staat al een bestand met die naam; kies een andere naam".into());
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("Kan de map niet maken: {e}"))?;
    if !dir.is_dir() {
        return Err("De map is niet gemaakt".into());
    }
    Ok((dir, created))
}

/// Controleert een bronbestand: echt bestand (geen snelkoppeling of map), niet verborgen, in een bekende map.
pub fn source_in(roots: &[(String, PathBuf)], path: &str) -> Result<PathBuf, String> {
    let p = Path::new(path);
    let meta = p.symlink_metadata().map_err(|_| "Dit bestand bestaat niet (meer)".to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("ARIA verplaatst alleen gewone bestanden, geen mappen of snelkoppelingen".into());
    }
    let real = p.canonicalize().map_err(|_| "Dit bestand bestaat niet (meer)".to_string())?;
    if real.file_name().and_then(|n| n.to_str()).is_none_or(|n| n.starts_with('.')) {
        return Err("Verborgen bestanden laat ARIA met rust".into());
    }
    if !roots.iter().any(|(_, r)| r.canonicalize().is_ok_and(|r| real.starts_with(r))) {
        return Err("ARIA beheert alleen bestanden uit je bekende mappen (Documenten, Downloads, …)".into());
    }
    Ok(real)
}

/// Een vrije naam in `dir`: "naam.ext", anders "naam (2).ext", … (nooit overschrijven).
fn free_target(dir: &Path, file_name: &str) -> Result<PathBuf, String> {
    let first = dir.join(file_name);
    if first.symlink_metadata().is_err() {
        return Ok(first);
    }
    let (stem, ext) = match file_name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (file_name.to_string(), String::new()),
    };
    for i in 2..1000 {
        let t = dir.join(format!("{stem} ({i}){ext}"));
        if t.symlink_metadata().is_err() {
            return Ok(t);
        }
    }
    Err("Geen vrije naam gevonden".into())
}

fn size(p: &Path) -> Option<u64> {
    p.symlink_metadata().ok().filter(|m| m.is_file()).map(|m| m.len())
}

/// Verplaatsen: eerst hernoemen (zelfde schijf); anders kopiëren, controleren en pas dan de bron weg.
fn move_file(src: &Path, dst: &Path) -> Result<(), String> {
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    let n = std::fs::copy(src, dst).map_err(|e| format!("Kopiëren lukte niet: {e}"))?;
    if Some(n) != size(src) || size(dst) != Some(n) {
        let _ = std::fs::remove_file(dst);
        return Err("Het gekopieerde bestand klopt niet; de bron is blijven staan".into());
    }
    std::fs::remove_file(src).map_err(|e| format!("Gekopieerd, maar het origineel kon niet weg: {e}"))
}

/// Kopieert of verplaatst bestanden naar `dest` en controleert elk resultaat op schijf.
pub fn transfer(roots: &[(String, PathBuf)], files: &[String], dest: &Path, mode: Mode) -> Vec<Item> {
    let dest_real = dest.canonicalize().unwrap_or_else(|_| dest.to_path_buf());
    let mut out = Vec::new();
    let mut done: Vec<PathBuf> = Vec::new();
    for f in files.iter().take(MAX_FILES) {
        let mut item = Item { source: f.clone(), target: String::new(), state: "mislukt".into(), error: String::new() };
        let src = match source_in(roots, f) {
            Ok(s) => s,
            Err(e) => {
                item.error = e;
                out.push(item);
                continue;
            }
        };
        if done.contains(&src) {
            item.state = "overgeslagen".into();
            item.error = "Dubbel in de lijst".into();
            out.push(item);
            continue;
        }
        if src.parent() == Some(dest_real.as_path()) {
            item.state = "overgeslagen".into();
            item.error = "Staat al in deze map".into();
            item.target = src.to_string_lossy().to_string();
            out.push(item);
            continue;
        }
        let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let target = match free_target(dest, &name) {
            Ok(t) => t,
            Err(e) => {
                item.error = e;
                out.push(item);
                continue;
            }
        };
        let before = size(&src);
        let res = match mode {
            Mode::Copy => std::fs::copy(&src, &target).map(|_| ()).map_err(|e| format!("Kopiëren lukte niet: {e}")),
            Mode::Move => move_file(&src, &target),
        };
        item.target = target.to_string_lossy().to_string();
        match res {
            Err(e) => item.error = e,
            Ok(()) => {
                // Controle: doel bestaat met dezelfde grootte; bij verplaatsen is de bron weg.
                let ok = size(&target) == before && (mode == Mode::Copy || src.symlink_metadata().is_err());
                if ok {
                    item.state = if mode == Mode::Copy { "gekopieerd" } else { "verplaatst" }.into();
                } else {
                    item.error = "Na afloop klopte het niet (grootte of bron)".into();
                }
            }
        }
        done.push(src);
        out.push(item);
    }
    out
}

/// Verplaatsen terugdraaien: alleen items die ARIA verplaatste, als het doel er nog is en de oude plek
/// vrij is en in een bekende map ligt.
pub fn undo(items: &[Item], places: &Places) -> Vec<Item> {
    let base = places.projects.canonicalize().unwrap_or_else(|_| places.projects.clone());
    let known = |dir: &Path| dir.canonicalize().is_ok_and(|d| places.roots.iter().any(|(_, r)| r.canonicalize().is_ok_and(|r| d.starts_with(r))));
    items
        .iter()
        .take(MAX_FILES)
        .filter(|i| i.state == "verplaatst")
        .map(|i| {
            let (src, dst) = (Path::new(&i.target), Path::new(&i.source));
            let mut it = Item { source: i.target.clone(), target: i.source.clone(), state: "mislukt".into(), error: String::new() };
            let inside = src.canonicalize().is_ok_and(|p| p.starts_with(&base));
            if !inside || src.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
                it.error = "Dit bestand staat niet meer in de projectmap".into();
            } else if dst.symlink_metadata().is_ok() {
                it.error = "Op de oude plek staat nu een ander bestand; niets overschreven".into();
            } else if !dst.parent().is_some_and(Path::is_dir) {
                it.error = "De oude map bestaat niet meer".into();
            } else if !dst.parent().is_some_and(known) || dst.file_name().is_none_or(|n| n.to_string_lossy().starts_with('.')) {
                it.error = "De oude plek ligt niet in je bekende mappen; niets verplaatst".into();
            } else {
                let before = size(src);
                match move_file(src, dst) {
                    Ok(()) if size(dst) == before && src.symlink_metadata().is_err() => it.state = "teruggezet".into(),
                    Ok(()) => it.error = "Na afloop klopte het niet".into(),
                    Err(e) => it.error = e,
                }
            }
            it
        })
        .collect()
}

/// Hernoemen in dezelfde map; de soort (extensie) blijft gelijk. Nooit overschrijven.
pub fn rename_in(roots: &[(String, PathBuf)], path: &str, new_name: &str) -> Result<Item, String> {
    let src = source_in(roots, path)?;
    let ext = src.extension().map(|e| e.to_string_lossy().to_string());
    let mut name = clean_name(new_name)?;
    let has_ext = Path::new(&name).extension().map(|e| e.to_string_lossy().to_lowercase());
    match (&ext, has_ext) {
        (Some(e), Some(n)) if e.to_lowercase() != n => return Err(format!("De soort bestand blijft .{e}; ARIA verandert de extensie niet")),
        (Some(e), None) => name = format!("{name}.{e}"),
        _ => {}
    }
    let dir = src.parent().ok_or("Geen map")?;
    let target = dir.join(&name);
    if target.symlink_metadata().is_ok() {
        return Err("Er bestaat al een bestand met die naam; niets overschreven".into());
    }
    let before = size(&src);
    std::fs::rename(&src, &target).map_err(|e| format!("Hernoemen lukte niet: {e}"))?;
    let ok = size(&target) == before && src.symlink_metadata().is_err();
    Ok(Item { source: src.to_string_lossy().to_string(), target: target.to_string_lossy().to_string(), state: if ok { "hernoemd".into() } else { "mislukt".into() }, error: if ok { String::new() } else { "Na afloop klopte het niet".into() } })
}

fn report(action: &str, tool: &str) -> ActionReport {
    let id = new_task_id();
    ActionReport { task_id: id.clone(), action: action.into(), tool: tool.into(), permission: "toegestaan".into(), state: "niet_uitgevoerd".into(), verified: false, message: String::new(), error: String::new(), audit_ref: id, folder: String::new(), items: Vec::new() }
}

fn log(paths: &Paths, r: &ActionReport) {
    let names: Vec<String> = r.items.iter().take(10).map(|i| format!("{} ({})", Path::new(&i.source).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), i.state)).collect();
    let detail = format!("[{}] {} · {} · gecontroleerd: {}{}{}", r.task_id, r.state, r.permission, if r.verified { "ja" } else { "nee" }, if r.folder.is_empty() { String::new() } else { format!(" · map: {}", r.folder) }, if names.is_empty() { String::new() } else { format!(" · {}", names.join(", ")) });
    let _ = append_log(paths, "ARIA", &format!("ARIA-actie: {}", r.action), &detail.chars().filter(|c| !c.is_control()).take(900).collect::<String>());
}

fn summarize(r: &mut ActionReport, ok_state: &str) {
    let ok = r.items.iter().filter(|i| i.state == ok_state).count();
    let skipped = r.items.iter().filter(|i| i.state == "overgeslagen").count();
    let failed = r.items.len() - ok - skipped;
    r.state = if failed == 0 && ok > 0 { "klaar" } else if ok > 0 { "deels" } else if failed == 0 && skipped > 0 { "klaar" } else { "mislukt" }.into();
    r.verified = failed == 0;
    if let Some(e) = r.items.iter().find(|i| i.state == "mislukt") {
        r.error = e.error.clone();
    }
}

/// "Maak een projectmap X" en eventueel bestanden erin kopiëren of verplaatsen. Verplaatsen zonder
/// `confirmed` doet niets en vraagt om bevestiging.
/// Waar ARIA mag lezen (bekende mappen) en waar projectmappen komen.
pub struct Places {
    pub roots: Vec<(String, PathBuf)>,
    pub projects: PathBuf,
}

impl Places {
    /// De echte plekken op deze computer.
    pub fn system() -> Self {
        Places { roots: roots(), projects: projects_root() }
    }
}

pub fn organize(paths: &Paths, settings: &Settings, places: &Places, name: &str, files: &[String], mode: Mode, confirmed: bool) -> ActionReport {
    let (roots, projects) = (&places.roots[..], places.projects.as_path());
    let action = if files.is_empty() { "projectmap" } else if mode == Mode::Copy { "kopiëren" } else { "verplaatsen" };
    let mut r = report(action, "aria_beheer::organize");
    if let Err((p, msg)) = permission(paths, settings) {
        r.permission = p;
        r.error = msg.clone();
        r.message = msg;
        log(paths, &r);
        return r;
    }
    if files.len() > MAX_FILES {
        r.state = "mislukt".into();
        r.error = format!("Hooguit {MAX_FILES} bestanden per keer");
        r.message = r.error.clone();
        log(paths, &r);
        return r;
    }
    if mode == Mode::Move && !files.is_empty() && !confirmed {
        r.permission = "bevestigen".into();
        r.message = format!("Ik verplaats {} bestand(en) naar de projectmap \"{}\". Bevestig dit eerst; je kunt het daarna ongedaan maken.", files.len(), name.trim());
        return r;
    }
    let (dir, created) = match make_project_in(projects, name) {
        Ok(x) => x,
        Err(e) => {
            r.state = "mislukt".into();
            r.error = e.clone();
            r.message = e;
            log(paths, &r);
            return r;
        }
    };
    r.folder = dir.to_string_lossy().to_string();
    if files.is_empty() {
        r.state = "klaar".into();
        r.verified = dir.is_dir();
        r.message = format!("Projectmap \"{}\" {} (gecontroleerd).", dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), if created { "gemaakt" } else { "bestond al" });
    } else {
        // De doelmap zelf hoort ook bij de toegestane plekken (bestanden staan er nog niet in).
        r.items = transfer(roots, files, &dir, mode);
        summarize(&mut r, if mode == Mode::Copy { "gekopieerd" } else { "verplaatst" });
        let ok = r.items.iter().filter(|i| i.state == "gekopieerd" || i.state == "verplaatst").count();
        r.message = format!("{ok} van {} bestand(en) {} naar \"{}\" (gecontroleerd op schijf){}.", r.items.len(), if mode == Mode::Copy { "gekopieerd" } else { "verplaatst" }, dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), if r.error.is_empty() { String::new() } else { format!("; niet gelukt: {}", r.error) });
    }
    log(paths, &r);
    r
}

pub fn undo_move(paths: &Paths, settings: &Settings, places: &Places, items: &[Item]) -> ActionReport {
    let mut r = report("ongedaan", "aria_beheer::undo");
    if let Err((p, msg)) = permission(paths, settings) {
        r.permission = p;
        r.error = msg.clone();
        r.message = msg;
        log(paths, &r);
        return r;
    }
    r.items = undo(items, places);
    summarize(&mut r, "teruggezet");
    let ok = r.items.iter().filter(|i| i.state == "teruggezet").count();
    r.message = format!("{ok} van {} bestand(en) teruggezet op de oude plek{}.", r.items.len(), if r.error.is_empty() { String::new() } else { format!("; niet gelukt: {}", r.error) });
    log(paths, &r);
    r
}

pub fn rename(paths: &Paths, settings: &Settings, roots: &[(String, PathBuf)], path: &str, new_name: &str, confirmed: bool) -> ActionReport {
    let mut r = report("hernoemen", "aria_beheer::rename");
    if let Err((p, msg)) = permission(paths, settings) {
        r.permission = p;
        r.error = msg.clone();
        r.message = msg;
        log(paths, &r);
        return r;
    }
    if !confirmed {
        r.permission = "bevestigen".into();
        r.message = format!("Ik hernoem \"{}\" naar \"{}\". Bevestig dit eerst.", Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), new_name.trim());
        return r;
    }
    match rename_in(roots, path, new_name) {
        Ok(item) => {
            r.items = vec![item];
            summarize(&mut r, "hernoemd");
            r.message = if r.verified { format!("Hernoemd naar \"{}\" (gecontroleerd).", Path::new(&r.items[0].target).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()) } else { r.error.clone() };
        }
        Err(e) => {
            r.state = "mislukt".into();
            r.error = e.clone();
            r.message = e;
        }
    }
    log(paths, &r);
    r
}

/// De bekende mappen plus de projectmappen (waar ARIA zelf bestanden neerzet).
pub fn roots() -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = aria_acties::folders().into_iter().filter(|f| f.available).filter_map(|f| aria_acties::folder(&f.id).ok().map(|p| (f.id, p))).collect();
    if let Ok(p) = std::fs::create_dir_all(projects_root()).map(|_| projects_root()) {
        v.push(("projecten".into(), p));
    }
    v
}

/// Zet zoekresultaten om naar paden (voor "zet deze bestanden in …").
pub fn paths_of(files: &[FoundFile]) -> Vec<String> {
    files.iter().map(|f| f.path.clone()).collect()
}

/// Veilige bestandsextensies die ARIA mag aanmaken (tekst, documenten, data en broncode).
/// Uitvoerbare bestanden en systeemscripts (.exe, .bat, .cmd, .ps1, .sh, .msi, .vbs, …) zijn verboden.
const CREATABLE_EXTS: &[&str] = &[
    "txt", "md", "markdown", "csv", "tsv", "json", "jsonl", "yaml", "yml", "toml", "xml", "html", "htm", "css", "scss",
    "js", "mjs", "cjs", "ts", "tsx", "jsx", "rs", "py", "go", "java", "c", "h", "cpp", "hpp", "cs", "php", "rb", "sql",
    "ini", "cfg", "conf", "log", "rtf", "svg",
];

const MAX_CREATE_BYTES: usize = 256 * 1024;

/// Controleert en normaliseert de bestandsnaam voor het aanmaken; zonder extensie wordt `.txt` gekozen.
pub fn clean_creatable_name(name: &str) -> Result<String, String> {
    let base = clean_name(name)?;
    let ext = Path::new(&base).extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
    match ext {
        Some(e) if CREATABLE_EXTS.contains(&e.as_str()) => Ok(base),
        Some(e) => Err(format!("ARIA maakt uit veiligheidsoverwegingen geen .{e}-bestanden aan (alleen tekst, documenten, data of broncode)")),
        None => {
            let with_ext = format!("{base}.txt");
            clean_name(&with_ext)
        }
    }
}

fn resolve_folder_id(folder: &str) -> &'static str {
    match folder.trim().to_ascii_lowercase().as_str() {
        "" | "documenten" | "documents" | "mijn documenten" => "documenten",
        "bureaublad" | "desktop" => "bureaublad",
        "downloads" | "download" => "downloads",
        "afbeeldingen" | "pictures" | "foto's" | "fotos" => "afbeeldingen",
        "videos" | "video's" | "films" => "videos",
        "muziek" | "music" => "muziek",
        "arnet" | "arnet-map" | "arnet map" => "arnet",
        "projecten" | "projectmap" | "projects" => "projecten",
        _ => "",
    }
}

/// Nieuw bestand aanmaken in één van de bekende mappen (Bureaublad, Documenten, Downloads, ARNET-map, …).
/// Overschrijft nooit stilzwijgend: bestaat het bestand al, dan vraagt ARIA eerst bevestiging (`confirmed`).
#[allow(clippy::too_many_arguments)]
pub fn create_file(
    paths: &Paths,
    settings: &Settings,
    roots: &[(String, PathBuf)],
    folder: &str,
    name: &str,
    content: &str,
    overwrite: bool,
    confirmed: bool,
) -> ActionReport {
    let mut r = report("aanmaken", "aria_beheer::create_file");
    if let Err((p, msg)) = permission(paths, settings) {
        r.permission = p;
        r.error = msg.clone();
        r.message = msg;
        log(paths, &r);
        return r;
    }
    if content.len() > MAX_CREATE_BYTES {
        r.state = "mislukt".into();
        r.error = format!("Inhoud is te groot (max. {} KB)", MAX_CREATE_BYTES / 1024);
        r.message = r.error.clone();
        log(paths, &r);
        return r;
    }
    let clean = match clean_creatable_name(name) {
        Ok(n) => n,
        Err(e) => {
            r.state = "mislukt".into();
            r.error = e.clone();
            r.message = e;
            log(paths, &r);
            return r;
        }
    };
    let folder_id = resolve_folder_id(folder);
    let dir = match roots.iter().find(|(id, _)| id == folder_id).map(|(_, p)| p.clone()) {
        Some(d) => d,
        None => {
            r.state = "mislukt".into();
            r.error = "Onbekende of niet-beschikbare map. Kies Bureaublad, Documenten, Downloads, Afbeeldingen, Video's, Muziek of de ARNET-map".into();
            r.message = r.error.clone();
            log(paths, &r);
            return r;
        }
    };
    if let Err(e) = std::fs::create_dir_all(&dir) {
        r.state = "mislukt".into();
        r.error = format!("Kan de doelmap niet openen: {e}");
        r.message = r.error.clone();
        log(paths, &r);
        return r;
    }
    let dir_real = match dir.canonicalize() {
        Ok(d) => d,
        Err(e) => {
            r.state = "mislukt".into();
            r.error = format!("Doelmap niet bereikbaar: {e}");
            r.message = r.error.clone();
            log(paths, &r);
            return r;
        }
    };
    r.folder = dir_real.to_string_lossy().to_string();
    let initial = dir_real.join(&clean);
    let exists = initial.symlink_metadata().is_ok();
    if exists {
        if initial.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink() || m.is_dir()) {
            r.state = "mislukt".into();
            r.error = "Op deze plek staat al een map of snelkoppeling; kies een andere naam".into();
            r.message = r.error.clone();
            log(paths, &r);
            return r;
        }
        if !confirmed {
            r.permission = "bevestigen".into();
            r.message = format!(
                "Het bestand \"{clean}\" bestaat al in {folder_id}. Bevestig om het te overschrijven (anders verandert er niets)."
            );
            return r;
        }
    }
    let target = if exists && !overwrite {
        match free_target(&dir_real, &clean) {
            Ok(t) => t,
            Err(e) => {
                r.state = "mislukt".into();
                r.error = e.clone();
                r.message = e;
                log(paths, &r);
                return r;
            }
        }
    } else {
        initial
    };
    if let Err(e) = std::fs::write(&target, content.as_bytes()) {
        r.state = "mislukt".into();
        r.error = format!("Bestand opslaan mislukt: {e}");
        r.message = r.error.clone();
        log(paths, &r);
        return r;
    }
    let expected = content.len() as u64;
    let ok = target.canonicalize().is_ok_and(|p| p.starts_with(&dir_real)) && size(&target) == Some(expected);
    let file_name = target.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(clean);
    let target_str = target.to_string_lossy().to_string();
    r.items = vec![Item {
        source: file_name.clone(),
        target: target_str.clone(),
        state: if ok { "aangemaakt".into() } else { "mislukt".into() },
        error: if ok { String::new() } else { "Na afloop klopte de bestandsgrootte niet".into() },
    }];
    r.state = if ok { "klaar".into() } else { "mislukt".into() };
    r.verified = ok;
    r.message = if ok {
        format!("Bestand \"{file_name}\" {} in {folder_id} (gecontroleerd op schijf).", if exists && overwrite { "bijgewerkt" } else { "aangemaakt" })
    } else {
        "Het bestand kon na het schrijven niet worden gecontroleerd.".into()
    };
    log(paths, &r);
    r
}

/// Voor agents via de takenmotor (`bestand.aanmaken`): maakt een nieuw bestand aan in een bekende map.
/// Schrijft nooit sleutels weg en overschrijft nooit een bestaand bestand.
pub fn create_file_for_agent(roots: &[(String, PathBuf)], folder: &str, name: &str, content: &str) -> Result<String, String> {
    if content.len() > MAX_CREATE_BYTES {
        return Err(format!("Inhoud is te groot (max. {} KB)", MAX_CREATE_BYTES / 1024));
    }
    if crate::geheugen::looks_secret(content) {
        return Err("De inhoud lijkt een sleutel of wachtwoord te bevatten; niet opgeslagen".into());
    }
    let clean = clean_creatable_name(name)?;
    let folder_id = resolve_folder_id(folder);
    let dir = roots
        .iter()
        .find(|(id, _)| id == folder_id)
        .map(|(_, p)| p.clone())
        .ok_or("Onbekende map. Kies documenten, bureaublad, downloads of arnet")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Kan doelmap niet openen: {e}"))?;
    let dir_real = dir.canonicalize().map_err(|e| format!("Doelmap niet bereikbaar: {e}"))?;
    let target = dir_real.join(&clean);
    if target.symlink_metadata().is_ok() {
        return Err(format!("Het bestand \"{clean}\" bestaat al in {folder_id}; agents overschrijven nooit bestaande bestanden"));
    }
    std::fs::write(&target, content.as_bytes()).map_err(|e| format!("Bestand opslaan mislukt: {e}"))?;
    let ok = target.canonicalize().is_ok_and(|p| p.starts_with(&dir_real)) && size(&target) == Some(content.len() as u64);
    if !ok {
        return Err("Na het schrijven kon het bestand niet worden gecontroleerd".into());
    }
    Ok(format!("Bestand \"{clean}\" aangemaakt in {folder_id}: {} ({} bytes)", target.display(), content.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Paths, Settings, Vec<(String, PathBuf)>, PathBuf, Places) {
        let d = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let s = Settings { aria_beheren: true, ..Default::default() };
        let docs = d.path().join("Documenten");
        std::fs::create_dir_all(&docs).unwrap();
        let projects = d.path().join("ARNET/Projecten");
        let roots = vec![("documenten".to_string(), docs), ("projecten".to_string(), projects.clone())];
        let places = Places { roots: roots.clone(), projects: projects.clone() };
        (d, paths, s, roots, projects, places)
    }

    #[test]
    fn namen_worden_streng_gecontroleerd() {
        assert_eq!(clean_name("  Avatar 2026 ").unwrap(), "Avatar 2026");
        for bad in ["", "../x", "a/b", "a\\b", ".verborgen", "CON", "com1", "lpt9.txt", "x:y", &"a".repeat(61)] {
            assert!(clean_name(bad).is_err(), "{bad}");
        }
        assert!(clean_name("Console").is_ok());
    }

    #[test]
    fn projectmap_maken_en_bestanden_kopieren_en_verplaatsen_met_controle() {
        let (d, paths, s, roots, projects, places) = setup();
        let docs = &roots[0].1;
        std::fs::write(docs.join("avatar.glb"), b"glb-data").unwrap();
        std::fs::write(docs.join("textuur.png"), b"png").unwrap();
        std::fs::write(docs.join(".geheim"), b"x").unwrap();
        let buiten = d.path().join("buiten.txt");
        std::fs::write(&buiten, b"x").unwrap();

        let r = organize(&paths, &s, &places, "Avatar", &[], Mode::Copy, false);
        assert_eq!((r.state.as_str(), r.verified), ("klaar", true), "{r:?}");
        assert!(projects.join("Avatar").is_dir());
        assert!(r.task_id.starts_with("aria-") && r.audit_ref == r.task_id);

        let files: Vec<String> = ["avatar.glb", "textuur.png", ".geheim"].iter().map(|n| docs.join(n).to_string_lossy().to_string()).chain([buiten.to_string_lossy().to_string()]).collect();
        let r = organize(&paths, &s, &places, "Avatar", &files, Mode::Copy, false);
        assert_eq!(r.state, "deels", "{r:?}");
        assert_eq!(r.items.iter().filter(|i| i.state == "gekopieerd").count(), 2);
        assert!(docs.join("avatar.glb").exists(), "kopiëren laat de bron staan");
        assert_eq!(std::fs::read(projects.join("Avatar/avatar.glb")).unwrap(), b"glb-data");

        // Nogmaals kopiëren overschrijft niets: "avatar (2).glb".
        let r = organize(&paths, &s, &places, "Avatar", &files[..1], Mode::Copy, false);
        assert!(r.items[0].target.ends_with("avatar (2).glb"), "{r:?}");

        // Verplaatsen zonder bevestiging doet niets.
        let r = organize(&paths, &s, &places, "Nieuw", &files[..2], Mode::Move, false);
        assert_eq!((r.permission.as_str(), r.state.as_str()), ("bevestigen", "niet_uitgevoerd"));
        assert!(!projects.join("Nieuw").exists() && docs.join("avatar.glb").exists());

        let r = organize(&paths, &s, &places, "Nieuw", &files[..2], Mode::Move, true);
        assert_eq!((r.state.as_str(), r.verified), ("klaar", true), "{r:?}");
        assert!(!docs.join("avatar.glb").exists() && projects.join("Nieuw/avatar.glb").exists());

        // Ongedaan maken zet alles terug.
        let u = undo_move(&paths, &s, &places, &r.items);
        assert_eq!((u.state.as_str(), u.verified), ("klaar", true), "{u:?}");
        assert!(docs.join("avatar.glb").exists() && !projects.join("Nieuw/avatar.glb").exists());
        // Ongedaan maken met een verzonnen item buiten de projectmap doet niets.
        let fake = vec![Item { source: docs.join("x.txt").to_string_lossy().to_string(), target: buiten.to_string_lossy().to_string(), state: "verplaatst".into(), error: String::new() }];
        assert_eq!(undo_move(&paths, &s, &places, &fake).items[0].state, "mislukt");
        assert!(buiten.exists());
        // Een verzonnen "oude plek" buiten de bekende mappen: niets verplaatst.
        std::fs::write(projects.join("Nieuw/los.txt"), b"x").unwrap();
        let weg = vec![Item { source: d.path().join("autostart.txt").to_string_lossy().to_string(), target: projects.join("Nieuw/los.txt").to_string_lossy().to_string(), state: "verplaatst".into(), error: String::new() }];
        let u2 = undo_move(&paths, &s, &places, &weg);
        assert_eq!(u2.items[0].state, "mislukt", "{u2:?}");
        assert!(projects.join("Nieuw/los.txt").exists() && !d.path().join("autostart.txt").exists());

        // Elke uitvoering staat met het taaknummer in het actielogboek.
        let log = crate::store::read_log(&paths, 50).unwrap();
        assert!(log.iter().any(|e| e.detail.contains(&u.task_id) && e.action.contains("ongedaan")), "{log:?}");
    }

    #[test]
    fn uit_noodstop_en_hernoemen() {
        let (_d, paths, mut s, roots, projects, places) = setup();
        let docs = roots[0].1.clone();
        std::fs::write(docs.join("offerte.pdf"), b"pdf").unwrap();
        std::fs::write(docs.join("bestaat.pdf"), b"pdf").unwrap();
        let f = docs.join("offerte.pdf").to_string_lossy().to_string();

        assert_eq!(rename(&paths, &s, &roots, &f, "klant", false).permission, "bevestigen");
        assert!(docs.join("offerte.pdf").exists());
        assert_eq!(rename(&paths, &s, &roots, &f, "bestaat", true).state, "mislukt", "niet overschrijven");
        assert_eq!(rename(&paths, &s, &roots, &f, "klant.exe", true).state, "mislukt", "extensie blijft");
        let r = rename(&paths, &s, &roots, &f, "offerte klant", true);
        assert_eq!((r.state.as_str(), r.verified), ("klaar", true), "{r:?}");
        assert!(docs.join("offerte klant.pdf").exists() && !docs.join("offerte.pdf").exists());

        crate::store::set_emergency_stop(&paths, true, "test").unwrap();
        let r = organize(&paths, &s, &places, "X", &[], Mode::Copy, false);
        assert_eq!(r.permission, "noodstop");
        crate::store::set_emergency_stop(&paths, false, "test").unwrap();
        s.aria_beheren = false;
        let r = organize(&paths, &s, &places, "X", &[], Mode::Copy, false);
        assert_eq!((r.permission.as_str(), r.state.as_str()), ("uit", "niet_uitgevoerd"));
        assert!(!projects.join("X").exists());
    }

    #[cfg(unix)]
    #[test]
    fn snelkoppelingen_en_mappen_worden_niet_verplaatst() {
        let (d, _paths, _s, roots, _projects, _places) = setup();
        let docs = &roots[0].1;
        let outside = d.path().join("buiten.txt");
        std::fs::write(&outside, b"x").unwrap();
        std::os::unix::fs::symlink(&outside, docs.join("link.txt")).unwrap();
        std::fs::create_dir_all(docs.join("submap")).unwrap();
        assert!(source_in(&roots, &docs.join("link.txt").to_string_lossy()).is_err());
        assert!(source_in(&roots, &docs.join("submap").to_string_lossy()).is_err());
        assert!(source_in(&roots, &docs.join("../buiten.txt").to_string_lossy()).is_err());
    }

    #[test]
    fn bestand_aanmaken_zonder_stilzwijgend_overschrijven_en_zonder_uitvoerbare_bestanden() {
        let (_d, paths, mut s, roots, _projects, _places) = setup();
        let docs = roots[0].1.clone();

        // Nieuw bestand zonder extensie krijgt .txt
        let r = create_file(&paths, &s, &roots, "documenten", "notities", "Hallo ARNET", false, false);
        assert_eq!((r.state.as_str(), r.verified), ("klaar", true), "{r:?}");
        assert_eq!(std::fs::read_to_string(docs.join("notities.txt")).unwrap(), "Hallo ARNET");

        // Bestaat al -> vraagt bevestiging, overschrijft niets
        let dup = create_file(&paths, &s, &roots, "documenten", "notities.txt", "Nieuw", true, false);
        assert_eq!((dup.permission.as_str(), dup.state.as_str()), ("bevestigen", "niet_uitgevoerd"));
        assert_eq!(std::fs::read_to_string(docs.join("notities.txt")).unwrap(), "Hallo ARNET");

        // Na bevestiging met overwrite=true -> werkt bij en controleert op schijf
        let ov = create_file(&paths, &s, &roots, "documenten", "notities.txt", "Bijgewerkt", true, true);
        assert_eq!((ov.state.as_str(), ov.verified), ("klaar", true), "{ov:?}");
        assert_eq!(std::fs::read_to_string(docs.join("notities.txt")).unwrap(), "Bijgewerkt");

        // Uitvoerbare bestanden en pad-ontsnapping geweigerd
        assert_eq!(create_file(&paths, &s, &roots, "documenten", "script.exe", "x", false, false).state, "mislukt");
        assert_eq!(create_file(&paths, &s, &roots, "documenten", "run.ps1", "x", false, false).state, "mislukt");
        assert_eq!(create_file(&paths, &s, &roots, "documenten", "../escape.txt", "x", false, false).state, "mislukt");

        // Agent-variant: geen sleutels, geen overschrijven
        assert!(create_file_for_agent(&roots, "documenten", "plan.md", "# Plan\nStap 1").is_ok());
        assert!(create_file_for_agent(&roots, "documenten", "plan.md", "ander").unwrap_err().contains("bestaat al"));
        assert!(create_file_for_agent(&roots, "documenten", "lek.txt", "sk-1234567890abcdefghijklmnop").unwrap_err().contains("sleutel"));

        // Niveau 4 uit -> geweigerd
        s.aria_beheren = false;
        assert_eq!(create_file(&paths, &s, &roots, "documenten", "uit.txt", "x", false, false).permission, "uit");
    }
}
