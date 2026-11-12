//! ARIA-acties, fase 1 (B102): ARIA bedient ARNET en opent websites en mappen, met vaste,
//! gecontroleerde doelen in plaats van vrije opdrachten.
//!
//! - **Mappen**: alleen de bekende mappen van het systeem (Bureaublad, Documenten, Downloads,
//!   Afbeeldingen, Video's, Muziek) en de ARNET-map. Het pad komt van het besturingssysteem (`dirs`),
//!   nooit uit de tekst van de gebruiker of de AI: geen `../`, geen eigen paden.
//! - **Websites**: een vaste lijst met officiële adressen (bijv. Meta Ads Manager). Na het openen
//!   kijkt de app naar het adres waar het venster echt op staat: een inlogpagina wordt eerlijk
//!   gemeld ("je moet eerst inloggen"), nooit "gelukt".
//! - Wat de app zelf doet (scherm openen, weergave wijzigen) controleert de app na afloop; dit
//!   bestand levert de doelen, de inlogcontrole en de regel in het actielogboek.
//! - Gevoelige acties (publiceren, versturen, betalen, verwijderen) zitten hier niet in: die blijven
//!   via de bestaande goedkeuringen lopen.

use crate::store::{append_log, Paths, Settings};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Folder {
    pub id: String,
    /// Nederlandse naam (de app vertaalt).
    pub name: String,
    /// Woorden waarmee je de map noemt (Nederlands en Engels, kleine letters).
    pub aliases: Vec<String>,
    /// Bestaat de map op deze computer?
    pub available: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SubPage {
    pub id: String,
    pub aliases: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Destination {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    /// Onderdelen binnen de site waar ARNET rechtstreeks heen kan (bijv. campagnes).
    pub subs: Vec<SubPage>,
}

const FOLDERS: [(&str, &str, &[&str]); 7] = [
    ("bureaublad", "Bureaublad", &["bureaublad", "desktop"]),
    ("documenten", "Documenten", &["documenten", "documents", "mijn documenten"]),
    ("downloads", "Downloads", &["downloads", "download", "gedownloade bestanden"]),
    ("afbeeldingen", "Afbeeldingen", &["afbeeldingen", "foto's", "fotos", "pictures", "photos", "images"]),
    ("videos", "Video's", &["video's", "videos", "films", "movies"]),
    ("muziek", "Muziek", &["muziek", "music"]),
    ("arnet", "ARNET-map", &["arnet-map", "arnet map", "arnet-bestanden", "projectmap", "project folder", "mijn projectmap"]),
];

fn folder_path(id: &str) -> Option<PathBuf> {
    match id {
        "bureaublad" => dirs::desktop_dir(),
        "documenten" => dirs::document_dir(),
        "downloads" => dirs::download_dir(),
        "afbeeldingen" => dirs::picture_dir(),
        "videos" => dirs::video_dir(),
        "muziek" => dirs::audio_dir(),
        "arnet" => Some(crate::bestanden::root()),
        _ => None,
    }
}

pub fn folders() -> Vec<Folder> {
    FOLDERS
        .iter()
        .map(|(id, name, aliases)| Folder {
            id: id.to_string(),
            name: name.to_string(),
            aliases: aliases.iter().map(|a| a.to_string()).collect(),
            available: folder_path(id).is_some_and(|p| p.is_dir() || *id == "arnet"),
        })
        .collect()
}

/// Het pad van een bekende map (alleen uit de vaste lijst). De ARNET-map wordt zo nodig gemaakt.
pub fn folder(id: &str) -> Result<PathBuf, String> {
    let name = FOLDERS.iter().find(|f| f.0 == id).map(|f| f.1).ok_or("Deze map kent ARIA niet. Kies Bureaublad, Documenten, Downloads, Afbeeldingen, Video's, Muziek of de ARNET-map")?;
    let path = folder_path(id).ok_or_else(|| format!("Je computer heeft geen map {name}"))?;
    if id == "arnet" {
        std::fs::create_dir_all(&path).map_err(|e| format!("Kan de ARNET-map niet maken: {e}"))?;
    }
    if !path.is_dir() {
        return Err(format!("De map {name} bestaat niet op deze computer"));
    }
    Ok(path)
}

struct Site {
    id: &'static str,
    name: &'static str,
    aliases: &'static [&'static str],
    url: &'static str,
    subs: &'static [(&'static str, &'static [&'static str], &'static str)],
}

/// Officiële adressen. Alleen https, alleen de echte domeinen van de dienst.
const SITES: &[Site] = &[
    Site {
        id: "meta-ads",
        name: "Meta Ads Manager",
        aliases: &["meta ads", "meta ads manager", "ads manager", "advertentiebeheer", "facebook ads", "instagram ads"],
        url: "https://adsmanager.facebook.com/adsmanager/",
        subs: &[("campagnes", &["campagnes", "campagne", "campaigns", "campaign"], "https://adsmanager.facebook.com/adsmanager/manage/campaigns")],
    },
    Site { id: "facebook", name: "Facebook", aliases: &["facebook"], url: "https://www.facebook.com/", subs: &[] },
    Site { id: "instagram", name: "Instagram", aliases: &["instagram"], url: "https://www.instagram.com/", subs: &[] },
    Site { id: "gmail", name: "Gmail", aliases: &["gmail", "google mail"], url: "https://mail.google.com/", subs: &[] },
    Site { id: "outlook", name: "Outlook", aliases: &["outlook", "hotmail", "outlook mail"], url: "https://outlook.live.com/mail/", subs: &[] },
    Site { id: "google-drive", name: "Google Drive", aliases: &["google drive", "drive"], url: "https://drive.google.com/", subs: &[] },
    Site { id: "google-agenda", name: "Google Agenda", aliases: &["google agenda", "google calendar"], url: "https://calendar.google.com/", subs: &[] },
    Site { id: "shopify", name: "Shopify-beheer", aliases: &["shopify", "shopify dashboard", "shopify admin", "mijn winkel", "webshopbeheer"], url: "https://admin.shopify.com/", subs: &[] },
    Site { id: "notion", name: "Notion", aliases: &["notion"], url: "https://www.notion.so/", subs: &[] },
    Site { id: "youtube", name: "YouTube", aliases: &["youtube"], url: "https://www.youtube.com/", subs: &[("studio", &["studio", "youtube studio", "mijn kanaal", "my channel"], "https://studio.youtube.com/")] },
    Site { id: "tiktok", name: "TikTok", aliases: &["tiktok"], url: "https://www.tiktok.com/", subs: &[] },
    Site { id: "pinterest", name: "Pinterest", aliases: &["pinterest"], url: "https://www.pinterest.com/", subs: &[] },
    Site { id: "twitch", name: "Twitch", aliases: &["twitch"], url: "https://www.twitch.tv/", subs: &[] },
    Site { id: "github", name: "GitHub", aliases: &["github"], url: "https://github.com/", subs: &[] },
    Site { id: "discord", name: "Discord", aliases: &["discord"], url: "https://discord.com/app", subs: &[] },
    Site { id: "slack", name: "Slack", aliases: &["slack"], url: "https://app.slack.com/", subs: &[] },
    Site { id: "linkedin", name: "LinkedIn", aliases: &["linkedin"], url: "https://www.linkedin.com/", subs: &[] },
    Site { id: "google-analytics", name: "Google Analytics", aliases: &["google analytics", "analytics van google"], url: "https://analytics.google.com/", subs: &[] },
    Site { id: "chatgpt", name: "ChatGPT", aliases: &["chatgpt", "chat gpt"], url: "https://chatgpt.com/", subs: &[] },
    Site { id: "claude", name: "Claude", aliases: &["claude"], url: "https://claude.ai/", subs: &[] },
];

pub fn destinations() -> Vec<Destination> {
    SITES
        .iter()
        .map(|s| Destination {
            id: s.id.into(),
            name: s.name.into(),
            aliases: s.aliases.iter().map(|a| a.to_string()).collect(),
            subs: s.subs.iter().map(|(id, al, _)| SubPage { id: id.to_string(), aliases: al.iter().map(|a| a.to_string()).collect() }).collect(),
        })
        .collect()
}

/// Het officiële adres van een doel (en eventueel een onderdeel). Shopify gaat naar de eigen winkel
/// als die bij Instellingen staat.
pub fn destination_url(id: &str, sub: Option<&str>, settings: &Settings) -> Result<(String, String), String> {
    let site = SITES.iter().find(|s| s.id == id).ok_or("Deze website staat niet in ARIA's lijst met officiële adressen")?;
    let url = match sub.filter(|s| !s.is_empty()) {
        Some(sub) => site.subs.iter().find(|x| x.0 == sub).map(|x| x.2).ok_or_else(|| format!("Dat onderdeel van {} kent ARIA niet", site.name))?.to_string(),
        None if id == "shopify" => {
            let shop = settings.shopify_shop.trim().trim_end_matches(".myshopify.com");
            if !shop.is_empty() && shop.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                format!("https://admin.shopify.com/store/{shop}")
            } else {
                site.url.to_string()
            }
        }
        None => site.url.to_string(),
    };
    Ok((url, site.name.to_string()))
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PageState {
    pub host: String,
    /// Het venster staat op een inlogpagina: eerst inloggen.
    pub login_required: bool,
}

/// Staat dit adres op een inlogpagina? (Herkend aan bekende inlogadressen; bij twijfel niet.)
pub fn page_state(url: &str) -> PageState {
    let lower = url.to_ascii_lowercase();
    let host = crate::browser::host(&lower);
    // Alleen het echte pad telt: een /login in query of fragment is geen inlogpagina.
    let path = lower
        .split_once("://")
        .map(|(_, rest)| rest.split(['?', '#']).next().unwrap_or(""))
        .and_then(|rest| rest.find('/').map(|idx| &rest[idx..]))
        .unwrap_or("");
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let login_hosts = ["accounts.google.com", "login.microsoftonline.com", "login.live.com", "accounts.shopify.com", "auth.openai.com", "login.tiktok.com"];
    let login_paths = ["/login", "/signin", "/sign-in", "/log-in", "/accounts/login", "/checkpoint", "/auth/login", "/session"];
    // Vergelijk complete padsegmenten, niet /login-hulp of /sign-informatie.
    let is_login_route = login_paths.iter().any(|p| {
        let parts: Vec<&str> = p.trim_start_matches('/').split('/').collect();
        segments.windows(parts.len()).any(|window| window == parts.as_slice())
    });
    let facebook_host = host == "facebook.com" || host.ends_with(".facebook.com");
    let login_required = login_hosts.contains(&host.as_str())
        || is_login_route
        || (facebook_host && segments.contains(&"login.php"));
    PageState { host, login_required }
}

/// Mag ARIA dit nu? `niveau`: "navigeren" (schermen, websites, mappen) of "lezen" (via koppelingen).
/// De noodstop blokkeert alles wat ARNET verlaat; een ARNET-scherm openen blijft kunnen (zodat je de
/// noodstop zelf kunt uitzetten), dat regelt de app.
pub fn check(paths: &Paths, settings: &Settings, niveau: &str) -> Result<(), String> {
    if crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan: ARIA voert nu niets uit buiten ARNET".into());
    }
    let on = match niveau {
        "navigeren" => settings.aria_navigeren,
        "lezen" => settings.aria_lezen,
        _ => return Err("Onbekend niveau".into()),
    };
    if !on {
        return Err(format!("Dit staat uit bij Instellingen → AI & Agents → ARIA-acties ({niveau})"));
    }
    Ok(())
}

/// Eén regel in het actielogboek per ARIA-actie (wat, waarop, met welke uitkomst).
pub fn record(paths: &Paths, kind: &str, target: &str, outcome: &str, detail: &str) -> Result<(), String> {
    let clean = |s: &str, n: usize| s.chars().filter(|c| !c.is_control()).take(n).collect::<String>();
    if !["scherm", "map", "website", "weergave", "lezen"].contains(&kind) || !["gelukt", "geblokkeerd", "mislukt", "onbekend", "inloggen"].contains(&outcome) {
        return Err("Onbekende ARIA-actie".into());
    }
    append_log(paths, "ARIA", &format!("ARIA-actie: {kind} ({outcome})"), &format!("{}{}", clean(target, 120), if detail.is_empty() { String::new() } else { format!(" — {}", clean(detail, 300)) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mappen_alleen_uit_de_vaste_lijst() {
        assert!(folder("../etc").unwrap_err().contains("kent ARIA niet"));
        assert!(folder("/home").is_err());
        assert!(folder("C:\\Windows").is_err());
        let ids: Vec<String> = folders().into_iter().map(|f| f.id).collect();
        assert_eq!(ids, ["bureaublad", "documenten", "downloads", "afbeeldingen", "videos", "muziek", "arnet"]);
        assert!(folders().iter().all(|f| !f.aliases.is_empty() && f.aliases.iter().all(|a| a == &a.to_lowercase())));
    }

    #[test]
    fn officiele_adressen_en_onderdelen() {
        let s = Settings::default();
        let (url, name) = destination_url("meta-ads", Some("campagnes"), &s).unwrap();
        assert_eq!((url.as_str(), name.as_str()), ("https://adsmanager.facebook.com/adsmanager/manage/campaigns", "Meta Ads Manager"));
        assert!(destination_url("meta-ads", Some("betalen"), &s).is_err());
        assert!(destination_url("http://evil.example", None, &s).is_err());
        let shop = Settings { shopify_shop: "groenetanden.myshopify.com".into(), ..Settings::default() };
        assert_eq!(destination_url("shopify", None, &shop).unwrap().0, "https://admin.shopify.com/store/groenetanden");
        assert_eq!(destination_url("shopify", None, &s).unwrap().0, "https://admin.shopify.com/");
        for d in destinations() {
            let (u, _) = destination_url(&d.id, None, &s).unwrap();
            assert!(u.starts_with("https://") && crate::browser::check_url(&u).is_ok(), "{u}");
            for sub in &d.subs {
                assert!(destination_url(&d.id, Some(&sub.id), &s).unwrap().0.starts_with("https://"));
            }
        }
        let ids: Vec<String> = destinations().into_iter().map(|d| d.id).collect();
        let mut uniq = ids.clone();
        uniq.dedup();
        assert_eq!(ids.len(), uniq.len());
    }

    #[test]
    fn inlogpagina_wordt_herkend() {
        assert!(page_state("https://www.facebook.com/login/?next=https%3A%2F%2Fadsmanager.facebook.com").login_required);
        assert!(page_state("https://accounts.google.com/v3/signin/identifier?continue=mail").login_required);
        assert!(page_state("https://login.microsoftonline.com/common/oauth2").login_required);
        assert!(!page_state("https://adsmanager.facebook.com/adsmanager/manage/campaigns?act=1").login_required);
        assert!(!page_state("https://mail.google.com/mail/u/0/#inbox").login_required);
        assert_eq!(page_state("https://www.youtube.com/").host, "www.youtube.com");
    }

    #[test]
    fn inlogdetectie_negeert_query_fragment_en_gelijkende_paden() {
        // Een campagne-URL met een redirect-parameter is niet zelf een loginpagina.
        assert!(!page_state("https://adsmanager.facebook.com/adsmanager/manage/campaigns?next=/login").login_required);
        assert!(!page_state("https://www.facebook.com?next=/login").login_required);
        assert!(!page_state("https://www.youtube.com/watch?v=/signin").login_required);
        assert!(!page_state("https://www.youtube.com/docs/login-helper").login_required);
        assert!(!page_state("https://www.youtube.com/login-information").login_required);
        // Het suffix van een lookalike-domein is geen geldig facebook.com-subdomein.
        assert!(!page_state("https://evilfacebook.com/login.php").login_required);
        // Echte inlogroutes blijven herkend, ook dieper in het pad.
        assert!(page_state("https://www.facebook.com/login.php?next=/adsmanager").login_required);
        assert!(page_state("https://example.com/auth/login?continue=/").login_required);
        assert!(page_state("https://accounts.google.com/v3/signin/identifier").login_required);
    }

    #[test]
    fn noodstop_en_schakelaars_blokkeren() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let s = Settings::default();
        assert!(check(&p, &s, "navigeren").is_ok() && check(&p, &s, "lezen").is_ok());
        assert!(check(&p, &Settings { aria_lezen: false, ..Settings::default() }, "lezen").unwrap_err().contains("staat uit"));
        assert!(check(&p, &s, "verwijderen").is_err(), "geen onbekende niveaus");
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(check(&p, &s, "navigeren").unwrap_err().contains("noodstop"));
    }

    #[test]
    fn logboekregel_zonder_vreemde_tekens() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        record(&p, "website", "Meta Ads Manager\n", "inloggen", "eerst inloggen").unwrap();
        assert!(record(&p, "shell", "rm -rf", "gelukt", "").is_err());
        let log = crate::store::read_log(&p, 5).unwrap();
        assert!(log.iter().any(|l| l.action == "ARIA-actie: website (inloggen)" && !l.detail.contains('\n')));
    }
}
