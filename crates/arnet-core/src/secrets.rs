//! API-sleutels in de systeem-keyring: Secret Service op Linux (in ARNET OS: GNOME Keyring),
//! Credential Manager op Windows, Keychain op macOS (B52).
//!
//! De gebruikersinterface kan sleutels alleen opslaan, verwijderen en zien óf ze bestaan.
//! De waarde zelf gaat nooit terug naar de interface; alleen de Rust-kant leest hem
//! wanneer een verbinding getest of (later) een agent gestart wordt.

use serde::Serialize;

const SERVICE: &str = "arnet-os";

// Alleen tests krijgen een eigen naamruimte. Geen omgevingsvariabele of override
// in de productiebuild; parallelle tests en echte credentials blijven gescheiden.
#[cfg(test)]
std::thread_local! {
    static TEST_SERVICE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Sleutels die bij het ARNET-account horen en dus voor alle workspaces gelden (B87).
const GLOBAL: [&str; 2] = ["supabase_refresh_token", "supabase_anon_key"];

/// Keyring-naamruimte: de standaardworkspace gebruikt de bestaande ("arnet-os"), zodat er niets
/// verhuist; elke andere workspace een eigen ("arnet-os/<id>"). Accountsleutels zijn gedeeld.
pub fn service_for(workspace: &str, name: &str) -> String {
    if workspace == crate::werkruimte::DEFAULT || GLOBAL.contains(&name) {
        SERVICE.into()
    } else {
        format!("{SERVICE}/{workspace}")
    }
}

fn service(name: &str) -> String {
    #[cfg(test)]
    if let Some(service) = TEST_SERVICE.with(|name| name.borrow().clone()) {
        return service;
    }
    service_for(&crate::werkruimte::current_id(), name)
}

/// Toegestane sleutels met hun naam voor het actielogboek.
pub const SECRETS: [(&str, &str); 53] = [
    ("openai_api_key", "OpenAI API-sleutel"),
    ("openai_admin_api_key", "OpenAI organisatiekosten — aparte admin-API-sleutel"),
    ("anthropic_api_key", "Claude (Anthropic) API-sleutel"),
    ("anthropic_admin_api_key", "Claude organisatiekosten — aparte admin-API-sleutel"),
    ("gemini_api_key", "Google Gemini API-sleutel"),
    ("mistral_api_key", "Mistral API-sleutel"),
    ("openrouter_api_key", "OpenRouter API-sleutel"),
    ("groq_api_key", "Groq API-sleutel"),
    ("deepseek_api_key", "DeepSeek API-sleutel"),
    ("xai_api_key", "Grok (xAI) API-sleutel"),
    ("compatibel_api_key", "Sleutel eigen AI-adres (optioneel)"),
    ("supabase_anon_key", "Supabase anon-sleutel"),
    ("shopify_client_secret", "Shopify Client-secret"),
    ("shopify_access_token", "Shopify Admin API-sleutel (oude custom app)"),
    ("callmebot_api_key", "CallMeBot API-sleutel (WhatsApp)"),
    ("smtp_password", "Wachtwoord e-mail"),
    ("meta_access_token", "Meta-toegangssleutel (alleen lezen)"),
    ("obs_password", "OBS WebSocket-wachtwoord"),
    ("youtube_client_secret", "YouTube client-secret (Google Cloud)"),
    ("youtube_refresh_token", "YouTube-toegang (vernieuwingssleutel)"),
    ("google_measure_refresh_token", "Google Analytics en Search Console (alleen lezen)"),
    ("meta_manage_token", "Meta-sleutel om campagnes te pauzeren (ads_management)"),
    ("tiktok_client_secret", "TikTok client secret (TikTok-app)"),
    ("tiktok_refresh_token", "TikTok-toegang (vernieuwingssleutel)"),
    ("pinterest_app_secret", "Pinterest app secret (Pinterest-app)"),
    ("pinterest_refresh_token", "Pinterest-toegang (vernieuwingssleutel)"),
    ("supabase_refresh_token", "ARNET-account (inlogsessie)"),
    ("google_workspace_refresh_token", "Google-toegang voor Gmail, Agenda en Drive"),
    ("microsoft_refresh_token", "Microsoft-toegang voor Outlook, Agenda en OneDrive"),
    ("meta_page_token", "Facebook-paginasleutel (posts plaatsen)"),
    ("notion_token", "Notion-integratiesleutel"),
    ("n8n_base_url", "n8n basisadres"),
    ("n8n_api_key", "n8n persoonlijke API-sleutel"),
    ("webhook_url_1", "Webhook-adres 1"),
    ("webhook_url_2", "Webhook-adres 2"),
    ("webhook_url_3", "Webhook-adres 3"),
    ("webhook_url_4", "Webhook-adres 4"),
    ("webhook_url_5", "Webhook-adres 5"),
    ("connector_token_1", "Connector-token 1"),
    ("connector_token_2", "Connector-token 2"),
    ("connector_token_3", "Connector-token 3"),
    ("connector_token_4", "Connector-token 4"),
    ("connector_token_5", "Connector-token 5"),
    ("serverpakket_geheim", "Server-pakket: hoofdgeheim voor de wachtwoorden (automatisch gemaakt)"),
    ("mcp_access_token", "Toegangssleutel AI-koppeling (online-variant)"),
    ("brave_search_api_key", "Brave Search API-sleutel (zoeken op internet, optioneel)"),
    ("elevenlabs_api_key", "ElevenLabs API-sleutel (stem voor ARIA, optioneel en betaald)"),
    ("github_token", "GitHub-sleutel (fine-grained, alleen jouw repositories; optioneel)"),
    ("bol_client_id", "bol.com Client ID (Retailer API)"),
    ("bol_client_secret", "bol.com Client secret (Retailer API)"),
    ("woo_url", "WooCommerce winkeladres"),
    ("woo_consumer_key", "WooCommerce Consumer key"),
    ("woo_consumer_secret", "WooCommerce Consumer secret"),
];

pub fn label(name: &str) -> Result<&'static str, String> {
    SECRETS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, l)| *l)
        .ok_or_else(|| format!("Onbekende sleutelnaam: {name}"))
}

pub fn validate_value(value: &str) -> Result<&str, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err("De sleutel is leeg".into());
    }
    if value.len() > 4096 || value.chars().any(char::is_whitespace) {
        return Err("Dit lijkt geen geldige sleutel (spaties of te lang)".into());
    }
    Ok(value)
}

#[cfg(target_os = "linux")]
use linux::{default_collection_exists, ensure_default_collection};

/// Windows en macOS hebben altijd een eigen sleutelopslag per gebruiker; daar hoeft niets
/// aangemaakt te worden.
#[cfg(not(target_os = "linux"))]
fn default_collection_exists() -> Result<bool, String> {
    Ok(true)
}

#[cfg(not(target_os = "linux"))]
fn ensure_default_collection() -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "linux")]
mod linux {
    use dbus_secret_service::{EncryptionType, Error as SsError, SecretService};

    /// Bestaat er al een standaard-keyring? Na inloggen met een wachtwoord maakt PAM die
    /// automatisch aan; bij automatisch inloggen (of de live-modus) nog niet.
    pub(super) fn default_collection_exists() -> Result<bool, String> {
        let ss = SecretService::connect(EncryptionType::Dh).map_err(unreachable)?;
        match ss.get_default_collection() {
            Ok(_) => Ok(true),
            Err(SsError::NoResult) => Ok(false),
            Err(e) => Err(unreachable(e)),
        }
    }

    /// Maakt de standaard-keyring aan als die ontbreekt. De keyring vraagt de gebruiker
    /// dan zelf om een wachtwoord; de app ziet dat wachtwoord nooit.
    pub(super) fn ensure_default_collection() -> Result<(), String> {
        let ss = SecretService::connect(EncryptionType::Dh).map_err(unreachable)?;
        match ss.get_default_collection() {
            Ok(_) => Ok(()),
            Err(SsError::NoResult) => match ss.create_collection("ARNET OS", "default") {
                Ok(_) => Ok(()),
                Err(SsError::Prompt) => Err("Het aanmaken van de keyring is geannuleerd".into()),
                Err(e) => Err(format!("Kon geen keyring aanmaken: {e}")),
            },
            Err(e) => Err(unreachable(e)),
        }
    }

    fn unreachable(e: SsError) -> String {
        format!("Keyring niet bereikbaar: {e}")
    }
}

fn entry(name: &str) -> Result<keyring::Entry, String> {
    label(name)?;
    keyring::Entry::new(&service(name), name).map_err(|e| format!("Keyring niet beschikbaar: {e}"))
}

pub fn set(name: &str, value: &str) -> Result<(), String> {
    let value = validate_value(value)?;
    let entry = entry(name)?;
    ensure_default_collection()?;
    entry
        .set_password(value)
        .map_err(|e| format!("Opslaan in de keyring is mislukt: {e}"))
}

pub fn get(name: &str) -> Result<Option<String>, String> {
    let entry = entry(name)?;
    if !default_collection_exists()? {
        return Ok(None);
    }
    match entry.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("Lezen uit de keyring is mislukt: {e}")),
    }
}

pub fn delete(name: &str) -> Result<(), String> {
    let entry = entry(name)?;
    if !default_collection_exists()? {
        return Ok(());
    }
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("Verwijderen uit de keyring is mislukt: {e}")),
    }
}

#[derive(Serialize)]
pub struct SecretStatus {
    pub name: &'static str,
    pub label: &'static str,
    pub stored: bool,
}

/// Per sleutel: is hij opgeslagen? (Zonder de waarde.)
pub fn status() -> Result<Vec<SecretStatus>, String> {
    SECRETS
        .iter()
        .map(|(name, label)| Ok(SecretStatus { name, label, stored: get(name)?.is_some() }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_names_are_allowed() {
        assert!(label("openai_api_key").is_ok());
        assert!(label("deepseek_api_key").is_ok());
        assert!(label("xai_api_key").is_ok());
        assert!(label("wachtwoord").is_err());
        assert!(entry("../etc/passwd").is_err());
    }

    /// Vereist een draaiende Secret Service. Draaien met:
    /// dbus-run-session -- sh -c 'echo test | gnome-keyring-daemon --unlock --components=secrets && cargo test -- --ignored'
    /// Zonder bestaande keyring vraagt de Secret Service eerst om een wachtwoord voor een nieuwe.
    #[test]
    #[ignore]
    fn keyring_round_trip() {
        let test_dir = tempfile::tempdir().unwrap();
        let test_service = format!("arnet-os-acceptance-{}", test_dir.path().file_name().unwrap().to_string_lossy());
        assert_ne!(test_service, SERVICE);
        TEST_SERVICE.with(|name| *name.borrow_mut() = Some(test_service));
        struct ResetService;
        impl Drop for ResetService {
            fn drop(&mut self) {
                if TEST_SERVICE.with(|name| name.borrow().is_some()) {
                    let _ = delete("anthropic_api_key");
                }
                TEST_SERVICE.with(|name| *name.borrow_mut() = None);
            }
        }
        let _reset = ResetService;
        // Deze get/set/delete/status-aanroepen gebruiken uitsluitend de willekeurige
        // testnaamruimte, nooit arnet-os/anthropic_api_key of andere echte waarden.
        delete("anthropic_api_key").unwrap();
        assert_eq!(get("anthropic_api_key").unwrap(), None);
        set("anthropic_api_key", " sk-ant-test-123 ").unwrap();
        assert_eq!(get("anthropic_api_key").unwrap().as_deref(), Some("sk-ant-test-123"));
        let st = status().unwrap();
        assert!(st.iter().any(|s| s.name == "anthropic_api_key" && s.stored));
        assert!(st.iter().any(|s| s.name == "openai_api_key" && !s.stored));
        delete("anthropic_api_key").unwrap();
        assert_eq!(get("anthropic_api_key").unwrap(), None);
    }


    /// Requires a disposable localhost n8n and a temporary unlocked Secret Service.
    #[test]
    #[ignore]
    fn n8n_live_draft_round_trip() {
        let origin = "http://127.0.0.1:5678";
        let key = std::env::var("ARNET_N8N_TEST_KEY").expect("ephemeral n8n API key required");
        let namespace = tempfile::tempdir().unwrap();
        let service = format!("arnet-n8n-test-{}", namespace.path().file_name().unwrap().to_string_lossy());
        TEST_SERVICE.with(|name| *name.borrow_mut() = Some(service));
        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = delete("n8n_api_key");
                let _ = delete("n8n_base_url");
                TEST_SERVICE.with(|name| *name.borrow_mut() = None);
            }
        }
        let _cleanup = Cleanup;
        set("n8n_base_url", origin).unwrap();
        set("n8n_api_key", &serde_json::json!({"origin":origin,"key":key}).to_string()).unwrap();
        let api = crate::n8n::status().unwrap();
        assert!(api.connected);
        let draft = crate::n8n::create_draft("ARNET acceptance", "Offline test", true, "arnet-local-live-0001").unwrap();
        assert!(!draft.active);
        let inspection = crate::n8n::inspect(&draft.id).unwrap();
        assert!(!inspection.active);
        assert_eq!(inspection.node_count, 1);
        assert_eq!(inspection.potentially_effectful_count, 0);
        let list = crate::n8n::workflows(None).unwrap();
        assert!(list.data.iter().any(|workflow| workflow.id == draft.id && !workflow.active));
    }

    #[test]
    fn values_are_trimmed_and_checked() {
        assert_eq!(validate_value("  sk-abc123 \n").unwrap(), "sk-abc123");
        assert!(validate_value("   ").is_err());
        assert!(validate_value("sk abc").is_err());
        assert!(validate_value(&"x".repeat(5000)).is_err());
    }
}

