//! API-sleutels in de systeem-keyring (Secret Service: KWallet of GNOME Keyring).
//!
//! De gebruikersinterface kan sleutels alleen opslaan, verwijderen en zien óf ze bestaan.
//! De waarde zelf gaat nooit terug naar de interface; alleen de Rust-kant leest hem
//! wanneer een verbinding getest of (later) een agent gestart wordt.

use serde::Serialize;

const SERVICE: &str = "arnet-os";

/// Toegestane sleutels met hun naam voor het actielogboek.
pub const SECRETS: [(&str, &str); 3] = [
    ("openai_api_key", "OpenAI API-sleutel"),
    ("anthropic_api_key", "Claude (Anthropic) API-sleutel"),
    ("supabase_anon_key", "Supabase anon-sleutel"),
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

fn entry(name: &str) -> Result<keyring::Entry, String> {
    label(name)?;
    keyring::Entry::new(SERVICE, name).map_err(|e| format!("Keyring niet beschikbaar: {e}"))
}

pub fn set(name: &str, value: &str) -> Result<(), String> {
    let value = validate_value(value)?;
    entry(name)?
        .set_password(value)
        .map_err(|e| format!("Opslaan in de keyring is mislukt: {e}"))
}

pub fn get(name: &str) -> Result<Option<String>, String> {
    match entry(name)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("Lezen uit de keyring is mislukt: {e}")),
    }
}

pub fn delete(name: &str) -> Result<(), String> {
    match entry(name)?.delete_credential() {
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
        assert!(label("wachtwoord").is_err());
        assert!(entry("../etc/passwd").is_err());
    }

    /// Vereist een draaiende Secret Service. Draaien met:
    /// dbus-run-session -- sh -c 'echo test | gnome-keyring-daemon --unlock --components=secrets && cargo test -- --ignored'
    #[test]
    #[ignore]
    fn keyring_round_trip() {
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

    #[test]
    fn values_are_trimmed_and_checked() {
        assert_eq!(validate_value("  sk-abc123 \n").unwrap(), "sk-abc123");
        assert!(validate_value("   ").is_err());
        assert!(validate_value("sk abc").is_err());
        assert!(validate_value(&"x".repeat(5000)).is_err());
    }
}
