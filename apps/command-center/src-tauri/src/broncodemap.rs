//! Instellingen: ArnetOS-broncodemap kiezen of erop slepen (B456). Jouw eigen instelling, geen ARIA-actie:
//! daarom hier en niet in aria.rs (de kluisdeur van Brain Core geldt voor ARIA-opdrachten).

use crate::paths;

/// B456: de ArnetOS-broncodemap kiezen met het mapvenster van het systeem (None = geannuleerd).
#[tauri::command]
pub async fn aria_arnet_source_pick(app: tauri::AppHandle) -> Result<Option<arnet_core::arnet_broncode::SourceStatus>, String> {
    use tauri_plugin_dialog::DialogExt;
    crate::blocking_task(move || {
        let Some(dir) = app.dialog().file().set_title("Kies de map met de ArnetOS-broncode").blocking_pick_folder() else {
            return Ok(None);
        };
        let dir = dir.into_path().map_err(|e| format!("Map niet bruikbaar: {e}"))?;
        arnet_core::arnet_broncode::set_root(&paths()?, &dir.to_string_lossy()).map(Some)
    })
    .await
}

/// B456: een gesleepte map instellen als ArnetOS-broncodemap.
#[tauri::command]
pub async fn aria_arnet_source_set(path: String) -> Result<arnet_core::arnet_broncode::SourceStatus, String> {
    crate::blocking_task(move || arnet_core::arnet_broncode::set_root(&paths()?, &path)).await
}
