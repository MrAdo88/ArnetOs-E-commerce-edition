//! Opt-in backend adapter for the existing local Ollama service.
//!
//! This module deliberately does not change the normal ARNET AI provider path.
//! It reuses AdmissionController from efficient_runtime and the existing
//! HTTP/AI types. Its file lock serializes requests from cooperating ARNET
//! processes, while Ollama remains an external inference service.
//!
//! A file lock is NOT a claim that independent third-party Ollama clients are
//! coordinated. We therefore never automatically evict a foreign resident
//! model. Memory estimates use model-size metadata and a conservative overhead;
//! accurate live VRAM metrics and multi-agent fairness need separate work.

use crate::ai::{Completion, Request};
use crate::efficient_runtime::{AdmissionController, AdmissionError, DeviceBudget};
use crate::ollama_beheer;
use crate::store::Paths;
use crate::studio_engine::Hardware;
use fs2::FileExt;
use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const MIN_WAIT: Duration = Duration::from_millis(30);
const MAX_SLEEP_CHECKS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SleepStatus {
    NotRequested,
    /// Ollama no longer lists the model as resident in /api/ps.
    Confirmed,
    /// Inference may have succeeded, but memory release is NOT verified.
    Unconfirmed(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunOutcome {
    pub completion: Completion,
    pub estimated_reservation_mb: u64,
    pub sleep: SleepStatus,
}

/// Local, lock-protected inference adapter. Constructing it does not load a
/// model, create a server, download anything or contact a paid provider.
#[derive(Clone)]
pub struct OllamaAdapter {
    paths: Paths,
    base_url: String,
    port: u16,
    max_wait: Duration,
}

/// Require direct loopback HTTP; avoid a user-supplied cloud URL or a host
/// named with localhost as a deceptive suffix. The existing settings allow
/// other URLs, but the efficient local runtime must never use them.
fn loopback_url(url: &str) -> bool {
    let authority = match url.strip_prefix("http://") {
        Some(rest) => rest.trim_end_matches('/'),
        None => return false,
    };
    let (host, port) = match authority.split_once(':') {
        Some(pair) => pair,
        None => return false,
    };
    (host == "127.0.0.1" || host == "localhost")
        && !authority.contains('/')
        && !authority.contains('@')
        && !authority.contains('?')
        && !authority.contains('#')
        && !authority.contains('\\')
        && port.parse::<u16>().ok().is_some_and(|n| n > 0)
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("Lokale Ollama gaf foutcode {code}"),
        ureq::Error::Transport(e) =>
            format!("Lokale Ollama is niet bereikbaar (transport: {:?}); controleer verbindings- en modelreactietijd", e.kind()),
    }
}

fn mib(bytes: u64) -> u64 {
    bytes / 1_048_576 + u64::from(bytes % 1_048_576 != 0)
}

/// fs2 exposes an exclusive-lock conflict as WouldBlock on Unix, but
/// Windows LockFileEx can surface ERROR_LOCK_VIOLATION (33) or
/// ERROR_SHARING_VIOLATION (32). Those are contention, not a fatal
/// permission or file-system error; never treat other I/O errors as busy.
fn lock_contended(err: &std::io::Error) -> bool {
    err.kind() == std::io::ErrorKind::WouldBlock
        || (cfg!(windows) && matches!(err.raw_os_error(), Some(32 | 33)))
}

impl OllamaAdapter {
    pub fn new(paths: &Paths, url: &str) -> Result<Self, String> {
        if !loopback_url(url) {
            return Err("Efficient Runtime werkt alleen via http://localhost:poort of http://127.0.0.1:poort".into());
        }
        let port = url.trim_end_matches('/').rsplit_once(':').and_then(|(_, v)| v.parse::<u16>().ok())
            .ok_or("Ongeldige lokale Ollama-poort")?;
        Ok(Self { paths: paths.clone(), base_url: url.trim_end_matches('/').to_string(), port, max_wait: Duration::from_secs(3) })
    }

    /// Bounded lock wait. The OS releases this lock if its owning process
    /// terminates unexpectedly. All cooperating ARNET processes use one lock
    /// per ARNET data directory. Independent Ollama clients are NOT covered.
    fn exclusive(&self, cancelled: &AtomicBool) -> Result<File, String> {
        std::fs::create_dir_all(&self.paths.data_dir).map_err(|e| format!("Map lokale AI-lock: {e}"))?;
        let path = self.paths.data_dir.join("efficient-ollama.lock");
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(path).map_err(|e| format!("Lokale AI-lock openen: {e}"))?;
        let start = Instant::now();
        loop {
            if cancelled.load(Ordering::SeqCst) {
                return Err("Lokale AI-aanvraag geannuleerd".into());
            }
            match file.try_lock_exclusive() {
                Ok(()) => return Ok(file),
                Err(e) if lock_contended(&e) && start.elapsed() < self.max_wait => {
                    thread::sleep(MIN_WAIT);
                }
                Err(e) if lock_contended(&e) => {
                    return Err("Lokale AI is bezet; probeer opnieuw".into());
                }
                Err(e) => return Err(format!("Lokale AI-lock geweigerd: {e}")),
            }
        }
    }

    /// A local inference request must not go through a proxy or follow
    /// redirects. Pin DNS resolution to 127.0.0.1 even for "localhost".
    fn direct_agent(&self, timeout: Duration) -> ureq::Agent {
        let port = self.port;
        ureq::AgentBuilder::new()
            .timeout(timeout)
            .redirects(0)
            .try_proxy_from_env(false)
            .resolver(move |netloc: &str| {
                if netloc == format!("localhost:{port}") || netloc == format!("127.0.0.1:{port}") {
                    Ok(vec![std::net::SocketAddr::from(([127, 0, 0, 1], port))])
                } else {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "Lokale Ollama mag niet omleiden naar een ander adres",
                    ))
                }
            })
            .build()
    }

    fn get_json(&self, path: &str) -> Result<Value, String> {
        self.direct_agent(Duration::from_secs(5))
            .get(&format!("{}{path}", self.base_url))
            .call().map_err(http_error)?
            .into_json::<Value>().map_err(|_| "Lokale Ollama stuurde geen geldige JSON".into())
    }

    /// Retrieve the currently resident models; error instead of assuming
    /// missing/broken status means the GPU is empty.
    fn resident(&self) -> Result<Vec<(String, u64)>, String> {
        let status = self.get_json("/api/ps")?;
        let models = status["models"].as_array().ok_or("Ollama gaf geen geldige modellenlijst (/api/ps)")?;
        models.iter().map(|m| {
            let name = m["name"].as_str().ok_or("Modelnaam ontbreekt in /api/ps")?;
            let bytes = m["size"].as_u64().ok_or("Modelgeheugen onbekend in /api/ps")?;
            Ok((name.to_string(), mib(bytes)))
        }).collect()
    }

    /// Estimate from Ollama's installed model size. This is NOT real VRAM:
    /// add 25% plus a 512-MiB KV/activation safety margin, then reconcile
    /// with actual loaded /api/ps size if available.
    fn estimate(&self, model: &str) -> Result<u64, String> {
        let tags = self.get_json("/api/tags")?;
        let models = tags["models"].as_array().ok_or("Ollama gaf geen geldige modelcatalogus")?;
        let info = models.iter().find(|m| m["name"].as_str() == Some(model))
            .ok_or("Model niet lokaal geïnstalleerd; download het eerst via AI Connect")?;
        let size = info["size"].as_u64().filter(|v| *v > 0).ok_or("Modelgrootte onbekend; geen veilige geheugenplanning mogelijk")?;
        Ok(mib(size).saturating_mul(5).saturating_div(4).saturating_add(512))
    }

    fn generate_local(&self, model: &str, req: &Request<'_>, format: Option<&Value>) -> Result<Completion, String> {
        let mut options = serde_json::Map::new();
        if let Some(t) = req.temperature {
            options.insert("temperature".into(), json!(t));
        }
        if let Some(n) = req.max_output_tokens {
            options.insert("num_predict".into(), json!(n));
        }
        // No automatic fallback: only the Ollama URL selected by the owner.
        let mut body = json!({
            "model": model, "system": req.system, "prompt": req.prompt,
            "stream": false, "options": options
        });
        if let Some(format) = format {
            // Local Ollama supports JSON-mode OR a JSON Schema in this field.
            // A response is still untrusted and validated by the Brain parser.
            body["format"] = format.clone();
        }
        let response = self.direct_agent(Duration::from_secs(req.timeout_secs.clamp(1, 600)))
            .post(&format!("{}/api/generate", self.base_url))
            .send_json(body).map_err(http_error)?
            .into_json::<Value>().map_err(|_| "Ollama gaf geen geldige JSON".to_string())?;
        let text = response["response"].as_str().filter(|s| !s.trim().is_empty())
            .ok_or("Ollama gaf geen tekst terug")?.trim().to_string();
        Ok(Completion {
            text,
            model: model.to_string(),
            input_tokens: response["prompt_eval_count"].as_u64().unwrap_or(0),
            output_tokens: response["eval_count"].as_u64().unwrap_or(0),
            provider_request_id: None,
        })
    }

    /// Caller MUST own the lock, have no outstanding requests for this
    /// model and hold explicit permission to sleep it.
    fn unload_verified(&self, model: &str) -> Result<(), String> {
        let response = self.direct_agent(Duration::from_secs(20))
            .post(&format!("{}/api/generate", self.base_url))
            .send_json(json!({"model": model, "keep_alive": 0, "stream": false}))
            .map_err(http_error)?
            .into_json::<Value>().map_err(|_| "Ollama unload stuurde geen JSON".to_string())?;
        if response["done"] != true {
            return Err("Ollama heeft het unload-verzoek niet bevestigd".into());
        }
        for _ in 0..MAX_SLEEP_CHECKS {
            if !self.resident()?.iter().any(|(name, _)| name == model) {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(100));
        }
        Err("Ollama houdt het model nog in het geheugen (/api/ps)".into())
    }

    /// Opt-in local inference: hold a per-data-directory cross-process lock,
    /// check hardware and Ollama residency, reserve one request, generate,
    /// optionally unload and VERIFY. Never evict another model automatically.
    ///
    /// Cancellation before submission avoids the request. Cancellation while
    /// blocking in Ollama cannot interrupt an in-flight HTTP generation;
    /// it is observed after response/timeout, before any sleep transition.
    pub fn generate(&self, hw: &Hardware, req: &Request<'_>, sleep_after: bool, cancelled: &AtomicBool) -> Result<RunOutcome, String> {
        self.generate_with_format(hw, req, sleep_after, cancelled, None)
    }

    /// Only for callers needing strict machine-readable JSON. Ollama receives
    /// format=json, and the caller still MUST validate schema and source facts.
    /// This has the same local-only lock, admission, no-fallback and stop rules.
    pub fn generate_json(&self, hw: &Hardware, req: &Request<'_>, sleep_after: bool, cancelled: &AtomicBool) -> Result<RunOutcome, String> {
        self.generate_with_format(hw, req, sleep_after, cancelled, Some(json!("json")))
    }

    /// Schema-constrained output for the isolated, explicitly enabled local
    /// Business Brain. A schema helps the model, but it does not certify facts.
    pub fn generate_structured(
        &self, hw: &Hardware, req: &Request<'_>, format: &Value,
        sleep_after: bool, cancelled: &AtomicBool,
    ) -> Result<RunOutcome, String> {
        if format["type"] != "object" || !format["properties"].is_object() {
            return Err("Ollama ontvangt alleen een expliciet objectschema".into());
        }
        self.generate_with_format(hw, req, sleep_after, cancelled, Some(format.clone()))
    }

    fn generate_with_format(&self, hw: &Hardware, req: &Request<'_>, sleep_after: bool, cancelled: &AtomicBool, format: Option<Value>) -> Result<RunOutcome, String> {
        if req.provider != "ollama" {
            return Err("Efficient Runtime ondersteunt uitsluitend expliciet gekozen lokale Ollama".into());
        }
        let model = ollama_beheer::check_name(req.model)?;
        if cancelled.load(Ordering::SeqCst) {
            return Err("Lokale AI-aanvraag geannuleerd".into());
        }
        let _lock = self.exclusive(cancelled)?;
        let estimate = self.estimate(&model)?;
        let resident = self.resident()?;
        // Ollama can be used outside ARNET: NEVER unload someone else's
        // model just to make space. Reject until the owner frees it.
        if resident.iter().any(|(name, _)| name != &model) {
            return Err("Ollama gebruikt al een ander model; geen automatische ontlading van externe sessies".into());
        }
        let allocated = resident.iter().find(|(name, _)| name == &model)
            .map(|(_, size)| *size).unwrap_or(0);
        let was_resident_before = resident.iter().any(|(name, _)| name == &model);
        let measured_estimate = estimate.max(allocated);
        let mut scheduler = AdmissionController::new(DeviceBudget::from_hardware(hw));
        let lease = scheduler.begin(&model, measured_estimate).map_err(|error| match error {
            AdmissionError::CapacityUnknown => "GPU/RAM onbekend: veilige lokale modelkeuze niet mogelijk".into(),
            AdmissionError::InsufficientCapacity { requested_mb, available_mb } => {
                format!("Model vereist ongeveer {requested_mb} MiB; budget is {available_mb} MiB")
            }
            other => format!("Lokale AI-planner weigerde het verzoek: {other:?}"),
        })?;
        if cancelled.load(Ordering::SeqCst) {
            scheduler.cancel(&lease);
            return Err("Lokale AI-aanvraag geannuleerd".into());
        }
        let generated = self.generate_local(&model, req, format.as_ref());
        // Request references remain until the HTTP response or timeout
        // finishes. Never free an active model even after a failed request.
        scheduler.finish(&lease);
        if cancelled.load(Ordering::SeqCst) {
            return Err("Lokale AI-aanvraag geannuleerd na antwoord van Ollama".into());
        }
        let completion = generated?;
        let sleep = if sleep_after && was_resident_before {
            // A third-party Ollama client may have loaded this exact model.
            // Without a durable owner registry, do not evict it.
            SleepStatus::Unconfirmed("Het model stond al geladen; ARNET ontlaadt geen mogelijk externe sessie".into())
        } else if sleep_after {
            match self.unload_verified(&model) {
                Ok(()) => {
                    scheduler.confirm_sleep(&model);
                    SleepStatus::Confirmed
                }
                Err(e) => SleepStatus::Unconfirmed(e),
            }
        } else {
            SleepStatus::NotRequested
        };
        Ok(RunOutcome { completion, estimated_reservation_mb: measured_estimate, sleep })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;
    use std::sync::atomic::AtomicBool;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("config"), data_dir: d.path().join("data") };
        (d, p)
    }

    fn hardware() -> Hardware {
        Hardware { ram_mb: Some(32_768), ..Hardware::default() }
    }

    fn reply(body: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".into())], body.to_string())
    }

    fn request<'a>(model: &'a str) -> Request<'a> {
        Request { provider: "ollama", model, system: "Test", prompt: "Hoi", timeout_secs: 3, ..Request::default() }
    }

    #[test]
    fn allows_only_direct_local_backend() {
        let (_d, p) = paths();
        for bad in [
            "https://localhost:11434", "http://localhost.evil:11434",
            "http://localhost@evil:11434", "http://127.0.0.1:0",
            "http://10.0.0.1:11434", "http://localhost:11434/api",
            "http://localhost:11434?token=abc", "http://localhost:xyz",
        ] {
            assert!(OllamaAdapter::new(&p, bad).is_err(), "{bad}");
        }
        assert!(OllamaAdapter::new(&p, "http://localhost:11434").is_ok());
        assert!(OllamaAdapter::new(&p, "http://127.0.0.1:11434/").is_ok());
    }

    #[test]
    fn rejects_redirects_to_external_providers_without_following_them() {
        let (url, seen) = server(vec![
            ("302 Found", vec![("Location", "https://external.example/models".to_string())], String::new()),
        ]);
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, &url).unwrap();
        assert!(adapter.generate(&hardware(), &request("small:q4"), false, &AtomicBool::new(false)).is_err());
        assert_eq!(seen.lock().unwrap().len(), 1, "redirect should not trigger more requests");
    }

    #[test]
    fn real_local_http_generation_with_verified_sleep() {
        let (url, seen) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[]})),
            reply(json!({"response":" Hallo lokaal ", "prompt_eval_count":13,"eval_count":7,"done":true})),
            reply(json!({"done":true})),
            reply(json!({"models":[]})),
        ]);
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, &url).unwrap();
        let result = adapter.generate(&hardware(), &request("small:q4"), true, &AtomicBool::new(false)).unwrap();
        assert_eq!(result.completion.text, "Hallo lokaal");
        assert_eq!((result.completion.input_tokens, result.completion.output_tokens), (13,7));
        assert_eq!(result.sleep, SleepStatus::Confirmed);
        let requests = seen.lock().unwrap();
        assert_eq!(requests.len(), 5);
        assert!(requests[2].2.contains("\"stream\":false"));
        assert!(requests[3].2.contains("\"keep_alive\":0"));
    }

    #[test]
    fn explicit_json_mode_is_sent_to_local_ollama_only_when_requested() {
        let (url, seen) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[]})),
            reply(json!({"response":"{\"vragen\":[]}", "prompt_eval_count":11,"eval_count":4})),
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[]})),
            reply(json!({"response":"normale tekst"})),
        ]);
        let (_d,p) = paths();
        let adapter = OllamaAdapter::new(&p,&url).unwrap();
        let json = adapter.generate_json(&hardware(), &request("small:q4"), false, &AtomicBool::new(false)).unwrap();
        assert!(json.completion.text.starts_with('{'));
        let plain = adapter.generate(&hardware(), &request("small:q4"), false, &AtomicBool::new(false)).unwrap();
        assert_eq!(plain.completion.text, "normale tekst");
        let logs = seen.lock().unwrap();
        assert!(logs[2].2.contains("\"format\":\"json\""));
        assert!(!logs[5].2.contains("\"format\""));
    }

    #[test]
    fn schema_mode_keeps_existing_local_security_and_sends_whole_schema() {
        let (url,seen) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[]})),
            reply(json!({"response":"{\"vragen\":[]}", "prompt_eval_count":11,"eval_count":4})),
        ]);
        let schema = json!({"type":"object",
            "properties":{"vragen":{"type":"array","items":{"type":"object"}}},
            "required":["vragen"],"additionalProperties":false});
        let (_d,p) = paths();
        let adapter=OllamaAdapter::new(&p,&url).unwrap();
        let outcome=adapter.generate_structured(
            &hardware(),&request("small:q4"),&schema,false,&AtomicBool::new(false)
        ).unwrap();
        assert_eq!(outcome.completion.text,"{\"vragen\":[]}");
        let recorded=seen.lock().unwrap();
        // The shared HTTP fixture records headers followed by a newline and
        // then the raw JSON body. Only parse the body, not HTTP headers.
        let raw=recorded[2].2.rsplit_once('\n').map_or(recorded[2].2.as_str(), |(_,body)| body);
        let payload:Value=serde_json::from_str(raw).unwrap();
        assert_eq!(payload["format"],schema);
        assert_eq!(payload["model"],"small:q4");
        assert_eq!(payload["stream"],false);
        assert!(adapter.generate_structured(
            &hardware(),&request("small:q4"),&json!({"type":"string"}),
            false,&AtomicBool::new(false)
        ).is_err());
        assert_eq!(recorded.len(),3,"invalid schema must not make a network request");
    }


    #[test]
    fn incomplete_unload_never_claims_sleep() {
        let (url, _) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[]})),
            reply(json!({"response":"antwoord","done":true})),
            reply(json!({"done":false})),
        ]);
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, &url).unwrap();
        let r = adapter.generate(&hardware(), &request("small:q4"), true, &AtomicBool::new(false)).unwrap();
        assert_eq!(r.completion.text, "antwoord");
        assert!(matches!(r.sleep, SleepStatus::Unconfirmed(_)));
    }

    #[test]
    fn foreign_resident_model_is_not_unloaded() {
        let (url, seen) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[{"name":"other","size":1_048_576_000u64}]})),
        ]);
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, &url).unwrap();
        let err = adapter.generate(&hardware(), &request("small:q4"), true, &AtomicBool::new(false)).unwrap_err();
        assert!(err.contains("ander model"));
        assert_eq!(seen.lock().unwrap().len(), 2, "no generate/unload requests are allowed");
    }

    #[test]
    fn already_resident_identical_model_is_not_evicted() {
        // Another local application may be using the exact same model.
        let (url, seen) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[{"name":"small:q4","size":1_500_000_000u64}]})),
            reply(json!({"response":"ok","done":true})),
        ]);
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, &url).unwrap();
        let r = adapter.generate(&hardware(), &request("small:q4"), true, &AtomicBool::new(false)).unwrap();
        assert_eq!(r.completion.text, "ok");
        assert!(matches!(r.sleep, SleepStatus::Unconfirmed(_)));
        assert_eq!(seen.lock().unwrap().len(), 3, "no unload request for a possibly foreign model");
    }

    #[test]
    fn cancelled_before_request_makes_no_network_calls() {
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, "http://localhost:11434").unwrap();
        assert!(adapter.generate(&hardware(), &request("small:q4"), true, &AtomicBool::new(true)).unwrap_err().contains("geannuleerd"));
        assert!(adapter.generate(&hardware(), &Request { provider:"openai", ..request("small:q4") }, false, &AtomicBool::new(false)).is_err());
    }

    #[test]
    fn lock_contention_only_accepts_genuine_busy_error_codes() {
        assert!(lock_contended(&std::io::Error::from(std::io::ErrorKind::WouldBlock)));
        assert!(!lock_contended(&std::io::Error::from(std::io::ErrorKind::PermissionDenied)));
    }

    #[cfg(windows)]
    #[test]
    fn windows_exclusive_lock_error_codes_mean_busy_not_permission_denied() {
        assert!(lock_contended(&std::io::Error::from_raw_os_error(33)));
        assert!(lock_contended(&std::io::Error::from_raw_os_error(32)));
        assert!(!lock_contended(&std::io::Error::from_raw_os_error(5)));
    }

    #[test]
    fn second_process_cannot_enter_while_first_holds_lock() {
        let (_d, p) = paths();
        let mut a = OllamaAdapter::new(&p, "http://localhost:11434").unwrap();
        let first = a.exclusive(&AtomicBool::new(false)).unwrap();
        a.max_wait = Duration::from_millis(80);
        let second = a.exclusive(&AtomicBool::new(false));
        assert!(second.as_ref().is_err_and(|e| e.contains("bezet")), "lock conflict should be classified as busy, got: {second:?}");
        drop(first);
        // Na het vrijgeven de gewone wachttijd: op een drukke CI-machine kan een gelijktijdig gestart
        // testproces de geërfde vergrendeling heel even vasthouden (CI 19-11, Linux).
        a.max_wait = Duration::from_secs(3);
        let again = a.exclusive(&AtomicBool::new(false));
        assert!(again.is_ok(), "lock should be free after release, got: {:?}", again.err());
    }

    #[test]
    fn no_auto_download_and_unknown_hardware_fail_closed() {
        let (url, seen) = server(vec![
            reply(json!({"models":[{"name":"small:q4","size":1_048_576_000u64}]})),
            reply(json!({"models":[]})),
        ]);
        let (_d, p) = paths();
        let adapter = OllamaAdapter::new(&p, &url).unwrap();
        let result = adapter.generate(&Hardware::default(), &request("small:q4"), false, &AtomicBool::new(false));
        assert!(result.unwrap_err().contains("onbekend"));
        assert_eq!(seen.lock().unwrap().len(), 2);
    }
}
