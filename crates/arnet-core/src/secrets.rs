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
pub const SECRETS: [(&str, &str); 63] = [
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
    ("arnet_broncode_github_token", "GitHub-leessleutel voor de ARNET-broncode (alleen lezen, optioneel: hogere limiet)"),
    ("bol_client_id", "bol.com Client ID (Retailer API)"),
    ("bol_client_secret", "bol.com Client secret (Retailer API)"),
    ("woo_url", "WooCommerce winkeladres"),
    ("woo_consumer_key", "WooCommerce Consumer key"),
    ("woo_consumer_secret", "WooCommerce Consumer secret"),
    ("amazon_client_id", "Amazon (SP-API) Client ID van je ontwikkelaarsapp"),
    ("amazon_client_secret", "Amazon (SP-API) Client secret"),
    ("amazon_refresh_token", "Amazon (SP-API) vernieuwingssleutel"),
    ("amazon_seller_id", "Amazon Verkopers-ID (Merchant Token)"),
    ("amazon_marketplace", "Amazon marktplaats-ID (standaard Nederland)"),
    ("whatsapp_access_token", "WhatsApp Business Cloud API token"),
    ("whatsapp_phone_number_id", "WhatsApp Business telefoonnummer-ID"),
    ("whatsapp_verify_token", "WhatsApp webhook verify-token (Meta Cloud API)"),
    ("whatsapp_app_secret", "WhatsApp app-secret voor webhook HMAC-validatie"),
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

/// B545: wachtwoord of authenticatorsleutel van een opgeslagen login (`inloggegevens`). Alleen namen van de vorm
/// `inlog_<id>_wachtwoord` of `inlog_<id>_code`; de waarde gaat nooit terug naar de interface.
fn inlog_entry(name: &str) -> Result<keyring::Entry, String> {
    let id = name.strip_prefix("inlog_").and_then(|r| r.strip_suffix("_wachtwoord").or_else(|| r.strip_suffix("_code")));
    if !id.is_some_and(|id| !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')) {
        return Err(format!("Onbekende sleutelnaam: {name}"));
    }
    keyring::Entry::new(&service(name), name).map_err(|e| format!("Keyring niet beschikbaar: {e}"))
}

pub fn set_inlog(name: &str, value: &str) -> Result<(), String> {
    if value.is_empty() || value.chars().count() > 1024 || value.chars().any(char::is_control) {
        return Err("Dit kan niet worden opgeslagen (leeg, te lang of met stuurtekens)".into());
    }
    let (entry, value) = (inlog_entry(name)?, value.to_string());
    WATCH.run(WRITE_LIMIT, move || {
        ensure_default_collection()?;
        entry.set_password(&value).map_err(|e| format!("Opslaan in de keyring is mislukt: {e}"))
    })
}

pub fn get_inlog(name: &str) -> Result<Option<String>, String> {
    let entry = inlog_entry(name)?;
    WATCH.run(READ_LIMIT, move || {
        if !default_collection_exists()? {
            return Ok(None);
        }
        match entry.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(read_failed(&e.to_string())),
        }
    })
}

pub fn delete_inlog(name: &str) -> Result<(), String> {
    let entry = inlog_entry(name)?;
    WATCH.run(WRITE_LIMIT, move || {
        if !default_collection_exists()? {
            return Ok(());
        }
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Verwijderen uit de keyring is mislukt: {e}")),
        }
    })
}

/// Hoe lang een aanroep op de sleutelkluis mag wachten. Lezen gebeurt ook in de agentdienst
/// (iedere tik); die mag nooit eindeloos blijven hangen. Opslaan en verwijderen doet de
/// gebruiker zelf en mag langer duren: het systeem kan dan om het kluiswachtwoord vragen.
const READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(20);
const WRITE_LIMIT: std::time::Duration = std::time::Duration::from_secs(90);

const NO_ANSWER: &str = "De sleutelkluis van je computer reageert niet (mogelijk is hij vergrendeld). \
Staat er een wachtwoordvenster open, vul dat dan in; anders log je uit en weer in. \
ARNET probeert het daarna vanzelf opnieuw.";

/// Bewaakt aanroepen op de sleutelkluis met een tijdslimiet.
///
/// Een vergrendelde Secret Service wacht zonder limiet op een ontgrendelvenster. Zonder deze
/// bewaking bleef de agentdienst daar voorgoed op hangen: geen agents, geen automatiseringen,
/// geen goedkeuringen meer tot de app opnieuw werd gestart. De aanroep draait daarom in een
/// eigen draad; antwoordt de kluis niet op tijd, dan krijgt de aanroeper een nette fout en
/// loopt de rest van ARNET door. Zolang zo'n aanroep nog hangt, falen nieuwe aanroepen
/// direct (geen stapel wachtende draden of vensters); zodra de kluis antwoordt, werkt alles weer.
struct Watch {
    hanging: std::sync::atomic::AtomicUsize,
}

#[derive(PartialEq)]
enum Call {
    Running,
    GaveUp,
    Done,
}

impl Watch {
    const fn new() -> Self {
        Self { hanging: std::sync::atomic::AtomicUsize::new(0) }
    }

    fn run<T: Send + 'static>(
        &'static self,
        limit: std::time::Duration,
        work: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        use std::sync::atomic::Ordering::SeqCst;
        use std::sync::{mpsc, Arc, Mutex};

        if self.hanging.load(SeqCst) > 0 {
            return Err(NO_ANSWER.into());
        }
        let state = Arc::new(Mutex::new(Call::Running));
        let worker_state = Arc::clone(&state);
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("arnet-sleutelkluis".into())
            .spawn(move || {
                let result = work();
                let mut state = worker_state.lock().unwrap_or_else(|e| e.into_inner());
                if *state == Call::GaveUp {
                    self.hanging.fetch_sub(1, SeqCst);
                }
                *state = Call::Done;
                drop(state);
                let _ = tx.send(result);
            })
            .map_err(|e| format!("Keyring niet beschikbaar: {e}"))?;
        match rx.recv_timeout(limit) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
                if *state == Call::Running {
                    *state = Call::GaveUp;
                    self.hanging.fetch_add(1, SeqCst);
                    return Err(NO_ANSWER.into());
                }
                drop(state);
                // Net op de grens toch klaar: het antwoord staat al klaar.
                rx.recv().unwrap_or_else(|_| Err(NO_ANSWER.into()))
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err(read_failed("de aanroep is onverwacht gestopt"))
            }
        }
    }
}

static WATCH: Watch = Watch::new();

pub fn set(name: &str, value: &str) -> Result<(), String> {
    let value = validate_value(value)?.to_string();
    let entry = entry(name)?;
    WATCH.run(WRITE_LIMIT, move || {
        ensure_default_collection()?;
        entry
            .set_password(&value)
            .map_err(|e| format!("Opslaan in de keyring is mislukt: {e}"))
    })
}

/// Eén gewone-taalmelding als de sleutelopslag niet te lezen is (klantsimulatie UX-011): eerst wat
/// er aan de hand is en wat je kunt doen, de technische tekst (bijv. "DBus error") erachter.
fn read_failed(detail: &str) -> String {
    format!("De beveiligde sleutelopslag van je computer is niet te lezen. Meld je af en weer aan (of herstart je computer) en probeer het opnieuw. Technische melding: {detail}")
}

pub fn get(name: &str) -> Result<Option<String>, String> {
    let entry = entry(name)?;
    WATCH.run(READ_LIMIT, move || {
        if !default_collection_exists()? {
            return Ok(None);
        }
        match entry.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(read_failed(&e.to_string())),
        }
    })
}

pub fn delete(name: &str) -> Result<(), String> {
    let entry = entry(name)?;
    WATCH.run(WRITE_LIMIT, move || {
        if !default_collection_exists()? {
            return Ok(());
        }
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Verwijderen uit de keyring is mislukt: {e}")),
        }
    })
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
    /// Regressie CORE-001: een sleutelkluis die niet antwoordt mag de aanroeper (de agentdienst)
    /// niet laten hangen. Binnen de limiet komt er een nette fout; zolang de kluis hangt falen
    /// nieuwe aanroepen direct; zodra hij antwoordt, werkt alles weer.
    #[test]
    fn hanging_keyring_never_blocks_the_caller() {
        use std::sync::mpsc;
        use std::time::{Duration, Instant};
        static WATCH: super::Watch = super::Watch::new();

        let (release, wait) = mpsc::channel::<()>();
        let begin = Instant::now();
        let hung: Result<(), String> = WATCH.run(Duration::from_millis(100), move || {
            let _ = wait.recv();
            Ok(())
        });
        assert!(begin.elapsed() < Duration::from_secs(5), "de aanroeper bleef hangen");
        assert!(hung.unwrap_err().contains("reageert niet"));

        // Zolang de kluis hangt: direct een fout, zonder opnieuw te wachten.
        let begin = Instant::now();
        let fast: Result<u8, String> = WATCH.run(Duration::from_secs(30), || Ok(1));
        assert!(fast.is_err());
        assert!(begin.elapsed() < Duration::from_secs(5));

        // De kluis antwoordt alsnog: daarna werkt lezen weer.
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match WATCH.run(Duration::from_secs(5), || Ok(7u8)) {
                Ok(value) => break assert_eq!(value, 7),
                Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
                Err(e) => panic!("geen herstel na antwoord van de kluis: {e}"),
            }
        }
    }

    #[test]
    fn keyring_answer_within_the_limit_is_passed_through() {
        static WATCH: super::Watch = super::Watch::new();
        let ok: Result<Option<String>, String> =
            WATCH.run(std::time::Duration::from_secs(5), || Ok(Some("x".into())));
        assert_eq!(ok.unwrap().as_deref(), Some("x"));
        let err: Result<(), String> =
            WATCH.run(std::time::Duration::from_secs(5), || Err("Lezen uit de keyring is mislukt: test".into()));
        assert_eq!(err.unwrap_err(), "Lezen uit de keyring is mislukt: test");
        // UX-011: gewone taal vooraan, de technische tekst erachter; het woord "sleutelopslag"
        // is waar het scherm Systeem zijn advies op baseert.
        let plain = read_failed("DBus error: timeout");
        assert!(plain.starts_with("De beveiligde sleutelopslag van je computer is niet te lezen"), "{plain}");
        assert!(plain.ends_with("Technische melding: DBus error: timeout"), "{plain}");
    }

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

