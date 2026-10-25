//! Welke ARNET OS-editie er draait (Fase 8, B30) en wat die editie in het Command Center toont.
//!
//! `iso/build.sh` zet de editie in `/etc/arnet-os/editie` (ID, NAAM, VERSIE). Ontbreekt dat bestand
//! (bijv. bij ontwikkelen), dan is het de E-commerce Edition. Een onbekende editie toont alles.

use serde::Serialize;
use std::path::Path;

pub const EDITION_FILE: &str = "/etc/arnet-os/editie";

/// Alle pagina's van het Command Center, in menuvolgorde.
pub const ALL_PAGES: [&str; 23] = [
    "dashboard", "growth", "agents", "tasks", "approvals", "webshop", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours",
    "relations", "support",
    "marketing", "dropshipping", "video", "stream", "notifications", "log", "settings",
];

/// Alle agents (zelfde id's als in de database).
pub const ALL_AGENTS: [&str; 12] = [
    "ceo", "growth", "shopify", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "dropshipping",
    "klantenservice", "stream",
];

/// Creators: geen webwinkel, klantenservice of dropshipping; wel video, livestream, marketing en de
/// administratie (sponsordeals factureren, inkomsten boeken).
const CREATORS_PAGES: [&str; 16] = [
    "dashboard", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices",
    "purchases", "notifications", "log", "settings",
];
const CREATORS_AGENTS: [&str; 8] = ["ceo", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"];

/// Developer: freelancers en kleine teams die software bouwen. Geen webwinkel, klantenservice,
/// dropshipping, video of livestream; wel de administratie (uren factureren, btw) en marketing.
const DEVELOPER_PAGES: [&str; 17] = [
    "dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations",
    "marketing", "notifications",
    "log", "settings",
];
const DEVELOPER_AGENTS: [&str; 6] = ["ceo", "assistent", "marketing", "finance", "boekhouding", "facturatie"];

/// Marketing: marketeers, social media managers en bureaus. Geen webwinkel, klantenservice,
/// dropshipping of livestream; wel campagnes, content (video) en de administratie (klanten factureren).
const MARKETING_PAGES: [&str; 19] = [
    "dashboard", "growth", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes",
    "hours", "relations",
    "notifications", "log", "settings",
];
const MARKETING_AGENTS: [&str; 8] = ["ceo", "growth", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"];

/// Business: MKB, freelancers, consultants en kantoorprofessionals. Administratie, uren, facturen en
/// klantcontact per e-mail; geen webwinkel, dropshipping, marketing, video of livestream.
const BUSINESS_PAGES: [&str; 17] = [
    "dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations",
    "support", "notifications",
    "log", "settings",
];
const BUSINESS_AGENTS: [&str; 6] = ["ceo", "assistent", "finance", "boekhouding", "facturatie", "klantenservice"];

/// Design: grafisch ontwerpers, illustratoren, fotografen en studio's. Geen webwinkel, klantenservice,
/// dropshipping of livestream; wel marketing (portfolio en campagnes), video (korte presentaties) en de
/// administratie (offertes, uren, facturen).
const DESIGN_PAGES: [&str; 18] = [
    "dashboard", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes",
    "hours", "relations",
    "notifications", "log", "settings",
];
const DESIGN_AGENTS: [&str; 7] = ["ceo", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"];

/// Education: trainers, coaches, docenten en cursusmakers. Geen webwinkel, dropshipping of livestream;
/// wel lesvideo's, marketing (cursussen aankondigen), klantenservice (vragen van deelnemers per e-mail)
/// en de administratie (offertes voor incompany-trainingen, uren, facturen, ook vrijgesteld van btw).
const EDUCATION_PAGES: [&str; 19] = [
    "dashboard", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes",
    "hours", "relations", "support",
    "notifications", "log", "settings",
];
const EDUCATION_AGENTS: [&str; 8] = ["ceo", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "klantenservice"];

/// Media: podcasters, radiomakers, journalisten en video- en audioproducenten. Geen webwinkel,
/// klantenservice of dropshipping; wel video, livestream (live-uitzendingen), marketing en de
/// administratie (producties voor klanten: offertes, uren, facturen).
const MEDIA_PAGES: [&str; 19] = [
    "dashboard", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases",
    "quotes", "hours", "relations",
    "notifications", "log", "settings",
];
const MEDIA_AGENTS: [&str; 8] = ["ceo", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"];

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
        "developer" => (DEVELOPER_PAGES.to_vec(), DEVELOPER_AGENTS.to_vec()),
        "marketing" => (MARKETING_PAGES.to_vec(), MARKETING_AGENTS.to_vec()),
        "business" => (BUSINESS_PAGES.to_vec(), BUSINESS_AGENTS.to_vec()),
        "design" => (DESIGN_PAGES.to_vec(), DESIGN_AGENTS.to_vec()),
        "education" => (EDUCATION_PAGES.to_vec(), EDUCATION_AGENTS.to_vec()),
        "media" => (MEDIA_PAGES.to_vec(), MEDIA_AGENTS.to_vec()),
        // E-commerce, de live-sessie van de Hybrid Edition en onbekende edities: alles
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
        let f = write("ID=gaming\n");
        let e = load(f.path());
        assert_eq!(e.name, "gaming");
        assert_eq!(e.pages.len(), ALL_PAGES.len());
    }

    #[test]
    fn hybrid_live_session_shows_everything() {
        // De Hybrid-ISO: in de live-sessie alles; na de installatie staat hier de gekozen editie
        let f = write("ID=hybrid\nNAAM=\"Hybrid Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!((e.id.as_str(), e.name.as_str()), ("hybrid", "Hybrid Edition"));
        assert_eq!((e.pages.len(), e.agents.len()), (ALL_PAGES.len(), ALL_AGENTS.len()));
    }

    #[test]
    fn developer_edition_has_no_shop_or_media() {
        let f = write("ID=developer\nNAAM=\"Developer Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!(e.name, "Developer Edition");
        for p in ["webshop", "support", "dropshipping", "video", "stream"] {
            assert!(!e.pages.contains(&p), "{p} hoort niet in de Developer Edition");
        }
        for p in ["invoices", "purchases", "bookkeeping", "approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
        assert!(e.shows_agent("facturatie") && !e.shows_agent("shopify") && !e.shows_agent("video"));
    }

    #[test]
    fn marketing_edition_has_campaigns_and_content_but_no_shop() {
        let f = write("ID=marketing\nNAAM=\"Marketing Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!(e.name, "Marketing Edition");
        for p in ["webshop", "support", "dropshipping", "stream"] {
            assert!(!e.pages.contains(&p), "{p} hoort niet in de Marketing Edition");
        }
        for p in ["marketing", "video", "invoices", "purchases", "approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
        assert!(e.shows_agent("marketing") && e.shows_agent("video") && !e.shows_agent("shopify"));
    }

    #[test]
    fn business_edition_has_administration_and_customer_mail() {
        let f = write("ID=business\nNAAM=\"Business Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!(e.name, "Business Edition");
        for p in ["webshop", "dropshipping", "marketing", "video", "stream"] {
            assert!(!e.pages.contains(&p), "{p} hoort niet in de Business Edition");
        }
        for p in ["invoices", "purchases", "quotes", "hours", "relations", "bank", "ledger", "bookkeeping", "finance", "support", "approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
        assert!(e.shows_agent("klantenservice") && e.shows_agent("facturatie") && !e.shows_agent("marketing"));
    }

    #[test]
    fn design_edition_has_studio_administration_but_no_shop() {
        let f = write("ID=design\nNAAM=\"Design Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!(e.name, "Design Edition");
        for p in ["webshop", "support", "dropshipping", "stream"] {
            assert!(!e.pages.contains(&p), "{p} hoort niet in de Design Edition");
        }
        for p in ["quotes", "hours", "invoices", "purchases", "relations", "marketing", "approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
        assert!(e.shows_agent("facturatie") && e.shows_agent("marketing") && !e.shows_agent("shopify") && !e.shows_agent("klantenservice"));
    }

    #[test]
    fn education_edition_has_lessons_support_and_administration_but_no_shop() {
        let f = write("ID=education\nNAAM=\"Education Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!(e.name, "Education Edition");
        for p in ["webshop", "dropshipping", "stream"] {
            assert!(!e.pages.contains(&p), "{p} hoort niet in de Education Edition");
        }
        for p in ["support", "video", "marketing", "quotes", "hours", "invoices", "relations", "approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
        assert!(e.shows_agent("klantenservice") && e.shows_agent("video") && !e.shows_agent("shopify") && !e.shows_agent("stream"));
    }

    #[test]
    fn media_edition_has_video_live_and_administration_but_no_shop() {
        let f = write("ID=media\nNAAM=\"Media Edition\"\nVERSIE=1.0\n");
        let e = load(f.path());
        assert_eq!(e.name, "Media Edition");
        for p in ["webshop", "support", "dropshipping"] {
            assert!(!e.pages.contains(&p), "{p} hoort niet in de Media Edition");
        }
        for p in ["video", "stream", "marketing", "quotes", "hours", "invoices", "relations", "approvals", "log", "settings"] {
            assert!(e.pages.contains(&p), "{p} ontbreekt");
        }
        assert!(e.shows_agent("video") && e.shows_agent("stream") && !e.shows_agent("shopify") && !e.shows_agent("klantenservice"));
    }

    #[test]
    fn page_and_agent_lists_are_known() {
        for p in CREATORS_PAGES.iter().chain(DEVELOPER_PAGES.iter()).chain(MARKETING_PAGES.iter()).chain(BUSINESS_PAGES.iter()).chain(DESIGN_PAGES.iter()).chain(EDUCATION_PAGES.iter()).chain(MEDIA_PAGES.iter()) {
            assert!(ALL_PAGES.contains(p), "{p}");
        }
        for a in CREATORS_AGENTS.iter().chain(DEVELOPER_AGENTS.iter()).chain(MARKETING_AGENTS.iter()).chain(BUSINESS_AGENTS.iter()).chain(DESIGN_AGENTS.iter()).chain(EDUCATION_AGENTS.iter()).chain(MEDIA_AGENTS.iter()) {
            assert!(ALL_AGENTS.contains(a), "{a}");
        }
        // Menuvolgorde van de basis aanhouden is niet nodig, maar elke pagina maar één keer
        for pages in [&CREATORS_PAGES[..], &DEVELOPER_PAGES[..], &MARKETING_PAGES[..], &BUSINESS_PAGES[..], &DESIGN_PAGES[..], &EDUCATION_PAGES[..], &MEDIA_PAGES[..]] {
            let mut sorted = pages.to_vec();
            sorted.sort();
            sorted.dedup();
            assert_eq!(sorted.len(), pages.len());
        }
    }
}
