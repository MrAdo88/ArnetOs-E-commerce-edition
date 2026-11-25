//! ARNET-account (B52, batch 4): inloggen bij Supabase met e-mail en wachtwoord, zoals Business OS.
//!
//! - Het wachtwoord gaat alleen naar Supabase en wordt nergens bewaard.
//! - Alleen de vernieuwingssleutel van de sessie staat in de systeem-keyring
//!   (`supabase_refresh_token`); in `account.json` staan alleen e-mailadres en gebruikers-ID.
//! - Organisaties en rollen komen uit de tabel `memberships` van Business OS en worden via de
//!   databaseregels (RLS) gefilterd: je ziet alleen je eigen organisaties.
//! - Alleen lezen in de database; deze module maakt geen rijen aan in Supabase.
//!
//! Teams fase C (B100) voegt de rest van de accountflows toe, op dezelfde Supabase Auth:
//! - **Registreren** met e-mail en wachtwoord; Supabase stuurt een bevestigingsmail (opnieuw sturen kan).
//! - **Wachtwoord vergeten**: Supabase mailt een code; met die code zet je in de app een nieuw wachtwoord.
//!   We zeggen nooit of een adres bestaat (geen lijst met klanten te raden).
//! - **Apple, Google en GitHub** via de systeembrowser met PKCE (S256) en een eigen `state`; de
//!   terugkeer gaat naar een tijdelijk adres op 127.0.0.1. Geen client-secret in de app: die staat
//!   bij Supabase. Alleen aanmelders die in het Supabase-project **aan staan** worden getoond.
//! - Inloggen met Google/GitHub/Apple geeft alleen toegang tot het ARNET-account; het koppelt
//!   nooit Gmail, Drive of GitHub-repositories (dat blijft een aparte koppeling bij Apps).

use crate::store::{append_log, now, Paths};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

/// Naam in de keyring (zie `secrets::SECRETS`).
pub const REFRESH_TOKEN: &str = "supabase_refresh_token";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Account {
    pub user_id: String,
    pub email: String,
    pub signed_in_at: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Organization {
    pub id: String,
    pub name: String,
    /// owner, admin, member of viewer (zoals in Business OS).
    pub role: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct AccountStatus {
    pub signed_in: bool,
    pub account: Option<Account>,
    pub organizations: Vec<Organization>,
    /// Uitleg als iets niet lukte (bijv. geen internet); de inlog blijft dan bewaard.
    pub message: Option<String>,
}

/// Waar de vernieuwingssleutel staat: de keyring in de app, een geheugenlijstje in de tests.
pub trait TokenStore {
    fn get(&self) -> Result<Option<String>, String>;
    fn set(&self, token: &str) -> Result<(), String>;
    fn delete(&self) -> Result<(), String>;
}

pub struct Keyring;

impl TokenStore for Keyring {
    fn get(&self) -> Result<Option<String>, String> {
        crate::secrets::get(REFRESH_TOKEN)
    }
    fn set(&self, token: &str) -> Result<(), String> {
        crate::secrets::set(REFRESH_TOKEN, token)
    }
    fn delete(&self) -> Result<(), String> {
        crate::secrets::delete(REFRESH_TOKEN)
    }
}

/// Supabase-adres en publieke (anon) sleutel van het project.
pub struct Project<'a> {
    pub url: &'a str,
    pub anon_key: &'a str,
}

struct Session {
    access_token: String,
    refresh_token: String,
    user_id: String,
    email: String,
}

fn agent() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(20))
}

fn endpoint(base: &str, path: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), path)
}

fn account_file(paths: &Paths) -> std::path::PathBuf {
    paths.global_config_dir().join("account.json")
}

pub fn load_account(paths: &Paths) -> Option<Account> {
    serde_json::from_str(&std::fs::read_to_string(account_file(paths)).ok()?).ok()
}

fn save_account(paths: &Paths, account: &Account) -> Result<(), String> {
    std::fs::create_dir_all(&paths.config_dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(account).map_err(|e| e.to_string())?;
    std::fs::write(account_file(paths), text).map_err(|e| format!("Account bewaren mislukt: {e}"))
}

/// Aanmelders die de app kent (volgorde op het scherm).
pub const OAUTH_PROVIDERS: [&str; 3] = ["apple", "google", "github"];

/// Wat het Supabase-project aanbiedt: alleen wat echt aan staat, wordt getoond.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct AuthOptions {
    /// Supabase-adres en publieke sleutel zijn ingevuld.
    pub configured: bool,
    pub email: bool,
    /// Nieuwe accounts mogen zich registreren.
    pub signup: bool,
    /// Aangezette aanmelders uit `OAUTH_PROVIDERS`.
    pub providers: Vec<String>,
    /// Waarom iets niet kan (niet ingesteld, niet bereikbaar).
    pub message: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct SignUp {
    /// Supabase wacht op de bevestigingslink in de mail.
    pub needs_confirmation: bool,
    pub status: AccountStatus,
}

fn auth_error(e: ureq::Error, what: &str) -> String {
    match e {
        ureq::Error::Status(429, _) => "Te veel pogingen; probeer het over een paar minuten opnieuw".into(),
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = ["msg", "error_description", "message", "error"].iter().find_map(|k| body[*k].as_str().map(str::to_string)).unwrap_or_default();
            let low = msg.to_lowercase();
            if low.contains("already registered") || low.contains("already exists") {
                "Er bestaat al een account met dit e-mailadres. Log in, of kies 'Wachtwoord vergeten'".into()
            } else if low.contains("password") && (low.contains("weak") || low.contains("at least") || low.contains("short")) {
                "Kies een sterker wachtwoord (minimaal 8 tekens, liever langer)".into()
            } else if low.contains("expired") || (low.contains("invalid") && low.contains("token")) || low.contains("otp") {
                "De code is verlopen of klopt niet. Vraag een nieuwe code aan".into()
            } else if low.contains("signup") && low.contains("disabled") {
                "Registreren staat uit in dit ARNET-account (Supabase). Log in met een bestaand account".into()
            } else if low.contains("provider") && (low.contains("not enabled") || low.contains("unsupported")) {
                "Deze aanmelder staat niet aan in het Supabase-project".into()
            } else {
                format!("{what} mislukt (Supabase-foutcode {code})")
            }
        }
        _ => "Supabase is niet bereikbaar — controleer het adres en je internet".into(),
    }
}

/// Welke aanmeldmethoden het project aanbiedt (`GET /auth/v1/settings`).
pub fn options(project: &Project) -> AuthOptions {
    if project.url.is_empty() || project.anon_key.is_empty() {
        return AuthOptions {
            message: Some("Het ARNET-account is nog niet ingesteld: vul bij Instellingen het Supabase-adres en de publieke sleutel in. Je kunt ARNET gewoon zonder account gebruiken".into()),
            ..AuthOptions::default()
        };
    }
    let res = agent().get(&endpoint(project.url, "auth/v1/settings")).set("apikey", project.anon_key).call();
    let v: Value = match res.map_err(|e| auth_error(e, "Instellingen lezen")).and_then(|r| r.into_json().map_err(|_| "Onverwacht antwoord van Supabase".to_string())) {
        Ok(v) => v,
        Err(e) => return AuthOptions { configured: true, message: Some(e), ..AuthOptions::default() },
    };
    let on = |k: &str| v["external"][k].as_bool().unwrap_or(false);
    AuthOptions {
        configured: true,
        email: on("email"),
        signup: !v["disable_signup"].as_bool().unwrap_or(false),
        providers: OAUTH_PROVIDERS.iter().filter(|p| on(p)).map(|p| p.to_string()).collect(),
        message: None,
    }
}

/// Sessie bewaren: vernieuwingssleutel in de keyring, alleen e-mail en ID op schijf.
fn keep(paths: &Paths, project: &Project, store: &dyn TokenStore, session: &Session, fallback_email: &str, how: &str) -> Result<AccountStatus, String> {
    // Een ander account dan het vorige: eerst alles van het vorige vergeten (geen lekken).
    if load_account(paths).is_some_and(|a| a.user_id != session.user_id) {
        forget(paths, store)?;
    }
    store.set(&session.refresh_token)?;
    let account = Account {
        user_id: session.user_id.clone(),
        email: if session.email.is_empty() { fallback_email.trim().to_string() } else { session.email.clone() },
        signed_in_at: now(),
    };
    save_account(paths, &account)?;
    append_log(paths, "gebruiker", "Ingelogd bij ARNET-account", &format!("{} ({how})", account.email))?;
    let (organizations, message) = match organizations(project, session) {
        Ok(o) => (o, None),
        Err(e) => (Vec::new(), Some(e)),
    };
    Ok(AccountStatus { signed_in: true, account: Some(account), organizations, message })
}

fn session_from(value: &Value) -> Option<Session> {
    let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_string);
    Some(Session {
        access_token: text(&value["access_token"])?,
        refresh_token: text(&value["refresh_token"])?,
        user_id: text(&value["user"]["id"])?,
        email: text(&value["user"]["email"]).unwrap_or_default(),
    })
}

/// Registreren met e-mail en wachtwoord. Staat bevestigen aan (aanbevolen), dan komt er een mail
/// en is de gebruiker nog niet ingelogd.
pub fn sign_up(paths: &Paths, project: &Project, store: &dyn TokenStore, email: &str, password: &str) -> Result<SignUp, String> {
    check_input(email, password)?;
    let value: Value = agent()
        .post(&endpoint(project.url, "auth/v1/signup"))
        .set("apikey", project.anon_key)
        .send_json(json!({ "email": email.trim(), "password": password }))
        .map_err(|e| auth_error(e, "Registreren"))?
        .into_json()
        .map_err(|_| "Onverwacht antwoord van Supabase".to_string())?;
    append_log(paths, "gebruiker", "ARNET-account geregistreerd", email.trim())?;
    match session_from(&value) {
        Some(session) => Ok(SignUp { needs_confirmation: false, status: keep(paths, project, store, &session, email, "e-mail")? }),
        None => Ok(SignUp { needs_confirmation: true, status: AccountStatus::default() }),
    }
}

fn check_email(email: &str) -> Result<(), String> {
    check_input(email, "12345678")
}

/// De bevestigingsmail opnieuw sturen.
pub fn resend_confirmation(project: &Project, email: &str) -> Result<(), String> {
    check_email(email)?;
    agent()
        .post(&endpoint(project.url, "auth/v1/resend"))
        .set("apikey", project.anon_key)
        .send_json(json!({ "type": "signup", "email": email.trim() }))
        .map_err(|e| auth_error(e, "Opnieuw sturen"))?;
    Ok(())
}

/// Wachtwoord vergeten: Supabase mailt een code (als het adres bestaat; dat zeggen we niet).
pub fn recover(project: &Project, email: &str) -> Result<(), String> {
    check_email(email)?;
    agent()
        .post(&endpoint(project.url, "auth/v1/recover"))
        .set("apikey", project.anon_key)
        .send_json(json!({ "email": email.trim() }))
        .map_err(|e| auth_error(e, "Herstel aanvragen"))?;
    Ok(())
}

/// Met de code uit de herstelmail een nieuw wachtwoord zetten; daarna ben je ingelogd.
pub fn reset_password(paths: &Paths, project: &Project, store: &dyn TokenStore, email: &str, code: &str, new_password: &str) -> Result<AccountStatus, String> {
    check_input(email, new_password)?;
    let code = code.trim();
    if code.len() < 6 || code.len() > 10 || !code.chars().all(|c| c.is_ascii_digit()) {
        return Err("Vul de code uit de mail in (alleen cijfers)".into());
    }
    let value: Value = agent()
        .post(&endpoint(project.url, "auth/v1/verify"))
        .set("apikey", project.anon_key)
        .send_json(json!({ "type": "recovery", "email": email.trim(), "token": code }))
        .map_err(|e| auth_error(e, "Code controleren"))?
        .into_json()
        .map_err(|_| "Onverwacht antwoord van Supabase".to_string())?;
    let session = session_from(&value).ok_or("Onverwacht antwoord van Supabase (geen sessie)")?;
    agent()
        .put(&endpoint(project.url, "auth/v1/user"))
        .set("apikey", project.anon_key)
        .set("Authorization", &format!("Bearer {}", session.access_token))
        .send_json(json!({ "password": new_password }))
        .map_err(|e| auth_error(e, "Nieuw wachtwoord opslaan"))?;
    append_log(paths, "gebruiker", "Wachtwoord van ARNET-account hersteld", email.trim())?;
    keep(paths, project, store, &session, email, "wachtwoord hersteld")
}

/// Het inlogadres bij Supabase voor Apple, Google of GitHub (PKCE S256).
pub fn oauth_url(project: &Project, provider: &str, redirect: &str, challenge: &str) -> String {
    let enc = crate::utm::encode;
    endpoint(
        project.url,
        &format!("auth/v1/authorize?provider={}&redirect_to={}&code_challenge={}&code_challenge_method=s256", enc(provider), enc(redirect), enc(challenge)),
    )
}

fn provider_name(provider: &str) -> &'static str {
    match provider {
        "apple" => "Apple",
        "google" => "Google",
        _ => "GitHub",
    }
}

/// Inloggen met Apple, Google of GitHub: de systeembrowser opent, de gebruiker logt daar in en
/// Supabase stuurt een eenmalige code terug naar 127.0.0.1. Annuleren of te laat geeft een
/// begrijpelijke fout; er wordt dan niets bewaard.
pub fn oauth_sign_in(
    paths: &Paths,
    project: &Project,
    store: &dyn TokenStore,
    provider: &str,
    open_browser: &dyn Fn(&str) -> Result<(), String>,
    timeout: Duration,
) -> Result<AccountStatus, String> {
    if !OAUTH_PROVIDERS.contains(&provider) {
        return Err("Onbekende aanmelder".into());
    }
    let opts = options(project);
    if let Some(m) = opts.message.filter(|_| !opts.configured || opts.providers.is_empty()) {
        return Err(m);
    }
    let name = provider_name(provider);
    if !opts.providers.iter().any(|p| p == provider) {
        return Err(format!("Inloggen met {name} staat nog niet aan in het ARNET-account (Supabase). Gebruik een andere manier"));
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let state = crate::youtube::random_token(32);
    let redirect = format!("http://127.0.0.1:{}/?state={state}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let (verifier, challenge) = crate::youtube::pkce();
    open_browser(&oauth_url(project, provider, &redirect, &challenge))?;
    let code = crate::youtube::wait_for_code_from(&listener, &state, timeout, name, "Je ARNET-account").map_err(|e| {
        if e.contains("geweigerd") {
            format!("Inloggen met {name} is geannuleerd. Er is niets veranderd")
        } else if e.contains("Geen antwoord") {
            format!("Inloggen met {name} duurde te lang en is gestopt. Probeer het opnieuw")
        } else {
            e
        }
    })?;
    let session = token(project, "pkce", json!({ "auth_code": code, "code_verifier": verifier }))?;
    keep(paths, project, store, &session, "", name)
}

/// Inloggen of de sessie vernieuwen bij Supabase Auth.
fn token(project: &Project, grant: &str, body: Value) -> Result<Session, String> {
    let res = agent()
        .post(&endpoint(project.url, &format!("auth/v1/token?grant_type={grant}")))
        .set("apikey", project.anon_key)
        .send_json(body);
    let value: Value = match res {
        Ok(r) => r.into_json().map_err(|_| "Onverwacht antwoord van Supabase".to_string())?,
        Err(ureq::Error::Status(400, _)) | Err(ureq::Error::Status(401, _)) if grant == "password" => {
            return Err("E-mailadres of wachtwoord klopt niet (of het account is nog niet bevestigd)".into())
        }
        Err(ureq::Error::Status(400, _)) | Err(ureq::Error::Status(401, _)) if grant == "pkce" => {
            return Err("De inlog is verlopen of al gebruikt; probeer het opnieuw".into())
        }
        Err(ureq::Error::Status(400, _)) | Err(ureq::Error::Status(401, _)) => {
            return Err("Je inlogsessie is verlopen; log opnieuw in".into())
        }
        Err(ureq::Error::Status(429, _)) => return Err("Te veel pogingen; probeer het over een paar minuten opnieuw".into()),
        Err(ureq::Error::Status(code, _)) => return Err(format!("Supabase gaf foutcode {code}")),
        Err(_) => return Err("Supabase is niet bereikbaar — controleer het adres en je internet".into()),
    };
    session_from(&value).ok_or_else(|| "Onverwacht antwoord van Supabase (geen sessie)".to_string())
}

/// Organisaties en rollen van deze gebruiker (RLS laat alleen de eigen rijen zien).
fn organizations(project: &Project, session: &Session) -> Result<Vec<Organization>, String> {
    let url = endpoint(
        project.url,
        &format!("rest/v1/memberships?select=organization_id,role,organizations(name)&user_id=eq.{}", session.user_id),
    );
    let res = agent()
        .get(&url)
        .set("apikey", project.anon_key)
        .set("Authorization", &format!("Bearer {}", session.access_token))
        .call();
    let rows: Vec<Value> = match res {
        Ok(r) => r.into_json().map_err(|_| "Onverwacht antwoord van Supabase".to_string())?,
        Err(ureq::Error::Status(code, _)) => return Err(format!("Organisaties lezen mislukt (foutcode {code})")),
        Err(_) => return Err("Supabase is niet bereikbaar — controleer je internet".into()),
    };
    Ok(rows
        .iter()
        .filter_map(|r| {
            Some(Organization {
                id: r["organization_id"].as_str()?.to_string(),
                name: r["organizations"]["name"].as_str().unwrap_or("(naam onbekend)").to_string(),
                role: r["role"].as_str()?.to_string(),
            })
        })
        .collect())
}

fn check_input(email: &str, password: &str) -> Result<(), String> {
    let email = email.trim();
    if email.len() > 254 || !email.contains('@') || email.contains(char::is_whitespace) {
        return Err("Vul een geldig e-mailadres in".into());
    }
    if password.len() < 8 || password.len() > 128 {
        return Err("Het wachtwoord heeft 8 tot 128 tekens".into());
    }
    Ok(())
}

/// Inloggen met e-mail en wachtwoord. Bewaart alleen de vernieuwingssleutel (keyring) en het
/// e-mailadres; het wachtwoord nooit.
pub fn sign_in(paths: &Paths, project: &Project, store: &dyn TokenStore, email: &str, password: &str) -> Result<AccountStatus, String> {
    check_input(email, password)?;
    let session = token(project, "password", json!({ "email": email.trim(), "password": password }))?;
    keep(paths, project, store, &session, email, "e-mail")
}

/// Huidige stand: vernieuwt de sessie en leest de organisaties. Zonder internet blijft de inlog
/// bewaard (met uitleg); bij een verlopen of ingetrokken sessie wordt de gebruiker uitgelogd.
pub fn status(paths: &Paths, project: &Project, store: &dyn TokenStore) -> Result<AccountStatus, String> {
    let (Some(account), Some(refresh)) = (load_account(paths), store.get()?) else {
        return Ok(AccountStatus::default());
    };
    match token(project, "refresh_token", json!({ "refresh_token": refresh })) {
        Ok(session) => {
            // Supabase geeft bij elke vernieuwing een nieuwe sleutel; de oude werkt daarna niet meer.
            store.set(&session.refresh_token)?;
            let (organizations, message) = match organizations(project, &session) {
                Ok(o) => (o, None),
                Err(e) => (Vec::new(), Some(e)),
            };
            Ok(AccountStatus { signed_in: true, account: Some(account), organizations, message })
        }
        Err(e) if e.contains("verlopen") => {
            forget(paths, store)?;
            append_log(paths, "gebruiker", "Uitgelogd: sessie verlopen", &account.email)?;
            Ok(AccountStatus { message: Some(e), ..AccountStatus::default() })
        }
        Err(e) => Ok(AccountStatus { signed_in: true, account: Some(account), organizations: Vec::new(), message: Some(e) }),
    }
}

/// Een verse toegangssleutel voor een verzoek namens de ingelogde gebruiker (bijv. de leerbank): geeft
/// (toegangssleutel, gebruikers-ID). De toegangssleutel wordt nergens bewaard; de nieuwe vernieuwingssleutel
/// gaat net als bij `status` terug in de keyring.
pub fn toegang(paths: &Paths, project: &Project, store: &dyn TokenStore) -> Result<(String, String), String> {
    let (Some(_), Some(refresh)) = (load_account(paths), store.get()?) else {
        return Err("Log eerst in bij je ARNET-account (Instellingen → Account)".into());
    };
    let session = token(project, "refresh_token", json!({ "refresh_token": refresh }))?;
    store.set(&session.refresh_token)?;
    Ok((session.access_token, session.user_id))
}

fn forget(paths: &Paths, store: &dyn TokenStore) -> Result<(), String> {
    store.delete()?;
    match std::fs::remove_file(account_file(paths)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Account verwijderen mislukt: {e}")),
    }
}

/// Uitloggen: de sessie bij Supabase intrekken (als dat lukt) en lokaal alles vergeten.
pub fn sign_out(paths: &Paths, project: &Project, store: &dyn TokenStore) -> Result<(), String> {
    let account = load_account(paths);
    if let (Some(refresh), true) = (store.get()?, !project.url.is_empty()) {
        // Eerst een geldige toegangssleutel halen; daarmee de sessie intrekken. Mislukt dit
        // (geen internet), dan wordt lokaal toch uitgelogd.
        if let Ok(session) = token(project, "refresh_token", json!({ "refresh_token": refresh })) {
            let _ = agent()
                .post(&endpoint(project.url, "auth/v1/logout"))
                .set("apikey", project.anon_key)
                .set("Authorization", &format!("Bearer {}", session.access_token))
                .call();
        }
    }
    forget(paths, store)?;
    append_log(paths, "gebruiker", "Uitgelogd bij ARNET-account", &account.map(|a| a.email).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::read_log;
    use crate::youtube::tests::server;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Memory(RefCell<Option<String>>);
    impl TokenStore for Memory {
        fn get(&self) -> Result<Option<String>, String> {
            Ok(self.0.borrow().clone())
        }
        fn set(&self, token: &str) -> Result<(), String> {
            *self.0.borrow_mut() = Some(token.to_string());
            Ok(())
        }
        fn delete(&self) -> Result<(), String> {
            *self.0.borrow_mut() = None;
            Ok(())
        }
    }

    fn setup() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    fn session(refresh: &str) -> String {
        json!({ "access_token": "toegang-1", "refresh_token": refresh, "user": { "id": "u-1", "email": "eigenaar@winkel.nl" } }).to_string()
    }

    fn orgs() -> String {
        json!([{ "organization_id": "o-1", "role": "owner", "organizations": { "name": "Mijn Winkel" } }]).to_string()
    }

    #[test]
    fn inloggen_bewaart_alleen_sessie_en_leest_organisaties() {
        let (_d, p) = setup();
        let (url, seen) = server(vec![("200 OK", vec![], session("vernieuw-1")), ("200 OK", vec![], orgs())]);
        let store = Memory::default();
        let project = Project { url: &url, anon_key: "anon" };
        let s = sign_in(&p, &project, &store, " eigenaar@winkel.nl ", "geheim-wachtwoord").unwrap();
        assert!(s.signed_in && s.message.is_none());
        assert_eq!(s.organizations, vec![Organization { id: "o-1".into(), name: "Mijn Winkel".into(), role: "owner".into() }]);
        assert_eq!(store.get().unwrap().as_deref(), Some("vernieuw-1"));

        let seen = seen.lock().unwrap();
        assert_eq!((seen[0].0.as_str(), seen[0].1.as_str()), ("POST", "/auth/v1/token?grant_type=password"));
        assert!(seen[0].2.to_lowercase().contains("apikey: anon") && seen[0].2.contains("\"email\":\"eigenaar@winkel.nl\""));
        assert!(seen[1].1.starts_with("/rest/v1/memberships?") && seen[1].1.contains("user_id=eq.u-1"));
        assert!(seen[1].2.contains("Bearer toegang-1"));

        // Het wachtwoord staat nergens op schijf of in het logboek.
        let file = std::fs::read_to_string(p.config_dir.join("account.json")).unwrap();
        assert!(file.contains("eigenaar@winkel.nl") && !file.contains("geheim") && !file.contains("vernieuw"));
        let log = read_log(&p, 10).unwrap();
        assert!(log.iter().any(|l| l.action == "Ingelogd bij ARNET-account"));
        assert!(log.iter().all(|l| !l.detail.contains("geheim")));
    }

    #[test]
    fn fout_wachtwoord_en_ongeldige_invoer() {
        let (_d, p) = setup();
        let store = Memory::default();
        let project = Project { url: "http://127.0.0.1:9", anon_key: "anon" };
        assert!(sign_in(&p, &project, &store, "geen-adres", "lang-genoeg").unwrap_err().contains("e-mailadres"));
        assert!(sign_in(&p, &project, &store, "a@b.nl", "kort").unwrap_err().contains("8 tot 128"));
        assert!(sign_in(&p, &project, &store, "a@b.nl", "lang-genoeg").unwrap_err().contains("niet bereikbaar"));

        let (url, _) = server(vec![("400 Bad Request", vec![], r#"{"error":"invalid_grant"}"#.into())]);
        let project = Project { url: &url, anon_key: "anon" };
        assert!(sign_in(&p, &project, &store, "a@b.nl", "fout-wachtwoord").unwrap_err().contains("klopt niet"));
        assert!(store.get().unwrap().is_none() && load_account(&p).is_none(), "niets bewaard na een mislukte poging");
    }

    #[test]
    fn status_vernieuwt_sessie_en_blijft_ingelogd_zonder_internet() {
        let (_d, p) = setup();
        let store = Memory::default();
        // Niet ingelogd: niets te doen, geen netwerk.
        let none = Project { url: "http://127.0.0.1:9", anon_key: "anon" };
        assert_eq!(status(&p, &none, &store).unwrap(), AccountStatus::default());

        let (url, _) = server(vec![("200 OK", vec![], session("vernieuw-1")), ("200 OK", vec![], orgs())]);
        sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", "geheim-wachtwoord").unwrap();

        // Vernieuwen geeft een nieuwe sleutel; die wordt bewaard.
        let (url, seen) = server(vec![("200 OK", vec![], session("vernieuw-2")), ("200 OK", vec![], orgs())]);
        let s = status(&p, &Project { url: &url, anon_key: "anon" }, &store).unwrap();
        assert!(s.signed_in && s.organizations.len() == 1);
        assert_eq!(store.get().unwrap().as_deref(), Some("vernieuw-2"));
        let first = &seen.lock().unwrap()[0];
        assert!(first.1.ends_with("grant_type=refresh_token") && first.2.contains("vernieuw-1"));

        // Geen internet: ingelogd blijven, met uitleg.
        let s = status(&p, &none, &store).unwrap();
        assert!(s.signed_in && s.organizations.is_empty() && s.message.unwrap().contains("niet bereikbaar"));
        assert_eq!(store.get().unwrap().as_deref(), Some("vernieuw-2"));
    }

    #[test]
    fn opties_tonen_alleen_aangezette_aanmelders_b100() {
        let none = options(&Project { url: "", anon_key: "" });
        assert!(!none.configured && none.providers.is_empty() && none.message.unwrap().contains("zonder account"));
        let (url, seen) = server(vec![(
            "200 OK",
            vec![],
            json!({ "external": { "email": true, "google": true, "github": false, "apple": false, "azure": true }, "disable_signup": false }).to_string(),
        )]);
        let o = options(&Project { url: &url, anon_key: "anon" });
        assert_eq!(o, AuthOptions { configured: true, email: true, signup: true, providers: vec!["google".into()], message: None });
        assert_eq!(seen.lock().unwrap()[0].1, "/auth/v1/settings");
        let down = options(&Project { url: "http://127.0.0.1:9", anon_key: "anon" });
        assert!(down.configured && down.providers.is_empty() && down.message.unwrap().contains("niet bereikbaar"));
    }

    #[test]
    fn registreren_met_bevestiging_en_bestaand_adres_b100() {
        let (_d, p) = setup();
        let store = Memory::default();
        // Bevestigen staat aan: geen sessie, wel "kijk in je mail".
        let (url, seen) = server(vec![("200 OK", vec![], json!({ "id": "u-9", "email": "nieuw@winkel.nl", "confirmation_sent_at": "2026-11-06T10:00:00Z" }).to_string())]);
        let r = sign_up(&p, &Project { url: &url, anon_key: "anon" }, &store, "nieuw@winkel.nl", "lang-wachtwoord").unwrap();
        assert!(r.needs_confirmation && !r.status.signed_in && store.get().unwrap().is_none());
        assert_eq!(seen.lock().unwrap()[0].1, "/auth/v1/signup");
        // Zonder bevestiging (project instelling): direct ingelogd.
        let (url, _) = server(vec![("200 OK", vec![], session("vernieuw-9")), ("200 OK", vec![], "[]".into())]);
        let r = sign_up(&p, &Project { url: &url, anon_key: "anon" }, &store, "nieuw@winkel.nl", "lang-wachtwoord").unwrap();
        assert!(!r.needs_confirmation && r.status.signed_in);
        // Bestaand adres en zwak wachtwoord: begrijpelijke uitleg.
        let (url, _) = server(vec![
            ("422 Unprocessable Entity", vec![], json!({ "msg": "User already registered" }).to_string()),
            ("422 Unprocessable Entity", vec![], json!({ "msg": "Password should be at least 12 characters" }).to_string()),
        ]);
        let pr = Project { url: &url, anon_key: "anon" };
        assert!(sign_up(&p, &pr, &store, "a@b.nl", "lang-genoeg").unwrap_err().contains("bestaat al"));
        assert!(sign_up(&p, &pr, &store, "a@b.nl", "lang-genoeg").unwrap_err().contains("sterker"));
        let (url, seen) = server(vec![("200 OK", vec![], "{}".into())]);
        resend_confirmation(&Project { url: &url, anon_key: "anon" }, "nieuw@winkel.nl").unwrap();
        assert!(seen.lock().unwrap()[0].2.contains("\"type\":\"signup\""));
    }

    #[test]
    fn wachtwoord_herstellen_met_code_b100() {
        let (_d, p) = setup();
        let store = Memory::default();
        let (url, seen) = server(vec![("200 OK", vec![], "{}".into())]);
        recover(&Project { url: &url, anon_key: "anon" }, "eigenaar@winkel.nl").unwrap();
        assert_eq!(seen.lock().unwrap()[0].1, "/auth/v1/recover");
        assert!(reset_password(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", "12ab", "nieuw-wachtwoord").unwrap_err().contains("code"));
        let (url, seen) = server(vec![("200 OK", vec![], session("vernieuw-5")), ("200 OK", vec![], "{}".into()), ("200 OK", vec![], orgs())]);
        let s = reset_password(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", " 123456 ", "nieuw-wachtwoord").unwrap();
        assert!(s.signed_in && store.get().unwrap().as_deref() == Some("vernieuw-5"));
        let seen = seen.lock().unwrap();
        assert_eq!((seen[0].1.as_str(), seen[1].0.as_str(), seen[1].1.as_str()), ("/auth/v1/verify", "PUT", "/auth/v1/user"));
        assert!(seen[0].2.contains("\"type\":\"recovery\"") && seen[1].2.contains("Bearer toegang-1"));
        assert!(read_log(&p, 10).unwrap().iter().all(|l| !l.detail.contains("nieuw-wachtwoord")));
        let (url, _) = server(vec![("403 Forbidden", vec![], json!({ "msg": "Token has expired or is invalid" }).to_string())]);
        assert!(reset_password(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", "123456", "nieuw-wachtwoord").unwrap_err().contains("verlopen"));
    }

    fn settings_with(providers: &[&str]) -> String {
        let mut ext = serde_json::Map::new();
        ext.insert("email".into(), json!(true));
        for p in providers {
            ext.insert(p.to_string(), json!(true));
        }
        json!({ "external": ext, "disable_signup": false }).to_string()
    }

    /// Doet wat de systeembrowser na het inloggen doet: terug naar het tijdelijke adres.
    fn browser_returns(query: impl Fn(&str) -> String + Send + Sync + 'static) -> impl Fn(&str) -> Result<(), String> {
        let query = std::sync::Arc::new(query);
        move |url: &str| {
            assert!(url.contains("code_challenge_method=s256") && url.contains("provider="));
            let u = url.to_string();
            let q = query.clone();
            std::thread::spawn(move || {
                let enc = u.split("redirect_to=").nth(1).unwrap().split('&').next().unwrap().to_string();
                let redirect = crate::youtube::percent_decode(&enc);
                let state = redirect.split("state=").nth(1).unwrap().to_string();
                let addr = redirect.trim_start_matches("http://").split('/').next().unwrap().to_string();
                let mut s = std::net::TcpStream::connect(addr).unwrap();
                use std::io::Write;
                write!(s, "GET /?{} HTTP/1.1\r\nHost: x\r\n\r\n", q(&state)).unwrap();
                let mut out = String::new();
                use std::io::Read;
                let _ = s.read_to_string(&mut out);
            });
            Ok(())
        }
    }

    #[test]
    fn inloggen_met_google_via_pkce_b100() {
        let (_d, p) = setup();
        let store = Memory::default();
        let (url, seen) = server(vec![("200 OK", vec![], settings_with(&["google"])), ("200 OK", vec![], session("vernieuw-g")), ("200 OK", vec![], orgs())]);
        let pr = Project { url: &url, anon_key: "anon" };
        let open = browser_returns(|state| format!("state={state}&code=eenmalig-123"));
        let s = oauth_sign_in(&p, &pr, &store, "google", &open, Duration::from_secs(10)).unwrap();
        assert!(s.signed_in && store.get().unwrap().as_deref() == Some("vernieuw-g"));
        let seen = seen.lock().unwrap();
        assert_eq!(seen[1].1, "/auth/v1/token?grant_type=pkce");
        assert!(seen[1].2.contains("\"auth_code\":\"eenmalig-123\"") && seen[1].2.contains("code_verifier"));
        assert!(read_log(&p, 10).unwrap().iter().any(|l| l.action == "Ingelogd bij ARNET-account" && l.detail.contains("Google")));
    }

    #[test]
    fn annuleren_valse_terugkeer_en_uitgezette_aanmelder_b100() {
        let (_d, p) = setup();
        let store = Memory::default();
        // GitHub staat niet aan: geen browser, eerlijke melding.
        let (url, _) = server(vec![("200 OK", vec![], settings_with(&["google"]))]);
        let never = |_: &str| -> Result<(), String> { panic!("browser mag niet open") };
        let e = oauth_sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "github", &never, Duration::from_secs(5)).unwrap_err();
        assert!(e.contains("staat nog niet aan"), "{e}");
        // Geannuleerd bij Google.
        let (url, _) = server(vec![("200 OK", vec![], settings_with(&["google"]))]);
        let open = browser_returns(|state| format!("state={state}&error=access_denied"));
        let e = oauth_sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "google", &open, Duration::from_secs(10)).unwrap_err();
        assert!(e.contains("geannuleerd"), "{e}");
        // Een terugkeer met een andere state (mogelijke aanval) wordt geweigerd.
        let (url, _) = server(vec![("200 OK", vec![], settings_with(&["apple"]))]);
        let open = browser_returns(|_| "state=vals&code=x".into());
        let e = oauth_sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "apple", &open, Duration::from_secs(10)).unwrap_err();
        assert!(e.contains("klopte niet"), "{e}");
        // Te laat.
        let (url, _) = server(vec![("200 OK", vec![], settings_with(&["google"]))]);
        let silent = |_: &str| -> Result<(), String> { Ok(()) };
        let e = oauth_sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "google", &silent, Duration::from_millis(300)).unwrap_err();
        assert!(e.contains("te lang"), "{e}");
        assert!(store.get().unwrap().is_none() && load_account(&p).is_none(), "niets bewaard");
    }

    #[test]
    fn ander_account_lekt_niets_van_het_vorige_b100() {
        let (_d, p) = setup();
        let store = Memory::default();
        let (url, _) = server(vec![("200 OK", vec![], session("vernieuw-1")), ("200 OK", vec![], orgs())]);
        sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", "geheim-wachtwoord").unwrap();
        sign_out(&p, &Project { url: "http://127.0.0.1:9", anon_key: "anon" }, &store).unwrap();
        let other = json!({ "access_token": "t2", "refresh_token": "vernieuw-b", "user": { "id": "u-2", "email": "ander@bedrijf.nl" } }).to_string();
        let (url, seen) = server(vec![("200 OK", vec![], other), ("200 OK", vec![], "[]".into())]);
        let s = sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "ander@bedrijf.nl", "ander-wachtwoord").unwrap();
        assert_eq!(s.account.unwrap().email, "ander@bedrijf.nl");
        assert!(s.organizations.is_empty(), "geen organisaties van het vorige account");
        assert!(seen.lock().unwrap()[1].1.contains("user_id=eq.u-2"));
        assert_eq!(store.get().unwrap().as_deref(), Some("vernieuw-b"));
    }

    /// Echte test tegen een Supabase-project (niet in CI). Draaien met:
    /// `ARNET_TEST_SUPABASE_URL=… ARNET_TEST_SUPABASE_ANON=… ARNET_TEST_EMAIL=… ARNET_TEST_PASSWORD=…
    ///  cargo test echt_supabase -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn echt_supabase_inloggen_vernieuwen_uitloggen() {
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} ontbreekt"));
        let (url, anon) = (env("ARNET_TEST_SUPABASE_URL"), env("ARNET_TEST_SUPABASE_ANON"));
        let project = Project { url: &url, anon_key: &anon };
        let (_d, p) = setup();
        let store = Memory::default();
        let e = sign_in(&p, &project, &store, &env("ARNET_TEST_EMAIL"), "zeker-niet-het-wachtwoord").unwrap_err();
        assert!(e.contains("klopt niet"), "{e}");
        let s = sign_in(&p, &project, &store, &env("ARNET_TEST_EMAIL"), &env("ARNET_TEST_PASSWORD")).unwrap();
        println!("ingelogd: {:?}, organisaties: {:?}, melding: {:?}", s.account.as_ref().map(|a| &a.email), s.organizations, s.message);
        assert!(s.signed_in && s.message.is_none());
        let first = store.get().unwrap();
        let s = status(&p, &project, &store).unwrap();
        assert!(s.signed_in && s.message.is_none());
        assert_ne!(store.get().unwrap(), first, "Supabase geeft bij vernieuwen een nieuwe sleutel");
        sign_out(&p, &project, &store).unwrap();
        assert!(store.get().unwrap().is_none());
        // Na uitloggen werkt de oude sleutel niet meer bij Supabase.
        store.set(&first.unwrap()).unwrap();
        save_account(&p, &Account { user_id: "x".into(), email: "x".into(), signed_in_at: now() }).unwrap();
        assert!(!status(&p, &project, &store).unwrap().signed_in);
    }

    #[test]
    fn verlopen_sessie_logt_uit_en_uitloggen_vergeet_alles() {
        let (_d, p) = setup();
        let store = Memory::default();
        let (url, _) = server(vec![("200 OK", vec![], session("vernieuw-1")), ("200 OK", vec![], orgs())]);
        sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", "geheim-wachtwoord").unwrap();

        let (url, _) = server(vec![("400 Bad Request", vec![], r#"{"error":"invalid_grant"}"#.into())]);
        let s = status(&p, &Project { url: &url, anon_key: "anon" }, &store).unwrap();
        assert!(!s.signed_in && s.message.unwrap().contains("verlopen"));
        assert!(store.get().unwrap().is_none() && load_account(&p).is_none());

        // Opnieuw inloggen en dan uitloggen: sessie bij Supabase ingetrokken, lokaal alles weg.
        let (url, _) = server(vec![("200 OK", vec![], session("vernieuw-3")), ("200 OK", vec![], orgs())]);
        sign_in(&p, &Project { url: &url, anon_key: "anon" }, &store, "eigenaar@winkel.nl", "geheim-wachtwoord").unwrap();
        let (url, seen) = server(vec![("200 OK", vec![], session("vernieuw-4")), ("204 No Content", vec![], String::new())]);
        sign_out(&p, &Project { url: &url, anon_key: "anon" }, &store).unwrap();
        assert_eq!(seen.lock().unwrap()[1].1, "/auth/v1/logout");
        assert!(store.get().unwrap().is_none() && load_account(&p).is_none());
        assert!(read_log(&p, 10).unwrap().iter().any(|l| l.action == "Uitgelogd bij ARNET-account"));

        // Uitloggen zonder internet lukt lokaal ook.
        sign_out(&p, &Project { url: "http://127.0.0.1:9", anon_key: "anon" }, &store).unwrap();
    }
}
