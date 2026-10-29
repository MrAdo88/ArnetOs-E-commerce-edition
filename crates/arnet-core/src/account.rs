//! ARNET-account (B52, batch 4): inloggen bij Supabase met e-mail en wachtwoord, zoals Business OS.
//!
//! - Het wachtwoord gaat alleen naar Supabase en wordt nergens bewaard.
//! - Alleen de vernieuwingssleutel van de sessie staat in de systeem-keyring
//!   (`supabase_refresh_token`); in `account.json` staan alleen e-mailadres en gebruikers-ID.
//! - Organisaties en rollen komen uit de tabel `memberships` van Business OS en worden via de
//!   databaseregels (RLS) gefilterd: je ziet alleen je eigen organisaties.
//! - Alleen lezen; deze module maakt niets aan in Supabase.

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

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build()
}

fn endpoint(base: &str, path: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), path)
}

fn account_file(paths: &Paths) -> std::path::PathBuf {
    paths.config_dir.join("account.json")
}

pub fn load_account(paths: &Paths) -> Option<Account> {
    serde_json::from_str(&std::fs::read_to_string(account_file(paths)).ok()?).ok()
}

fn save_account(paths: &Paths, account: &Account) -> Result<(), String> {
    std::fs::create_dir_all(&paths.config_dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(account).map_err(|e| e.to_string())?;
    std::fs::write(account_file(paths), text).map_err(|e| format!("Account bewaren mislukt: {e}"))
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
        Err(ureq::Error::Status(400, _)) | Err(ureq::Error::Status(401, _)) => {
            return Err("Je inlogsessie is verlopen; log opnieuw in".into())
        }
        Err(ureq::Error::Status(429, _)) => return Err("Te veel pogingen; probeer het over een paar minuten opnieuw".into()),
        Err(ureq::Error::Status(code, _)) => return Err(format!("Supabase gaf foutcode {code}")),
        Err(_) => return Err("Supabase is niet bereikbaar — controleer het adres en je internet".into()),
    };
    let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_string);
    match (text(&value["access_token"]), text(&value["refresh_token"]), text(&value["user"]["id"])) {
        (Some(access_token), Some(refresh_token), Some(user_id)) => Ok(Session {
            access_token,
            refresh_token,
            user_id,
            email: text(&value["user"]["email"]).unwrap_or_default(),
        }),
        _ => Err("Onverwacht antwoord van Supabase (geen sessie)".into()),
    }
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
    store.set(&session.refresh_token)?;
    let account = Account {
        user_id: session.user_id.clone(),
        email: if session.email.is_empty() { email.trim().to_string() } else { session.email.clone() },
        signed_in_at: now(),
    };
    save_account(paths, &account)?;
    append_log(paths, "gebruiker", "Ingelogd bij ARNET-account", &account.email)?;
    let (organizations, message) = match organizations(project, &session) {
        Ok(o) => (o, None),
        Err(e) => (Vec::new(), Some(e)),
    };
    Ok(AccountStatus { signed_in: true, account: Some(account), organizations, message })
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
