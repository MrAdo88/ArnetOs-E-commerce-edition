//! Welke ARNET OS-editie er draait (Fase 8, B30) en wat die editie in het Command Center toont.
//!
//! `iso/build.sh` zet de editie in `/etc/arnet-os/editie` (ID, NAAM, VERSIE). Ontbreekt dat bestand
//! (bijv. bij ontwikkelen), dan is het de E-commerce Edition. Een onbekende editie toont alles.

use serde::Serialize;
use crate::store::{append_log, Paths};
use std::path::{Path, PathBuf};

pub const EDITION_FILE: &str = "/etc/arnet-os/editie";

/// Alle pagina's van het Command Center, in menuvolgorde.
pub const ALL_PAGES: [&str; 24] = [
    "dashboard", "creative", "growth", "agents", "tasks", "approvals", "webshop", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours",
    "relations", "support",
    "marketing", "dropshipping", "video", "stream", "notifications", "log", "settings",
];

/// Alle agents (zelfde id's als in de database).
pub const ALL_AGENTS: [&str; 13] = [
    "ceo", "creative", "growth", "shopify", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "dropshipping",
    "klantenservice", "stream",
];

/// Creators: geen webwinkel, klantenservice of dropshipping; wel video, livestream, marketing en de
/// administratie (sponsordeals factureren, inkomsten boeken).
const CREATORS_PAGES: [&str; 17] = [
    "dashboard", "creative", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices",
    "purchases", "notifications", "log", "settings",
];
const CREATORS_AGENTS: [&str; 9] = ["ceo", "creative", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"];

/// Developer: freelancers en kleine teams die software bouwen. Geen webwinkel, klantenservice,
/// dropshipping, video of livestream; wel de administratie (uren factureren, btw) en marketing.
const DEVELOPER_PAGES: [&str; 17] = [
    "dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations",
    "marketing", "notifications",
    "log", "settings",
];
const DEVELOPER_AGENTS: [&str; 19] = [
    "ceo", "assistent", "marketing", "finance", "boekhouding", "facturatie",
    // Engineering-team (B64)
    "eng_lead", "eng_architect", "eng_frontend", "eng_backend", "eng_ai", "eng_database", "eng_security", "eng_qa", "eng_devops", "eng_platform",
    "eng_integratie", "eng_performance", "eng_release",
];

/// Marketing: marketeers, social media managers en bureaus. Geen webwinkel, klantenservice,
/// dropshipping of livestream; wel campagnes, content (video) en de administratie (klanten factureren).
const MARKETING_PAGES: [&str; 20] = [
    "dashboard", "creative", "growth", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes",
    "hours", "relations",
    "notifications", "log", "settings",
];
const MARKETING_AGENTS: [&str; 9] = ["ceo", "creative", "growth", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"];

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
const DESIGN_PAGES: [&str; 19] = [
    "dashboard", "creative", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes",
    "hours", "relations",
    "notifications", "log", "settings",
];
const DESIGN_AGENTS: [&str; 8] = ["ceo", "creative", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"];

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
const MEDIA_PAGES: [&str; 20] = [
    "dashboard", "creative", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases",
    "quotes", "hours", "relations",
    "notifications", "log", "settings",
];
const MEDIA_AGENTS: [&str; 9] = ["ceo", "creative", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"];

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

    /// Hoort deze agent in deze editie zichtbaar en inzetbaar (B87)? Zelf toegevoegde agents altijd;
    /// meegeleverde volgens de editie (op template). Gepauzeerd, gearchiveerd of losse template: nee.
    pub fn shows(&self, agent: &crate::agents::Agent) -> bool {
        let template = if agent.template_id.is_empty() { agent.id.as_str() } else { agent.template_id.as_str() };
        agent.status == "actief" && (agent.personal || self.shows_agent(template))
    }

    /// Zelfde, maar ook gepauzeerde agents (voor het overzicht van het team).
    pub fn lists(&self, agent: &crate::agents::Agent) -> bool {
        let template = if agent.template_id.is_empty() { agent.id.as_str() } else { agent.template_id.as_str() };
        matches!(agent.status.as_str(), "actief" | "gepauzeerd") && (agent.personal || self.shows_agent(template))
    }
}

/// De edities die je in ARNET Desktop kunt kiezen (id, naam). Hybrid is alleen een live-sessie van de ISO.
pub const CHOICES: [(&str, &str); 8] = [
    ("e-commerce", "E-commerce Edition"),
    ("business", "Business Edition"),
    ("creators", "Creators Edition"),
    ("marketing", "Marketing Edition"),
    ("developer", "Developer Edition"),
    ("design", "Design Edition"),
    ("education", "Education Edition"),
    ("media", "Media Edition"),
];

/// Bestand met de editie die de gebruiker in ARNET Desktop koos (zelfde opmaak als op de ISO).
pub fn user_file(paths: &Paths) -> PathBuf {
    paths.global_config_dir().join("editie")
}

/// De editie van deze computer:
/// 1. `ARNET_EDITIE_BESTAND` (tests, ontwikkelen);
/// 2. ARNET OS (ISO): `/etc/arnet-os/editie`, gekozen bij de installatie;
/// 3. ARNET Desktop: de keuze in Instellingen (`<configuratiemap>/editie`, B59);
/// 4. anders E-commerce (alles zichtbaar).
pub fn current() -> Edition {
    if let Ok(file) = std::env::var("ARNET_EDITIE_BESTAND") {
        return load(Path::new(&file));
    }
    // B250: unit tests lezen nooit de gekozen editie van het ontwikkelsysteem uit %APPDATA% / /etc.
    #[cfg(test)]
    {
        by_id("e-commerce")
    }
    #[cfg(not(test))]
    {
        let user = Paths::for_user().map(|p| user_file(&p)).unwrap_or_default();
        load(&pick(Path::new(EDITION_FILE), &user))
    }
}

fn pick(system: &Path, user: &Path) -> PathBuf {
    if system.is_file() { system.to_path_buf() } else { user.to_path_buf() }
}

/// Mag de gebruiker de editie kiezen? Niet op ARNET OS: daar hoort de editie bij de installatie.
pub fn choosable() -> bool {
    std::env::var_os("ARNET_EDITIE_BESTAND").is_none() && !Path::new(EDITION_FILE).is_file()
}

/// Editie kiezen in ARNET Desktop: bewaard op deze computer en in het actielogboek.
pub fn choose(paths: &Paths, id: &str) -> Result<Edition, String> {
    if !choosable() {
        return Err("Op ARNET OS hoort de editie bij de installatie en kan hij hier niet gewijzigd worden".into());
    }
    choose_in(paths, id)
}

fn choose_in(paths: &Paths, id: &str) -> Result<Edition, String> {
    let (id, name) = CHOICES.iter().find(|(i, _)| *i == id).ok_or_else(|| format!("Onbekende editie: {id}"))?;
    std::fs::create_dir_all(&paths.config_dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", paths.config_dir.display()))?;
    let file = user_file(paths);
    let tmp = file.with_extension("nieuw");
    std::fs::write(&tmp, format!("# Gekozen in ARNET Desktop (Instellingen)\nID={id}\nNAAM=\"{name}\"\n"))
        .and_then(|_| std::fs::rename(&tmp, &file))
        .map_err(|e| format!("Kan de editie niet opslaan: {e}"))?;
    append_log(paths, "gebruiker", "Editie gekozen", name)?;
    Ok(load(&file))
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
    build(id, name, version)
}

/// Een editie op id (voor overzichten per editie, B161), met de standaardnaam uit [`CHOICES`].
pub fn by_id(id: &str) -> Edition {
    let name = CHOICES.iter().find(|(i, _)| *i == id).map(|(_, n)| n.to_string());
    build(id.to_string(), name, None)
}

fn build(id: String, name: Option<String>, version: Option<String>) -> Edition {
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
    fn desktop_editie_kiezen_bewaren_en_loggen() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let geen_iso = d.path().join("etc-arnet-os-editie");
        // Nog niets gekozen: E-commerce met alles.
        assert_eq!(load(&pick(&geen_iso, &user_file(&p))).id, "e-commerce");
        let e = choose_in(&p, "business").unwrap();
        assert_eq!((e.id.as_str(), e.name.as_str()), ("business", "Business Edition"));
        assert!(!e.pages.contains(&"webshop") && e.pages.contains(&"invoices"));
        // Na herstarten leest de app dezelfde keuze terug.
        let opnieuw = load(&pick(&geen_iso, &user_file(&p)));
        assert_eq!((opnieuw.id.as_str(), opnieuw.name.as_str()), ("business", "Business Edition"));
        assert!(crate::store::read_log(&p, 1).unwrap()[0].detail == "Business Edition");
        assert!(choose_in(&p, "hybrid").unwrap_err().contains("Onbekende editie"));
        assert!(choose_in(&p, "../etc").is_err());
        // Op ARNET OS (ISO) gaat het bestand van de installatie voor.
        let iso = write("ID=media\nNAAM=\"Media Edition\"\n");
        assert_eq!(load(&pick(iso.path(), &user_file(&p))).id, "media");
    }

    #[test]
    fn alle_keuzes_hebben_een_eigen_menu_of_alles() {
        for (id, name) in CHOICES {
            let f = write(&format!("ID={id}\nNAAM=\"{name}\"\n"));
            let e = load(f.path());
            assert_eq!(e.name, name);
            assert!(e.pages.contains(&"settings") && e.pages.contains(&"dashboard"), "{id}");
        }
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
        assert!(e.shows_agent("eng_lead") && e.shows_agent("eng_release"), "engineering-team in de Developer Edition");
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
            assert!(ALL_AGENTS.contains(a) || crate::engineering::role(a).is_some(), "{a}");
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
