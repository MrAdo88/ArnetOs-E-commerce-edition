//! Design Edition: overzicht van de studio (Fase 8, B41). Welke ontwerpprogramma's er staan (met
//! versie), je recente ontwerpen in ~/Ontwerpen, en "Klaar voor web": van een afbeelding een lichte
//! WebP- en JPG-versie maken voor websites en social media. Het origineel wordt nooit veranderd.

use crate::devtools::{parse_version, run};
use crate::store::{append_log, Paths};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Map met ontwerpen (staat in de persoonlijke map van elke nieuwe gebruiker).
pub const DESIGN_DIR: &str = "Ontwerpen";
/// Submap waar "Klaar voor web" de nieuwe bestanden neerzet.
pub const EXPORT_DIR: &str = "Klaar-voor-web";
const MAX_FILES: usize = 20;
/// Grootste origineel dat "Klaar voor web" accepteert.
const MAX_INPUT_BYTES: u64 = 200 * 1024 * 1024;

/// (id, naam, programma, argumenten)
const TOOLS: [(&str, &str, &str, &[&str]); 7] = [
    ("gimp", "GIMP", "gimp", &["--version"]),
    ("inkscape", "Inkscape", "inkscape", &["--version"]),
    ("krita", "Krita", "krita", &["--version"]),
    ("scribus", "Scribus", "scribus", &["--version"]),
    ("blender", "Blender", "blender", &["--version"]),
    ("darktable", "darktable", "darktable", &["--version"]),
    ("imagemagick", "ImageMagick", "convert", &["-version"]),
];

/// Bestandstypen die als ontwerp tellen: (extensie, soort)
const KINDS: [(&str, &str); 17] = [
    ("xcf", "GIMP"),
    ("svg", "Inkscape (vector)"),
    ("kra", "Krita"),
    ("ora", "Krita / MyPaint"),
    ("blend", "Blender (3D)"),
    ("sla", "Scribus (opmaak)"),
    ("psd", "Photoshop"),
    ("ai", "Illustrator"),
    ("eps", "EPS (vector)"),
    ("pdf", "PDF"),
    ("png", "Afbeelding"),
    ("jpg", "Afbeelding"),
    ("jpeg", "Afbeelding"),
    ("webp", "Afbeelding"),
    ("tif", "Afbeelding"),
    ("tiff", "Afbeelding"),
    ("gif", "Afbeelding"),
];

/// Afbeeldingen waar "Klaar voor web" mee werkt.
const WEB_INPUT: [&str; 7] = ["png", "jpg", "jpeg", "webp", "tif", "tiff", "gif"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    /// None = niet geïnstalleerd
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DesignFile {
    pub name: String,
    pub path: String,
    /// Map binnen Ontwerpen (leeg = in Ontwerpen zelf)
    pub folder: String,
    pub kind: String,
    pub bytes: u64,
    pub modified: String,
    /// Kan "Klaar voor web" ervan maken?
    pub web_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StudioOverview {
    pub tools: Vec<Tool>,
    pub design_dir: String,
    pub files: Vec<DesignFile>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WebFile {
    pub path: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WebExport {
    pub original_bytes: u64,
    pub files: Vec<WebFile>,
}

pub fn tools() -> Vec<Tool> {
    TOOLS
        .iter()
        .map(|(id, name, program, args)| Tool {
            id: id.to_string(),
            name: name.to_string(),
            version: run(program, args, None, Duration::from_secs(8)).and_then(|o| parse_version(&o)),
        })
        .collect()
}

pub fn design_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(DESIGN_DIR))
}

pub(crate) fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn kind_of(path: &Path) -> Option<&'static str> {
    let ext = extension(path);
    KINDS.iter().find(|(e, _)| *e == ext).map(|(_, k)| *k)
}

/// Recente ontwerpen in `dir` en één niveau submappen (projecten), nieuwste eerst. Verborgen
/// bestanden en de map Klaar-voor-web tellen niet mee.
pub fn files(dir: &Path) -> Vec<DesignFile> {
    let mut found: Vec<(std::time::SystemTime, PathBuf, String, u64)> = Vec::new();
    let mut scan = |d: &Path, folder: &str| {
        let Ok(entries) = std::fs::read_dir(d) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(meta) = e.metadata() else { continue };
            if name.starts_with('.') || !meta.is_file() || kind_of(&e.path()).is_none() {
                continue;
            }
            found.push((meta.modified().unwrap_or(std::time::UNIX_EPOCH), e.path(), folder.to_string(), meta.len()));
        }
    };
    scan(dir, "");
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !name.starts_with('.') && name != EXPORT_DIR {
                scan(&e.path(), &name);
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found
        .into_iter()
        .take(MAX_FILES)
        .map(|(time, path, folder, bytes)| DesignFile {
            name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            kind: kind_of(&path).unwrap_or("").to_string(),
            web_ready: WEB_INPUT.contains(&extension(&path).as_str()),
            path: path.to_string_lossy().into_owned(),
            folder,
            bytes,
            modified: DateTime::<Utc>::from(time).to_rfc3339(),
        })
        .collect()
}

pub fn overview() -> StudioOverview {
    let dir = design_dir().unwrap_or_else(|| PathBuf::from(DESIGN_DIR));
    StudioOverview { tools: tools(), design_dir: dir.to_string_lossy().into_owned(), files: files(&dir) }
}

/// Pad binnen `base` (na het oplossen van symbolische links); anders een foutmelding.
pub fn inside(base: &Path, path: &str) -> Result<PathBuf, String> {
    inside_folder(base, path, DESIGN_DIR)
}

/// Volledig pad (symbolische links opgelost). Windows geeft zo'n pad terug als `\\?\C:\…`;
/// dat voorvoegsel halen we weg, want de gebruiker ziet het pad in de app (B52).
pub(crate) fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let full = path.canonicalize()?;
    if cfg!(windows) {
        if let Some(plain) = without_verbatim_prefix(&full.to_string_lossy()) {
            return Ok(PathBuf::from(plain));
        }
    }
    Ok(full)
}

/// `\\?\C:\map` → `C:\map`. Netwerkpaden (`\\?\UNC\…`) blijven ongewijzigd.
fn without_verbatim_prefix(text: &str) -> Option<String> {
    let rest = text.strip_prefix(r"\\?\")?;
    (!rest.starts_with(r"UNC\")).then(|| rest.to_string())
}

/// Pad binnen de map `base` (in de foutmelding `folder` genoemd), ook na symbolische links.
pub(crate) fn inside_folder(base: &Path, path: &str, folder: &str) -> Result<PathBuf, String> {
    let base = canonical(base).map_err(|_| format!("De map {folder} bestaat niet"))?;
    let target = canonical(Path::new(path)).map_err(|_| "Bestand niet gevonden".to_string())?;
    if !target.starts_with(&base) || target == base {
        return Err(format!("Alleen bestanden uit je map {folder} kunnen hier gebruikt worden."));
    }
    Ok(target)
}

/// Vrije bestandsnaam: naam.webp, anders naam-2.webp, naam-3.webp, … (nooit iets overschrijven).
pub(crate) fn free_name(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{stem}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| dir.join(format!("{stem}-{n}.{ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

fn image_program() -> &'static str {
    if run("magick", &["-version"], None, Duration::from_secs(5)).is_some() {
        "magick"
    } else {
        "convert"
    }
}

/// Maakt van een afbeelding uit Ontwerpen een WebP en een JPG (max. `max_px` breed of hoog,
/// zonder metadata, transparantie op wit bij JPG) in Ontwerpen/Klaar-voor-web.
pub fn export_for_web(paths: &Paths, base: &Path, file: &str, max_px: u32) -> Result<WebExport, String> {
    if !(320..=4000).contains(&max_px) {
        return Err("Kies een maximale maat tussen 320 en 4000 pixels".into());
    }
    let source = inside(base, file)?;
    let ext = extension(&source);
    if !WEB_INPUT.contains(&ext.as_str()) {
        return Err("Klaar voor web werkt met PNG, JPG, WebP, TIFF en GIF. Exporteer je ontwerp eerst als PNG".into());
    }
    let original_bytes = std::fs::metadata(&source).map_err(|e| e.to_string())?.len();
    if original_bytes > MAX_INPUT_BYTES {
        return Err("Dit bestand is te groot (max. 200 MB)".into());
    }
    let out_dir = base.join(EXPORT_DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", out_dir.display()))?;
    let stem: String = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "ontwerp".into());
    let size = format!("{max_px}x{max_px}>");
    let input = format!("{}[0]", source.display()); // bij GIF/TIFF alleen het eerste beeld
    let program = image_program();
    let mut files = Vec::new();
    for (out_ext, extra) in [("webp", vec!["-quality", "80"]), ("jpg", vec!["-background", "white", "-alpha", "remove", "-alpha", "off", "-quality", "82", "-interlace", "Plane"])] {
        let out = free_name(&out_dir, &stem, out_ext);
        let mut args: Vec<String> = vec![input.clone(), "-auto-orient".into(), "-resize".into(), size.clone(), "-strip".into()];
        args.extend(extra.iter().map(|s| s.to_string()));
        args.push(out.display().to_string());
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        run(program, &refs, None, Duration::from_secs(120)).ok_or("Omzetten is mislukt (is ImageMagick geïnstalleerd?)")?;
        let bytes = std::fs::metadata(&out).map(|m| m.len()).map_err(|_| "Omzetten is mislukt".to_string())?;
        files.push(WebFile { path: out.display().to_string(), bytes });
    }
    let detail = files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>().join(", ");
    append_log(paths, "gebruiker", "Klaar voor web", &format!("{} → {detail}", source.display()))?;
    Ok(WebExport { original_bytes, files })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, PathBuf, Paths) {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join(DESIGN_DIR);
        std::fs::create_dir_all(&base).unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, base, p)
    }

    #[test]
    fn lists_recent_designs_one_level_deep() {
        let (_d, base, _p) = setup();
        std::fs::write(base.join("logo.svg"), "<svg/>").unwrap();
        std::fs::write(base.join("notities.txt"), "x").unwrap();
        std::fs::write(base.join(".verborgen.png"), "x").unwrap();
        std::fs::create_dir_all(base.join("Bakkerij De Molen/oud")).unwrap();
        std::fs::write(base.join("Bakkerij De Molen/flyer.SLA"), "x").unwrap();
        std::fs::write(base.join("Bakkerij De Molen/oud/diep.png"), "x").unwrap();
        std::fs::create_dir_all(base.join(EXPORT_DIR)).unwrap();
        std::fs::write(base.join(EXPORT_DIR).join("logo.webp"), "x").unwrap();
        let mut list = files(&base);
        list.sort_by(|a, b| a.name.cmp(&b.name));
        let names: Vec<(&str, &str, &str)> = list.iter().map(|f| (f.name.as_str(), f.folder.as_str(), f.kind.as_str())).collect();
        assert_eq!(names, vec![("flyer.SLA", "Bakkerij De Molen", "Scribus (opmaak)"), ("logo.svg", "", "Inkscape (vector)")]);
        assert!(!list[0].web_ready && !list[1].web_ready);
        assert!(files(Path::new("/bestaat/niet")).is_empty());
        assert_eq!(tools().len(), TOOLS.len());
    }

    #[test]
    fn only_files_inside_the_design_folder() {
        let (d, base, _p) = setup();
        std::fs::write(d.path().join("geheim.png"), "x").unwrap();
        std::fs::write(base.join("ok.png"), "x").unwrap();
        assert!(inside(&base, base.join("ok.png").to_str().unwrap()).is_ok());
        assert!(inside(&base, d.path().join("geheim.png").to_str().unwrap()).unwrap_err().contains("Alleen bestanden"));
        assert!(inside(&base, base.join("../geheim.png").to_str().unwrap()).unwrap_err().contains("Alleen bestanden"));
        assert!(inside(&base, base.to_str().unwrap()).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(d.path().join("geheim.png"), base.join("link.png")).unwrap();
            assert!(inside(&base, base.join("link.png").to_str().unwrap()).is_err(), "symbolische link naar buiten");
        }
    }

    #[test]
    fn windows_paths_lose_the_verbatim_prefix() {
        assert_eq!(without_verbatim_prefix(r"\\?\C:\Users\a\Ontwerpen\x.png").as_deref(), Some(r"C:\Users\a\Ontwerpen\x.png"));
        assert_eq!(without_verbatim_prefix(r"\\?\UNC\server\deel\x.png"), None);
        assert_eq!(without_verbatim_prefix("/home/a/Ontwerpen/x.png"), None);
    }

    #[test]
    fn makes_light_web_versions_without_touching_the_original() {
        if run("convert", &["-version"], None, Duration::from_secs(5)).is_none() && run("magick", &["-version"], None, Duration::from_secs(5)).is_none() {
            eprintln!("ImageMagick ontbreekt: test overgeslagen");
            return;
        }
        let (_d, base, p) = setup();
        let src = base.join("Poster groot.png");
        let ok = std::process::Command::new(image_program())
            .args(["-size", "3000x2000", "gradient:teal-white", "-fill", "red", "-draw", "circle 1500,1000 1500,1500", src.to_str().unwrap()])
            .status()
            .unwrap()
            .success();
        assert!(ok);
        let before = std::fs::read(&src).unwrap();
        let r = export_for_web(&p, &base, src.to_str().unwrap(), 1600).unwrap();
        assert_eq!(r.files.len(), 2);
        // Per mapdeel vergelijken: Windows gebruikt \ in plaats van /.
        assert!(Path::new(&r.files[0].path).ends_with(Path::new("Klaar-voor-web").join("Poster groot.webp")));
        assert!(Path::new(&r.files[1].path).ends_with(Path::new("Klaar-voor-web").join("Poster groot.jpg")));
        assert!(!r.files[0].path.starts_with(r"\\?\"), "geen Windows-voorvoegsel in wat de gebruiker ziet");
        for f in &r.files {
            assert!(f.bytes > 0 && f.bytes < r.original_bytes, "{f:?} kleiner dan {}", r.original_bytes);
            // ImageMagick 7 (o.a. Windows) heeft alleen `magick identify`.
            let id = run("identify", &["-format", "%w %h", &f.path], None, Duration::from_secs(10))
                .or_else(|| run("magick", &["identify", "-format", "%w %h", &f.path], None, Duration::from_secs(10)))
                .unwrap();
            assert_eq!(id.trim(), "1600 1067", "{}", f.path);
        }
        assert_eq!(std::fs::read(&src).unwrap(), before, "origineel onveranderd");
        // Nog een keer: niets overschreven
        let again = export_for_web(&p, &base, src.to_str().unwrap(), 1600).unwrap();
        assert!(again.files[0].path.ends_with("Poster groot-2.webp"));
        // Geen afbeelding, foute maat
        std::fs::write(base.join("logo.svg"), "<svg/>").unwrap();
        assert!(export_for_web(&p, &base, base.join("logo.svg").to_str().unwrap(), 1600).unwrap_err().contains("Exporteer je ontwerp eerst als PNG"));
        assert!(export_for_web(&p, &base, src.to_str().unwrap(), 50).unwrap_err().contains("tussen 320 en 4000"));
        assert!(crate::store::read_log(&p, 5).unwrap().iter().any(|e| e.action == "Klaar voor web"));
    }
}
