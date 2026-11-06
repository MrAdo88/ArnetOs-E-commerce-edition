//! Persoonlijke teams fase C–E (B100): account (registreren, herstel, Apple/Google/GitHub),
//! openingswizard en "Mijn team". Alleen doorgeven aan de kern (account.rs, onboarding.rs, team.rs).

use super::{blocking, paths};
use arnet_core::account::{self, AccountStatus, AuthOptions, SignUp};
use arnet_core::agents::Agent;
use arnet_core::onboarding::{self, AutomationIdea, Draft, Finished, Preset, State, Suggestion};
use arnet_core::team::{self, Profile, Template};
use arnet_core::{db, planner, weergave};
use serde::Serialize;

fn project() -> Result<(String, String), String> {
    super::account_project()
}

fn open_browser(url: &str) -> Result<(), String> {
    crate::openen::open(url).map_err(|_| "De browser kon niet geopend worden".to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn account_options() -> Result<AuthOptions, String> {
    blocking(move || {
        let (url, key) = project().unwrap_or_default();
        Ok(account::options(&account::Project { url: &url, anon_key: &key }))
    })
    .await
}

#[tauri::command]
pub async fn account_sign_up(email: String, password: String) -> Result<SignUp, String> {
    let p = paths()?;
    blocking(move || {
        let (url, key) = project()?;
        account::sign_up(&p, &account::Project { url: &url, anon_key: &key }, &account::Keyring, &email, &password)
    })
    .await
}

#[tauri::command]
pub async fn account_resend(email: String) -> Result<(), String> {
    blocking(move || {
        let (url, key) = project()?;
        account::resend_confirmation(&account::Project { url: &url, anon_key: &key }, &email)
    })
    .await
}

#[tauri::command]
pub async fn account_recover(email: String) -> Result<(), String> {
    blocking(move || {
        let (url, key) = project()?;
        account::recover(&account::Project { url: &url, anon_key: &key }, &email)
    })
    .await
}

#[tauri::command]
pub async fn account_reset_password(email: String, code: String, password: String) -> Result<AccountStatus, String> {
    let p = paths()?;
    blocking(move || {
        let (url, key) = project()?;
        account::reset_password(&p, &account::Project { url: &url, anon_key: &key }, &account::Keyring, &email, &code, &password)
    })
    .await
}

#[tauri::command]
pub async fn account_oauth(provider: String) -> Result<AccountStatus, String> {
    let p = paths()?;
    blocking(move || {
        let (url, key) = project()?;
        account::oauth_sign_in(&p, &account::Project { url: &url, anon_key: &key }, &account::Keyring, &provider, &open_browser, arnet_core::youtube::LOGIN_TIMEOUT)
    })
    .await
}

// --- Mijn team ---

#[tauri::command]
pub fn team_templates() -> Result<Vec<Template>, String> {
    team::templates(&crate::conn()?)
}

/// Het hele team inclusief gearchiveerde en templates (voor beheer).
#[tauri::command]
pub fn team_all() -> Result<Vec<Agent>, String> {
    arnet_core::agents::list_all(&crate::conn()?)
}

#[tauri::command]
pub fn team_add(template_id: String, profile: Profile) -> Result<Agent, String> {
    team::add(&crate::conn()?, &paths()?, &template_id, &profile)
}

#[tauri::command]
pub fn team_update(id: String, profile: Profile) -> Result<Agent, String> {
    team::update_profile(&crate::conn()?, &paths()?, &id, &profile)
}

#[tauri::command]
pub fn team_set_status(id: String, status: String, transfer_to: Option<String>) -> Result<Agent, String> {
    team::set_status(&crate::conn()?, &paths()?, &id, &status, transfer_to.as_deref())
}

#[tauri::command]
pub fn team_duplicate(id: String, name: String) -> Result<Agent, String> {
    team::duplicate(&crate::conn()?, &paths()?, &id, &name)
}

#[derive(Serialize)]
pub struct OpenWork {
    tasks: i64,
    work: i64,
    automations: usize,
}

/// Wat er nog loopt bij een agent (taken, werkstromen en actieve automatiseringen).
#[tauri::command]
pub fn team_open_work(id: String) -> Result<OpenWork, String> {
    let conn = crate::conn()?;
    let (tasks, work) = team::open_work(&conn, &id)?;
    let automations = planner::list(&conn)?.into_iter().filter(|a| a.agent_id == id && a.status != "verwijderd").count();
    Ok(OpenWork { tasks, work, automations })
}

// --- Openingswizard ---

#[tauri::command]
pub fn onboarding_load() -> Result<State, String> {
    Ok(onboarding::load(&paths()?))
}

#[tauri::command]
pub fn onboarding_save(draft: Draft) -> Result<State, String> {
    onboarding::save_draft(&paths()?, &draft)
}

#[derive(Serialize)]
pub struct Ideas {
    suggestions: Vec<Suggestion>,
    presets: Vec<Preset>,
}

#[tauri::command]
pub fn onboarding_ideas(kinds: Vec<String>, goals: Vec<String>) -> Ideas {
    Ideas { suggestions: onboarding::suggest(&kinds, &goals), presets: onboarding::presets() }
}

#[tauri::command]
pub fn onboarding_automations(templates: Vec<String>) -> Vec<AutomationIdea> {
    onboarding::automation_suggestions(&templates)
}

#[tauri::command]
pub async fn onboarding_finish(draft: Draft) -> Result<Finished, String> {
    let p = paths()?;
    blocking(move || {
        let tz = {
            let w = weergave::load(&p);
            if w.timezone.is_empty() { planner::local_timezone() } else { w.timezone }
        };
        onboarding::finish(&db::open(&p)?, &p, &draft, &tz, planner::utc_now())
    })
    .await
}
