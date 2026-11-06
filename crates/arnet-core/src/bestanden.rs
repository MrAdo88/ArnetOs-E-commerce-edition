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
}
