//! Welke ARNET OS-editie er draait (Fase 8, B30) en wat die editie in het Command Center toont.
//!
//! `iso/build.sh` zet de editie in `/etc/arnet-os/editie` (ID, NAAM, VERSIE). Ontbreekt dat bestand
//! (bijv. bij ontwikkelen), dan is het de E-commerce Edition. Een onbekende editie toont alles.

use serde::Serialize;
use std::path::Path;

pub const EDITION_FILE: &str = "/etc/arnet-os/editie";

/// Alle pagina's van het Command Center, in menuvolgorde.
pub const ALL_PAGES: [&str; 16] = [
    "dashboard", "agents", "tasks", "approvals", "webshop", "finance", "bookkeeping", "invoices", "support",
    "marketing", "dropshipping", "video", "stream", "notifications", "log", "settings",
];

/// Alle agents (zelfde id's als in de database).
pub const ALL_AGENTS: [&str; 11] = [
    "ceo", "shopify", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "dropshipping",
    "klantenservice", "stream",
];

/// Creators: geen webwinkel, klantenservice of dropshipping; wel video, livestream, marketing en de
/// administratie (sponsordeals factureren, inkomsten boeken).
const CREATORS_PAGES: [&str; 13] = [
    "dashboard", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "invoices",
    "notifications", "log", "settings",
];
const CREATORS_AGENTS: [&str; 8] = ["ceo", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Edition {
    pub id: String,
    /// Bijv. "E-commerce Edition"
    pub name: String,
    /// Versie van ARNET OS, bijv. "1.0"
    pub version: String,
    /// Pagina's in het menu, in volgorde
    pub pages: Vec<&'static str>,
    /// Agents die deze editie toont
    pub agents: Vec<&'static str>,
}

impl Edition {
    pub fn shows_agent(&self, id: &str) -> bool {
        self.agents.contains(&id)
    }
}

/// De editie van deze computer. `ARNET_EDITIE_BESTAND` kan een ander bestand aanwijzen (tests, ontwikkelen).
pub fn current() -> Edition {
    let file = std::env::var("ARNET_EDITIE_BESTAND").unwrap_or_else(|_| EDITION_FILE.to_string());
    load(Path::new(&file))
}

pub fn load(file: &Path) -> Edition {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let (mut id, mut name, mut version) = (None, None, None);
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().trim_matches('"').to_string();
        match key.trim() {
            "ID" => id = Some(value),
            "NAAM" => name = Some(value),
            "VERSIE" => version = Some(value),
            _ => {}
        }
    }
    let id = id.filter(|v| !v.is_empty()).unwrap_or_else(|| "e-commerce".into());
    let (pages, agents): (Vec<&'static str>, Vec<&'static str>) = match id.as_str() {
        "creators" => (CREATORS_PAGES.to_vec(), CREATORS_AGENTS.to_vec()),
        // E-commerce en onbekende edities: alles
        _ => (ALL_PAGES.to_vec(), ALL_AGENTS.to_vec()),
    };
    let name = name.filter(|v| !v.is_empty()).unwrap_or_else(|| match id.as_str() {
        "e-commerce" => "E-commerce Edition".into(),
        other => other.to_string(),
    });
    Edition { id, name, version: version.unwrap_or_else(|| "1.0".into()), pages, agents }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(text: &str) -> tempfile::NamedTempFile {
        let f = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(f.path(), text).unwrap();
        f
    }

    #[test]
    fn missing_file_is_e_commerce_with_everything() {
        let e = load(Path::new("/bestaat/niet"));
        assert_eq!((e.id.as_str(), e.name.as_str(), e.version.as_str()), ("e-commerce", "E-commerce Edition", "1.0"));
        assert_eq!(e.pages, ALL_PAGES.to_vec());
        assert!(e.shows_agent("dropshipping"));
    }

    #[test]
    fn reads_the_file_written_by_the_iso_build() {
        let f = write("# Welke editie\nID=creators\nNAAM=\"Creators Edition\"\nVERSIE=1.1\n");
        let e = load(f.path());
        assert_eq!((e.id.as_str(), e.name.as_str(), e.version.as_str()), ("creators", "Creators Edition", "1.1"));
        assert!(!e.pages.contains(&"webshop") && !e.pages.contains(&"dropshipping") && !e.pages.contains(&"support"));
        assert!(e.pages.contains(&"stream") && e.pages.contains(&"video"));
        assert!(!e.shows_agent("shopify") && !e.shows_agent("klantenservice"));
        assert!(e.shows_agent("ceo") && e.shows_agent("stream"));
        // Veiligheid blijft altijd bereikbaar
        for p in ["approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
    }

    #[test]
    fn unknown_edition_shows_everything() {
        let f = write("ID=developer\n");
        let e = load(f.path());
        assert_eq!(e.name, "developer");
        assert_eq!(e.pages.len(), ALL_PAGES.len());
    }

    #[test]
    fn page_and_agent_lists_are_known() {
        for p in CREATORS_PAGES {
            assert!(ALL_PAGES.contains(&p), "{p}");
        }
        for a in CREATORS_AGENTS {
            assert!(ALL_AGENTS.contains(&a), "{a}");
        }
    }
}
