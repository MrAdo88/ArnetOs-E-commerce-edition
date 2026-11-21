//! "Bestanden" (B92): wat ARNET voor je heeft gemaakt en bewaard in Documenten/ARNET (facturen,
//! exports, voice-overs, beelden). Alleen lezen; openen gaat via het systeem (app-kant).

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Bestand {
    pub path: String,
    pub name: String,
    /// Map binnen ARNET, bijv. "Facturen" ("" = bovenste map).
    pub folder: String,
    pub size: u64,
    /// Laatst gewijzigd (UTC, RFC 3339), of "" als het systeem dat niet weet.
    pub modified: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overzicht {
    pub root: String,
    pub exists: bool,
    pub files: Vec<Bestand>,
    /// Er zijn meer bestanden dan getoond.
    pub more: bool,
}

pub fn root() -> PathBuf {
    crate::boekhouding::default_export_dir()
}

fn walk(dir: &Path, base: &Path, depth: usize, out: &mut Vec<Bestand>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = e.metadata() else { continue };
        if meta.is_dir() {
            if depth > 0 {
                walk(&p, base, depth - 1, out);
            }
        } else if meta.is_file() {
            // Altijd met "/" (ook op Windows), zodat het scherm overal hetzelfde toont.
            let folder = p
                .parent()
                .and_then(|f| f.strip_prefix(base).ok())
                .map(|f| f.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/"))
                .unwrap_or_default();
            let modified = meta
                .modified()
                .ok()
                .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
                .unwrap_or_default();
            out.push(Bestand { path: p.to_string_lossy().to_string(), name, folder, size: meta.len(), modified });
        }
    }
}

/// De nieuwste bestanden (hooguit `limit`), tot 3 mappen diep.
pub fn list_in(dir: &Path, limit: usize) -> Overzicht {
    let mut files = Vec::new();
    if dir.is_dir() {
        walk(dir, dir, 3, &mut files);
    }
    files.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
    let more = files.len() > limit;
    files.truncate(limit);
    Overzicht { root: dir.to_string_lossy().to_string(), exists: dir.is_dir(), files, more }
}

pub fn list(limit: usize) -> Overzicht {
    list_in(&root(), limit)
}

/// Mag dit pad geopend worden? Alleen bestanden binnen de ARNET-map (geen willekeurige paden).
pub fn inside_root(path: &str) -> bool {
    let (Ok(p), Ok(r)) = (std::fs::canonicalize(path), std::fs::canonicalize(root())) else { return false };
    p.starts_with(r)
}

const MAX_REPORT_BYTES: usize = 1_048_576;

fn safe_slug(title: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in title.trim().chars() {
        let keep = ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_');
        if keep {
            let mapped = if ch == ' ' || ch == '_' { '-' } else { ch };
            if mapped == '-' {
                if !out.is_empty() && !last_dash {
                    out.push('-');
                    last_dash = true;
                }
            } else {
                out.push(mapped);
                last_dash = false;
            }
        }
        if out.chars().count() >= 60 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "rapport".to_string()
    } else {
        trimmed
    }
}

/// Een rapport of document van ARIA/agents bewaren in `<root>/Rapporten` als `.md`.
/// Overschrijft nooit bestaande bestanden (voegt bij gelijke naam `-2`, `-3`, … toe).
pub fn save_report_in(dir: &Path, title: &str, content: &str) -> Result<Bestand, String> {
    let body = content.trim();
    if body.is_empty() {
        return Err("Het rapport is leeg en kan niet worden opgeslagen".into());
    }
    if body.len() > MAX_REPORT_BYTES {
        return Err("Het rapport is te groot om op te slaan (max. 1 MB)".into());
    }
    let folder_dir = dir.join("Rapporten");
    std::fs::create_dir_all(&folder_dir).map_err(|e| format!("Kan de map Rapporten niet maken: {e}"))?;
    let date = chrono::Local::now().format("%Y-%m-%d");
    let stem = format!("{date}-{}", safe_slug(title));
    let mut candidate = folder_dir.join(format!("{stem}.md"));
    let mut n = 2u32;
    while candidate.exists() && n < 1000 {
        candidate = folder_dir.join(format!("{stem}-{n}.md"));
        n += 1;
    }
    let heading = title.trim();
    let full = if heading.is_empty() || body.starts_with('#') {
        format!("{body}\n")
    } else {
        format!("# {heading}\n\n{body}\n")
    };
    std::fs::write(&candidate, full.as_bytes()).map_err(|e| format!("Opslaan van rapport mislukt: {e}"))?;
    let name = candidate.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let meta = std::fs::metadata(&candidate).map_err(|e| format!("Rapport gelezen met fout: {e}"))?;
    let modified = meta
        .modified()
        .ok()
        .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_default();
    Ok(Bestand { path: candidate.to_string_lossy().to_string(), name, folder: "Rapporten".into(), size: meta.len(), modified })
}

pub fn save_report(title: &str, content: &str) -> Result<Bestand, String> {
    save_report_in(&root(), title, content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_newest_files_with_folder_and_hides_dotfiles() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Facturen/2026")).unwrap();
        std::fs::write(d.path().join("Facturen/2026/F-001.pdf"), b"pdf").unwrap();
        std::fs::write(d.path().join("notitie.txt"), b"hallo").unwrap();
        std::fs::write(d.path().join(".verborgen"), b"x").unwrap();
        let o = list_in(d.path(), 10);
        assert!(o.exists && !o.more);
        assert_eq!(o.files.len(), 2);
        let f = o.files.iter().find(|f| f.name == "F-001.pdf").unwrap();
        assert_eq!((f.folder.as_str(), f.size), ("Facturen/2026", 3), "ook op Windows met /");
        assert_eq!(list_in(d.path(), 1).files.len(), 1);
        assert!(list_in(d.path(), 1).more);
        assert!(!list_in(&d.path().join("bestaat-niet"), 10).exists);
        assert!(!inside_root("/etc/passwd"));
    }

    #[test]
    fn saves_report_safely_in_rapporten_without_overwriting() {
        let d = tempfile::tempdir().unwrap();
        let first = save_report_in(d.path(), "Weekrapport: Q4 / Omzet?", "## Samenvatting\n\nAlles klopt.").unwrap();
        assert_eq!(first.folder, "Rapporten");
        assert!(first.name.ends_with("-Weekrapport-Q4-Omzet.md"), "{}", first.name);
        let text = std::fs::read_to_string(&first.path).unwrap();
        assert!(text.starts_with("## Samenvatting"), "geen dubbele kop bij bestaande markdown-kop: {text}");

        // Tweede keer met dezelfde titel krijgt een uniek nummer en overschrijft de eerste niet.
        let second = save_report_in(d.path(), "Weekrapport: Q4 / Omzet?", "Tweede versie").unwrap();
        assert_ne!(first.path, second.path);
        assert!(second.name.ends_with("-2.md"), "{}", second.name);
        let second_text = std::fs::read_to_string(&second.path).unwrap();
        assert!(second_text.starts_with("# Weekrapport: Q4 / Omzet?"), "{second_text}");

        // Lege inhoud wordt geweigerd; pad-traversal in de titel wordt geneutraliseerd.
        assert!(save_report_in(d.path(), "Leeg", "   ").is_err());
        let trav = save_report_in(d.path(), "../../geheim", "Inhoud").unwrap();
        assert!(std::path::Path::new(&trav.path).starts_with(d.path().join("Rapporten")));
    }
}
