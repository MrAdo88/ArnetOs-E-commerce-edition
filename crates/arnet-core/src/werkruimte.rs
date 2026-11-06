//! Workspaces (B87): één workspace per bedrijf of project, elk met een **eigen database**
//! (team, kennis, gesprekken, taken, instellingen, budgetten) en **eigen sleutels** in de keyring.
//!
//! - De bestaande gegevens zijn de standaardworkspace `standaard` ("Mijn bedrijf"): die blijven
//!   precies waar ze zijn, er wordt niets gekopieerd of omgezet.
//! - Een nieuwe workspace staat in `werkruimtes/<id>/` (configuratie- en gegevensmap) en neemt
//!   **niets** mee uit een andere workspace.
//! - Gedeeld over workspaces: alleen de weergave (thema, taal), het ARNET-account, de editie en de
//!   noodstop (één noodstop stopt alles).
//! - Een proces werkt met één workspace: de keuze wordt bij het starten gelezen. Wisselen bewaart de
//!   keuze en vraagt een herstart van de app, zodat er nooit halverwege een taak van database wordt
//!   gewisseld.

use crate::store::{append_log, now, Paths};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

pub const DEFAULT: &str = "standaard";
pub const MAX_WORKSPACES: usize = 20;
/// Snelle keuzes voor wat een workspace is; meerdere tegelijk mag.
pub const KINDS: [&str; 8] = ["webshop", "dienstverlening", "marketing", "content", "software", "onderzoek", "persoonlijk", "anders"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
struct Registry {
    active: String,
    items: Vec<Workspace>,
}

fn registry_file(root: &Paths) -> PathBuf {
    root.global_config_dir().join("werkruimtes.json")
}

fn default_workspace() -> Workspace {
    Workspace { id: DEFAULT.into(), name: "Mijn bedrijf".into(), kinds: Vec::new(), created_at: String::new() }
}

fn load(root: &Paths) -> Registry {
    let mut r: Registry = std::fs::read_to_string(registry_file(root)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if !r.items.iter().any(|w| w.id == DEFAULT) {
        r.items.insert(0, default_workspace());
    }
    if !r.items.iter().any(|w| w.id == r.active) {
        r.active = DEFAULT.into();
    }
    r
}

fn save(root: &Paths, r: &Registry) -> Result<(), String> {
    let file = registry_file(root);
    std::fs::create_dir_all(file.parent().ok_or("Ongeldige map")?).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(r).map_err(|e| e.to_string())?).map_err(|e| format!("Workspaces bewaren mislukt: {e}"))?;
    std::fs::rename(&tmp, &file).map_err(|e| format!("Workspaces bewaren mislukt: {e}"))
}

pub fn list(root: &Paths) -> Vec<Workspace> {
    load(root).items
}

/// De gekozen workspace volgens het register (zonder cache; voor tests en de wisselknop).
pub fn read_active(root: &Paths) -> String {
    load(root).active
}

static PROCESS_ACTIVE: OnceLock<String> = OnceLock::new();

/// De workspace van dit proces: één keer gelezen bij het eerste gebruik, daarna vast.
pub fn active_id(root: &Paths) -> String {
    PROCESS_ACTIVE.get_or_init(|| read_active(root)).clone()
}

/// Zelfde, zonder mappen bij de hand (voor de keyring). Valt terug op de standaardworkspace.
pub fn current_id() -> String {
    match Paths::root() {
        Ok(root) => active_id(&root),
        Err(_) => DEFAULT.into(),
    }
}

fn slug(name: &str) -> String {
    let s: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let s: String = s.chars().take(24).collect();
    if s.is_empty() { "werkruimte".into() } else { s }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Een nieuwe, lege workspace. Neemt niets over uit andere workspaces. In de nieuwe database staan
/// de meegeleverde agents alleen als **template** (niet in het team), behalve de CEO: die levert
/// ARIA haar eigen AI-instellingen. Het team stel je daarna zelf samen (`team::add`).
pub fn create(root: &Paths, name: &str, kinds: &[String]) -> Result<Workspace, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 || name.chars().any(char::is_control) {
        return Err("De naam van een workspace is 1 tot 60 tekens".into());
    }
    if let Some(k) = kinds.iter().find(|k| !KINDS.contains(&k.as_str())) {
        return Err(format!("Onbekende soort: {k}"));
    }
    let mut r = load(root);
    if r.items.len() >= MAX_WORKSPACES {
        return Err(format!("Je kunt hooguit {MAX_WORKSPACES} workspaces hebben"));
    }
    let base = slug(name);
    let id = (1..1000)
        .map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") })
        .find(|id| id != DEFAULT && !r.items.iter().any(|w| &w.id == id) && !root.workspace(id).data_dir.exists())
        .ok_or("Kies een andere naam")?;
    let ws = Workspace { id: id.clone(), name: name.into(), kinds: kinds.to_vec(), created_at: now() };
    let paths = root.workspace(&id);
    let conn = crate::db::open(&paths)?;
    conn.execute("UPDATE agents SET status = 'sjabloon' WHERE id <> 'ceo'", []).map_err(crate::db::err)?;
    drop(conn);
    r.items.push(ws.clone());
    save(root, &r)?;
    append_log(&paths, "gebruiker", "Workspace aangemaakt", name)?;
    Ok(ws)
}

pub fn rename(root: &Paths, id: &str, name: &str) -> Result<Workspace, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 || name.chars().any(char::is_control) {
        return Err("De naam van een workspace is 1 tot 60 tekens".into());
    }
    let mut r = load(root);
    let ws = r.items.iter_mut().find(|w| w.id == id).ok_or("Onbekende workspace")?;
    ws.name = name.into();
    let out = ws.clone();
    save(root, &r)?;
    Ok(out)
}

/// Naam en soort van een workspace bijwerken (wizard: "Bedrijf of project").
pub fn update_details(root: &Paths, id: &str, name: &str, kinds: &[String]) -> Result<Workspace, String> {
    if let Some(k) = kinds.iter().find(|k| !KINDS.contains(&k.as_str())) {
        return Err(format!("Onbekende soort: {k}"));
    }
    rename(root, id, name)?;
    let mut r = load(root);
    let ws = r.items.iter_mut().find(|w| w.id == id).ok_or("Onbekende workspace")?;
    ws.kinds = kinds.to_vec();
    let out = ws.clone();
    save(root, &r)?;
    Ok(out)
}

/// De workspace kiezen voor de volgende start van de app. Het lopende proces blijft bij zijn
/// workspace tot de herstart (geen wissel halverwege een taak).
pub fn set_active(root: &Paths, id: &str) -> Result<Workspace, String> {
    if !valid_id(id) {
        return Err("Onbekende workspace".into());
    }
    let mut r = load(root);
    let ws = r.items.iter().find(|w| w.id == id).cloned().ok_or("Onbekende workspace")?;
    r.active = id.into();
    save(root, &r)?;
    append_log(&root.workspace(id), "gebruiker", "Workspace gekozen", &ws.name)?;
    Ok(ws)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn existing_data_is_the_default_workspace_and_stays_in_place() {
        let (_d, root) = root();
        let conn = crate::db::open(&root).unwrap();
        crate::tasks::create(&conn, "ceo", "Bestaande taak", "", false).unwrap();
        drop(conn);
        assert_eq!(read_active(&root), DEFAULT);
        assert_eq!(list(&root)[0].name, "Mijn bedrijf");
        let same = root.workspace(DEFAULT);
        assert_eq!(same.db_file(), root.db_file(), "zelfde map, niets verplaatst");
        assert_eq!(crate::tasks::list(&crate::db::open(&same).unwrap(), 10).unwrap().len(), 1);
    }

    #[test]
    fn workspaces_are_isolated_from_each_other() {
        let (_d, root) = root();
        let a = crate::db::open(&root).unwrap();
        crate::tasks::create(&a, "ceo", "Geheim van A", "", false).unwrap();
        crate::team::add(&a, &root, "marketing", &crate::team::Profile { name: "Mila".into(), ..Default::default() }).unwrap();
        let ws = create(&root, "Studio B", &["content".to_string()]).unwrap();
        let pb = root.workspace(&ws.id);
        assert_ne!(pb.db_file(), root.db_file());
        assert_ne!(pb.config_dir, root.config_dir);
        assert_ne!(pb.log_file(), root.log_file());
        let b = crate::db::open(&pb).unwrap();
        assert!(crate::tasks::list(&b, 10).unwrap().is_empty(), "geen taken van A");
        // B heeft alleen ARIA's CEO in het team; de rest is template. Mila (A) bestaat in B niet.
        let team: Vec<String> = crate::agents::list(&b).unwrap().into_iter().map(|a| a.id).collect();
        assert_eq!(team, vec!["ceo".to_string()]);
        assert!(crate::agents::get(&b, "marketing-2").is_err());
        // Gedeeld: alleen de globale map (weergave, account, register, noodstop).
        assert_eq!(pb.global_config_dir(), root.config_dir);
        assert_eq!(pb.emergency_file(), root.emergency_file(), "één noodstop voor alles");
        // Sleutels: een andere keyring-naamruimte per workspace.
        assert_ne!(crate::secrets::service_for(&ws.id, "openai_api_key"), crate::secrets::service_for(DEFAULT, "openai_api_key"));
        assert_eq!(crate::secrets::service_for(&ws.id, crate::account::REFRESH_TOKEN), crate::secrets::service_for(DEFAULT, crate::account::REFRESH_TOKEN), "het ARNET-account is gedeeld");
    }

    #[test]
    fn choosing_renaming_and_bad_input() {
        let (_d, root) = root();
        let ws = create(&root, "Mijn Webshop!", &["webshop".into(), "marketing".into()]).unwrap();
        assert_eq!(ws.id, "mijn-webshop");
        let again = create(&root, "Mijn webshop", &[]).unwrap();
        assert_eq!(again.id, "mijn-webshop-2", "nooit een bestaande map hergebruiken");
        set_active(&root, &ws.id).unwrap();
        assert_eq!(read_active(&root), ws.id);
        assert_eq!(rename(&root, &ws.id, "Shop").unwrap().name, "Shop");
        assert!(set_active(&root, "../buiten").is_err());
        assert!(set_active(&root, "bestaat-niet").is_err());
        assert!(create(&root, "", &[]).is_err());
        assert!(create(&root, "X", &["raketten".into()]).is_err());
        // Beschadigd register: terug naar de standaardworkspace, niets kwijt.
        std::fs::write(registry_file(&root), "{kapot").unwrap();
        assert_eq!(read_active(&root), DEFAULT);
    }
}
