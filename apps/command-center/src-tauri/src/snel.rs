//! Tauri-commando's voor kant-en-klare taken (B69). Alleen doorgeven aan de kern (arnet-core/snel.rs).

use super::{blocking, paths};
use arnet_core::ai::Endpoints;
use arnet_core::db;
use arnet_core::snel::{self, QuickResult, QuickTask};
use arnet_core::store;
use std::collections::BTreeMap;

#[tauri::command]
pub fn quick_tasks() -> Vec<QuickTask> {
    snel::catalog()
}

#[tauri::command]
pub async fn quick_run(task_id: String, values: BTreeMap<String, String>) -> Result<QuickResult, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || snel::run(&db::open(&p)?, &p, &settings, &Endpoints::default(), &task_id, &values)).await
}

#[tauri::command]
pub async fn quick_benchmark(agent_id: String) -> Result<usize, String> {
    let p = paths()?;
    blocking(move || snel::add_benchmark(&db::open(&p)?, &p, &agent_id)).await
}
