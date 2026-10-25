//! Tekst laten schrijven door de gekozen AI-aanbieder: Ollama (lokaal), OpenAI of Claude.
//!
//! Gebruikt voor korte teksten zoals de dagelijkse briefing van de CEO-agent. Faalt de
//! aanroep, dan valt de aanroeper terug op een vaste tekst — agents werken altijd door.

use crate::secrets;
use crate::store::Settings;
use serde_json::{json, Value};
use std::time::Duration;

pub const ANTHROPIC_URL: &str = "https://api.anthropic.com";
pub const OPENAI_URL: &str = "https://api.openai.com";

/// Standaardmodel per aanbieder als de gebruiker niets kiest. Voor OpenAI is er geen
/// standaard: de gebruiker kiest zelf een model bij Instellingen.
pub fn default_model(provider: &str) -> Option<&'static str> {
    match provider {
        "anthropic" => Some("claude-opus-5-5"),
        _ => None,
    }
}

/// Waar de aanbieders bereikbaar zijn (in tests: een lokale testserver).
pub struct Endpoints {
    pub anthropic: String,
    pub openai: String,
    /// WhatsApp-meldingen (Executive Assistant).
    pub callmebot: String,
    /// Meta Graph API (Marketing-agent, alleen lezen).
    pub meta: String,
    /// Google OAuth (sleutels) en YouTube Data API (Growth Commander).
    pub google_token: String,
    /// www.googleapis.com: YouTube Data API en Search Console
    pub youtube: String,
    /// Google Analytics Data API (GA4)
    pub analytics: String,
    /// TikTok (inloggen en Content Posting API)
    pub tiktok: String,
    /// Pinterest API v5 (ook voor inloggen) en de testomgeving (sandbox)
    pub pinterest: String,
    pub pinterest_sandbox: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self { anthropic: ANTHROPIC_URL.into(), openai: OPENAI_URL.into(), callmebot: crate::notify::CALLMEBOT_URL.into(), meta: crate::marketing::META_URL.into(), google_token: crate::youtube::TOKEN_BASE.into(), youtube: crate::youtube::API_BASE.into(), analytics: crate::measure::ANALYTICS_BASE.into(),
            tiktok: crate::tiktok::API_BASE.into(),
            pinterest: crate::pinterest::API_BASE.into(),
            pinterest_sandbox: crate::pinterest::SANDBOX_BASE.into(),
        }
    }
}

fn agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(timeout_secs)).build()
}

fn http_error(provider: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) | ureq::Error::Status(403, _) => format!("{provider} weigert de API-sleutel"),
        ureq::Error::Status(429, _) => format!("{provider}: te veel verzoeken of tegoed op"),
        ureq::Error::Status(code, _) => format!("{provider} gaf foutcode {code}"),
        _ => format!("{provider} is niet bereikbaar"),
    }
}

/// Schrijft een tekst met de aanbieder uit de instellingen. De API-sleutel komt uit de keyring.
pub fn generate(settings: &Settings, endpoints: &Endpoints, system: &str, prompt: &str) -> Result<String, String> {
    match settings.ai_provider.as_str() {
        "ollama" => ollama(&settings.ollama_url, &settings.ai_model, system, prompt),
        "anthropic" => {
            let key = secrets::get("anthropic_api_key")?.ok_or("Geen Claude API-sleutel ingesteld")?;
            let model = model_or_default(settings)?;
            anthropic(&endpoints.anthropic, &key, &model, system, prompt)
        }
        "openai" => {
            let key = secrets::get("openai_api_key")?.ok_or("Geen OpenAI API-sleutel ingesteld")?;
            let model = model_or_default(settings)?;
            openai(&endpoints.openai, &key, &model, system, prompt)
        }
        other => Err(format!("Onbekende AI-aanbieder: {other}")),
    }
}

fn model_or_default(settings: &Settings) -> Result<String, String> {
    if !settings.ai_model.is_empty() {
        return Ok(settings.ai_model.clone());
    }
    default_model(&settings.ai_provider)
        .map(str::to_string)
        .ok_or_else(|| "Kies eerst een model bij Instellingen".into())
}

/// Ollama: zonder ingesteld model wordt het eerste gedownloade model gebruikt.
pub fn ollama(base_url: &str, model: &str, system: &str, prompt: &str) -> Result<String, String> {
    let base = base_url.trim_end_matches('/');
    let model = if model.is_empty() {
        let tags: Value = agent(5)
            .get(&format!("{base}/api/tags"))
            .call()
            .map_err(|e| http_error("Ollama", e))?
            .into_json()
            .map_err(|_| "Ollama gaf een onverwacht antwoord")?;
        tags["models"][0]["name"]
            .as_str()
            .ok_or("Ollama heeft nog geen model gedownload")?
            .to_string()
    } else {
        model.to_string()
    };
    let body = json!({ "model": model, "system": system, "prompt": prompt, "stream": false });
    let resp: Value = agent(300)
        .post(&format!("{base}/api/generate"))
        .send_json(body)
        .map_err(|e| http_error("Ollama", e))?
        .into_json()
        .map_err(|_| "Ollama gaf een onverwacht antwoord")?;
    non_empty(resp["response"].as_str())
}

/// Claude via de Messages API. Met server-side 'fallbacks' probeert de API bij een
/// weigering automatisch een ander model; een weigering die overblijft wordt een fout.
pub fn anthropic(base_url: &str, key: &str, model: &str, system: &str, prompt: &str) -> Result<String, String> {
    let body = json!({
        "model": model,
        "max_tokens": 16000,
        "system": system,
        "messages": [{ "role": "user", "content": prompt }],
        "output_config": { "effort": "low" },
        "fallbacks": "default",
    });
    let resp: Value = agent(120)
        .post(&format!("{}/v1/messages", base_url.trim_end_matches('/')))
        .set("x-api-key", key)
        .set("anthropic-version", "2023-06-01")
        .set("anthropic-beta", "server-side-fallback-2026-07-01")
        .send_json(body)
        .map_err(|e| http_error("Claude", e))?
        .into_json()
        .map_err(|_| "Claude gaf een onverwacht antwoord")?;
    if resp["stop_reason"] == "refusal" {
        return Err("Claude heeft dit verzoek geweigerd".into());
    }
    let text: Vec<&str> = resp["content"]
        .as_array()
        .map(|blocks| {
            blocks
                .iter()
                .filter(|b| b["type"] == "text")
                .filter_map(|b| b["text"].as_str())
                .collect()
        })
        .unwrap_or_default();
    non_empty(Some(&text.join("\n")))
}

/// OpenAI via de Chat Completions API.
pub fn openai(base_url: &str, key: &str, model: &str, system: &str, prompt: &str) -> Result<String, String> {
    let body = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": prompt },
        ],
    });
    let resp: Value = agent(120)
        .post(&format!("{}/v1/chat/completions", base_url.trim_end_matches('/')))
        .set("Authorization", &format!("Bearer {key}"))
        .send_json(body)
        .map_err(|e| http_error("OpenAI", e))?
        .into_json()
        .map_err(|_| "OpenAI gaf een onverwacht antwoord")?;
    non_empty(resp["choices"][0]["message"]["content"].as_str())
}

fn non_empty(text: Option<&str>) -> Result<String, String> {
    match text.map(str::trim) {
        Some(t) if !t.is_empty() => Ok(t.to_string()),
        _ => Err("De AI gaf een leeg antwoord".into()),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    /// Minimale HTTP-server die een vast antwoord geeft op elk verzoek en de verzoeken teruggeeft.
    pub fn serve(responses: Vec<(&'static str, String)>) -> (String, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = vec![0u8; 65536];
                let mut n = 0;
                // Lees tot de volledige body binnen is (Content-Length).
                loop {
                    n += stream.read(&mut buf[n..]).unwrap();
                    let text = String::from_utf8_lossy(&buf[..n]).to_string();
                    if let Some(head_end) = text.find("\r\n\r\n") {
                        let len = text[..head_end]
                            .lines()
                            .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                            .unwrap_or(0);
                        if n >= head_end + 4 + len {
                            break;
                        }
                    }
                }
                requests.push(String::from_utf8_lossy(&buf[..n]).to_string());
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
            requests
        });
        (url, handle)
    }

    #[test]
    fn anthropic_request_and_text_blocks() {
        let body = json!({"stop_reason": "end_turn", "content": [
            {"type": "thinking", "thinking": ""},
            {"type": "text", "text": "Goedemorgen."},
            {"type": "text", "text": "Twee goedkeuringen wachten."}
        ]})
        .to_string();
        let (url, h) = serve(vec![("200 OK", body)]);
        let out = anthropic(&url, "sk-test", "claude-opus-5-5", "Je bent de CEO-agent.", "Briefing?").unwrap();
        assert_eq!(out, "Goedemorgen.\nTwee goedkeuringen wachten.");
        let req = &h.join().unwrap()[0];
        assert!(req.starts_with("POST /v1/messages"));
        let lower = req.to_lowercase();
        assert!(lower.contains("x-api-key: sk-test"));
        assert!(lower.contains("anthropic-version: 2023-06-01"));
        assert!(lower.contains("anthropic-beta: server-side-fallback-2026-07-01"));
        let json_body: Value = serde_json::from_str(&req[req.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!(json_body["model"], "claude-opus-5-5");
        assert_eq!(json_body["fallbacks"], "default");
        assert_eq!(json_body["system"], "Je bent de CEO-agent.");
    }

    #[test]
    fn anthropic_refusal_and_bad_key() {
        let (url, h) = serve(vec![
            ("200 OK", json!({"stop_reason": "refusal", "content": []}).to_string()),
            ("401 Unauthorized", "{}".into()),
        ]);
        assert!(anthropic(&url, "k", "m", "s", "p").unwrap_err().contains("geweigerd"));
        assert!(anthropic(&url, "k", "m", "s", "p").unwrap_err().contains("weigert de API-sleutel"));
        h.join().unwrap();
    }

    #[test]
    fn openai_chat_completion() {
        let body = json!({"choices": [{"message": {"content": " Hallo "}}]}).to_string();
        let (url, h) = serve(vec![("200 OK", body)]);
        assert_eq!(openai(&url, "sk-o", "mijn-model", "s", "p").unwrap(), "Hallo");
        let req = &h.join().unwrap()[0];
        assert!(req.starts_with("POST /v1/chat/completions"));
        assert!(req.to_lowercase().contains("authorization: bearer sk-o"));
    }

    #[test]
    fn ollama_picks_first_model_when_none_set() {
        let (url, h) = serve(vec![
            ("200 OK", json!({"models": [{"name": "llama3.2:3b"}]}).to_string()),
            ("200 OK", json!({"response": "Lokale briefing"}).to_string()),
        ]);
        assert_eq!(ollama(&url, "", "s", "p").unwrap(), "Lokale briefing");
        let reqs = h.join().unwrap();
        assert!(reqs[0].starts_with("GET /api/tags"));
        assert!(reqs[1].contains("\"model\":\"llama3.2:3b\""));
    }

    #[test]
    fn ollama_without_models_or_empty_answer_fails() {
        let (url, h) = serve(vec![
            ("200 OK", json!({"models": []}).to_string()),
            ("200 OK", json!({"response": "  "}).to_string()),
        ]);
        assert!(ollama(&url, "", "s", "p").unwrap_err().contains("geen model"));
        assert!(ollama(&url, "m", "s", "p").unwrap_err().contains("leeg"));
        h.join().unwrap();
    }

    #[test]
    fn model_defaults() {
        let s = Settings { ai_provider: "openai".into(), ..Settings::default() };
        assert!(model_or_default(&s).is_err());
        let s = Settings { ai_provider: "anthropic".into(), ..Settings::default() };
        assert_eq!(model_or_default(&s).unwrap(), "claude-opus-5-5");
        let s = Settings { ai_provider: "anthropic".into(), ai_model: "claude-haiku-5-5".into(), ..Settings::default() };
        assert_eq!(model_or_default(&s).unwrap(), "claude-haiku-5-5");
    }
}
