//! Achtergrondwerking in de app (B91): icoon bij de klok, venster sluiten = verbergen (alleen als
//! "Doorwerken op de achtergrond" aanstaat) en starten bij inloggen (alleen als de gebruiker dat
//! aanzet). Beide standaard uit en altijd met één klik weer uit te zetten.

use arnet_core::achtergrond::{self, Keuzes, Status};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent};
use tauri_plugin_autostart::ManagerExt;

const TRAY: &str = "arnet";
/// Meegegeven door "starten bij inloggen": dan start ARNET zonder venster.
pub const HIDDEN_ARG: &str = "--achtergrond";

/// Bij het opstarten: icoon tonen als doorwerken aanstaat, en sluiten van het hoofdvenster opvangen.
pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let handle = app.handle().clone();
    if crate::paths().map(|p| achtergrond::load(&p).doorwerken).unwrap_or(false) {
        tray(&handle, true)?;
    }
    if let Some(window) = app.get_window("main") {
        let w = window.clone();
        window.on_window_event(move |e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                // Doorwerken aan: verbergen in plaats van afsluiten (het icoon blijft bij de klok).
                if crate::paths().map(|p| achtergrond::load(&p).doorwerken).unwrap_or(false) {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        });
    }
    Ok(())
}

/// Start ARNET zonder venster? Alleen als het via "starten bij inloggen" kwam én doorwerken aanstaat.
pub fn start_hidden() -> bool {
    std::env::args().any(|a| a == HIDDEN_ARG) && crate::paths().map(|p| achtergrond::load(&p).doorwerken).unwrap_or(false)
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn tray(app: &AppHandle, on: bool) -> tauri::Result<()> {
    if !on {
        let _ = app.remove_tray_by_id(TRAY);
        return Ok(());
    }
    if app.tray_by_id(TRAY).is_some() {
        return Ok(());
    }
    let open = MenuItem::with_id(app, "open", "ARNET openen", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "ARNET afsluiten (stopt ook het werk op de achtergrond)", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut b = TrayIconBuilder::with_id(TRAY).tooltip("ARNET werkt op de achtergrond").menu(&menu).on_menu_event(|app, e| match e.id().as_ref() {
        "open" => show_main(app),
        "quit" => app.exit(0),
        _ => {}
    });
    b = b.on_tray_icon_event(|t, e| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            show_main(t.app_handle());
        }
    });
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.build(app)?;
    Ok(())
}

#[tauri::command]
pub fn background_status() -> Result<Status, String> {
    Ok(achtergrond::status(&crate::paths()?, std::process::id()))
}

/// Keuzes opslaan en meteen toepassen: icoon aan/uit, starten bij inloggen aan/uit.
#[tauri::command]
pub fn background_save(app: AppHandle, keuzes: Keuzes) -> Result<Status, String> {
    let p = crate::paths()?;
    let mut k = keuzes;
    // Starten bij inloggen heeft alleen zin als ARNET op de achtergrond doorwerkt.
    if !k.doorwerken {
        k.starten_bij_inloggen = false;
    }
    let auto = app.autolaunch();
    let result = if k.starten_bij_inloggen { auto.enable() } else if auto.is_enabled().unwrap_or(false) { auto.disable() } else { Ok(()) };
    if let Err(e) = result {
        return Err(format!("Starten bij inloggen lukte niet op deze computer: {e}"));
    }
    achtergrond::save(&p, &k)?;
    tray(&app, k.doorwerken).map_err(|e| format!("Het icoon bij de klok lukte niet: {e}"))?;
    Ok(achtergrond::status(&p, std::process::id()))
}
