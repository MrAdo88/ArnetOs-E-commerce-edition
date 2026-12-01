//! whisper-server als blijvend proces voor gesprekken met ARIA (B177).
//!
//! whisper-cli start voor elke vraag opnieuw en laadt het taalmodel opnieuw (gemeten: 0,2–0,4 s plus
//! het opstarten). whisper-server (MIT, uit dezelfde whisper.cpp-versie) houdt het model geladen en
//! luistert alleen op 127.0.0.1, op een vrije poort. Eén vraag tegelijk (geen overbelasting), na
//! 10 minuten zonder gebruik stopt hij weer (geheugen vrij). Lukt iets niet, dan valt de kern terug op
//! whisper-cli; geluid gaat nooit naar internet.
//!
//! Videokaart (B183): staat `voice_stt_gpu` aan, dan gebruikt de kern de Vulkan-variant
//! (`whisper-server-vulkan`, Windows en Linux) of Metal (in het Mac-programma voor Apple-chips).
//! Zonder videokaart rekent whisper.cpp vanzelf op de processor; start de Vulkan-variant niet (bijv.
//! geen Vulkan-stuurprogramma), dan neemt de gewone variant het over en probeert de kern het deze
//! sessie niet opnieuw. Of de videokaart echt rekent, leest de kern uit de eigen melding van whisper.

use std::path::{Path, PathBuf};
use std::io::BufRead;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::spraak::SttPlan;

/// Na zoveel stilte stopt de server (model uit het geheugen).
pub const IDLE: Duration = Duration::from_secs(10 * 60);
/// Zo lang mag het laden van het model duren.
const START_TIMEOUT: Duration = Duration::from_secs(30);

struct Running {
    child: Child,
    port: u16,
    bin: PathBuf,
    model: PathBuf,
    threads: usize,
    gpu: bool,
    /// whisper meldde "using <videokaart> backend".
    on_gpu: Arc<AtomicBool>,
    last_used: Instant,
}

/// De Vulkan-variant wilde niet starten: deze sessie niet opnieuw proberen.
static GPU_FAILED: AtomicBool = AtomicBool::new(false);

static SERVER: Mutex<Option<Running>> = Mutex::new(None);
static REAPER: std::sync::Once = std::sync::Once::new();

/// Meegeleverde whisper-server: met `gpu` eerst de Vulkan-variant (als die er is en niet eerder
/// faalde), daarna de snelle variant met AVX2 als dat kan, anders de basisvariant.
pub fn server_bin(dir: &Path, gpu: bool) -> Option<PathBuf> {
    let exe = std::env::consts::EXE_SUFFIX;
    let mut names = Vec::new();
    if gpu && !GPU_FAILED.load(Ordering::Relaxed) {
        names.push(format!("whisper-server-vulkan{exe}"));
    }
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

/// Regel uit de meldingen van whisper: rekent hij op een videokaart?
pub fn gpu_line(line: &str) -> Option<bool> {
    if line.contains("whisper_backend_init_gpu: using") {
        Some(true)
    } else if line.contains("whisper_backend_init_gpu: no GPU found") {
        Some(false)
    } else {
        None
    }
}

fn is_vulkan(bin: &Path) -> bool {
    bin.file_stem().is_some_and(|n| n.to_string_lossy().ends_with("-vulkan"))
}

fn start(bin: &Path, plan: &SttPlan) -> Result<Running, String> {
    let port = free_port()?;
    let mut args = vec!["-m".to_string(), plan.model.to_string_lossy().into_owned(), "--host".into(), "127.0.0.1".into(), "--port".into(), port.to_string(), "-t".into(), plan.threads.to_string(), "-nt".into()];
    if !plan.gpu {
        args.push("-ng".into());
    }
    let mut child = crate::proces::stil(bin)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("whisper-server kon niet starten: {e}"))?;
    // Meldingen blijven lezen (anders loopt de pijp vol) en onthouden of de videokaart rekent.
    let on_gpu = Arc::new(AtomicBool::new(false));
    if let Some(err) = child.stderr.take() {
        let flag = on_gpu.clone();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                if let Some(g) = gpu_line(&line) {
                    flag.store(g, Ordering::Relaxed);
                }
            }
        });
    }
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
    Ok(Running { child, port, bin: bin.to_path_buf(), model: plan.model.clone(), threads: plan.threads, gpu: plan.gpu, on_gpu, last_used: Instant::now() })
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
    // B371: eigen woorden als hint (per vraag; de server neemt hem niet mee naar de volgende vraag).
    field("prompt", &plan.prompt);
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
    ask(bin, plan, wav, lang).map(|(t, _)| t)
}

/// Zoals `transcribe`, maar kiest zelf de variant in `dir` (videokaart volgens het plan) en valt bij
/// een Vulkan-variant die niet start terug op de gewone. Geeft ook terug of de videokaart rekende.
pub fn transcribe_in(dir: &Path, plan: &SttPlan, wav: &[u8], lang: &str) -> Result<(String, bool), String> {
    let bin = server_bin(dir, plan.gpu).ok_or("whisper-server ontbreekt")?;
    match ask(&bin, plan, wav, lang) {
        Err(e) if is_vulkan(&bin) => {
            eprintln!("whisper-server (videokaart): {e}; verder op de processor");
            GPU_FAILED.store(true, Ordering::Relaxed);
            let cpu = server_bin(dir, false).ok_or("whisper-server ontbreekt")?;
            ask(&cpu, plan, wav, lang)
        }
        other => other,
    }
}

fn ask(bin: &Path, plan: &SttPlan, wav: &[u8], lang: &str) -> Result<(String, bool), String> {
    let mut guard = SERVER.lock().map_err(|_| "whisper-server: interne fout".to_string())?;
    let reuse = guard.as_mut().is_some_and(|r| alive(r) && r.bin == bin && r.model == plan.model && r.threads == plan.threads && r.gpu == plan.gpu);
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
            parse_reply(&json).map(|t| (t, r.on_gpu.load(Ordering::Relaxed)))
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
        SttPlan { prompt: String::new(), model: PathBuf::from("m.bin"), model_id: "small", greedy, audio_ctx: ctx, threads: 4, gpu: false }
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
        // B371: de hint gaat mee als veld "prompt" (leeg = geen hint).
        let hinted = String::from_utf8_lossy(&form("B", b"x", &SttPlan { prompt: "Woorden: Lumora lamp.".into(), ..plan(true, 0) }, "nl")).to_string();
        assert!(hinted.contains("name=\"prompt\"\r\n\r\nWoorden: Lumora lamp.\r\n"));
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
        assert!(server_bin(d.path(), false).is_none());
        std::fs::write(d.path().join(format!("whisper-server-basis{}", std::env::consts::EXE_SUFFIX)), b"").unwrap();
        assert!(server_bin(d.path(), false).is_some());
    }

    /// GPU_FAILED is gedeeld: tests die hem gebruiken lopen na elkaar.
    static GPU_TEST: Mutex<()> = Mutex::new(());

    #[test]
    fn videokaart_variant_alleen_als_gevraagd_en_aanwezig() {
        let _l = GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        GPU_FAILED.store(false, Ordering::Relaxed);
        let exe = std::env::consts::EXE_SUFFIX;
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(format!("whisper-server-basis{exe}")), b"").unwrap();
        // Gevraagd maar niet meegeleverd: gewoon de processorvariant.
        assert!(!is_vulkan(&server_bin(d.path(), true).unwrap()));
        std::fs::write(d.path().join(format!("whisper-server-vulkan{exe}")), b"").unwrap();
        assert!(is_vulkan(&server_bin(d.path(), true).unwrap()));
        assert!(!is_vulkan(&server_bin(d.path(), false).unwrap()));
    }

    #[test]
    fn melding_van_whisper_zegt_of_de_videokaart_rekent() {
        assert_eq!(gpu_line("whisper_backend_init_gpu: using Vulkan0 backend"), Some(true));
        assert_eq!(gpu_line("whisper_backend_init_gpu: using MTL0 backend"), Some(true));
        assert_eq!(gpu_line("whisper_backend_init_gpu: no GPU found"), Some(false));
        assert_eq!(gpu_line("whisper_init_with_params_no_state: use gpu    = 1"), None);
    }

    /// Vulkan-variant die niet kan starten (kapot programma): de kern valt terug op de gewone variant
    /// en probeert de videokaart deze sessie niet opnieuw. Alleen met een echte whisper-server.
    #[test]
    fn kapotte_videokaart_variant_valt_terug() {
        let (Some(srv), Some(model), Some(wav)) = (
            std::env::var_os("ARNET_TEST_WHISPER_SERVER"),
            std::env::var_os("ARNET_TEST_WHISPER_MODEL"),
            std::env::var_os("ARNET_TEST_WHISPER_WAV"),
        ) else {
            return;
        };
        let _l = GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        GPU_FAILED.store(false, Ordering::Relaxed);
        let exe = std::env::consts::EXE_SUFFIX;
        let d = tempfile::tempdir().unwrap();
        std::fs::copy(&srv, d.path().join(format!("whisper-server-basis{exe}"))).unwrap();
        let kapot = d.path().join(format!("whisper-server-vulkan{exe}"));
        std::fs::write(&kapot, b"geen programma").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&kapot, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let p = SttPlan { prompt: String::new(), model: PathBuf::from(model), model_id: "small", greedy: true, audio_ctx: 400, threads: crate::spraak::stt_threads(), gpu: true };
        let (text, on_gpu) = transcribe_in(d.path(), &p, &std::fs::read(wav).unwrap(), "nl").unwrap();
        assert!(!text.trim().is_empty());
        assert!(!on_gpu);
        assert!(!is_vulkan(&server_bin(d.path(), true).unwrap()), "na een fout niet opnieuw de videokaart");
        GPU_FAILED.store(false, Ordering::Relaxed);
        stop();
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
        let p = SttPlan { prompt: String::new(), model: PathBuf::from(model), model_id: "small", greedy: true, audio_ctx: 400, threads: crate::spraak::stt_threads(), gpu: false };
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
