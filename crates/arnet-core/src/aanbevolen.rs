//! Aanbevolen apps per editie (Fase 9A): gratis en open-source programma's van Flathub die niet in de
//! ISO zitten (dat scheelt ruimte), met één klik te openen in Ontdekken. Installeren doet Ontdekken
//! zelf, met de gewone vraag om het wachtwoord; ARNET installeert niets op de achtergrond.
//!
//! Alleen apps met een open-source licentie (zie docs/SOFTWARE-INVENTARIS.md). De Flathub-namen zijn
//! op 24-10-2026 gecontroleerd via de Flathub-API.

use crate::devtools::run;
use serde::Serialize;
use std::time::Duration;

/// (Flathub-id, naam, waarvoor, licentie)
type App = (&'static str, &'static str, &'static str, &'static str);

const LOSSLESSCUT: App = ("no.mifi.losslesscut", "LosslessCut", "Video's snel knippen zonder kwaliteitsverlies", "GPL-2.0");
const UPSCAYL: App = ("org.upscayl.Upscayl", "Upscayl", "Afbeeldingen scherper en groter maken met AI (lokaal)", "AGPL-3.0");
const ONLYOFFICE: App = ("org.onlyoffice.desktopeditors", "ONLYOFFICE", "Kantoorpakket dat Word, Excel en PowerPoint goed opent", "AGPL-3.0");
const JOPLIN: App = ("net.cozic.joplin_desktop", "Joplin", "Notities en taken, ook versleuteld synchroniseren", "AGPL-3.0");
const LOGSEQ: App = ("com.logseq.Logseq", "Logseq", "Kennisbank met gekoppelde notities", "AGPL-3.0");
const OLIVE: App = ("org.olivevideoeditor.Olive", "Olive", "Videobewerking met tijdlijn en kleurcorrectie", "GPL-3.0");
const CHATTERINO: App = ("com.chatterino.chatterino", "Chatterino", "Twitch-chat volgen en modereren", "MIT");
const ZED: App = ("dev.zed.Zed", "Zed", "Snelle code-editor", "GPL-3.0");
const BRUNO: App = ("com.usebruno.Bruno", "Bruno", "API's testen (alternatief voor Postman)", "MIT");
const PODMAN_DESKTOP: App = ("io.podman_desktop.PodmanDesktop", "Podman Desktop", "Containers beheren met een venster", "Apache-2.0");
const PINTA: App = ("com.github.PintaProject.Pinta", "Pinta", "Eenvoudig tekenen en foto's bewerken", "MIT");
const CONVERTER: App = ("io.gitlab.adhami3310.Converter", "Switcheroo", "Afbeeldingen omzetten naar een ander formaat", "GPL-3.0");
const CURTAIL: App = ("com.github.huluti.Curtail", "Curtail", "Afbeeldingen kleiner maken voor het web", "GPL-3.0");
const ZOTERO: App = ("org.zotero.Zotero", "Zotero", "Bronnen verzamelen en citeren", "AGPL-3.0");
const ANKI: App = ("net.ankiweb.Anki", "Anki", "Leren met flashcards (herhalen op het juiste moment)", "AGPL-3.0");
const ZETTLR: App = ("com.zettlr.Zettlr", "Zettlr", "Schrijven in Markdown met bronvermelding", "GPL-3.0");
const RNOTE: App = ("com.github.flxzt.rnote", "Rnote", "Handgeschreven notities en schetsen", "GPL-3.0");
const NATRON: App = ("fr.natron.Natron", "Natron", "Compositing en visuele effecten", "GPL-2.0");
const SYNFIG: App = ("org.synfig.SynfigStudio", "Synfig Studio", "2D-animatie", "GPL-3.0");

const ECOMMERCE: [App; 4] = [LOSSLESSCUT, UPSCAYL, ONLYOFFICE, JOPLIN];
const CREATORS: [App; 4] = [LOSSLESSCUT, OLIVE, CHATTERINO, UPSCAYL];
const DEVELOPER: [App; 4] = [ZED, BRUNO, PODMAN_DESKTOP, JOPLIN];
const MARKETING: [App; 4] = [LOSSLESSCUT, UPSCAYL, ONLYOFFICE, JOPLIN];
const BUSINESS: [App; 3] = [ONLYOFFICE, JOPLIN, LOGSEQ];
const DESIGN: [App; 4] = [UPSCAYL, PINTA, CONVERTER, CURTAIL];
const EDUCATION: [App; 6] = [ZOTERO, ANKI, JOPLIN, LOGSEQ, ZETTLR, RNOTE];
const MEDIA: [App; 4] = [NATRON, OLIVE, LOSSLESSCUT, SYNFIG];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecommendedApp {
    /// Flathub-id, bijv. "org.zotero.Zotero"
    pub id: String,
    pub name: String,
    pub purpose: String,
    pub license: String,
    pub installed: bool,
}

/// De lijst van een editie. Een onbekende editie (bijv. tijdens ontwikkelen) krijgt alles.
fn list(edition: &str) -> Vec<App> {
    let all: [&[App]; 8] = [&ECOMMERCE, &CREATORS, &DEVELOPER, &MARKETING, &BUSINESS, &DESIGN, &EDUCATION, &MEDIA];
    match edition {
        "e-commerce" => ECOMMERCE.to_vec(),
        "creators" => CREATORS.to_vec(),
        "developer" => DEVELOPER.to_vec(),
        "marketing" => MARKETING.to_vec(),
        "business" => BUSINESS.to_vec(),
        "design" => DESIGN.to_vec(),
        "education" => EDUCATION.to_vec(),
        "media" => MEDIA.to_vec(),
        _ => {
            let mut out: Vec<App> = Vec::new();
            for app in all.iter().flat_map(|l| l.iter()) {
                if !out.iter().any(|a| a.0 == app.0) {
                    out.push(*app);
                }
            }
            out
        }
    }
}

/// Geïnstalleerde Flatpak-apps (gebruiker en systeem). Leeg als flatpak ontbreekt.
fn installed_ids() -> Vec<String> {
    run("flatpak", &["list", "--app", "--columns=application"], None, Duration::from_secs(10))
        .map(|out| out.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect())
        .unwrap_or_default()
}

fn build(edition: &str, installed: &[String]) -> Vec<RecommendedApp> {
    list(edition)
        .into_iter()
        .map(|(id, name, purpose, license)| RecommendedApp {
            id: id.into(),
            name: name.into(),
            purpose: purpose.into(),
            license: license.into(),
            installed: installed.iter().any(|i| i == id),
        })
        .collect()
}

/// Alle aanbevolen apps met de edities waarvoor ze aanbevolen zijn (voor het softwareregister, B161).
/// (Flathub-id, naam, waarvoor, licentie, edities)
pub fn catalog() -> Vec<(&'static str, &'static str, &'static str, &'static str, Vec<&'static str>)> {
    let mut out: Vec<(&'static str, &'static str, &'static str, &'static str, Vec<&'static str>)> = Vec::new();
    for (ed, _) in crate::edition::CHOICES {
        for (id, name, purpose, license) in list(ed) {
            match out.iter_mut().find(|a| a.0 == id) {
                Some(a) => a.4.push(ed),
                None => out.push((id, name, purpose, license, vec![ed])),
            }
        }
    }
    out
}

/// Geïnstalleerde Flatpak-apps, of `None` als Flatpak hier niet bestaat (Windows, macOS).
pub fn flatpak_installed() -> Option<Vec<String>> {
    if cfg!(target_os = "linux") { Some(installed_ids()) } else { None }
}

/// Aanbevolen apps komen van Flathub en worden via Ontdekken geïnstalleerd: dat bestaat alleen op
/// Linux. Op Windows en macOS is de lijst leeg, zodat de app geen knop toont die niets doet (B52).
pub fn overview(edition: &str) -> Vec<RecommendedApp> {
    if !cfg!(target_os = "linux") {
        return Vec::new();
    }
    build(edition, &installed_ids())
}

/// Alleen apps uit de lijst van deze editie mogen geopend worden (geen willekeurige adressen).
pub fn is_recommended(edition: &str, id: &str) -> bool {
    list(edition).iter().any(|a| a.0 == id)
}

/// Adres dat Ontdekken opent op de pagina van de app.
pub fn discover_url(id: &str) -> String {
    format!("appstream://{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDITIONS: [&str; 8] = ["e-commerce", "creators", "developer", "marketing", "business", "design", "education", "media"];

    #[test]
    fn elke_editie_heeft_aanbevelingen() {
        for e in EDITIONS {
            let apps = list(e);
            assert!(apps.len() >= 3, "{e}");
            let mut ids: Vec<_> = apps.iter().map(|a| a.0).collect();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), apps.len(), "dubbele app in {e}");
        }
    }

    #[test]
    fn onbekende_editie_krijgt_alles_zonder_dubbelen() {
        let all = list("hybrid");
        for e in EDITIONS {
            for app in list(e) {
                assert!(all.iter().any(|a| a.0 == app.0), "{} ontbreekt", app.0);
            }
        }
        let mut ids: Vec<_> = all.iter().map(|a| a.0).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
    }

    #[test]
    fn alleen_open_source_en_geldige_flathub_namen() {
        for (id, name, purpose, license) in list("alles") {
            assert!(!name.is_empty() && !purpose.is_empty());
            assert!(["GPL-2.0", "GPL-3.0", "AGPL-3.0", "MIT", "Apache-2.0"].contains(&license), "{id}: {license}");
            assert!(id.split('.').count() >= 3, "{id}");
            assert!(id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'), "{id}");
        }
    }

    #[test]
    fn geinstalleerd_wordt_herkend() {
        let apps = build("education", &["org.zotero.Zotero".to_string(), "org.kde.kate".to_string()]);
        assert!(apps.iter().find(|a| a.id == "org.zotero.Zotero").unwrap().installed);
        assert!(!apps.iter().find(|a| a.id == "net.ankiweb.Anki").unwrap().installed);
    }

    #[test]
    fn alleen_eigen_lijst_mag_geopend_worden() {
        assert!(is_recommended("education", "net.ankiweb.Anki"));
        assert!(!is_recommended("business", "net.ankiweb.Anki"));
        assert!(!is_recommended("education", "https://example.com"));
        assert_eq!(discover_url("org.zotero.Zotero"), "appstream://org.zotero.Zotero");
    }
}
