//! Command Workspace (B92): dashboardcijfers, "Mijn Taken", "Bestanden" en workspaces.

use arnet_core::{bestanden, dashboard, todo, werkruimte};
use serde::Serialize;

#[tauri::command]
pub fn dashboard_kpis(days: i64) -> Result<dashboard::Kpis, String> {
    dashboard::kpis(&crate::conn()?, days)
}

#[tauri::command]
pub fn todos_list() -> Result<Vec<todo::Todo>, String> {
    todo::list(&crate::conn()?)
}

#[tauri::command]
pub fn todo_add(title: String, due: Option<String>) -> Result<todo::Todo, String> {
    todo::add(&crate::conn()?, &crate::paths()?, &title, due.as_deref())
}

#[tauri::command]
pub fn todo_done(id: i64, done: bool) -> Result<todo::Todo, String> {
    todo::set_done(&crate::conn()?, &crate::paths()?, id, done)
}

#[tauri::command]
pub fn todo_delete(id: i64) -> Result<(), String> {
    todo::delete(&crate::conn()?, &crate::paths()?, id)
}

#[tauri::command]
pub fn files_list() -> bestanden::Overzicht {
    bestanden::list(200)
}

/// Een bestand of de ARNET-map openen; alleen binnen Documenten/ARNET.
#[tauri::command]
pub fn files_open(path: Option<String>) -> Result<(), String> {
    let target = match path {
        Some(p) if bestanden::inside_root(&p) => p,
        Some(_) => return Err("Alleen bestanden in de ARNET-map kunnen hier geopend worden".into()),
        None => {
            let root = bestanden::root();
            std::fs::create_dir_all(&root).map_err(|e| format!("Kan de map niet maken: {e}"))?;
            root.to_string_lossy().to_string()
        }
    };
    crate::openen::open(&target).map_err(|e| format!("Openen lukte niet: {e}"))
}

/// Een rapport of document van ARIA/agents opslaan in Documenten/ARNET/Rapporten.
#[tauri::command]
pub fn files_save_report(title: String, content: String) -> Result<bestanden::Bestand, String> {
    let saved = bestanden::save_report(&title, &content)?;
    let _ = arnet_core::store::append_log(
        &crate::paths()?,
        arnet_core::agentconfig::USER,
        "Rapport opgeslagen",
        &format!("{}/{}", saved.folder, saved.name),
    );
    Ok(saved)
}

#[derive(Serialize)]
pub struct WorkspaceOverview {
    /// De workspace waarmee deze app nu werkt.
    pub current: String,
    /// De keuze voor de volgende start (anders dan `current` = herstart nodig).
    pub chosen: String,
    pub items: Vec<werkruimte::Workspace>,
}

fn overview() -> Result<WorkspaceOverview, String> {
    let root = arnet_core::store::Paths::root()?;
    Ok(WorkspaceOverview { current: werkruimte::current_id(), chosen: werkruimte::read_active(&root), items: werkruimte::list(&root) })
}

#[tauri::command]
pub fn workspaces_overview() -> Result<WorkspaceOverview, String> {
    overview()
}

#[tauri::command]
pub fn workspace_create(name: String, kinds: Vec<String>) -> Result<WorkspaceOverview, String> {
    werkruimte::create(&arnet_core::store::Paths::root()?, &name, &kinds)?;
    overview()
}

/// Kiezen voor de volgende start; wisselen gebeurt pas na een herstart (nooit halverwege een taak).
#[tauri::command]
pub fn workspace_choose(id: String) -> Result<WorkspaceOverview, String> {
    werkruimte::set_active(&arnet_core::store::Paths::root()?, &id)?;
    overview()
}
