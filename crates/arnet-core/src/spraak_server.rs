//! whisper-server als blijvend proces voor gesprekken met ARIA (B176).
//!
//! whisper-cli start voor elke vraag opnieuw en laadt het taalmodel opnieuw (gemeten: 0,2–0,4 s plus
//! het opstarten). whisper-server (MIT, uit dezelfde whisper.cpp-versie) houdt het model geladen en
//! luistert alleen op 127.0.0.1, op een vrije poort. Eén vraag tegelijk (geen overbelasting), na
//! 10 minuten zonder gebruik stopt hij weer (geheugen vrij). Lukt iets niet, dan valt de kern terug op
//! whisper-cli; geluid gaat nooit naar internet.

use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::spraak::SttPlan;

/// Na zoveel stilte stopt de server (model uit het geheugen).
pub const IDLE: Duration = Duration::from_secs(10 * 60);
/// Zo lang mag het laden van het model duren.
const START_TIMEOUT: Duration = Duration::from_secs(30);

struct Running {
    child: Child,
    port: u16,
    model: PathBuf,
    threads: usize,
    last_used: Instant,
}

static SERVER: Mutex<Option<Running>> = Mutex::new(None);
static REAPER: std::sync::Once = std::sync::Once::new();

/// Meegeleverde whisper-server: de snelle variant met AVX2 als dat kan, anders de basisvariant.
pub fn server_bin(dir: &Path) -> Option<PathBuf> {
    let exe = std::env::consts::EXE_SUFFIX;
    let mut names = Vec::new();
    if crate::subtitles::has_avx2() {
        names.push(format!("whisper-server-avx2{exe}"));
    }
    names.push(format!("whisper-server-basis{exe}"));
    names.push(format!("whisper-server{exe}"));
    names.into_iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

fn free_port() -> Result<u16, String> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Geen vrije poort: {e}"))?;
    l.local_addr().map(|a| a.port()).map_err(|e| e.to_string())
}

fn alive(r: &mut Running) -> bool {
    matches!(r.child.try_wait(), Ok(None))
}

fn kill(mut r: Running) {
    let _ = r.child.kill();
    let _ = r.child.wait();
}

fn start(bin: &Path, plan: &SttPlan) -> Result<Running, String> {
    let port = free_port()?;
    let mut child = crate::proces::stil(bin)
        .args(["-m", &plan.model.to_string_lossy(), "--host", "127.0.0.1", "--port", &port.to_string(), "-t", &plan.threads.to_string(), "-nt"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("whisper-server kon niet starten: {e}"))?;
    let http = crate::http::agent(Duration::from_secs(2));
    let deadline = Instant::now() + START_TIMEOUT;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("whisper-server stopte meteen ({status})"));
        }
        if http.get(&format!("http://127.0.0.1:{port}/")).call().is_ok() {
            break;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("whisper-server werd niet op tijd klaar".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    REAPER.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(30));
            stop_if_idle(IDLE);
        });
    });
    Ok(Running { child, port, model: plan.model.clone(), threads: plan.threads, last_used: Instant::now() })
}

/// Multipart-formulier voor /inference (alleen velden die whisper-server kent).
pub fn form(boundary: &str, wav: &[u8], plan: &SttPlan, lang: &str) -> Vec<u8> {
    let mut body = Vec::with_capacity(wav.len() + 1024);
    let mut field = |name: &str, value: &str| {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes());
    };
    let lang = if ["nl", "en", "ar", "auto"].contains(&lang) { lang } else { "auto" };
    field("language", lang);
    field("response_format", "json");
    field("no_timestamps", "true");
    field("suppress_nst", "true");
    let (beam, best) = if plan.greedy { ("1", "1") } else { ("5", "5") };
    field("beam_size", beam);
    field("best_of", best);
    field("audio_ctx", &plan.audio_ctx.to_string());
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"opname.wav\"\r\nContent-Type: audio/wav\r\n\r\n").as_bytes());
    body.extend_from_slice(wav);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

/// Tekst uit het antwoord van whisper-server.
pub fn parse_reply(json: &serde_json::Value) -> Result<String, String> {
    if let Some(e) = json.get("error").and_then(|e| e.as_str()) {
        return Err(format!("whisper-server: {e}"));
    }
    json.get("text").and_then(|t| t.as_str()).map(str::to_string).ok_or_else(|| "whisper-server gaf geen tekst".into())
}

/// Opname (al voorbereid: 16 kHz mono WAV) naar tekst via de blijvende server. Houdt de server vast
/// tijdens de vraag: zo loopt er nooit meer dan één tegelijk.
pub fn transcribe(bin: &Path, plan: &SttPlan, wav: &[u8], lang: &str) -> Result<String, String> {
    let mut guard = SERVER.lock().map_err(|_| "whisper-server: interne fout".to_string())?;
    let reuse = guard.as_mut().is_some_and(|r| alive(r) && r.model == plan.model && r.threads == plan.threads);
    if !reuse {
        if let Some(old) = guard.take() {
            kill(old);
        }
        *guard = Some(start(bin, plan)?);
    }
    let r = guard.as_mut().expect("server is net gestart");
    let boundary = format!("arnet{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let body = form(&boundary, wav, plan, lang);
    let result = crate::http::agent(Duration::from_secs(120))
        .post(&format!("http://127.0.0.1:{}/inference", r.port))
        .set("Content-Type", &format!("multipart/form-data; boundary={boundary}"))
        .send_bytes(&body);
    r.last_used = Instant::now();
    match result {
        Ok(resp) => {
            let json: serde_json::Value = resp.into_json().map_err(|e| format!("whisper-server: onleesbaar antwoord ({e})"))?;
            parse_reply(&json)
        }
        Err(e) => {
            // Bij een fout de server opnieuw laten starten bij de volgende vraag.
            if let Some(old) = guard.take() {
                kill(old);
            }
            Err(format!("whisper-server gaf geen antwoord: {e}"))
        }
    }
}

/// Stopt de server als hij langer dan `idle` niet gebruikt is.
pub fn stop_if_idle(idle: Duration) {
    if let Ok(mut guard) = SERVER.try_lock() {
        if guard.as_ref().is_some_and(|r| r.last_used.elapsed() >= idle) {
            if let Some(old) = guard.take() {
                kill(old);
            }
        }
    }
}

/// Stopt de server (bij afsluiten van de app).
pub fn stop() {
    if let Ok(mut guard) = SERVER.lock() {
        if let Some(old) = guard.take() {
            kill(old);
        }
    }
}

/// Draait er nu een server? (voor de diagnose)
pub fn running() -> bool {
    SERVER.try_lock().map(|mut g| g.as_mut().is_some_and(alive)).unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(greedy: bool, ctx: u32) -> SttPlan {
        SttPlan { model: PathBuf::from("m.bin"), model_id: "small", greedy, audio_ctx: ctx, threads: 4 }
    }

    #[test]
    fn formulier_bevat_alleen_bekende_velden_en_het_geluid() {
        let body = form("B", b"RIFFxx", &plan(true, 278), "nl");
        let text = String::from_utf8_lossy(&body);
        for f in ["language\"\r\n\r\nnl", "beam_size\"\r\n\r\n1", "best_of\"\r\n\r\n1", "audio_ctx\"\r\n\r\n278", "response_format\"\r\n\r\njson", "filename=\"opname.wav\""] {
            assert!(text.contains(f), "{f} ontbreekt");
        }
        assert!(text.ends_with("RIFFxx\r\n--B--\r\n"));
        let nauw = String::from_utf8_lossy(&form("B", b"x", &plan(false, 0), "xx")).to_string();
        assert!(nauw.contains("beam_size\"\r\n\r\n5") && nauw.contains("language\"\r\n\r\nauto"));
    }

    #[test]
    fn antwoord_lezen() {
        assert_eq!(parse_reply(&serde_json::json!({"text": " Hallo."})).unwrap(), " Hallo.");
        assert!(parse_reply(&serde_json::json!({"error": "failed to read WAV"})).unwrap_err().contains("failed"));
        assert!(parse_reply(&serde_json::json!({})).is_err());
    }

    #[test]
    fn zonder_meegeleverde_server_geen_server() {
        let d = tempfile::tempdir().unwrap();
        assert!(server_bin(d.path()).is_none());
        std::fs::write(d.path().join(format!("whisper-server-basis{}", std::env::consts::EXE_SUFFIX)), b"").unwrap();
        assert!(server_bin(d.path()).is_some());
    }

    /// Echte whisper-server (alleen als ARNET_TEST_WHISPER_SERVER, ARNET_TEST_WHISPER_MODEL en
    /// ARNET_TEST_WHISPER_WAV gezet zijn): model één keer laden, twee vragen, dan stoppen.
    #[test]
    fn echte_server_als_beschikbaar() {
        let (Some(bin), Some(model), Some(wav)) = (
            std::env::var_os("ARNET_TEST_WHISPER_SERVER"),
            std::env::var_os("ARNET_TEST_WHISPER_MODEL"),
            std::env::var_os("ARNET_TEST_WHISPER_WAV"),
        ) else {
            return;
        };
        let wav = std::fs::read(wav).unwrap();
        let p = SttPlan { model: PathBuf::from(model), model_id: "small", greedy: true, audio_ctx: 400, threads: crate::spraak::stt_threads() };
        let a = transcribe(Path::new(&bin), &p, &wav, "nl").unwrap();
        let t = Instant::now();
        let b = transcribe(Path::new(&bin), &p, &wav, "nl").unwrap();
        eprintln!("tweede vraag (model al geladen): {:?}: {b}", t.elapsed());
        assert_eq!(a, b);
        assert!(running());
        stop();
        assert!(!running());
    }
}
