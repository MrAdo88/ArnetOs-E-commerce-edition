//! ARNET Command Center — Tauri-opdrachten die de interface mag aanroepen.

mod net;
mod secrets;
mod store;

use store::{EmergencyStop, LogEntry, Paths, Settings};

fn paths() -> Result<Paths, String> {
    Paths::for_user()
}

/// Voert blokkerend werk (netwerk, keyring) uit buiten de hoofdthread,
/// zodat het venster blijft reageren.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("Interne fout: {e}"))?
}

#[tauri::command]
fn get_settings() -> Result<Settings, String> {
    store::load_settings(&paths()?)
}

#[tauri::command]
fn save_settings(settings: Settings) -> Result<Vec<String>, String> {
    store::save_settings(&paths()?, &settings)
}

#[tauri::command]
async fn secret_status() -> Result<Vec<secrets::SecretStatus>, String> {
    blocking(secrets::status).await
}

#[tauri::command]
async fn set_secret(name: String, value: String) -> Result<(), String> {
    let label = secrets::label(&name)?;
    blocking(move || secrets::set(&name, &value)).await?;
    store::append_log(&paths()?, "gebruiker", "Sleutel opgeslagen in keyring", label)
}

#[tauri::command]
async fn delete_secret(name: String) -> Result<(), String> {
    let label = secrets::label(&name)?;
    blocking(move || secrets::delete(&name)).await?;
    store::append_log(&paths()?, "gebruiker", "Sleutel verwijderd uit keyring", label)
}

#[tauri::command]
fn get_emergency_stop() -> Result<EmergencyStop, String> {
    store::load_emergency_stop(&paths()?)
}

#[tauri::command]
fn set_emergency_stop(active: bool, reason: String) -> Result<EmergencyStop, String> {
    store::set_emergency_stop(&paths()?, active, &reason)
}

#[tauri::command]
fn read_log(limit: usize) -> Result<Vec<LogEntry>, String> {
    store::read_log(&paths()?, limit.min(1000))
}

#[tauri::command]
async fn check_ollama() -> Result<net::CheckResult, String> {
    let url = store::load_settings(&paths()?)?.ollama_url;
    blocking(move || Ok(net::check_ollama(&url))).await
}

#[tauri::command]
async fn test_supabase() -> Result<net::CheckResult, String> {
    let url = store::load_settings(&paths()?)?.supabase_url;
    blocking(move || {
        let key = secrets::get("supabase_anon_key")?;
        Ok(net::test_supabase(&url, key.as_deref()))
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            secret_status,
            set_secret,
            delete_secret,
            get_emergency_stop,
            set_emergency_stop,
            read_log,
            check_ollama,
            test_supabase,
        ])
        .run(tauri::generate_context!())
        .expect("ARNET Command Center kon niet starten");
}
