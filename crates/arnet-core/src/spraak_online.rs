//! Online spraakherkenning via OpenAI (spraakplan fase 7, B388).
//!
//! Alleen als de gebruiker het zelf aanzet (Voice Studio → Snelheid van gesprekken → "Online herkenning
//! (OpenAI)"); standaard uit, en alleen met een OpenAI-sleutel in de keyring. De opname gaat dan naar de
//! transcriptie-API van OpenAI (`POST {openai}/v1/audio/transcriptions`, multipart). Mislukt dat (geen
//! internet, sleutel geweigerd, geen tegoed, time-out), dan neemt de lokale herkenning het over en zegt
//! `Transcript` eerlijk wat er misging (`spraak::transcribe_auto`).
//!
//! Geld (CLAUDE.md): een harde maandgrens in minuten opname (`voice_stt_online_max_min`, standaard 60) die
//! nooit wordt overschreden, zoals de tekengrens van ElevenLabs. Na een geweigerde sleutel (401/403) of
//! "geen tegoed" (429) probeert ARNET het 10 minuten niet opnieuw. "Hey ARIA" en de tussenstukken van het
//! meeschrijven gaan nooit online (de aanroeper vraagt dan `only_local`).
//!
//! Logboek: elke echte aanvraag één regel (wie/wat/wanneer, nooit de tekst, de opname of de sleutel); een
//! pauze geeft één regel, niet één per vraag. De sleutel gaat alleen in de Authorization-header.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::store::{Paths, Settings};

/// Zelfde sleutel als de OpenAI-koppeling voor de AI (`ai.rs`): één sleutel per aanbieder.
pub const SECRET: &str = "openai_api_key";
/// Standaardmodel: het kleinste transcriptiemodel van OpenAI.
pub const DEFAULT_MODEL: &str = "gpt-4o-mini-transcribe";
/// Transcriptiemodellen van OpenAI die ARNET kent.
pub const MODELS: [&str; 3] = ["gpt-4o-mini-transcribe", "gpt-4o-transcribe", "whisper-1"];
/// Grootste bestand dat OpenAI aanneemt (25 MB, documentatie van OpenAI). Opnames in ARNET zijn hooguit
/// 2 minuten (±3,8 MB), dus dit is een vangnet.
pub const MAX_BYTES: usize = 25 * 1024 * 1024;
/// Hoe lang ARNET hooguit op OpenAI wacht; daarna de lokale herkenning.
pub const TIMEOUT: Duration = Duration::from_secs(20);
/// Zo lang niet online na een geweigerde sleutel of "geen tegoed".
pub const PAUSE: Duration = Duration::from_secs(10 * 60);
/// Hoogste maandgrens die je kunt instellen (minuten).
pub const MAX_LIMIT_MIN: u32 = 10_000;
/// Langste hint met eigen woorden (zoals de Whisper-hint, `spraakwoorden::MAX_HINT_CHARS`).
const MAX_PROMPT_CHARS: usize = crate::spraakwoorden::MAX_HINT_CHARS;
pub const LOCAL_ONLY: &str = "\"alleen gratis AI op deze computer\" staat aan; niets naar internet gestuurd";

pub fn valid_model(id: &str) -> bool {
    MODELS.contains(&id)
}

/// Het model uit de instellingen, of het standaardmodel als het veld leeg is.
pub fn model(settings: &Settings) -> &str {
    if settings.voice_stt_online_model.is_empty() { DEFAULT_MODEL } else { &settings.voice_stt_online_model }
}

/// Mag ARNET deze opname naar OpenAI sturen? Zo niet: de reden in gewone taal (komt in de stemdiagnose).
/// `key` is de sleutel uit de keyring (of `None`).
pub fn allowed(settings: &Settings, key: Option<&str>) -> Result<(), String> {
    if !settings.voice_stt_online {
        return Err("online herkenning staat uit".into());
    }
    if settings.ai_local_only {
        return Err(LOCAL_ONLY.into());
    }
    if key.is_none_or(|k| k.trim().is_empty()) {
        return Err("geen OpenAI-sleutel in de keyring; niets verstuurd".into());
    }
    Ok(())
}

// --- Verbruik per maand (zoals elevenlabs::usage: kalendermaand in lokale tijd) ---

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Usage {
    /// "2026-11"
    pub month: String,
    /// Seconden opname die deze maand naar OpenAI gingen (gelukt, of time-out: mogelijk gerekend).
    pub seconds: f64,
}

fn usage_file(paths: &Paths) -> PathBuf {
    paths.data_dir.join("openai-spraak-verbruik.json")
}

fn this_month() -> String {
    chrono::Local::now().format("%Y-%m").to_string()
}

/// Verbruik van deze maand (een nieuwe maand begint bij 0).
pub fn usage(paths: &Paths) -> Usage {
    let month = this_month();
    std::fs::read_to_string(usage_file(paths))
        .ok()
        .and_then(|s| serde_json::from_str::<Usage>(&s).ok())
        .filter(|u| u.month == month)
        .unwrap_or(Usage { month, seconds: 0.0 })
}

fn add_usage(paths: &Paths, secs: f32) {
    let mut u = usage(paths);
    u.seconds += secs.max(0.0) as f64;
    let saved = std::fs::create_dir_all(&paths.data_dir)
        .map_err(|e| e.to_string())
        .and_then(|_| serde_json::to_string(&u).map_err(|e| e.to_string()))
        .and_then(|s| std::fs::write(usage_file(paths), s).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        eprintln!("Verbruik online spraakherkenning niet bewaard: {e}");
    }
}

fn minutes(secs: f64) -> String {
    format!("{:.1}", secs / 60.0).replace('.', ",")
}

/// Past deze opname nog binnen de maandgrens? Zo niet: de reden.
pub fn within_limit(paths: &Paths, settings: &Settings, secs: f32) -> Result<(), String> {
    let used = usage(paths).seconds;
    let max = settings.voice_stt_online_max_min as f64 * 60.0;
    if used + secs as f64 > max {
        return Err(format!("maandgrens online herkenning bereikt ({} van {} min); niets verstuurd", minutes(used), settings.voice_stt_online_max_min));
    }
    Ok(())
}

// --- Pauze na een geweigerde sleutel of "geen tegoed" (in het geheugen, per datamap) ---

static PAUSES: Mutex<Vec<(PathBuf, Instant, String)>> = Mutex::new(Vec::new());

fn paused(paths: &Paths) -> Option<(u64, String)> {
    let mut p = PAUSES.lock().ok()?;
    p.retain(|(_, until, _)| *until > Instant::now());
    p.iter().find(|(d, _, _)| *d == paths.data_dir).map(|(_, until, why)| (until.saturating_duration_since(Instant::now()).as_secs().div_ceil(60), why.clone()))
}

fn set_pause(paths: &Paths, why: &str) {
    if let Ok(mut p) = PAUSES.lock() {
        p.retain(|(d, _, _)| *d != paths.data_dir);
        p.push((paths.data_dir.clone(), Instant::now() + PAUSE, why.to_string()));
    }
}

/// Pauze opheffen (bij aan- of uitzetten van online herkenning, of een nieuwe sleutel).
pub fn clear_pause(paths: &Paths) {
    if let Ok(mut p) = PAUSES.lock() {
        p.retain(|(d, _, _)| *d != paths.data_dir);
    }
}

// --- De aanvraag ---

/// Waarom een aanvraag mislukte: de melding, of ARNET even moet pauzeren (sleutel/tegoed) en of OpenAI de
/// opname mogelijk toch rekende (time-out: de aanvraag was al verstuurd).
#[derive(Clone, Debug, PartialEq)]
pub struct Fail {
    pub msg: String,
    pub pause: bool,
    pub maybe_billed: bool,
}

fn fail(msg: impl Into<String>) -> Fail {
    Fail { msg: msg.into(), pause: false, maybe_billed: false }
}

fn status_fail(code: u16) -> Fail {
    match code {
        401 | 403 => Fail { msg: format!("OpenAI weigert de sleutel ({code}); controleer hem bij Instellingen → AI"), pause: true, maybe_billed: false },
        429 => Fail { msg: "OpenAI: te veel aanvragen of geen tegoed meer (429)".into(), pause: true, maybe_billed: false },
        413 => fail("de opname is te groot voor OpenAI (413)"),
        400 => fail("OpenAI begreep de aanvraag niet (400)"),
        c if c >= 500 => fail(format!("OpenAI heeft een storing ({c})")),
        c => fail(format!("OpenAI gaf een fout ({c})")),
    }
}

/// Een veld in een multipart-body. Waarden zijn gecontroleerde ARNET-tekst (model, taal, hint zonder
/// stuurtekens), dus er kan geen grens of kopregel in zitten.
fn part(body: &mut Vec<u8>, boundary: &str, name: &str, value: &str) {
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes());
}

/// De body voor `/v1/audio/transcriptions`: bestand, model, taal (nl/en/ar), hint en `response_format=json`.
pub fn multipart(boundary: &str, wav: &[u8], model: &str, lang: &str, prompt: &str) -> Vec<u8> {
    let mut body = Vec::with_capacity(wav.len() + 1024);
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"opname.wav\"\r\nContent-Type: audio/wav\r\n\r\n").as_bytes());
    body.extend_from_slice(wav);
    body.extend_from_slice(b"\r\n");
    part(&mut body, boundary, "model", model);
    if ["nl", "en", "ar"].contains(&lang) {
        part(&mut body, boundary, "language", lang);
    }
    let prompt: String = prompt.chars().filter(|c| !c.is_control()).take(MAX_PROMPT_CHARS).collect();
    if !prompt.trim().is_empty() {
        part(&mut body, boundary, "prompt", prompt.trim());
    }
    part(&mut body, boundary, "response_format", "json");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

/// Eén opname laten herkennen door OpenAI. Geeft de ruwe tekst terug (de kern maakt hem daarna netjes
/// en controleert op verzonnen tekst, zoals bij de lokale motoren).
pub fn transcribe(base: &str, key: &str, model: &str, wav: &[u8], lang: &str, prompt: &str, timeout: Duration) -> Result<String, Fail> {
    if !valid_model(model) {
        return Err(fail(format!("onbekend OpenAI-model voor spraak: {model}")));
    }
    if wav.len() > MAX_BYTES {
        return Err(fail(format!("de opname is te groot voor OpenAI (maximaal {} MB)", MAX_BYTES / 1024 / 1024)));
    }
    if key.trim().is_empty() || key.chars().any(|c| c.is_control()) {
        return Err(fail("geen geldige OpenAI-sleutel; niets verstuurd"));
    }
    let boundary = format!("arnet-spraak-{:016x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7));
    let body = multipart(&boundary, wav, model, lang, prompt);
    let url = format!("{}/v1/audio/transcriptions", base.trim_end_matches('/'));
    let resp = crate::http::agent(timeout)
        .post(&url)
        .set("Authorization", &format!("Bearer {}", key.trim()))
        .set("Content-Type", &format!("multipart/form-data; boundary={boundary}"))
        .send_bytes(&body);
    let resp = match resp {
        Ok(r) => r,
        Err(ureq::Error::Status(code, _)) => return Err(status_fail(code)),
        // Geen internet, geen antwoord binnen de tijd, of een proxy die weigert. De melding van ureq bevat
        // hooguit het adres (zonder sleutel); we geven alleen de soort fout door.
        Err(ureq::Error::Transport(t)) => {
            let text = t.to_string().to_lowercase();
            return Err(if text.contains("timed out") || text.contains("timeout") {
                Fail { msg: format!("OpenAI antwoordde niet binnen {} s (time-out); mogelijk toch in rekening gebracht", timeout.as_secs()), pause: false, maybe_billed: true }
            } else {
                fail(format!("OpenAI is niet bereikbaar (geen internet?): {}", t.kind()))
            });
        }
    };
    let v: serde_json::Value = resp.into_json().map_err(|_| fail("OpenAI gaf een onleesbaar antwoord"))?;
    let text = v.get("text").and_then(|t| t.as_str()).ok_or_else(|| fail("OpenAI gaf geen tekst terug"))?;
    Ok(text.to_string())
}

/// De hele online stap voor één opname, met alle controles in deze volgorde: "alleen gratis AI" (zonder de
/// keyring te lezen), pauze, sleutel, maandgrens; dan de aanvraag, het verbruik en het logboek.
/// Ok = de ruwe tekst van OpenAI; Err = de reden (voor de stemdiagnose), de aanroeper gebruikt dan lokaal.
pub fn run(paths: &Paths, settings: &Settings, base: &str, key: &dyn Fn() -> Result<Option<String>, String>, wav: &[u8], lang: &str, prompt: &str) -> Result<String, String> {
    if settings.ai_local_only {
        return Err(LOCAL_ONLY.into());
    }
    if let Some((left, why)) = paused(paths) {
        return Err(format!("gepauzeerd na \"{why}\"; nog {left} min alleen lokaal"));
    }
    let k = key()?;
    allowed(settings, k.as_deref())?;
    let secs = crate::spraak::wav_seconds(wav);
    within_limit(paths, settings, secs)?;
    let model = model(settings);
    match transcribe(base, k.as_deref().unwrap_or_default(), model, wav, lang, prompt, TIMEOUT) {
        Ok(text) => {
            add_usage(paths, secs);
            record(paths, model, secs, Ok(()));
            Ok(text)
        }
        Err(f) => {
            if f.maybe_billed {
                add_usage(paths, secs);
            }
            if f.pause {
                set_pause(paths, &f.msg);
                let m = format!("{}; 10 minuten niet online geprobeerd", f.msg);
                record(paths, model, secs, Err(&m));
                return Err(m);
            }
            record(paths, model, secs, Err(&f.msg));
            Err(f.msg)
        }
    }
}

/// Eén regel in het actielogboek per online aanvraag: wie (ARIA), wat (model, uitkomst), wanneer (tijd van
/// de regel), lengte van de opname. Nooit de tekst, de opname of de sleutel.
pub fn record(paths: &Paths, model: &str, secs: f32, outcome: Result<(), &str>) {
    let detail = match outcome {
        Ok(()) => format!("gelukt · {model} · opname {secs:.1} s · opname naar OpenAI (VS) gestuurd"),
        Err(why) => format!("mislukt: {} · {model} · opname {secs:.1} s · lokale herkenning gebruikt", why.chars().filter(|c| !c.is_control()).take(200).collect::<String>()),
    };
    if let Err(e) = crate::store::append_log(paths, "ARIA", "Spraakherkenning online (OpenAI)", &detail) {
        eprintln!("Actielogboek (online spraakherkenning): {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    const NEP: &str = "sk-test-nep-sleutel-123";

    fn aan() -> Settings {
        Settings { voice_stt_online: true, ..Settings::default() }
    }

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    /// Opname van `secs` seconden (16 kHz mono, stil; de inhoud doet er voor de aanvraag niet toe).
    fn wav(secs: f32) -> Vec<u8> {
        let mut v = b"RIFF".to_vec();
        v.resize(44 + (secs * 32_000.0) as usize, 0);
        v
    }

    fn online_log(p: &Paths) -> Vec<crate::store::LogEntry> {
        crate::store::read_log(p, 20).unwrap().into_iter().filter(|e| e.action == "Spraakherkenning online (OpenAI)").collect()
    }

    #[test]
    fn standaard_uit_en_nooit_zonder_sleutel_of_bij_alleen_lokaal() {
        assert!(!Settings::default().voice_stt_online, "standaard uit");
        assert_eq!(Settings::default().voice_stt_online_max_min, 60, "standaard 60 minuten per maand");
        assert!(allowed(&Settings::default(), Some(NEP)).unwrap_err().contains("staat uit"));
        assert!(allowed(&aan(), None).unwrap_err().contains("geen OpenAI-sleutel"));
        assert!(allowed(&aan(), Some("  ")).unwrap_err().contains("geen OpenAI-sleutel"));
        assert!(allowed(&Settings { ai_local_only: true, ..aan() }, Some(NEP)).unwrap_err().contains("alleen gratis AI"));
        assert!(allowed(&aan(), Some(NEP)).is_ok());
        assert_eq!(model(&aan()), DEFAULT_MODEL);
        assert_eq!(model(&Settings { voice_stt_online_model: "whisper-1".into(), ..aan() }), "whisper-1");
    }

    #[test]
    fn stuurt_opname_model_taal_hint_en_json_met_sleutel_alleen_in_de_kop() {
        let (url, seen) = server(vec![("200 OK", vec![], r#"{"text":"Hoe ging de verkoop bij Lumora?"}"#.into())]);
        let wav = b"RIFF....WAVEdata1234".to_vec();
        let text = transcribe(&url, NEP, DEFAULT_MODEL, &wav, "nl", "Woorden: Lumora, Arnet.", TIMEOUT).unwrap();
        assert_eq!(text, "Hoe ging de verkoop bij Lumora?");
        let s = seen.lock().unwrap();
        let (m, path, head, _) = &s[0];
        assert_eq!((m.as_str(), path.as_str()), ("POST", "/v1/audio/transcriptions"));
        assert!(!path.contains(NEP), "sleutel nooit in het adres");
        assert!(head.contains(&format!("Bearer {NEP}")));
        assert!(head.to_lowercase().contains("content-type: multipart/form-data; boundary=arnet-spraak-"));
        for want in ["name=\"file\"; filename=\"opname.wav\"", "RIFF....WAVEdata1234", "name=\"model\"\r\n\r\ngpt-4o-mini-transcribe", "name=\"language\"\r\n\r\nnl", "name=\"prompt\"\r\n\r\nWoorden: Lumora, Arnet.", "name=\"response_format\"\r\n\r\njson"] {
            assert!(head.contains(want), "ontbreekt: {want}");
        }
    }

    #[test]
    fn zonder_hint_en_onbekende_taal_geen_lege_velden() {
        let body = String::from_utf8(multipart("g", b"x", "whisper-1", "auto", "  ")).unwrap();
        assert!(!body.contains("name=\"language\"") && !body.contains("name=\"prompt\""));
        let lang = String::from_utf8(multipart("g", b"x", "whisper-1", "ar", "")).unwrap();
        assert!(lang.contains("name=\"language\"\r\n\r\nar"));
        // Stuurtekens (bijv. een regeleinde in een productnaam) kunnen geen eigen kopregel maken.
        let evil = String::from_utf8(multipart("g", b"x", "whisper-1", "nl", "a\r\n--g\r\nContent-Disposition: x")).unwrap();
        assert_eq!(evil.matches("--g\r\n").count(), 5, "bestand, model, taal, hint, formaat; geen extra deel");
    }

    #[test]
    fn foutcodes_in_gewone_taal_zonder_de_sleutel() {
        for (code, woord, pause) in [("401 Unauthorized", "weigert de sleutel", true), ("429 Too Many Requests", "geen tegoed", true), ("413 Payload Too Large", "te groot", false), ("500 Internal Server Error", "storing", false)] {
            let (url, _) = server(vec![(code, vec![], r#"{"error":{"message":"Incorrect API key provided: sk-test-nep..."}}"#.into())]);
            let e = transcribe(&url, NEP, DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err();
            assert!(e.msg.contains(woord), "{code}: {}", e.msg);
            assert_eq!((e.pause, e.maybe_billed), (pause, false), "{code}");
            assert!(!e.msg.contains("sk-test"), "sleutel of foutbericht van OpenAI nooit in de melding: {}", e.msg);
        }
        let (url, _) = server(vec![("200 OK", vec![], "geen json".into())]);
        assert!(transcribe(&url, NEP, DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err().msg.contains("onleesbaar"));
    }

    #[test]
    fn te_groot_geen_sleutel_of_onbekend_model_wordt_niet_verstuurd() {
        // Poort 9 luistert niet: als er toch iets verstuurd werd, zou de fout "niet bereikbaar" zijn.
        let big = vec![0u8; MAX_BYTES + 1];
        assert!(transcribe("http://127.0.0.1:9", NEP, DEFAULT_MODEL, &big, "nl", "", TIMEOUT).unwrap_err().msg.contains("te groot"));
        assert!(transcribe("http://127.0.0.1:9", " ", DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err().msg.contains("geen geldige"));
        assert!(transcribe("http://127.0.0.1:9", NEP, "gpt-4o", b"RIFF", "nl", "", TIMEOUT).unwrap_err().msg.contains("onbekend"));
        assert!(transcribe("http://127.0.0.1:9", NEP, DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err().msg.contains("niet bereikbaar"));
    }

    #[test]
    fn time_out_als_openai_niet_antwoordt_eerlijk_mogelijk_gerekend() {
        // Neemt de verbinding aan, maar antwoordt nooit.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let hold = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            std::thread::sleep(Duration::from_secs(3));
            drop(s);
        });
        let start = Instant::now();
        let e = transcribe(&url, NEP, DEFAULT_MODEL, b"RIFF", "nl", "", Duration::from_secs(1)).unwrap_err();
        assert!(e.msg.contains("time-out") && e.msg.contains("mogelijk toch in rekening gebracht"), "{}", e.msg);
        assert!(e.maybe_billed && !e.pause);
        assert!(start.elapsed() < Duration::from_secs(3));
        hold.join().unwrap();
    }

    #[test]
    fn logboekregel_zonder_tekst_of_sleutel() {
        let (_d, p) = paths();
        record(&p, DEFAULT_MODEL, 2.04, Ok(()));
        record(&p, DEFAULT_MODEL, 1.0, Err("OpenAI weigert de sleutel (401)"));
        let log = crate::store::read_log(&p, 10).unwrap();
        assert_eq!(log.len(), 2);
        assert_eq!((log[0].actor.as_str(), log[0].action.as_str()), ("ARIA", "Spraakherkenning online (OpenAI)"));
        assert!(log[0].detail.starts_with("mislukt: OpenAI weigert de sleutel (401)") && log[0].detail.contains("lokale herkenning"));
        assert!(log[1].detail.starts_with("gelukt · gpt-4o-mini-transcribe · opname 2.0 s"));
    }

    #[test]
    fn alleen_gratis_ai_leest_geen_sleutel_en_schrijft_geen_regel() {
        let (_d, p) = paths();
        let s = Settings { ai_local_only: true, ..aan() };
        let e = run(&p, &s, "http://127.0.0.1:9", &|| panic!("sleutel gelezen"), &wav(1.0), "nl", "").unwrap_err();
        assert!(e.contains("alleen gratis AI"), "{e}");
        assert!(online_log(&p).is_empty(), "niets geprobeerd, dus geen 'mislukt'-regel");
    }

    #[test]
    fn maandgrens_in_minuten_wordt_nooit_overschreden() {
        let (_d, p) = paths();
        let s = Settings { voice_stt_online_max_min: 1, ..aan() };
        // 50 s gelukt: telt mee.
        let (url, _) = server(vec![("200 OK", vec![], r#"{"text":"Hallo."}"#.into())]);
        run(&p, &s, &url, &|| Ok(Some(NEP.into())), &wav(50.0), "nl", "").unwrap();
        assert!((usage(&p).seconds - 50.0).abs() < 0.1);
        // Nog 20 s past niet in 1 minuut: niets verstuurd (geen server nodig), eerlijke melding, geen regel.
        let (url, seen) = server(vec![]);
        let e = run(&p, &s, &url, &|| Ok(Some(NEP.into())), &wav(20.0), "nl", "").unwrap_err();
        assert!(e.contains("maandgrens online herkenning bereikt (0,8 van 1 min)"), "{e}");
        assert!(seen.lock().unwrap().is_empty());
        assert_eq!(online_log(&p).len(), 1, "alleen de gelukte aanvraag");
        // Een mislukte aanvraag (500) telt niet; een time-out wel (mogelijk gerekend) — zie run.
        let (_d2, p2) = paths();
        let (url, _) = server(vec![("500 Internal Server Error", vec![], "{}".into())]);
        assert!(run(&p2, &s, &url, &|| Ok(Some(NEP.into())), &wav(10.0), "nl", "").is_err());
        assert_eq!(usage(&p2).seconds, 0.0);
        // Een nieuwe maand begint bij 0.
        std::fs::write(usage_file(&p), r#"{"month":"2000-01","seconds":9999}"#).unwrap();
        assert_eq!(usage(&p).seconds, 0.0);
    }

    #[test]
    fn na_401_of_429_tien_minuten_pauze_met_een_regel() {
        for code in ["401 Unauthorized", "429 Too Many Requests"] {
            let (_d, p) = paths();
            let (url, seen) = server(vec![(code, vec![], "{}".into())]);
            let e = run(&p, &aan(), &url, &|| Ok(Some(NEP.into())), &wav(1.0), "nl", "").unwrap_err();
            assert!(e.contains("10 minuten niet online"), "{code}: {e}");
            // De volgende vragen: niets verstuurd, eerlijke melding, geen nieuwe regel per vraag.
            for _ in 0..3 {
                let e = run(&p, &aan(), &url, &|| panic!("sleutel gelezen tijdens pauze"), &wav(1.0), "nl", "").unwrap_err();
                assert!(e.starts_with("gepauzeerd na") && e.contains("nog 10 min"), "{e}");
            }
            assert_eq!(seen.lock().unwrap().len(), 1);
            assert_eq!(online_log(&p).len(), 1, "één regel per pauze");
            // Opheffen (aan/uit of nieuwe sleutel): weer online.
            clear_pause(&p);
            let (url, _) = server(vec![("200 OK", vec![], r#"{"text":"Weer online."}"#.into())]);
            assert_eq!(run(&p, &aan(), &url, &|| Ok(Some(NEP.into())), &wav(1.0), "nl", "").unwrap(), "Weer online.");
        }
    }
}
