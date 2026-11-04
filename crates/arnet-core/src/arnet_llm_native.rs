//! ARNET LLM Native Engine — opt-in execution of an explicitly pinned llama.cpp CLI.
//!
//! This path needs neither Ollama nor a paid provider. It DOES require a
//! separately installed, checksum-verified llama-cli and GGUF model.
//! No downloader, trainer, public server or automatic agent routing is enabled.

use crate::efficient_runtime::{AdmissionController, DeviceBudget};
use crate::store::Paths;
use crate::studio_engine::Hardware;
use fs2::FileExt;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const MAX_INPUT_BYTES: usize = 64 * 1024;
const MAX_OUTPUT_BYTES: u64 = 1024 * 1024;
const WAIT_STEP: Duration = Duration::from_millis(25);
const MAX_LOCK_WAIT: Duration = Duration::from_secs(5);

#[derive(Clone, Debug)]
pub struct NativeConfig {
    /// The binary and model digests must come from an approved, trusted manifest.
    /// A user-facing installer with signature/digest verification is a later step.
    pub binary_sha256: String,
    pub model_name: String,
    pub model_sha256: String,
    /// Includes process startup and generation, not the time spent waiting
    /// for a cross-process inference lock or hashing GGUF on disk.
    pub timeout: Duration,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NativeResult {
    pub text: String,
    pub model: String,
    pub estimated_memory_mb: u64,
    /// llamacpp CLI currently does not provide structured token counts here.
    pub token_counts_available: bool,
}

#[derive(Clone)]
pub struct NativeEngine {
    paths: Paths,
    config: NativeConfig,
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn valid_model_name(name: &str) -> bool {
    name.len() > 5
        && name.len() <= 128
        && name.ends_with(".gguf")
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut input = File::open(path).map_err(|e| format!("ARNET LLM bestand niet beschikbaar: {e}"))?;
    let mut hash = Sha256::new();
    let mut buf = [0u8; 128 * 1024];
    loop {
        let n = input.read(&mut buf).map_err(|e| format!("Hashcontrole mislukt: {e}"))?;
        if n == 0 { break; }
        hash.update(&buf[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(""))
}

fn checked_file(root: &Path, candidate: &Path, digest: &str) -> Result<PathBuf, String> {
    let root = root.canonicalize().map_err(|_| "ARNET LLM map ontbreekt".to_string())?;
    let file = candidate.canonicalize().map_err(|_| "ARNET LLM bestand ontbreekt".to_string())?;
    if !file.starts_with(&root) || !file.is_file() {
        return Err("ARNET LLM weigert een bestand buiten de beheerde map".into());
    }
    if sha256_file(&file)? != digest.to_ascii_lowercase() {
        return Err("ARNET LLM SHA-256-controle mislukt; bestand is niet vertrouwd".into());
    }
    Ok(file)
}

#[cfg(windows)]
const BINARY_NAME: &str = "llama-cli.exe";
#[cfg(not(windows))]
const BINARY_NAME: &str = "llama-cli";

impl NativeEngine {
    pub fn new(paths: &Paths, config: NativeConfig) -> Result<Self, String> {
        if !is_sha256(&config.binary_sha256) || !is_sha256(&config.model_sha256) {
            return Err("ARNET LLM vereist vertrouwde SHA-256-controlegetallen".into());
        }
        if !valid_model_name(&config.model_name) {
            return Err("ARNET LLM vereist een veilige lokale .gguf-modelnaam".into());
        }
        if config.timeout < Duration::from_secs(1) || config.timeout > Duration::from_secs(600) {
            return Err("ARNET LLM timeout moet 1 tot 600 seconden zijn".into());
        }
        Ok(Self { paths: paths.clone(), config })
    }

    fn root(&self) -> PathBuf { self.paths.data_dir.join("arnet-llm") }

    fn paths_checked(&self) -> Result<(PathBuf, PathBuf, u64), String> {
        let root = self.root();
        let binary = checked_file(
            &root.join("bin"), &root.join("bin").join(BINARY_NAME), &self.config.binary_sha256
        )?;
        let model = checked_file(
            &root.join("models"), &root.join("models").join(&self.config.model_name), &self.config.model_sha256
        )?;
        let bytes = model.metadata().map_err(|_| "Modelgrootte onbekend".to_string())?.len();
        if bytes < 4 {
            return Err("GGUF-modelbestand is te klein".into());
        }
        let mut header = [0u8; 4];
        File::open(&model).map_err(|e| e.to_string())?
            .read_exact(&mut header).map_err(|e| e.to_string())?;
        if &header != b"GGUF" {
            return Err("Geen GGUF-modelbestand (ongeldige magic)".into());
        }
        Ok((binary, model, bytes))
    }

    /// Cross-process coordination with cooperating ARNET inference adapters.
    /// The operating system frees this lock if the current process crashes.
    fn acquire(&self, cancelled: &AtomicBool) -> Result<File, String> {
        fs::create_dir_all(&self.paths.data_dir).map_err(|e| format!("ARNET LLM lockmap: {e}"))?;
        let f = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(self.paths.data_dir.join("efficient-ollama.lock"))
            .map_err(|e| format!("ARNET LLM lockbestand: {e}"))?;
        let start = Instant::now();
        loop {
            if cancelled.load(Ordering::SeqCst) { return Err("ARNET LLM geannuleerd".into()); }
            match f.try_lock_exclusive() {
                Ok(()) => return Ok(f),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock
                    && start.elapsed() < MAX_LOCK_WAIT => thread::sleep(WAIT_STEP),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    return Err("ARNET LLM is bezig; geen extra GPU-verzoek gestart".into());
                }
                Err(e) => return Err(format!("ARNET LLM kon geen exclusieve lock verkrijgen: {e}")),
            }
        }
    }

    /// Run a native llama.cpp CLI subprocess with no network and no shell.
    /// Prompt and system text are passed as owner-private temporary files, not
    /// as visible command-line arguments. The subprocess owns its model memory
    /// and must exit before the reservation is treated as released.
    pub fn generate(
        &self,
        hw: &Hardware,
        system: &str,
        prompt: &str,
        output_tokens: u32,
        cancelled: &AtomicBool,
    ) -> Result<NativeResult, String> {
        if system.len().saturating_add(prompt.len()) > MAX_INPUT_BYTES || prompt.trim().is_empty() {
            return Err("ARNET LLM invoer is leeg of te groot (maximaal 64 KiB)".into());
        }
        if cancelled.load(Ordering::SeqCst) { return Err("ARNET LLM geannuleerd".into()); }
        let _lock = self.acquire(cancelled)?;
        let (binary, model, model_bytes) = self.paths_checked()?;
        let estimate_mb = (model_bytes / 1_048_576 + u64::from(model_bytes % 1_048_576 != 0))
            .saturating_mul(5).saturating_div(4).saturating_add(512);
        let mut control = AdmissionController::new(DeviceBudget::from_hardware(hw));
        let lease = control.begin(&self.config.model_name, estimate_mb)
            .map_err(|e| format!("ARNET LLM onvoldoende lokaal geheugen: {e:?}"))?;
        if cancelled.load(Ordering::SeqCst) {
            control.cancel(&lease);
            return Err("ARNET LLM geannuleerd".into());
        }
        let result = self.generate_verified(&binary, &model, hw, (system, prompt), output_tokens, cancelled);
        // With a separate llama-cli process, exiting (or killing and waiting)
        // ends process-owned allocations; no claim about external GPU usage.
        control.finish(&lease);
        result.map(|text| NativeResult {
            text, model: self.config.model_name.clone(),
            estimated_memory_mb: estimate_mb, token_counts_available: false
        })
    }

    fn generate_verified(
        &self,
        binary: &Path,
        model: &Path,
        _hw: &Hardware,
        prompt_parts: (&str, &str),
        output_tokens: u32,
        cancelled: &AtomicBool,
    ) -> Result<String, String> {
        let temp = tempfile::Builder::new().prefix("native-request-")
            .tempdir_in(&self.paths.data_dir)
            .map_err(|e| format!("Tijdelijke privémap kon niet worden gemaakt: {e}"))?;
        let prompt_file = temp.path().join("prompt.txt");
        let system_file = temp.path().join("system.txt");
        fs::write(&prompt_file, prompt_parts.1).map_err(|e| format!("Prompt kon niet worden opgeslagen: {e}"))?;
        fs::write(&system_file, prompt_parts.0).map_err(|e| format!("Instructie kon niet worden opgeslagen: {e}"))?;
        let output_file = temp.path().join("response.txt");
        let out = OpenOptions::new().create_new(true).write(true)
            .open(&output_file).map_err(|e| format!("Uitvoerbestand kon niet worden gemaakt: {e}"))?;

        let mut cmd = Command::new(binary);
        cmd.current_dir(binary.parent().ok_or("Ongeldige ARNET LLM runtime-map")?)
            .arg("-m").arg(model)
            .arg("-f").arg(&prompt_file)
            .arg("--system-prompt-file").arg(&system_file)
            .arg("--single-turn")
            .arg("--no-display-prompt")
            .arg("--simple-io")
            .arg("--no-show-timings")
            .arg("--color").arg("off")
            .arg("-n").arg(output_tokens.clamp(1, 8192).to_string())
            .arg("-c").arg("4096")
            // The bundled runtime is CPU-only. GPU detection must never enable
            // automatic offload on this path (including Windows CI runners).
            .arg("-ngl").arg("0")
            .stdin(Stdio::null())
            .stdout(Stdio::from(out))
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if cancelled.load(Ordering::SeqCst) { return Err("ARNET LLM geannuleerd".into()); }
        let mut child = cmd.spawn().map_err(|e| format!("ARNET LLM kon llama-cli niet starten: {e}"))?;
        let start = Instant::now();
        let exit = loop {
            if cancelled.load(Ordering::SeqCst) || start.elapsed() >= self.config.timeout {
                let _ = child.kill();
                let _ = child.wait();
                return Err(if cancelled.load(Ordering::SeqCst) {
                    "ARNET LLM geannuleerd; inference-proces beëindigd".into()
                } else {
                    "ARNET LLM timeout; inference-proces beëindigd".into()
                });
            }
            if fs::metadata(&output_file).map(|m| m.len() > MAX_OUTPUT_BYTES).unwrap_or(false) {
                let _ = child.kill();
                let _ = child.wait();
                return Err("ARNET LLM uitvoer te groot; inference-proces beëindigd".into());
            }
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => thread::sleep(WAIT_STEP),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("ARNET LLM processtatus onbekend: {e}"));
                }
            }
        };
        if !exit.success() {
            return Err(format!("ARNET LLM inference-proces stopte met status {exit}"));
        }
        if fs::metadata(&output_file).map_err(|e| e.to_string())?.len() > MAX_OUTPUT_BYTES {
            return Err("ARNET LLM uitvoer te groot".into());
        }
        let text = fs::read_to_string(&output_file)
            .map_err(|_| "ARNET LLM uitvoer is geen UTF-8".to_string())?;
        clean_cli_output(&text, prompt_parts.1)
    }
}

/// Removes terminal control codes. A backspace erases the previous character,
/// so the "Loading model..." spinner of llama-cli leaves no rubbish behind.
fn strip_control(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => {
                // ANSI escape: ESC [ ... final byte (@ to ~)
                if chars.peek() == Some(&'[') {
                    chars.next();
                    for n in chars.by_ref() {
                        if ('@'..='~').contains(&n) { break; }
                    }
                }
            }
            '\u{8}' => { out.pop(); }
            '\r' => {}
            '\n' | '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// The interactive llama-cli (b12038) prints a banner, the available commands and
/// an echo of the question ("> ...") on stdout, and exits with status 0 even when
/// the request fails ("Error: request ... exceeds the available context size").
/// Only the real answer may reach the user; a llama.cpp error is a failure, never
/// an answer (CLAUDE.md: mislukt is nooit geslaagd).
pub(crate) fn clean_cli_output(raw: &str, prompt: &str) -> Result<String, String> {
    let text = strip_control(raw);
    let banner = text.contains("available commands:") || text.trim_start().starts_with("Loading model");
    let body: &str = if !banner {
        &text
    } else {
        // The first line starting with "> " after the banner is the echoed question.
        let echo = text.match_indices("\n> ").map(|(i, _)| i + 1).next();
        match echo {
            None => "",
            Some(start) => {
                let after = &text[start + 2..];
                let question = prompt.replace("\r\n", "\n");
                let question = question.trim();
                if !question.is_empty() && after.starts_with(question) {
                    &after[question.len()..]
                } else {
                    after.split_once('\n').map(|(_, rest)| rest).unwrap_or("")
                }
            }
        }
    };
    let lines: Vec<&str> = body
        .lines()
        .filter(|l| {
            let t = l.trim();
            !(banner && (t == "Exiting..." || (t.starts_with("[ Prompt:") && t.ends_with(']'))))
        })
        .collect();
    let answer = lines.join("\n").trim().to_string();
    if banner {
        if let Some(first) = answer.lines().map(str::trim).find(|l| !l.is_empty()) {
            if first.starts_with("Error:") || first.starts_with("error:") {
                return Err(if answer.contains("exceeds the available context size") {
                    "De vraag met de instructies van de agent is te lang voor dit model (te kleine context). \
                     Kies een groter model of maak de vraag korter."
                        .to_string()
                } else {
                    let reason: String = answer.lines().take(2).collect::<Vec<_>>().join(" ").chars().take(200).collect();
                    format!("ARNET LLM gaf een fout in plaats van een antwoord: {reason}")
                });
            }
        }
    }
    if answer.is_empty() {
        return Err("ARNET LLM gaf geen antwoord".into());
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio_engine::Gpu;
    use std::sync::Arc;

    fn make_fixture(program: &str) -> (tempfile::TempDir, Paths, NativeConfig) {
        let home = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: home.path().join("cfg"), data_dir: home.path().join("data") };
        let root = paths.data_dir.join("arnet-llm");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("models")).unwrap();
        let binary = root.join("bin").join(BINARY_NAME);
        fs::write(&binary, program).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&binary, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let model = root.join("models").join("demo.gguf");
        fs::write(&model, b"GGUFfake_model_bytes").unwrap();
        let config = NativeConfig {
            binary_sha256: sha256_file(&binary).unwrap(),
            model_sha256: sha256_file(&model).unwrap(),
            model_name: "demo.gguf".into(),
            timeout: Duration::from_secs(3),
        };
        (home, paths, config)
    }

    fn hardware() -> Hardware {
        Hardware {
            ram_mb: Some(8_192),
            gpus: vec![Gpu { name: "RTX".into(), vendor: "nvidia".into(), vram_mb: Some(4_096) }],
            ..Hardware::default()
        }
    }

    #[test]
    fn require_pinned_hashes_and_safe_model_name() {
        let (_d, paths, mut config) = make_fixture("fake runtime");
        config.model_name = "../secrets.gguf".into();
        assert!(NativeEngine::new(&paths, config.clone()).is_err());
        config.model_name = "demo.gguf".into();
        config.binary_sha256 = "none".into();
        assert!(NativeEngine::new(&paths, config).is_err());
    }

    #[test]
    fn refuse_modified_binary_model_and_invalid_header() {
        let (_d, paths, config) = make_fixture("fake runtime");
        let engine = NativeEngine::new(&paths, config.clone()).unwrap();
        assert!(engine.paths_checked().is_ok());
        fs::write(paths.data_dir.join("arnet-llm/models/demo.gguf"), b"danger").unwrap();
        assert!(engine.paths_checked().unwrap_err().contains("SHA-256"));
        let mut modified = config;
        modified.model_sha256 = sha256_file(&paths.data_dir.join("arnet-llm/models/demo.gguf")).unwrap();
        let engine = NativeEngine::new(&paths, modified).unwrap();
        assert!(engine.paths_checked().unwrap_err().contains("GGUF"));
    }

    #[cfg(unix)]
    #[test]
    fn native_cli_works_without_ollama_and_does_not_expose_prompt_as_arg() {
        let script = "#!/bin/sh\nfor x in \"$@\"; do if [ \"$x\" = 'PRIVATE_INPUT' ]; then exit 12; fi; done\nprintf 'ArnetLLM antwoord\\n'\n";
        let (_d, paths, config) = make_fixture(script);
        let engine = NativeEngine::new(&paths, config).unwrap();
        let result = engine.generate(&hardware(), "system", "PRIVATE_INPUT", 32, &AtomicBool::new(false)).unwrap();
        assert_eq!(result.text, "ArnetLLM antwoord");
        assert_eq!(result.model, "demo.gguf");
        assert!(!result.token_counts_available);
        let dir = paths.data_dir.read_dir().unwrap();
        assert!(!dir.filter_map(Result::ok).any(|d| d.file_name().to_string_lossy().starts_with("native-request-")));
    }

    #[cfg(unix)]
    #[test]
    fn cancel_terminates_native_process() {
        let script = "#!/bin/sh\nexec sleep 5\n";
        let (_d, paths, config) = make_fixture(script);
        let engine = NativeEngine::new(&paths, config).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let cloned = stop.clone();
        let thread = thread::spawn(move || {
            thread::sleep(Duration::from_millis(150));
            cloned.store(true, Ordering::SeqCst);
        });
        let start = Instant::now();
        let err = engine.generate(&hardware(), "", "hi", 16, &stop).unwrap_err();
        thread.join().unwrap();
        assert!(err.contains("geannuleerd"));
        assert!(start.elapsed() < Duration::from_secs(3));
    }

    #[cfg(unix)]
    #[test]
    fn native_timeout_kills_process_and_removes_private_request() {
        let script = "#!/bin/sh\nexec sleep 5\n";
        let (_d, paths, mut config) = make_fixture(script);
        config.timeout = Duration::from_secs(1);
        let engine = NativeEngine::new(&paths, config).unwrap();
        let err = engine.generate(&hardware(), "", "hi", 16, &AtomicBool::new(false)).unwrap_err();
        assert!(err.contains("timeout"));
        assert!(!paths.data_dir.read_dir().unwrap()
            .filter_map(Result::ok)
            .any(|d| d.file_name().to_string_lossy().starts_with("native-request-")));
    }

    /// Exact stdout of the pinned llama-cli b12038 on Windows (GitHub run 41847974315):
    /// banner, echoed question and an error, with exit status 0.
    const B12038_CONTEXT_ERROR: &str = "Loading model... |\u{8}-\u{8}\\\u{8} \n\n\u{2584}\u{2584} \u{2584}\u{2584}\n\nbuild      : b12038-a7a490a49\nmodel      : \\\\?\\C:\\x\\stories15M-q4_0.gguf\nmodalities : text\nusing custom system prompt\n\navailable commands:\n  /exit or Ctrl+C     stop or exit\n  /glob <pattern>     add text files using globbing pattern\n\n\n> Reply briefly: the Sun is a star.\nError: request (170 tokens) exceeds the available context size (128 tokens), try increasing it\n\n\nExiting...\n";

    #[test]
    fn llama_cli_context_error_is_a_failure_not_an_answer() {
        let err = clean_cli_output(B12038_CONTEXT_ERROR, "Reply briefly: the Sun is a star.").unwrap_err();
        assert!(err.contains("te lang"), "{err}");
        let other = B12038_CONTEXT_ERROR.replace(
            "Error: request (170 tokens) exceeds the available context size (128 tokens), try increasing it",
            "Error: failed to decode",
        );
        assert!(clean_cli_output(&other, "Reply briefly: the Sun is a star.").unwrap_err().contains("failed to decode"));
    }

    #[test]
    fn llama_cli_banner_and_echo_are_removed_from_the_answer() {
        let ok = B12038_CONTEXT_ERROR.replace(
            "Error: request (170 tokens) exceeds the available context size (128 tokens), try increasing it",
            "\u{1b}[0mThe Sun is a star.\n> Not an echo: a quote in the answer.",
        ).replace("Exiting...\n", "[ Prompt: 812.3 t/s | Generation: 95.1 t/s ]\n\nExiting...\n");
        assert_eq!(
            clean_cli_output(&ok, "Reply briefly: the Sun is a star.").unwrap(),
            "The Sun is a star.\n> Not an echo: a quote in the answer."
        );
        // Multi-line question echoed in full; Windows line endings.
        let multi = "available commands:\n  /exit\n\n> regel een\r\nregel twee\nAntwoord\r\n\nExiting...\n";
        assert_eq!(clean_cli_output(multi, "regel een\r\nregel twee").unwrap(), "Antwoord");
        // Banner without any answer: nothing to show.
        assert!(clean_cli_output("Loading model...\navailable commands:\n  /exit\n\nExiting...\n", "x").is_err());
        // Plain output (older CLI or test fixture) stays as it is.
        assert_eq!(clean_cli_output("  ArnetLLM antwoord\n", "x").unwrap(), "ArnetLLM antwoord");
        assert_eq!(clean_cli_output("Error: dit is een gewoon antwoord", "x").unwrap(), "Error: dit is een gewoon antwoord");
    }

    #[test]
    fn unknown_hardware_fails_closed() {
        let (_d, paths, config) = make_fixture("fake runtime");
        let engine = NativeEngine::new(&paths, config).unwrap();
        let err = engine.generate(&Hardware::default(), "", "hi", 16, &AtomicBool::new(false)).unwrap_err();
        assert!(err.contains("CapacityUnknown"));
    }
}
