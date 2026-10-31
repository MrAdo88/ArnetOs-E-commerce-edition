//! Tauri-commando's voor AI Connect (B72): Ollama-beheer en de kostenmodus. Alleen doorgeven aan
//! de kern (arnet-core/ollama_beheer.rs); downloaden loopt op de achtergrond met voortgang.

use super::{blocking, paths};
use arnet_core::ollama_beheer::{self as ob, Benchmark, Billing, Recommendation, Status};
use arnet_core::studio_engine::{self, Hardware};
use arnet_core::{db, store};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Serialize)]
pub struct PullProgress {
    name: String,
    status: String,
    completed: u64,
    total: u64,
    done: bool,
    error: Option<String>,
}

fn pulls() -> &'static Mutex<BTreeMap<String, PullProgress>> {
    static P: OnceLock<Mutex<BTreeMap<String, PullProgress>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(BTreeMap::new()))
}

#[derive(Serialize)]
pub struct AiConnectOverview {
    billing: Billing,
    ollama: Status,
    hardware: Hardware,
    recommendations: Vec<Recommendation>,
}

#[tauri::command]
pub async fn aiconnect_overview() -> Result<AiConnectOverview, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let billing = ob::billing(&db::open(&p)?, &settings)?;
        let ollama = ob::status(&settings.ollama_url);
        let hardware = studio_engine::detect(&p.data_dir);
        let names: Vec<String> = ollama.models.iter().map(|m| m.name.clone()).collect();
        let recommendations = ob::recommend(&hardware, &names);
        Ok(AiConnectOverview { billing, ollama, hardware, recommendations })
    })
    .await
}

/// Start een download op de achtergrond; de voortgang via `ollama_pull_progress`.
#[tauri::command]
pub fn ollama_pull(name: String) -> Result<(), String> {
    let name = ob::check_name(&name)?;
    let p = paths()?;
    let url = store::load_settings(&p)?.ollama_url;
    {
        let mut map = pulls().lock().map_err(|e| e.to_string())?;
        if map.get(&name).is_some_and(|x| !x.done) {
            return Err(format!("{name} wordt al gedownload"));
        }
        map.insert(name.clone(), PullProgress { name: name.clone(), status: "starten".into(), completed: 0, total: 0, done: false, error: None });
    }
    std::thread::spawn(move || {
        let set = |f: &dyn Fn(&mut PullProgress)| {
            if let Ok(mut map) = pulls().lock() {
                if let Some(x) = map.get_mut(&name) {
                    f(x);
                }
            }
        };
        let r = ob::pull(&p, &url, &name, &mut |s, c, t| {
            set(&|x| {
                x.status = s.to_string();
                if t > 0 {
                    x.completed = c;
                    x.total = t;
                }
            })
        });
        set(&|x| {
            x.done = true;
            x.error = r.as_ref().err().cloned();
        });
    });
    Ok(())
}

#[tauri::command]
pub fn ollama_pull_progress() -> Result<Vec<PullProgress>, String> {
    Ok(pulls().lock().map_err(|e| e.to_string())?.values().cloned().collect())
}

#[tauri::command]
pub async fn ollama_delete(name: String) -> Result<(), String> {
    let p = paths()?;
    let url = store::load_settings(&p)?.ollama_url;
    blocking(move || ob::delete(&p, &url, &name)).await
}

#[tauri::command]
pub async fn ollama_unload(name: String) -> Result<(), String> {
    let url = store::load_settings(&paths()?)?.ollama_url;
    blocking(move || ob::unload(&url, &name)).await
}

#[tauri::command]
pub async fn ollama_benchmark(name: String) -> Result<Benchmark, String> {
    let p = paths()?;
    let url = store::load_settings(&p)?.ollama_url;
    blocking(move || ob::benchmark(&p, &url, &name)).await
}

/// Opent de officiële downloadpagina van Ollama in de browser.
#[tauri::command]
pub fn ollama_open_download() -> Result<(), String> {
    crate::openen::open(ob::DOWNLOAD_URL).map_err(|_| "De browser kon niet geopend worden".to_string())
}
