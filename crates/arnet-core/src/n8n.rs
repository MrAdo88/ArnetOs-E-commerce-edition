//! Native n8n Public API adapter. Never expose API keys or arbitrary HTTP requests to web content.
//! Explicit user-controlled operations only; webhook execution continues through ARNET approvals.
use serde::{Deserialize, Serialize};
use std::io::Read;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default, rename = "activeVersionId")]
    pub active_version_id: Option<String>,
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
    credentials_for_origin(&address, &key)
}

// The destination and key are stored together. A partial save or concurrent address
// change must never send the previous key to a different n8n instance.
fn credentials_for_origin(address: &str, stored: &str) -> Result<(String, String), String> {
    #[derive(Deserialize)]
    struct BoundKey { origin: String, key: String }
    let origin = validate_base_url(address)?;
    let binding: BoundKey = serde_json::from_str(stored)
        .map_err(|_| "Koppel het n8n-adres opnieuw met de bijbehorende API-sleutel")?;
    if validate_base_url(&binding.origin)? != origin {
        return Err("Vul de API-sleutel in die bij dit n8n-adres hoort".into());
    }
    crate::secrets::validate_value(&binding.key)?;
    Ok((origin, binding.key))
}

// n8n is a remote, untrusted service. Bound even successful HTTP responses before
// deserializing: workflow node parameters can otherwise exhaust desktop memory.
const MAX_N8N_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

fn parse_limited_json(reader: impl Read, limit: usize) -> Result<serde_json::Value, String> {
    let mut bytes = Vec::new();
    reader.take((limit as u64).saturating_add(1)).read_to_end(&mut bytes)
        .map_err(|_| "n8n-antwoord kon niet veilig worden gelezen")?;
    if bytes.len() > limit {
        return Err("n8n-antwoord is te groot voor de veilige ARNET-controle".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "n8n gaf geen geldig JSON-antwoord".into())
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
        Ok(res) => parse_limited_json(res.into_reader(), MAX_N8N_RESPONSE_BYTES),
        Err(ureq::Error::Status(401 | 403, _)) => Err("n8n weigerde de API-sleutel of rechten (401/403)".into()),
        Err(ureq::Error::Status(404, _)) => Err("n8n API-endpoint niet beschikbaar (404); controleer adres en API-instellingen".into()),
        Err(ureq::Error::Status(429, _)) => Err("n8n-snelheidslimiet bereikt; probeer later opnieuw".into()),
        Err(ureq::Error::Status(code, _)) => Err(format!("n8n gaf foutcode {code} (details verborgen om geheimen te beschermen)")),
        Err(ureq::Error::Transport(_)) => Err("n8n is niet bereikbaar of TLS/DNS-beveiliging heeft de verbinding geweigerd".into()),
    }
}

/// A safe, unpublished starter draft: no external requests, code, credentials or schedules.
/// ARIA may propose a plan, but only the UI may confirm remote creation.
pub fn draft_payload(name: &str, purpose: &str) -> Result<serde_json::Value, String> {
    let name = name.trim();
    let purpose = purpose.trim();
    if name.is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
        return Err("Kies een workflownaam van maximaal 120 tekens".into());
    }
    if purpose.is_empty() || purpose.chars().count() > 1000 || purpose.chars().any(char::is_control) {
        return Err("Omschrijf de workflow in maximaal 1000 tekens (één regel)".into());
    }
    Ok(serde_json::json!({
        "name": name,
        "nodes": [{
            "name": "Handmatig starten",
            "type": "n8n-nodes-base.manualTrigger",
            "typeVersion": 1,
            "position": [250, 300],
            "parameters": {},
            "notesInFlow": true,
            "notes": format!("ARNET-ontwerp; eerst zelf de gewenste stappen toevoegen en controleren. Doel: {purpose}")
        }],
        "connections": {},
        "settings": { "executionOrder": "v1", "callerPolicy": "none", "availableInMCP": false }
    }))
}

fn idempotency_key(value: &str) -> Result<&str, String> {
    if value.len() < 16 || value.len() > 128 || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err("Ongeldige aanvraagcode voor workflow-aanmaak".into());
    }
    Ok(value)
}

/// Create a proposal-like workflow in n8n that is NOT published and has no external actions.
/// A duplicated timed-out request must reuse the same client-generated idempotency key.
pub fn create_draft(name: &str, purpose: &str, confirmed: bool, request_id: &str) -> Result<Workflow, String> {
    if !confirmed {
        return Err("Nieuwe workflows mogen uitsluitend na expliciete gebruikersbevestiging worden aangemaakt".into());
    }
    let body = draft_payload(name, purpose)?;
    let key = idempotency_key(request_id)?;
    let (origin, secret) = credentials()?;
    let agent = crate::http::webhook_agent(&origin)?;
    let endpoint = format!("{origin}/api/v1/workflows");
    let response = agent.post(&endpoint)
        .set("X-N8N-API-KEY", &secret)
        .set("Accept", "application/json")
        .set("Idempotency-Key", key)
        .send_json(body);
    let data: serde_json::Value = match response {
        Ok(res) => parse_limited_json(res.into_reader(), MAX_N8N_RESPONSE_BYTES)?,
        Err(ureq::Error::Status(401 | 403, _)) => return Err("De n8n API-sleutel mist rechten voor workflow:create".into()),
        Err(ureq::Error::Status(400 | 422, _)) => return Err("n8n heeft dit concept geweigerd; controleer API-versie en velden".into()),
        Err(ureq::Error::Status(409, _)) => return Err("n8n verwerkt deze aanvraag al; herhaal dezelfde aanvraagcode later".into()),
        Err(ureq::Error::Status(429, _)) => return Err("n8n heeft tijdelijk te veel aanvragen; probeer later met dezelfde aanvraagcode".into()),
        Err(ureq::Error::Status(code, _)) => return Err(format!("n8n workflow aanmaken mislukt (HTTP {code})")),
        Err(ureq::Error::Transport(_)) => return Err("n8n is niet bereikbaar; het is onbekend of het concept is aangemaakt. Controleer eerst de workflowlijst voordat je opnieuw probeert".into()),
    };
    parse_created_draft(data)
}

fn parse_created_draft(data: serde_json::Value) -> Result<Workflow, String> {
    if !data["activeVersionId"].is_null() || !data["activeVersion"].is_null() {
        return Err("n8n meldde een gepubliceerde workflow na een conceptaanvraag. Controleer n8n onmiddellijk".into());
    }
    if data["active"].as_bool() != Some(false) {
        return Err("n8n bevestigde geen inactief concept. Controleer de workflowlijst voordat je opnieuw probeert".into());
    }
    let mut workflow: Workflow = serde_json::from_value(data)
        .map_err(|_| "n8n gaf een onjuist workflow-antwoord terug; controleer de lijst op een mogelijk aangemaakt concept")?;
    safe_id(&workflow.id)?;
    workflow.name = display_workflow_name(&workflow.name)?;
    Ok(workflow)
}

pub fn status() -> Result<ConnectionStatus, String> {
    let (address, _) = credentials()?;
    let _ = request("GET", "workflows?limit=1")?;
    Ok(ConnectionStatus { connected: true, address })
}

// Remote labels can contain Unicode bidi overrides/isolates that visually disguise
// workflow names or node types in the approval UI. Preserve normal RTL letters,
// but remove directional formatting characters before displaying remote text.
fn unsafe_display_char(c: char) -> bool {
    c.is_control() || matches!(c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' |
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

// Keep untrusted workflow metadata bounded before returning it to the desktop UI.
// IDs must also be safe for the follow-up API paths composed by this adapter.
fn display_workflow_name(name: &str) -> Result<String, String> {
    let clean: String = name.chars().filter(|c| !unsafe_display_char(*c)).take(120).collect();
    if clean.trim().is_empty() {
        return Err("n8n gaf een lege of ongeldige workflownaam terug".into());
    }
    Ok(clean)
}

fn validate_workflow_page(mut page: Page<Workflow>) -> Result<Page<Workflow>, String> {
    if page.data.len() > 100 {
        return Err("n8n gaf te veel workflows in één pagina terug".into());
    }
    if let Some(cursor) = &page.next_cursor {
        escape_query(cursor)?;
    }
    for workflow in &mut page.data {
        safe_id(&workflow.id)?;
        workflow.name = display_workflow_name(&workflow.name)?;
        if let Some(version) = &workflow.active_version_id {
            if version.is_empty() || version.len() > 128 || version.chars().any(unsafe_display_char) {
                return Err("n8n gaf een ongeldige actieve workflowversie terug".into());
            }
        }
        workflow.active |= workflow.active_version_id.is_some();
    }
    Ok(page)
}

pub fn workflows(cursor: Option<&str>) -> Result<Page<Workflow>, String> {
    let endpoint = match cursor {
        Some(c) => format!("workflows?limit=100&cursor={}", escape_query(c)?),
        None => "workflows?limit=100".to_string(),
    };
    let page: Page<Workflow> = serde_json::from_value(request("GET", &endpoint)?)
        .map_err(|_| "n8n gaf een onbekend workflow-formaat")?;
    validate_workflow_page(page)
}

// Execution lists are remote metadata too: do not forward arbitrary IDs, cursors,
// oversized pages or control characters into the desktop UI.
fn validate_execution_page(page: Page<Execution>, requested_workflow_id: &str) -> Result<Page<Execution>, String> {
    if page.data.len() > 50 {
        return Err("n8n gaf te veel uitvoeringen in één pagina terug".into());
    }
    if let Some(cursor) = &page.next_cursor {
        escape_query(cursor)?;
    }
    for execution in &page.data {
        safe_id(&execution.id)?;
        if let Some(id) = &execution.workflow_id {
            safe_id(id)?;
            if id != requested_workflow_id {
                return Err("n8n gaf een uitvoering van een andere workflow terug".into());
            }
        }
        if execution.status.len() > 40 || execution.status.chars().any(unsafe_display_char) {
            return Err("n8n gaf een ongeldige uitvoeringsstatus terug".into());
        }
        for value in [&execution.started_at, &execution.stopped_at].into_iter().flatten() {
            if value.len() > 64 || value.chars().any(unsafe_display_char) {
                return Err("n8n gaf een ongeldige uitvoeringstijd terug".into());
            }
        }
    }
    Ok(page)
}

pub fn executions(workflow_id: &str) -> Result<Page<Execution>, String> {
    let endpoint = format!("executions?workflowId={}&limit=50", safe_id(workflow_id)?);
    let page: Page<Execution> = serde_json::from_value(request("GET", &endpoint)?)
        .map_err(|_| "n8n gaf een onbekend uitvoeringsformaat".to_string())?;
    validate_execution_page(page, workflow_id)
}

/// Minimal metadata only. Node parameters, credentials, and execution payloads must never
/// cross the Rust/JS boundary during safety review.
#[derive(Debug, Clone, Serialize)]
pub struct WorkflowInspection {
    pub id: String,
    pub name: String,
    pub version_id: Option<String>,
    pub active: bool,
    pub node_count: usize,
    pub potentially_effectful_count: usize,
    pub node_types_to_review: Vec<String>,
}

/// Extract a bounded summary of arbitrary untrusted n8n workflow data.
/// A "manual trigger" is inert while unpublished; every other node deserves review.
fn inspect_value(raw: &serde_json::Value) -> Result<WorkflowInspection, String> {
    let id = raw["id"].as_str().ok_or("n8n gaf geen workflow-ID terug")?;
    safe_id(id)?;
    let name = raw["name"].as_str().ok_or("n8n gaf geen workflownaam terug")?;
    let version_id = raw["versionId"].as_str()
        .filter(|v| !v.is_empty() && v.len() <= 128 && !v.chars().any(unsafe_display_char))
        .map(str::to_string);
    let nodes = raw["nodes"].as_array().ok_or("n8n gaf geen nodes terug")?;
    if nodes.len() > 300 {
        return Err("Deze workflow heeft te veel nodes voor de veilige ARNET-controle".into());
    }
    let mut flagged = 0;
    let mut types = std::collections::BTreeSet::new();
    for node in nodes {
        let node_type = node["type"].as_str().unwrap_or("onbekende node");
        if node_type != "n8n-nodes-base.manualTrigger" {
            flagged += 1;
            // Never show arbitrary node parameters, credentials or user-defined node descriptions.
            let label: String = node_type.chars().filter(|c| !unsafe_display_char(*c)).take(100).collect();
            if types.len() < 12 { types.insert(label); }
        }
    }
    let active = raw["activeVersionId"].as_str().is_some() || raw["active"].as_bool().unwrap_or(false);
    Ok(WorkflowInspection {
        id: id.to_string(),
        name: display_workflow_name(name)?,
        version_id,
        active,
        node_count: nodes.len(),
        potentially_effectful_count: flagged,
        node_types_to_review: types.into_iter().collect(),
    })
}

// A remote n8n instance must not substitute another workflow for the requested ID.
// This identity check also protects checked_set_active, which re-inspects before mutation.
fn inspect_for_workflow(raw: &serde_json::Value, requested_id: &str) -> Result<WorkflowInspection, String> {
    let id = safe_id(requested_id)?;
    if raw["id"].as_str() != Some(id) {
        return Err("n8n gaf een andere workflow terug dan gevraagd".into());
    }
    inspect_value(raw)
}

pub fn inspect(workflow_id: &str) -> Result<WorkflowInspection, String> {
    let id = safe_id(workflow_id)?;
    inspect_for_workflow(&request("GET", &format!("workflows/{id}"))?, id)
}

/// Reject stale UI decisions: if the workflow graph changed since review, do not change state.
/// n8n's activate endpoint lacks conditional version headers, so there remains a small
/// remote race window. Users should still review unexpected external-action nodes in n8n.
pub fn checked_set_active(workflow_id: &str, expected_version: &str, active: bool, confirmed: bool) -> Result<(), String> {
    if !confirmed { return Err("Geen gebruikersbevestiging voor n8n".into()); }
    if expected_version.is_empty() || expected_version.len() > 128 { return Err("Controleer eerst de huidige workflowversie".into()); }
    let current = inspect(workflow_id)?;
    if current.version_id.as_deref() != Some(expected_version) {
        return Err("De n8n-workflow is gewijzigd sinds de controle. Bekijk hem opnieuw voordat je doorgaat".into());
    }
    if current.active == active {
        return Ok(());
    }
    set_active(workflow_id, active, confirmed)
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
    fn n8n_responses_are_bounded_and_errors_do_not_leak_remote_content() {
        let valid = br#"{"ok":true}"#;
        assert_eq!(parse_limited_json(valid.as_slice(), valid.len()).unwrap()["ok"], true);
        assert!(parse_limited_json(valid.as_slice(), valid.len() - 1).unwrap_err().contains("te groot"));
        // An endless reader must stop at the cap, not keep allocating or hanging.
        assert!(parse_limited_json(std::io::repeat(b'x'), 32).unwrap_err().contains("te groot"));
        let malformed = br#"{"secret":"NEVER_ECHO",}"#;
        let error = parse_limited_json(malformed.as_slice(), 1024).unwrap_err();
        assert!(error.contains("geen geldig JSON"));
        assert!(!error.contains("NEVER_ECHO"));
    }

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
    fn api_key_is_bound_to_the_entered_origin() {
        let bound = r#"{"origin":"https://first.example/","key":"test-key"}"#;
        assert!(credentials_for_origin("https://first.example", bound).is_ok());
        assert!(credentials_for_origin("https://second.example", bound).is_err());
        assert!(credentials_for_origin("https://first.example:8443", bound).is_err());
        assert!(credentials_for_origin("https://first.example", "old-unbound-key").is_err());
    }
    #[test]
    fn remote_mutations_need_consent() {
        assert!(set_active("1", true, false).is_err());
    }
    #[test]
    fn safe_draft_has_no_external_actions() {
        let body = draft_payload("Shopbestellingen", "orders beoordelen en klant informeren").unwrap();
        assert_eq!(body["name"], "Shopbestellingen");
        assert_eq!(body["nodes"][0]["type"], "n8n-nodes-base.manualTrigger");
        assert_eq!(body["nodes"].as_array().unwrap().len(), 1);
        assert_eq!(body["connections"], serde_json::json!({}));
        assert_eq!(body["settings"]["availableInMCP"], false);
        assert_eq!(body["settings"]["callerPolicy"], "none");
        assert!(body.get("description").is_none());
        assert!(body["nodes"][0]["notes"].as_str().unwrap().contains("orders beoordelen"));
        assert!(body.get("active").is_none());
        assert!(body.get("credentials").is_none());
    }
    #[test]
    fn unsafe_drafts_and_unconfirmed_creates_are_blocked() {
        assert!(draft_payload("", "iets").is_err());
        assert!(draft_payload("A".repeat(121).as_str(), "iets").is_err());
        assert!(draft_payload("Naam", "").is_err());
        assert!(draft_payload("Naam", "a\nb").is_err());
        assert!(draft_payload("Naam", &"x".repeat(1001)).is_err());
        assert!(create_draft("Naam", "iets", false, "f6f7eafaa08343a2a9ec233412f7a4a1").is_err());
        assert!(idempotency_key("unsafe/key").is_err());
        assert!(idempotency_key("x").is_err());
        assert!(idempotency_key("f6f7eafaa08343a2a9ec233412f7a4a1").is_ok());
    }

    #[test]
    fn review_redacts_node_parameters_and_credentials() {
        let raw = serde_json::json!({
            "id":"wf123","name":"Orders","versionId":"ver-1","activeVersionId":null,
            "nodes":[
                {"type":"n8n-nodes-base.manualTrigger","parameters":{"secret":"DO-NOT-RETURN"}},
                {"type":"n8n-nodes-base.httpRequest","parameters":{"token":"private"},"credentials":{"httpHeaderAuth":{"id":"supersecret"}}}
            ]
        });
        let result = inspect_value(&raw).unwrap();
        let output = serde_json::to_string(&result).unwrap();
        assert_eq!(result.version_id.as_deref(), Some("ver-1"));
        assert_eq!(result.node_count, 2);
        assert_eq!(result.potentially_effectful_count, 1);
        assert!(output.contains("n8n-nodes-base.httpRequest"));
        assert!(!output.contains("DO-NOT-RETURN"));
        assert!(!output.contains("supersecret"));
        assert!(!output.contains("private"));
    }
    #[test]
    fn workflow_inspection_rejects_mismatched_remote_identity() {
        let correct = serde_json::json!({
            "id": "wf_requested", "name": "Safe", "versionId": "v1", "nodes": []
        });
        assert_eq!(inspect_for_workflow(&correct, "wf_requested").unwrap().id, "wf_requested");
        assert!(inspect_for_workflow(&correct, "wf_other").is_err());
        assert!(inspect_for_workflow(&correct, "../unsafe").is_err());
        for mismatched in [
            serde_json::json!({"id": "wf_other", "name": "Safe", "versionId": "v1", "nodes": []}),
            serde_json::json!({"name": "Safe", "versionId": "v1", "nodes": []}),
            serde_json::json!({"id": "WF_REQUESTED", "name": "Safe", "versionId": "v1", "nodes": []})
        ] {
            let error = inspect_for_workflow(&mismatched, "wf_requested").unwrap_err();
            assert!(error.contains("andere workflow"));
        }
    }

    #[test]
    fn review_rejects_untrusted_id_and_oversized_graph() {
        let path = serde_json::json!({"id":"../admin","name":"bad","nodes":[]});
        assert!(inspect_value(&path).is_err());
        let oversized = serde_json::json!({"id":"1","name":"many","nodes":vec![serde_json::json!({"type":"unknown"}) ; 301]});
        assert!(inspect_value(&oversized).is_err());
        assert!(checked_set_active("1", "", true, true).is_err());
        assert!(checked_set_active("1", "v1", true, false).is_err());
    }

    #[test]
    fn draft_creation_requires_explicit_inactive_status() {
        let mut reply = serde_json::json!({"id":"123","name":"Orders"});
        assert!(parse_created_draft(reply.clone()).is_err());
        for active in [serde_json::Value::Null, serde_json::json!("false"), serde_json::json!(true)] {
            reply["active"] = active;
            assert!(parse_created_draft(reply.clone()).is_err());
        }
        reply["active"] = serde_json::json!(false);
        assert!(parse_created_draft(reply.clone()).is_ok());
        reply["activeVersionId"] = serde_json::json!("v1");
        assert!(parse_created_draft(reply).is_err());
    }

    #[test]
    fn workflow_metadata_is_bounded_before_reaching_the_desktop() {
        let raw = serde_json::json!({
            "data": [{"id":"wf_1","name":format!("{}\n", "a".repeat(150)),
                      "active":false,"activeVersionId":"v1"}],
            "nextCursor":"next+/="
        });
        let page = validate_workflow_page(serde_json::from_value(raw).unwrap()).unwrap();
        assert_eq!(page.data[0].name, "a".repeat(120));
        assert!(page.data[0].active);
        assert_eq!(page.next_cursor.as_deref(), Some("next+/="));

        for id in ["../admin", "id/secret", "id?x=1"] {
            let raw = serde_json::json!({"data":[{"id":id,"name":"Safe"}]});
            let page: Page<Workflow> = serde_json::from_value(raw).unwrap();
            assert!(validate_workflow_page(page).is_err(), "{id}");
        }
        for cursor in ["", &"x".repeat(2049)] {
            let raw = serde_json::json!({"data":[],"nextCursor":cursor});
            let page: Page<Workflow> = serde_json::from_value(raw).unwrap();
            assert!(validate_workflow_page(page).is_err());
        }
        let many = serde_json::json!({"data":vec![serde_json::json!({"id":"1","name":"Safe"});101]});
        let page: Page<Workflow> = serde_json::from_value(many).unwrap();
        assert!(validate_workflow_page(page).is_err());

        let blank = serde_json::json!({"data":[{"id":"1","name":"\n\r"}]});
        let page: Page<Workflow> = serde_json::from_value(blank).unwrap();
        assert!(validate_workflow_page(page).is_err());

        let inspect = serde_json::json!({"id":"1","name":"Orders\nprivate","nodes":[]});
        assert_eq!(inspect_value(&inspect).unwrap().name, "Ordersprivate");
    }

    #[test]
    fn remote_n8n_display_text_cannot_spoof_with_bidi_controls() {
        let raw = serde_json::json!({
            "data": [{"id":"wf_1", "name":"طلبات\u{202E}evil\u{202C}\u{2066}shop\u{2069}\u{200F}"}]
        });
        let page: Page<Workflow> = serde_json::from_value(raw).unwrap();
        assert_eq!(validate_workflow_page(page).unwrap().data[0].name, "طلباتevilshop");
        assert_eq!(display_workflow_name("مرحبًا").unwrap(), "مرحبًا");
        assert!(display_workflow_name("\u{202E}\u{2066}\u{2069}").is_err());

        let inspected = serde_json::json!({
            "id":"wf_1", "name":"Good\u{202E}bad", "versionId":"v1",
            "nodes":[{"type":"danger\u{202E}hidden\u{202C}"}]
        });
        let summary = inspect_value(&inspected).unwrap();
        assert_eq!(summary.name, "Goodbad");
        assert_eq!(summary.node_types_to_review, vec!["dangerhidden".to_string()]);
        let mut bad_version = inspected.clone();
        bad_version["versionId"] = serde_json::json!("v1\u{202E}spoof");
        assert!(inspect_value(&bad_version).unwrap().version_id.is_none());

        let mut created = serde_json::json!({
            "id":"wf_1", "name":"New\u{2066}draft\u{2069}", "active":false
        });
        assert_eq!(parse_created_draft(created.clone()).unwrap().name, "Newdraft");
        created["name"] = serde_json::json!("\u{202E}\u{202C}");
        assert!(parse_created_draft(created).is_err());

        let execution = serde_json::json!({"data":[{
            "id":"exec_1", "workflowId":"wf_1", "status":"success\u{202E}failed"
        }]});
        let page: Page<Execution> = serde_json::from_value(execution).unwrap();
        assert!(validate_execution_page(page, "wf_1").is_err());

        let workflow = serde_json::json!({"data":[{
            "id":"wf_1", "name":"Safe", "activeVersionId":"v1\u{2066}spoof"
        }]});
        let page: Page<Workflow> = serde_json::from_value(workflow).unwrap();
        assert!(validate_workflow_page(page).is_err());
    }

    #[test]
    fn execution_timestamps_accept_missing_and_both_present_values() {
        for (started, stopped) in [
            (None, None),
            (Some("2026-11-10T01:00:00Z"), None),
            (None, Some("2026-11-10T02:00:00Z")),
            (Some("2026-11-10T01:00:00Z"), Some("2026-11-10T02:00:00Z")),
        ] {
            let raw = serde_json::json!({"data":[{
                "id":"exec_1", "workflowId":"wf_1",
                "startedAt":started, "stoppedAt":stopped
            }]});
            let page: Page<Execution> = serde_json::from_value(raw).unwrap();
            assert!(validate_execution_page(page, "wf_1").is_ok());
        }
    }

    #[test]
    fn execution_metadata_is_bounded_and_scoped_to_requested_workflow() {
        let valid = serde_json::json!({"data":[{
            "id":"exec_1","workflowId":"wf_1","status":"success",
            "startedAt":"2026-11-10T01:00:00.000Z","stoppedAt":null
        }],"nextCursor":"next+/="});
        let page: Page<Execution> = serde_json::from_value(valid).unwrap();
        let checked = validate_execution_page(page, "wf_1").unwrap();
        assert_eq!(checked.data[0].id, "exec_1");
        assert_eq!(checked.next_cursor.as_deref(), Some("next+/="));

        for id in ["../admin", "exec/secret", "exec?x=1"] {
            let raw = serde_json::json!({"data":[{"id":id,"workflowId":"wf_1"}]});
            let page: Page<Execution> = serde_json::from_value(raw).unwrap();
            assert!(validate_execution_page(page, "wf_1").is_err(), "{id}");
        }
        let wrong_workflow = serde_json::json!({"data":[{"id":"1","workflowId":"wf_2"}]});
        let page: Page<Execution> = serde_json::from_value(wrong_workflow).unwrap();
        assert!(validate_execution_page(page, "wf_1").is_err());

        for cursor in ["", &"x".repeat(2049)] {
            let raw = serde_json::json!({"data":[],"nextCursor":cursor});
            let page: Page<Execution> = serde_json::from_value(raw).unwrap();
            assert!(validate_execution_page(page, "wf_1").is_err());
        }
        let too_many = serde_json::json!({"data":vec![serde_json::json!({"id":"1"});51]});
        let page: Page<Execution> = serde_json::from_value(too_many).unwrap();
        assert!(validate_execution_page(page, "wf_1").is_err());

        for (field, value) in [
            ("status", "success\\nsecret".replace("\\n", "\n")),
            ("startedAt", "2026-11-10\\r".replace("\\r", "\r")),
            ("stoppedAt", "x".repeat(65))
        ] {
            let mut raw = serde_json::json!({"data":[{"id":"1","workflowId":"wf_1"}]});
            raw["data"][0][field] = serde_json::Value::String(value);
            let page: Page<Execution> = serde_json::from_value(raw).unwrap();
            assert!(validate_execution_page(page, "wf_1").is_err(), "{field}");
        }
    }

    #[test]
    fn pages_parse_without_secrets() {
        let value = serde_json::json!({"data":[{"id":"123","name":"Orders","active":true}],"nextCursor":null});
        let page: Page<Workflow> = serde_json::from_value(value).unwrap();
        assert_eq!(page.data[0].name, "Orders");
        let newer: Workflow = serde_json::from_value(serde_json::json!({"id":"x","name":"Live","active":false,"activeVersionId":"v1"})).unwrap();
        assert!(newer.active_version_id.is_some());
    }
}
