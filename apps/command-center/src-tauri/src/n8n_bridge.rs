//! Explicit n8n UI commands. API keys remain in the OS keyring, never returned to JS.
use arnet_core::{n8n, store};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

#[tauri::command]
pub async fn n8n_status() -> Result<n8n::ConnectionStatus, String> {
    crate::blocking(n8n::status).await
}

#[tauri::command]
pub async fn n8n_workflows(cursor: Option<String>) -> Result<n8n::Page<n8n::Workflow>, String> {
    crate::blocking(move || n8n::workflows(cursor.as_deref())).await
}

#[tauri::command]
pub async fn n8n_executions(workflow_id: String) -> Result<n8n::Page<n8n::Execution>, String> {
    crate::blocking(move || n8n::executions(&workflow_id)).await
}

#[tauri::command]
pub async fn n8n_inspect(workflow_id: String) -> Result<n8n::WorkflowInspection, String> {
    crate::blocking(move || n8n::inspect(&workflow_id)).await
}

#[tauri::command]
pub async fn n8n_set_active(app: tauri::AppHandle, workflow_id: String, expected_version: String, active: bool, confirmed: bool) -> Result<(), String> {
    if !confirmed {
        return Err("Bevestig deze actie eerst zelf".into());
    }
    let paths = crate::paths()?;
    crate::blocking(move || {
        if active && store::emergency_active(&paths) {
            return Err("ARNET-noodstop staat aan; activeren is geblokkeerd".into());
        }
        let action = if active { "ACTIVEREN" } else { "DEACTIVEREN" };
        let approved = app.dialog()
            .message(format!("Wil je deze externe n8n-workflow werkelijk {action}?\n\nWorkflow-ID: {workflow_id}\n\nDeze wijziging wordt op jouw n8n-server uitgevoerd."))
            .title("ARNET — n8n-actie bevestigen")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancel)
            .blocking_show();
        if !approved {
            return Err("n8n-actie geannuleerd in de beveiligde systeembevestiging".into());
        }
        n8n::checked_set_active(&workflow_id, &expected_version, active, confirmed)?;
        store::append_log(&paths, "gebruiker", if active { "n8n-workflow geactiveerd" } else { "n8n-workflow gedeactiveerd" }, &workflow_id)
    }).await
}

/// Remote creation is never a side effect of answering a chat prompt.
/// The UI must present the exact name/purpose, ask confirmation, and reuse the same
/// request code for retries. Neither scripts nor arbitrary node JSON are accepted.
#[tauri::command]
pub async fn n8n_create_draft(app: tauri::AppHandle, name: String, purpose: String, confirmed: bool, request_id: String) -> Result<n8n::Workflow, String> {
    if !confirmed {
        return Err("Bevestig eerst het aanmaken van dit n8n-ontwerp".into());
    }
    let paths = crate::paths()?;
    crate::blocking(move || {
        if store::emergency_active(&paths) {
            return Err("ARNET-noodstop staat aan; nieuwe n8n-workflows zijn geblokkeerd".into());
        }
        // Validate locally before opening the confirmation. This is an inert, unpublished graph.
        let _ = n8n::draft_payload(&name, &purpose)?;
        let approved = app.dialog()
            .message(format!("Nieuw INACTIEF n8n-workflowconcept aanmaken?\n\nNaam: {name}\n\nHet concept bevat alleen een handmatige start. Er worden geen klanten benaderd en er wordt niets automatisch uitgevoerd."))
            .title("ARNET — n8n-concept bevestigen")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancel)
            .blocking_show();
        if !approved {
            return Err("Nieuw n8n-concept geannuleerd in de beveiligde systeembevestiging".into());
        }
        let result = n8n::create_draft(&name, &purpose, confirmed, &request_id)?;
        store::append_log(&paths, "gebruiker", "n8n-inactief concept aangemaakt", &result.id)?;
        Ok(result)
    }).await
}
