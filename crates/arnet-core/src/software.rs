//! Softwareregister (B160): alle software die ARNET kent, op één plek.
//!
//! Voegt samen wat al bestaat, zonder iets te installeren of te koppelen:
//! - **koppelingen** met hun echte stand (`capabilities::registry`, B133);
//! - **apps via je eigen Zapier, Make of n8n** (de app-catalogus, B101, `data/appcatalogus.json`);
//! - **programma's in ARNET OS** per editie (de pakketlijsten van de ISO's);
//! - **aanbevolen apps** van Flathub per editie (`aanbevolen.rs`, fase 9A);
//! - **programma's die op deze computer gevonden zijn** (`desktop_apps`).
//!
//! Per agent: wat hij mag met elk soort gereedschap, uit zijn echte rechten (`agentconfig`).
//!
//! Eerlijkheid (CLAUDE.md §3):
//! - "verbonden" alleen als de koppeling dat zelf zegt (account én sleutel); alleen een sleutel is
//!   "sleutel_aanwezig"; de noodstop maakt koppelingen "geblokkeerd";
//! - "geinstalleerd" alleen als het programma echt op deze computer is gevonden, anders "niet_gevonden";
//! - via Zapier/Make/n8n kan ARNET alleen versturen (met jouw akkoord), nooit lezen.

use crate::capabilities::Capability;
use crate::desktop_apps::InstalledApp;
use crate::edition;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EditionMark {
    pub edition: String,
    /// "iso" (zit in ARNET OS van die editie), "aanbevolen" (Flathub), "koppeling" (bruikbaar in die
    /// editie) of "webhook" (via je eigen Zapier/Make/n8n).
    pub mark: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AgentAccess {
    pub agent: String,
    pub name: String,
    /// "lezen" of "schrijven" (maken, wijzigen, versturen, publiceren of betalen, volgens zijn rechten).
    pub access: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SoftwareEntry {
    pub id: String,
    pub name: String,
    /// Soort in gewone taal, bijv. "Webshop" of "Afbeeldingen".
    pub category: String,
    /// "koppeling", "webhook", "iso", "flathub" of "computer".
    pub route: String,
    /// "verbonden", "sleutel_aanwezig", "niet_gekoppeld", "geblokkeerd", "uit", "webhook_klaar",
    /// "geen_webhook", "geinstalleerd" of "niet_gevonden".
    pub status: String,
    pub detail: String,
    pub editions: Vec<EditionMark>,
    /// Gereedschap uit de agentrechten (`agentconfig::TOOLS`) waar dit onder valt, leeg als geen agent het gebruikt.
    pub tool: String,
    pub agents: Vec<AgentAccess>,
    /// Wat AI ermee mag, in gewone taal.
    pub ai: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Counts {
    pub total: usize,
    pub installed: usize,
    pub connected: usize,
    pub key_only: usize,
    /// Bedoeld voor de huidige editie (in ARNET OS, aanbevolen of een koppeling voor die editie).
    pub for_edition: usize,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AgentTools {
    pub id: String,
    pub name: String,
    /// Gereedschap → "lezen" of "schrijven" (alleen wat hij mag).
    pub tools: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Registry {
    pub edition: String,
    pub counts: Counts,
    pub entries: Vec<SoftwareEntry>,
    /// (id, naam) van alle edities, voor de kolommen.
    pub editions: Vec<(String, String)>,
    /// (id, omschrijving) van het gereedschap, voor de kolommen van de agenttabel.
    pub tools: Vec<(String, String)>,
    pub agents: Vec<AgentTools>,
}

/// Wat het register nodig heeft (los van keyring, schijf en database, voor tests).
pub struct Inputs {
    pub capabilities: Vec<Capability>,
    pub installed: Vec<InstalledApp>,
    /// Flatpak-apps op deze computer, of `None` als Flatpak hier niet bestaat.
    pub flatpak: Option<Vec<String>>,
    pub edition: String,
    /// Agents van deze editie met hun rechten (gereedschap → handelingen).
    pub agents: Vec<(String, String, BTreeMap<String, Vec<String>>)>,
}

// --- Programma's in ARNET OS (ISO) ---

/// Basislijsten (alle edities) en de lijst per editie, zoals de ISO ze installeert.
const BASE_LISTS: [&str; 2] = [include_str!("../../../iso/config/package-lists/20-desktop.list.chroot"), include_str!("../../../iso/config/package-lists/30-office.list.chroot")];
const EDITION_LISTS: [(&str, &str); 8] = [
    ("e-commerce", include_str!("../../../iso/edities/e-commerce/pakketten.list.chroot")),
    ("business", include_str!("../../../iso/edities/business/pakketten.list.chroot")),
    ("creators", include_str!("../../../iso/edities/creators/pakketten.list.chroot")),
    ("marketing", include_str!("../../../iso/edities/marketing/pakketten.list.chroot")),
    ("developer", include_str!("../../../iso/edities/developer/pakketten.list.chroot")),
    ("design", include_str!("../../../iso/edities/design/pakketten.list.chroot")),
    ("education", include_str!("../../../iso/edities/education/pakketten.list.chroot")),
    ("media", include_str!("../../../iso/edities/media/pakketten.list.chroot")),
];

/// Bekende programma's met een venster: (id, naam, soort, Debian-pakketten, namen om hem op de computer te herkennen).
/// Hulpprogramma's zonder venster (git, ffmpeg, lettertypen) staan er niet in.
const PROGRAMS: [(&str, &str, &str, &[&str], &[&str]); 36] = [
    ("libreoffice", "LibreOffice", "Kantoor", &["libreoffice-writer", "libreoffice-calc", "libreoffice-impress"], &["libreoffice", "libreoffice writer", "libreoffice calc"]),
    ("thunderbird", "Thunderbird", "E-mail", &["thunderbird"], &["thunderbird", "mozilla thunderbird"]),
    ("firefox", "Firefox", "Browser", &["firefox-esr"], &["firefox", "firefox esr", "mozilla firefox"]),
    ("okular", "Okular", "Documenten lezen", &["okular"], &["okular"]),
    ("keepassxc", "KeePassXC", "Wachtwoorden", &["keepassxc"], &["keepassxc"]),
    ("gimp", "GIMP", "Afbeeldingen", &["gimp"], &["gimp", "gnu image manipulation program"]),
    ("inkscape", "Inkscape", "Vectorontwerp", &["inkscape"], &["inkscape"]),
    ("krita", "Krita", "Tekenen en schilderen", &["krita"], &["krita"]),
    ("mypaint", "MyPaint", "Tekenen en schilderen", &["mypaint"], &["mypaint"]),
    ("darktable", "darktable", "Foto's bewerken", &["darktable"], &["darktable"]),
    ("digikam", "digiKam", "Foto's beheren", &["digikam"], &["digikam"]),
    ("scribus", "Scribus", "Opmaak en drukwerk", &["scribus"], &["scribus"]),
    ("fontforge", "FontForge", "Lettertypen maken", &["fontforge"], &["fontforge"]),
    ("gpick", "Gpick", "Kleuren kiezen", &["gpick"], &["gpick"]),
    ("blender", "Blender", "3D en animatie", &["blender"], &["blender"]),
    ("kdenlive", "Kdenlive", "Video bewerken", &["kdenlive"], &["kdenlive"]),
    ("shotcut", "Shotcut", "Video bewerken", &["shotcut"], &["shotcut"]),
    ("handbrake", "HandBrake", "Video omzetten", &["handbrake"], &["handbrake"]),
    ("obs", "OBS Studio", "Opnemen en livestream", &["obs-studio"], &["obs studio", "obs"]),
    ("vlc", "VLC", "Afspelen", &["vlc"], &["vlc", "vlc media player"]),
    ("subtitleeditor", "Subtitle Editor", "Ondertitels", &["subtitleeditor"], &["subtitle editor", "subtitleeditor"]),
    ("mkvtoolnix", "MKVToolNix", "Video omzetten", &["mkvtoolnix-gui"], &["mkvtoolnix gui", "mkvtoolnix"]),
    ("audacity", "Audacity", "Audio bewerken", &["audacity"], &["audacity"]),
    ("ardour", "Ardour", "Muziek opnemen", &["ardour"], &["ardour"]),
    ("soundconverter", "Sound Converter", "Audio omzetten", &["soundconverter"], &["sound converter", "soundconverter"]),
    ("kid3", "Kid3", "Muziektags", &["kid3-qt"], &["kid3"]),
    ("calibre", "calibre", "E-boeken", &["calibre"], &["calibre", "calibre e-book viewer"]),
    ("xournalpp", "Xournal++", "Notities en pdf's", &["xournalpp"], &["xournal++", "xournalpp"]),
    ("texstudio", "TeXstudio", "LaTeX schrijven", &["texstudio"], &["texstudio"]),
    ("ghostwriter", "ghostwriter", "Schrijven in Markdown", &["ghostwriter"], &["ghostwriter"]),
    ("jupyterlab", "JupyterLab", "Data en notebooks", &["jupyterlab"], &["jupyterlab", "jupyter lab"]),
    ("kate", "Kate", "Code en tekst bewerken", &["kate"], &["kate"]),
    ("meld", "Meld", "Bestanden vergelijken", &["meld"], &["meld"]),
    ("sqlitebrowser", "DB Browser for SQLite", "Databases", &["sqlitebrowser"], &["db browser for sqlite", "sqlitebrowser"]),
    ("pdfarranger", "PDF Arranger", "Pdf's samenvoegen", &["pdfarranger"], &["pdf arranger", "pdfarranger"]),
    ("flameshot", "Flameshot", "Schermafbeeldingen", &["flameshot"], &["flameshot"]),
];

fn packages(list: &str) -> Vec<&str> {
    list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}

/// In welke edities zit dit programma op de ISO? (Basislijst = alle edities.)
fn iso_editions(pkgs: &[&str]) -> Vec<&'static str> {
    let in_list = |list: &str| packages(list).iter().any(|p| pkgs.contains(p));
    if BASE_LISTS.iter().any(|l| in_list(l)) {
        return edition::CHOICES.iter().map(|(id, _)| *id).collect();
    }
    EDITION_LISTS.iter().filter(|(_, l)| in_list(l)).map(|(id, _)| *id).collect()
}

// --- App-catalogus (via Zapier, Make of n8n) ---

#[derive(Deserialize)]
struct CatalogData {
    categories: BTreeMap<String, String>,
    apps: Vec<(String, String, String, Option<String>)>,
}

const CATALOG_JSON: &str = include_str!("../data/appcatalogus.json");

fn catalog() -> CatalogData {
    serde_json::from_str(CATALOG_JSON).expect("data/appcatalogus.json is geldig (test controleert dit)")
}

// --- Koppelingen ---

/// Koppeling → (soort, gereedschap in de agentrechten, pagina die de editie moet hebben; leeg = alle edities).
fn link_meta(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "shopify" => ("Webshop", "winkel", "webshop"),
        "meta-ads" => ("Advertenties", "geld", "marketing"),
        "meta-posts" => ("Social media", "publiceren", "marketing"),
        "google" => ("Mail, agenda en opslag", "apps", ""),
        "microsoft" => ("Mail, agenda en opslag", "apps", ""),
        "notion" => ("Notities", "apps", ""),
        "automatisering" => ("Automatisering", "apps", ""),
        "ai-koppeling" => ("AI-model", "ai", ""),
        _ => return None,
    })
}

/// Wat AI met een koppeling mag, uit zijn handelingen: lezen, en schrijven met of zonder akkoord.
fn ai_text(c: &Capability) -> String {
    let read = c.operations.iter().any(|o| !o.write);
    let writes: Vec<_> = c.operations.iter().filter(|o| o.write).collect();
    let mut parts = Vec::new();
    if read {
        parts.push("lezen".to_string());
    }
    if !writes.is_empty() {
        parts.push(if writes.iter().all(|o| o.confirm) { "schrijven met jouw akkoord".into() } else { "schrijven".into() });
    }
    if parts.is_empty() {
        return "niets".into();
    }
    let mut s = parts.join(" · ");
    s[..1].make_ascii_uppercase();
    s
}

const WRITE_OPS: [&str; 6] = ["schrijven", "uitvoeren", "verwijderen", "publiceren", "betalen", "extern"];

fn access(ops: &[String]) -> Option<&'static str> {
    if ops.iter().any(|o| WRITE_OPS.contains(&o.as_str())) {
        Some("schrijven")
    } else if ops.iter().any(|o| o == "lezen") {
        Some("lezen")
    } else {
        None
    }
}

fn installed_match<'a>(installed: &'a [InstalledApp], names: &[&str]) -> Option<&'a InstalledApp> {
    installed.iter().find(|a| names.iter().any(|n| a.aliases.iter().any(|x| x == n) || a.name.to_lowercase() == *n))
}

pub fn build(i: &Inputs) -> Registry {
    let all_editions: Vec<&str> = edition::CHOICES.iter().map(|(id, _)| *id).collect();
    let agent_tools: Vec<AgentTools> = i
        .agents
        .iter()
        .map(|(id, name, tools)| AgentTools {
            id: id.clone(),
            name: name.clone(),
            tools: tools.iter().filter_map(|(t, ops)| access(ops).map(|a| (t.clone(), a.to_string()))).collect(),
        })
        .collect();
    let agents_for = |tool: &str| -> Vec<AgentAccess> {
        if tool.is_empty() {
            return Vec::new();
        }
        agent_tools
            .iter()
            .filter_map(|a| a.tools.get(tool).map(|acc| AgentAccess { agent: a.id.clone(), name: a.name.clone(), access: acc.clone() }))
            .collect()
    };
    let marks = |eds: &[&str], mark: &str| eds.iter().map(|e| EditionMark { edition: e.to_string(), mark: mark.into() }).collect::<Vec<_>>();
    let mut entries: Vec<SoftwareEntry> = Vec::new();
    let mut matched: Vec<String> = Vec::new(); // gevonden programma's die al een regel hebben

    // 1. Koppelingen.
    for c in &i.capabilities {
        let Some((category, tool, page)) = link_meta(&c.id) else { continue };
        let eds: Vec<&str> = if page.is_empty() { all_editions.clone() } else { all_editions.iter().copied().filter(|e| edition::by_id(e).pages.contains(&page)).collect() };
        entries.push(SoftwareEntry {
            id: format!("koppeling:{}", c.id),
            name: c.name.clone(),
            category: category.into(),
            route: "koppeling".into(),
            status: c.status.clone(),
            detail: c.detail.clone(),
            editions: marks(&eds, "koppeling"),
            tool: tool.into(),
            agents: agents_for(tool),
            ai: ai_text(c),
        });
    }

    // 2. Apps via je eigen Zapier, Make of n8n.
    let hook = i.capabilities.iter().find(|c| c.id == "automatisering").map(|c| c.status.as_str()).unwrap_or("niet_gekoppeld");
    let (hook_status, hook_detail) = match hook {
        "geblokkeerd" => ("geblokkeerd", "Noodstop staat aan."),
        "verbonden" | "sleutel_aanwezig" => ("webhook_klaar", "Er staat een webhook of n8n klaar. Of deze app in jouw Zapier, Make of n8n zit, controleer je daar zelf."),
        _ => ("geen_webhook", "Voeg eerst een webhook of n8n toe bij Instellingen → Apps & Accounts."),
    };
    let cat = catalog();
    for (id, name, category, _) in &cat.apps {
        entries.push(SoftwareEntry {
            id: format!("webhook:{id}"),
            name: name.clone(),
            category: cat.categories.get(category).cloned().unwrap_or_else(|| category.clone()),
            route: "webhook".into(),
            status: hook_status.into(),
            detail: hook_detail.into(),
            editions: marks(&all_editions, "webhook"),
            tool: "apps".into(),
            agents: agents_for("apps"),
            ai: "Alleen versturen, met jouw akkoord (lezen kan niet)".into(),
        });
    }

    // 3. Programma's in ARNET OS (ISO).
    for (id, name, category, pkgs, names) in PROGRAMS {
        let found = installed_match(&i.installed, names);
        if let Some(a) = found {
            matched.push(a.id.clone());
        }
        entries.push(SoftwareEntry {
            id: format!("iso:{id}"),
            name: name.into(),
            category: category.into(),
            route: "iso".into(),
            status: if found.is_some() { "geinstalleerd" } else { "niet_gevonden" }.into(),
            detail: if found.is_some() { "Op deze computer gevonden.".into() } else { "Niet op deze computer gevonden.".into() },
            editions: marks(&iso_editions(pkgs), "iso"),
            tool: String::new(),
            agents: Vec::new(),
            ai: "Openen (ARIA, als jij het programma toestaat)".into(),
        });
    }

    // 4. Aanbevolen apps (Flathub).
    for (id, name, purpose, _license, eds) in crate::aanbevolen::catalog() {
        let lname = name.to_lowercase();
        let by_name = installed_match(&i.installed, &[lname.as_str()]);
        if let Some(a) = by_name {
            matched.push(a.id.clone());
        }
        let found = by_name.is_some() || i.flatpak.as_ref().is_some_and(|l| l.iter().any(|x| x == id));
        entries.push(SoftwareEntry {
            id: format!("flathub:{id}"),
            name: name.into(),
            category: purpose.into(),
            route: "flathub".into(),
            status: if found { "geinstalleerd" } else { "niet_gevonden" }.into(),
            detail: if found {
                "Op deze computer gevonden.".into()
            } else if i.flatpak.is_some() {
                "Niet geïnstalleerd. Te installeren via Ontdekken.".into()
            } else {
                "Niet gevonden. Flathub bestaat alleen op Linux; op Windows en macOS zelf downloaden.".into()
            },
            editions: marks(&eds, "aanbevolen"),
            tool: String::new(),
            agents: Vec::new(),
            ai: "Openen (ARIA, als jij het programma toestaat)".into(),
        });
    }

    // 5. Overige programma's die op deze computer gevonden zijn.
    for a in i.installed.iter().filter(|a| !matched.contains(&a.id)) {
        if entries.iter().any(|e| e.route == "computer" && e.name.eq_ignore_ascii_case(&a.name)) {
            continue;
        }
        entries.push(SoftwareEntry {
            id: format!("computer:{}", a.id),
            name: a.name.clone(),
            category: "Programma".into(),
            route: "computer".into(),
            status: "geinstalleerd".into(),
            detail: "Op deze computer gevonden.".into(),
            editions: Vec::new(),
            tool: String::new(),
            agents: Vec::new(),
            ai: "Openen (ARIA, als jij het programma toestaat)".into(),
        });
    }

    let counts = Counts {
        total: entries.len(),
        installed: entries.iter().filter(|e| e.status == "geinstalleerd").count(),
        connected: entries.iter().filter(|e| e.route == "koppeling" && e.status == "verbonden").count(),
        key_only: entries.iter().filter(|e| e.route == "koppeling" && e.status == "sleutel_aanwezig").count(),
        for_edition: entries.iter().filter(|e| e.route != "webhook" && e.editions.iter().any(|m| m.edition == i.edition)).count(),
    };
    Registry {
        edition: i.edition.clone(),
        counts,
        entries,
        editions: edition::CHOICES.iter().map(|(id, n)| (id.to_string(), n.to_string())).collect(),
        tools: crate::agentconfig::TOOLS.iter().map(|(id, n)| (id.to_string(), n.to_string())).collect(),
        agents: agent_tools,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::Operation;

    fn cap(id: &str, status: &str, ops: Vec<(bool, bool)>) -> Capability {
        Capability {
            id: id.into(),
            name: id.into(),
            kind: "koppeling".into(),
            status: status.into(),
            detail: String::new(),
            operations: ops.into_iter().map(|(write, confirm)| Operation { name: "x".into(), write, confirm, needs: String::new(), allowed: true }).collect(),
            limits: String::new(),
            cancel: false,
            next: String::new(),
            kan_intrekken: false,
        }
    }

    fn app(name: &str) -> InstalledApp {
        InstalledApp { id: format!("linux:{name}.desktop"), name: name.into(), aliases: vec![name.to_lowercase()], project: vec![] }
    }

    fn inputs() -> Inputs {
        let mut tools = BTreeMap::new();
        tools.insert("winkel".to_string(), vec!["lezen".to_string()]);
        tools.insert("apps".to_string(), vec!["lezen".to_string(), "extern".to_string()]);
        tools.insert("web".to_string(), vec![]);
        Inputs {
            capabilities: vec![
                cap("shopify", "verbonden", vec![(false, false), (true, true)]),
                cap("meta-ads", "sleutel_aanwezig", vec![(false, false), (true, true)]),
                cap("notion", "niet_gekoppeld", vec![(false, false)]),
                cap("automatisering", "niet_gekoppeld", vec![(true, true)]),
                cap("bestanden", "lokaal", vec![]),
            ],
            installed: vec![app("GIMP"), app("Joplin"), app("Mijn Eigen Tool")],
            flatpak: None,
            edition: "e-commerce".into(),
            agents: vec![("shopify".into(), "Webshop".into(), tools)],
        }
    }

    fn get<'a>(r: &'a Registry, id: &str) -> &'a SoftwareEntry {
        r.entries.iter().find(|e| e.id == id).unwrap_or_else(|| panic!("{id} ontbreekt"))
    }

    #[test]
    fn catalogus_is_geldig_en_compleet() {
        let c = catalog();
        assert_eq!(c.apps.len(), 290);
        assert_eq!(c.categories.len(), 15);
        assert!(c.apps.iter().all(|a| c.categories.contains_key(&a.2)), "elke app heeft een bekende soort");
    }

    #[test]
    fn koppelingen_houden_hun_echte_stand() {
        let r = build(&inputs());
        let shop = get(&r, "koppeling:shopify");
        assert_eq!(shop.status, "verbonden");
        assert_eq!(shop.ai, "Lezen · schrijven met jouw akkoord");
        // Shopify alleen in edities met een webshop-pagina (niet Creators).
        assert!(shop.editions.iter().any(|m| m.edition == "e-commerce"));
        assert!(!shop.editions.iter().any(|m| m.edition == "creators"));
        assert_eq!(shop.agents, vec![AgentAccess { agent: "shopify".into(), name: "Webshop".into(), access: "lezen".into() }]);
        assert_eq!(get(&r, "koppeling:meta-ads").status, "sleutel_aanwezig");
        assert_eq!(get(&r, "koppeling:notion").status, "niet_gekoppeld");
        // Interne onderdelen (bestanden) zijn geen software.
        assert!(r.entries.iter().all(|e| e.id != "koppeling:bestanden"));
        assert_eq!(r.counts.connected, 1);
        assert_eq!(r.counts.key_only, 1);
    }

    #[test]
    fn webhook_apps_alleen_versturen_en_eerlijke_stand() {
        let r = build(&inputs());
        let mc = get(&r, "webhook:mailchimp");
        assert_eq!(mc.status, "geen_webhook");
        assert!(mc.ai.contains("lezen kan niet"));
        // Agent mag "extern" op apps → schrijven.
        assert_eq!(mc.agents[0].access, "schrijven");
        assert_eq!(r.entries.iter().filter(|e| e.route == "webhook").count(), 290);
        let mut i = inputs();
        i.capabilities[3].status = "verbonden".into();
        assert_eq!(get(&build(&i), "webhook:mailchimp").status, "webhook_klaar");
        i.capabilities[3].status = "geblokkeerd".into();
        assert_eq!(get(&build(&i), "webhook:mailchimp").status, "geblokkeerd");
    }

    #[test]
    fn programmas_alleen_geinstalleerd_als_echt_gevonden() {
        let r = build(&inputs());
        let gimp = get(&r, "iso:gimp");
        assert_eq!(gimp.status, "geinstalleerd");
        assert_eq!(get(&r, "iso:blender").status, "niet_gevonden");
        // LibreOffice zit in de basislijst: alle edities.
        assert_eq!(get(&r, "iso:libreoffice").editions.len(), edition::CHOICES.len());
        // Blender alleen in de edities waarvan de pakketlijst hem heeft.
        let blender: Vec<_> = get(&r, "iso:blender").editions.iter().map(|m| m.edition.clone()).collect();
        assert!(!blender.is_empty() && blender.len() < edition::CHOICES.len(), "{blender:?}");
        // Joplin (aanbevolen) gevonden op naam, ook zonder Flatpak.
        assert_eq!(get(&r, "flathub:net.cozic.joplin_desktop").status, "geinstalleerd");
        assert!(get(&r, "flathub:org.zotero.Zotero").detail.contains("alleen op Linux"));
        // Overig gevonden programma: eigen regel; GIMP en Joplin niet dubbel.
        assert_eq!(get(&r, "computer:linux:Mijn Eigen Tool.desktop").status, "geinstalleerd");
        assert_eq!(r.entries.iter().filter(|e| e.route == "computer").count(), 1);
        assert_eq!(r.counts.installed, 3);
    }

    #[test]
    fn elke_iso_programma_staat_echt_in_een_pakketlijst() {
        for (id, _, _, pkgs, _) in PROGRAMS {
            assert!(!iso_editions(pkgs).is_empty(), "{id} staat in geen enkele pakketlijst");
        }
    }

    #[test]
    fn agentrechten_lezen_schrijven_of_niets() {
        let r = build(&inputs());
        let a = &r.agents[0];
        assert_eq!(a.tools.get("winkel").map(String::as_str), Some("lezen"));
        assert_eq!(a.tools.get("apps").map(String::as_str), Some("schrijven"));
        assert!(!a.tools.contains_key("web"), "geen handelingen = geen toegang");
        assert_eq!(r.tools.len(), crate::agentconfig::TOOLS.len());
    }

    #[test]
    fn telling_voor_de_editie_zonder_webhook_apps() {
        let r = build(&inputs());
        let expected = r.entries.iter().filter(|e| e.route != "webhook" && e.editions.iter().any(|m| m.edition == "e-commerce")).count();
        assert_eq!(r.counts.for_edition, expected);
        assert!(r.counts.for_edition > 0 && r.counts.for_edition < r.counts.total);
        assert_eq!(r.counts.total, r.entries.len());
    }
}
