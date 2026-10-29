//! Verbindingstests voor Ollama (lokale AI) en Supabase. Alleen lezen, nooit schrijven.

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize, Debug, PartialEq)]
pub struct CheckResult {
    pub ok: bool,
    pub message: String,
    pub models: Vec<String>,
}

impl CheckResult {
    fn fail(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), models: Vec::new() }
    }
}

/// Via de centrale verbinding van de kern: proxy en systeemcertificaten (B52).
fn agent() -> arnet_core::http::Http {
    arnet_core::http::agent(Duration::from_secs(5))
}

fn join(base: &str, path: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'))
}

#[derive(Deserialize)]
struct OllamaTags {
    models: Vec<OllamaModel>,
}

#[derive(Deserialize)]
struct OllamaModel {
    name: String,
}

pub fn check_ollama(base_url: &str) -> CheckResult {
    match agent().get(&join(base_url, "api/tags")).call() {
        Ok(resp) => match resp.into_json::<OllamaTags>() {
            Ok(tags) => {
                let models: Vec<String> = tags.models.into_iter().map(|m| m.name).collect();
                let message = if models.is_empty() {
                    "Ollama draait, maar er is nog geen model gedownload".to_string()
                } else {
                    format!("Ollama draait met {} model(len)", models.len())
                };
                CheckResult { ok: true, message, models }
            }
            Err(_) => CheckResult::fail("Er antwoordt iets op dit adres, maar het is geen Ollama"),
        },
        Err(ureq::Error::Status(code, _)) => CheckResult::fail(format!("Ollama gaf foutcode {code}")),
        Err(_) => CheckResult::fail("Ollama is niet bereikbaar (nog niet geïnstalleerd of niet gestart)"),
    }
}

pub fn test_supabase(base_url: &str, anon_key: Option<&str>) -> CheckResult {
    if base_url.is_empty() {
        return CheckResult::fail("Vul eerst het Supabase-adres in");
    }
    let Some(key) = anon_key else {
        return CheckResult::fail("Sla eerst de Supabase anon-sleutel op");
    };
    let result = agent()
        .get(&join(base_url, "auth/v1/health"))
        .set("apikey", key)
        .set("Authorization", &format!("Bearer {key}"))
        .call();
    match result {
        Ok(_) => CheckResult { ok: true, message: "Verbonden met Supabase".into(), models: Vec::new() },
        Err(ureq::Error::Status(401, _)) | Err(ureq::Error::Status(403, _)) => {
            CheckResult::fail("Supabase weigert de sleutel — controleer de anon-sleutel")
        }
        Err(ureq::Error::Status(code, _)) => CheckResult::fail(format!("Supabase gaf foutcode {code}")),
        Err(_) => CheckResult::fail("Supabase is niet bereikbaar — controleer het adres en je internet"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    /// Minimale HTTP-server die één verzoek beantwoordt en het verzoek teruggeeft.
    fn serve_once(status: &str, body: &str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap();
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8_lossy(&buf[..n]).to_string()
        });
        (url, handle)
    }

    #[test]
    fn join_handles_slashes() {
        assert_eq!(join("http://a/", "/api/tags"), "http://a/api/tags");
        assert_eq!(join("http://a", "api/tags"), "http://a/api/tags");
    }

    #[test]
    fn ollama_lists_models() {
        let (url, h) = serve_once("200 OK", r#"{"models":[{"name":"llama3.2:3b"},{"name":"qwen2.5:7b"}]}"#);
        let r = check_ollama(&url);
        assert!(h.join().unwrap().starts_with("GET /api/tags"));
        assert!(r.ok);
        assert_eq!(r.models, ["llama3.2:3b", "qwen2.5:7b"]);
    }

    #[test]
    fn ollama_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        assert!(!check_ollama(&url).ok);
    }

    #[test]
    fn supabase_needs_url_and_key() {
        assert!(!test_supabase("", Some("k")).ok);
        assert!(!test_supabase("https://x.supabase.co", None).ok);
    }

    #[test]
    fn supabase_sends_key_and_reports_rejection() {
        let (url, h) = serve_once("200 OK", "{}");
        assert!(test_supabase(&url, Some("anon123")).ok);
        let request = h.join().unwrap();
        assert!(request.starts_with("GET /auth/v1/health"));
        assert!(request.to_lowercase().contains("apikey: anon123"));

        let (url, h) = serve_once("401 Unauthorized", "{}");
        let r = test_supabase(&url, Some("fout"));
        h.join().unwrap();
        assert!(!r.ok);
        assert!(r.message.contains("weigert"));
    }
}
