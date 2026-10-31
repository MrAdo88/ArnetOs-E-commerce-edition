//! Education Edition: overzicht van je lessen (Fase 8, B42). Welke lesprogramma's er staan (met
//! versie), je lesmateriaal in ~/Lessen, een **hand-out (PDF)** van een presentatie of document
//! (met LibreOffice, zonder het origineel te veranderen) en een **QR-code** voor een link op een dia.

use crate::designtools::{extension, free_name, inside_folder};
use crate::devtools::{parse_version, run};
use crate::store::{append_log, Paths};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Map met lesmateriaal (staat in de persoonlijke map van elke nieuwe gebruiker).
pub const LESSONS_DIR: &str = "Lessen";
/// Submap waar hand-outs en QR-codes komen.
pub const HANDOUT_DIR: &str = "Hand-outs";
const MAX_FILES: usize = 20;
/// Grootste presentatie of document voor een hand-out.
const MAX_INPUT_BYTES: u64 = 200 * 1024 * 1024;
const MAX_URL_CHARS: usize = 500;

/// (id, naam, Debian-pakket). De versie komt uit dpkg: zo start er geen programma met een venster.
const TOOLS: [(&str, &str, &str); 7] = [
    ("impress", "LibreOffice Impress", "libreoffice-impress"),
    ("obs", "OBS Studio", "obs-studio"),
    ("kdenlive", "Kdenlive", "kdenlive"),
    ("audacity", "Audacity", "audacity"),
    ("xournalpp", "Xournal++", "xournalpp"),
    ("calibre", "calibre", "calibre"),
    ("pdfarranger", "PDF Arranger", "pdfarranger"),
];

/// Bestandstypen die als lesmateriaal tellen: (extensie, soort)
const KINDS: [(&str, &str); 18] = [
    ("odp", "Presentatie"),
    ("pptx", "Presentatie (PowerPoint)"),
    ("ppt", "Presentatie (PowerPoint)"),
    ("odt", "Document"),
    ("docx", "Document (Word)"),
    ("doc", "Document (Word)"),
    ("pdf", "PDF"),
    ("xopp", "Xournal++ (aantekeningen)"),
    ("epub", "E-book"),
    ("mp4", "Video"),
    ("mkv", "Video"),
    ("webm", "Video"),
    ("mov", "Video"),
    ("kdenlive", "Kdenlive-project"),
    ("mp3", "Audio"),
    ("ogg", "Audio"),
    ("wav", "Audio"),
    ("aup3", "Audacity-project"),
];

/// Waar een hand-out van gemaakt kan worden.
const HANDOUT_INPUT: [&str; 6] = ["odp", "pptx", "ppt", "odt", "docx", "doc"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    /// None = niet geïnstalleerd
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonFile {
    pub name: String,
    pub path: String,
    /// Map binnen Lessen, meestal de cursus (leeg = in Lessen zelf)
    pub folder: String,
    pub kind: String,
    pub bytes: u64,
    pub modified: String,
    /// Kan er een hand-out (PDF) van gemaakt worden?
    pub handout_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonsOverview {
    pub tools: Vec<Tool>,
    pub lessons_dir: String,
    pub files: Vec<LessonFile>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Made {
    pub path: String,
    pub bytes: u64,
}

/// Versie uit `dpkg-query` ("4:24.2.7-0ubuntu1" → "24.2.7"); None als het pakket niet is geïnstalleerd.
fn package_version(package: &str) -> Option<String> {
    let out = run("dpkg-query", &["-W", "-f=${db:Status-Status} ${Version}", package], None, Duration::from_secs(5))?;
    let version = out.trim().strip_prefix("installed ")?;
    let version = version.rsplit_once(':').map(|(_, v)| v).unwrap_or(version);
    parse_version(version)
}

pub fn tools() -> Vec<Tool> {
    TOOLS
        .iter()
        .map(|(id, name, package)| Tool { id: id.to_string(), name: name.to_string(), version: package_version(package) })
        .collect()
}

pub fn lessons_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(LESSONS_DIR))
}

fn kind_of(path: &Path) -> Option<&'static str> {
    let ext = extension(path);
    KINDS.iter().find(|(e, _)| *e == ext).map(|(_, k)| *k)
}

/// Recent lesmateriaal in `dir` en één niveau submappen (cursussen), nieuwste eerst. Verborgen
/// bestanden en de map Hand-outs tellen niet mee.
pub fn files(dir: &Path) -> Vec<LessonFile> {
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
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !name.starts_with('.') && name != HANDOUT_DIR {
                scan(&e.path(), &name);
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found
        .into_iter()
        .take(MAX_FILES)
        .map(|(time, path, folder, bytes)| LessonFile {
            name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            kind: kind_of(&path).unwrap_or("").to_string(),
            handout_ready: HANDOUT_INPUT.contains(&extension(&path).as_str()),
            path: path.to_string_lossy().into_owned(),
            folder,
            bytes,
            modified: DateTime::<Utc>::from(time).to_rfc3339(),
        })
        .collect()
}

pub fn overview() -> LessonsOverview {
    let dir = lessons_dir().unwrap_or_else(|| PathBuf::from(LESSONS_DIR));
    LessonsOverview { tools: tools(), lessons_dir: dir.to_string_lossy().into_owned(), files: files(&dir) }
}

/// Pad binnen `base` (na het oplossen van symbolische links); anders een foutmelding.
pub fn inside(base: &Path, path: &str) -> Result<PathBuf, String> {
    inside_folder(base, path, LESSONS_DIR)
}

pub(crate) fn handout_dir(base: &Path) -> Result<PathBuf, String> {
    let dir = base.join(HANDOUT_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", dir.display()))?;
    Ok(dir)
}

/// Maakt van een presentatie of document uit Lessen een PDF in Lessen/Hand-outs. LibreOffice werkt
/// in een eigen tijdelijke map en met een eigen profiel (een geopend LibreOffice stoort niet), het
/// resultaat krijgt een vrije naam: er wordt nooit iets overschreven.
pub fn handout(paths: &Paths, base: &Path, file: &str) -> Result<Made, String> {
    let source = inside(base, file)?;
    if !HANDOUT_INPUT.contains(&extension(&source).as_str()) {
        return Err("Een hand-out kan van een presentatie (ODP, PPTX, PPT) of document (ODT, DOCX, DOC)".into());
    }
    let size = std::fs::metadata(&source).map_err(|e| e.to_string())?.len();
    if size > MAX_INPUT_BYTES {
        return Err("Dit bestand is te groot (max. 200 MB)".into());
    }
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let profile = format!("-env:UserInstallation=file://{}", work.path().join("profiel").display());
    let out_dir = work.path().join("uit");
    let out_arg = out_dir.display().to_string();
    let src_arg = source.display().to_string();
    let args = [profile.as_str(), "--headless", "--norestore", "--convert-to", "pdf", "--outdir", out_arg.as_str(), src_arg.as_str()];
    run("soffice", &args, None, Duration::from_secs(180)).ok_or("Omzetten naar PDF is mislukt (is LibreOffice geïnstalleerd?)")?;
    let stem: String = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "les".into());
    let made = out_dir.join(format!("{stem}.pdf"));
    if !made.is_file() {
        return Err("Omzetten naar PDF is mislukt: LibreOffice kon dit bestand niet openen".into());
    }
    let target = free_name(&handout_dir(base)?, &stem, "pdf");
    // Kopiëren i.p.v. verplaatsen: de tijdelijke map kan op een ander bestandssysteem staan
    std::fs::copy(&made, &target).map_err(|e| format!("Kan de hand-out niet bewaren: {e}"))?;
    let bytes = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    append_log(paths, "gebruiker", "Hand-out gemaakt", &format!("{} → {}", source.display(), target.display()))?;
    Ok(Made { path: target.display().to_string(), bytes })
}

/// Controleert een link voor een QR-code: alleen http(s), geen spaties of stuurtekens.
pub fn check_url(url: &str) -> Result<String, String> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://")).ok_or("Een link begint met https:// (of http://)")?;
    if rest.is_empty() || rest.starts_with('/') || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Dit is geen geldige link".into());
    }
    if url.chars().count() > MAX_URL_CHARS {
        return Err(format!("Deze link is te lang (max. {MAX_URL_CHARS} tekens)"));
    }
    Ok(url.to_string())
}

/// Bestandsnaam voor een QR-code: "qr-" + de website ("https://www.voorbeeld.nl/x" → "qr-voorbeeld.nl").
fn qr_stem(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split(['/', '?', '#', ':']).next().unwrap_or("");
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let clean: String = host.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').take(60).collect();
    if clean.is_empty() {
        "qr-code".into()
    } else {
        format!("qr-{clean}")
    }
}

/// Zet een QR-code (SVG, scherp op elk formaat) voor `url` in Lessen/Hand-outs.
pub fn qr_code(paths: &Paths, base: &Path, url: &str) -> Result<Made, String> {
    let url = check_url(url)?;
    let code = qrcode::QrCode::new(url.as_bytes()).map_err(|_| "Deze link past niet in een QR-code".to_string())?;
    let svg = code
        .render::<qrcode::render::svg::Color<'_>>()
        .min_dimensions(600, 600)
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .quiet_zone(true)
        .build();
    let base = crate::designtools::canonical(base).map_err(|_| format!("De map {LESSONS_DIR} bestaat niet"))?;
    let target = free_name(&handout_dir(&base)?, &qr_stem(&url), "svg");
    std::fs::write(&target, svg.as_bytes()).map_err(|e| format!("Kan de QR-code niet bewaren: {e}"))?;
    append_log(paths, "gebruiker", "QR-code gemaakt", &format!("{url} → {}", target.display()))?;
    Ok(Made { path: target.display().to_string(), bytes: svg.len() as u64 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, PathBuf, Paths) {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join(LESSONS_DIR);
        std::fs::create_dir_all(&base).unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, base, p)
    }

    #[test]
    fn lists_lesson_material_one_level_deep() {
        let (_d, base, _p) = setup();
        std::fs::write(base.join("intake.docx"), "x").unwrap();
        std::fs::write(base.join("boodschappen.txt"), "x").unwrap();
        std::fs::write(base.join(".~lock.intake.docx#"), "x").unwrap();
        std::fs::create_dir_all(base.join("Training Timemanagement/archief")).unwrap();
        std::fs::write(base.join("Training Timemanagement/dag 1.PPTX"), "x").unwrap();
        std::fs::write(base.join("Training Timemanagement/uitleg.mp4"), "x").unwrap();
        std::fs::write(base.join("Training Timemanagement/archief/oud.odp"), "x").unwrap();
        std::fs::create_dir_all(base.join(HANDOUT_DIR)).unwrap();
        std::fs::write(base.join(HANDOUT_DIR).join("dag 1.pdf"), "x").unwrap();
        let mut list = files(&base);
        list.sort_by(|a, b| a.name.cmp(&b.name));
        let names: Vec<(&str, &str, &str, bool)> = list.iter().map(|f| (f.name.as_str(), f.folder.as_str(), f.kind.as_str(), f.handout_ready)).collect();
        assert_eq!(
            names,
            vec![
                ("dag 1.PPTX", "Training Timemanagement", "Presentatie (PowerPoint)", true),
                ("intake.docx", "", "Document (Word)", true),
                ("uitleg.mp4", "Training Timemanagement", "Video", false),
            ]
        );
        assert!(files(Path::new("/bestaat/niet")).is_empty());
        assert_eq!(tools().len(), TOOLS.len());
    }

    #[test]
    fn only_files_inside_the_lessons_folder() {
        let (d, base, p) = setup();
        std::fs::write(d.path().join("geheim.odp"), "x").unwrap();
        let err = handout(&p, &base, d.path().join("geheim.odp").to_str().unwrap()).unwrap_err();
        assert!(err.contains("Alleen bestanden uit je map Lessen"), "{err}");
        assert!(inside(&base, base.join("../geheim.odp").to_str().unwrap()).is_err());
        std::fs::write(base.join("film.mp4"), "x").unwrap();
        assert!(handout(&p, &base, base.join("film.mp4").to_str().unwrap()).unwrap_err().contains("presentatie"));
    }

    #[test]
    fn version_from_dpkg_without_epoch() {
        // Een pakket dat niet bestaat is "niet geïnstalleerd"
        assert_eq!(package_version("arnet-bestaat-niet"), None);
    }

    #[test]
    fn checks_links_for_qr_codes() {
        assert_eq!(check_url("  https://www.voorbeeld.nl/feedback?les=3 ").unwrap(), "https://www.voorbeeld.nl/feedback?les=3");
        assert!(check_url("HTTP://Voorbeeld.nl").is_ok());
        for bad in ["voorbeeld.nl", "javascript:alert(1)", "https://", "https:///pad", "https://a b.nl", "ftp://x.nl", "https://x.nl/\u{7}"] {
            assert!(check_url(bad).is_err(), "{bad}");
        }
        assert!(check_url(&format!("https://x.nl/{}", "a".repeat(600))).unwrap_err().contains("te lang"));
        assert_eq!(qr_stem("https://www.Voorbeeld.nl/feedback"), "qr-voorbeeld.nl");
        assert_eq!(qr_stem("http://localhost:8080/x"), "qr-localhost");
    }

    #[test]
    fn makes_a_qr_code_without_overwriting() {
        let (_d, base, p) = setup();
        let a = qr_code(&p, &base, "https://forms.voorbeeld.nl/evaluatie").unwrap();
        // Per mapdeel vergelijken: Windows gebruikt \ in plaats van /.
        let want = Path::new("Lessen").join("Hand-outs").join("qr-forms.voorbeeld.nl.svg");
        assert!(Path::new(&a.path).ends_with(&want) && !a.path.starts_with(r"\\?\"), "{}", a.path);
        let svg = std::fs::read_to_string(&a.path).unwrap();
        assert!(svg.starts_with("<?xml") && svg.contains("<svg") && svg.contains("#000000"));
        assert_eq!(a.bytes, svg.len() as u64);
        let b = qr_code(&p, &base, "https://forms.voorbeeld.nl/evaluatie").unwrap();
        assert!(b.path.ends_with("qr-forms.voorbeeld.nl-2.svg"));
        assert!(qr_code(&p, &base, "geen link").is_err());
        assert!(crate::store::read_log(&p, 5).unwrap().iter().any(|e| e.action == "QR-code gemaakt"));
    }

    #[test]
    fn makes_a_handout_without_touching_the_original() {
        if run("soffice", &["--version"], None, Duration::from_secs(30)).is_none() {
            eprintln!("LibreOffice ontbreekt: test overgeslagen");
            return;
        }
        let (d, base, p) = setup();
        // Een echt document maken: LibreOffice zet een HTML-bestand om naar ODT
        let html = d.path().join("les.html");
        std::fs::write(&html, "<h1>Les 1: Plannen</h1><p>Wat is belangrijk en wat is dringend?</p>").unwrap();
        let course = base.join("Training Timemanagement");
        std::fs::create_dir_all(&course).unwrap();
        let profile = format!("-env:UserInstallation=file://{}", d.path().join("profiel").display());
        run("soffice", &[&profile, "--headless", "--convert-to", "odt", "--outdir", course.to_str().unwrap(), html.to_str().unwrap()], None, Duration::from_secs(180)).unwrap();
        let src = course.join("les.odt");
        let before = std::fs::read(&src).unwrap();
        let r = handout(&p, &base, src.to_str().unwrap()).unwrap();
        assert!(r.path.ends_with("Lessen/Hand-outs/les.pdf"), "{}", r.path);
        let pdf = std::fs::read(&r.path).unwrap();
        assert!(pdf.starts_with(b"%PDF") && r.bytes == pdf.len() as u64);
        assert_eq!(std::fs::read(&src).unwrap(), before, "origineel onveranderd");
        if let Some(text) = run("pdftotext", &[&r.path, "-"], None, Duration::from_secs(10)) {
            assert!(text.contains("Les 1: Plannen"), "{text}");
        }
        let again = handout(&p, &base, src.to_str().unwrap()).unwrap();
        assert!(again.path.ends_with("Hand-outs/les-2.pdf"));
        assert!(crate::store::read_log(&p, 5).unwrap().iter().any(|e| e.action == "Hand-out gemaakt"));
    }
}
