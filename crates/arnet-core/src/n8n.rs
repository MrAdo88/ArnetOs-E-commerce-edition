//! Native n8n Public API adapter. Never expose API keys or arbitrary HTTP requests to web content.
//! Explicit user-controlled operations only; webhook execution continues through ARNET approvals.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execution {
    pub id: String,
    #[serde(rename = "workflowId")]
    pub workflow_id: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(rename = "stoppedAt")]
    pub stopped_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    #[serde(rename = "nextCursor")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub address: String,
}

/// Accept an origin only. Block credentials, paths, query parameters, fragments, internal IPs,
/// insecure remote HTTP, DNS rebinding, redirects and proxies via the existing webhook guard.
pub fn validate_base_url(value: &str) -> Result<String, String> {
    let raw = value.trim();
    let (scheme, after) = raw.split_once("://").ok_or("Vul het volledige n8n-adres in, beginnend met https://")?;
    let authority = after.trim_end_matches('/');
    if authority.is_empty() || authority.chars().any(|c| matches!(c, '/' | '?' | '#')) || raw.chars().any(|c| matches!(c, '?' | '#'))
        || raw.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        || !matches!(scheme, "https" | "http")
    {
        return Err("Gebruik alleen het n8n-basisadres (geen pad, accountgegevens of parameters)".into());
    }
    let origin = format!("{scheme}://{authority}");
    crate::apps::check_webhook_url(&origin)?;
    Ok(origin)
}

fn safe_id(id: &str) -> Result<&str, String> {
    if id.is_empty() || id.len() > 128 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err("Ongeldig n8n-workflow-ID".into());
    }
    Ok(id)
}

fn escape_query(value: &str) -> Result<String, String> {
    if value.is_empty() || value.len() > 2048 {
        return Err("Ongeldige n8n-paginacursor".into());
    }
    let mut result = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            result.push(b as char);
        } else {
            result.push_str(&format!("%{b:02X}"));
        }
    }
    Ok(result)
}

fn credentials() -> Result<(String, String), String> {
    let address = crate::secrets::get("n8n_base_url")?.ok_or("Sla eerst het n8n-adres op")?;
    let key = crate::secrets::get("n8n_api_key")?.ok_or("Sla eerst je persoonlijke n8n API-sleutel op")?;
    Ok((validate_base_url(&address)?, key))
}

/// Only endpoints composed by this module, pinned DNS and zero redirects.
fn request(method: &str, endpoint: &str) -> Result<serde_json::Value, String> {
    let (origin, key) = credentials()?;
    let url = format!("{origin}/api/v1/{endpoint}");
    let agent = crate::http::webhook_agent(&origin)?;
    let req = match method {
        "GET" => agent.get(&url),
        "POST" => agent.post(&url),
        _ => return Err("Methode niet toegestaan".into()),
    };
    let response = req.set("X-N8N-API-KEY", &key).set("Accept", "application/json").call();
    match response {
        Ok(res) => res.into_json().map_err(|_| "n8n gaf geen geldig JSON-antwoord".into()),
        Err(ureq::Error::Status(401 | 403, _)) => Err("n8n weigerde de API-sleutel of rechten (401/403)".into()),
        Err(ureq::Error::Status(404, _)) => Err("n8n API-endpoint niet beschikbaar (404); controleer adres en API-instellingen".into()),
        Err(ureq::Error::Status(429, _)) => Err("n8n-snelheidslimiet bereikt; probeer later opnieuw".into()),
        Err(ureq::Error::Status(code, _)) => Err(format!("n8n gaf foutcode {code} (details verborgen om geheimen te beschermen)")),
        Err(ureq::Error::Transport(_)) => Err("n8n is niet bereikbaar of TLS/DNS-beveiliging heeft de verbinding geweigerd".into()),
    }
}

pub fn status() -> Result<ConnectionStatus, String> {
    let (address, _) = credentials()?;
    let _ = request("GET", "workflows?limit=1")?;
    Ok(ConnectionStatus { connected: true, address })
}

pub fn workflows(cursor: Option<&str>) -> Result<Page<Workflow>, String> {
    let endpoint = match cursor {
        Some(c) => format!("workflows?limit=100&cursor={}", escape_query(c)?),
        None => "workflows?limit=100".to_string(),
    };
    serde_json::from_value(request("GET", &endpoint)?)
        .map_err(|_| "n8n gaf een onbekend workflow-formaat".into())
}

pub fn executions(workflow_id: &str) -> Result<Page<Execution>, String> {
    let endpoint = format!("executions?workflowId={}&limit=50", safe_id(workflow_id)?);
    serde_json::from_value(request("GET", &endpoint)?)
        .map_err(|_| "n8n gaf een onbekend uitvoeringsformaat".into())
}

/// Activation is a remote mutation, never performed by autonomous agents.
pub fn set_active(workflow_id: &str, active: bool, confirmed: bool) -> Result<(), String> {
    if !confirmed {
        return Err("n8n-acties vereisen expliciete bevestiging van de gebruiker".into());
    }
    let id = safe_id(workflow_id)?;
    let action = if active { "activate" } else { "deactivate" };
    request("POST", &format!("workflows/{id}/{action}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn origins_are_strict() {
        assert_eq!(validate_base_url("https://my-workflows.n8n.cloud/").unwrap(), "https://my-workflows.n8n.cloud");
        assert_eq!(validate_base_url("http://localhost:5678").unwrap(), "http://localhost:5678");
        for bad in ["http://n8n.example.com", "https://user:pw@example.com", "https://example.com/api/v1",
                    "http://localhost.attacker.test/", "https://127.0.0.1", "https://example.com/?key=secret",
                    "https://169.254.169.254", "https://example.com\\@evil.test"] {
            assert!(validate_base_url(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn ids_cannot_modify_paths() {
        assert_eq!(safe_id("abc-12_3").unwrap(), "abc-12_3");
        for bad in ["", "..", "abc/../secret", "abc?limit=0", "a b"] {
            assert!(safe_id(bad).is_err(), "{bad}");
        }
        assert_eq!(escape_query("abc+/=").unwrap(), "abc%2B%2F%3D");
    }
    #[test]
    fn remote_mutations_need_consent() {
        assert!(set_active("1", true, false).is_err());
    }
    #[test]
    fn pages_parse_without_secrets() {
        let value = serde_json::json!({"data":[{"id":"123","name":"Orders","active":true}],"nextCursor":null});
        let page: Page<Workflow> = serde_json::from_value(value).unwrap();
        assert_eq!(page.data[0].name, "Orders");
    }
}
