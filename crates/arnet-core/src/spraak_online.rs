//! Online spraakherkenning via OpenAI (spraakplan fase 7, B388).
//!
//! Alleen als de gebruiker het zelf aanzet (Voice Studio → Snelheid van gesprekken → "Online herkenning
//! (OpenAI)"); standaard uit, en alleen met een OpenAI-sleutel in de keyring. De opname gaat dan naar de
//! transcriptie-API van OpenAI (`POST {openai}/v1/audio/transcriptions`, multipart). Mislukt dat (geen
//! internet, sleutel geweigerd, geen tegoed, time-out), dan neemt de lokale herkenning het over en zegt
//! `Transcript` eerlijk wat er misging (`spraak::transcribe_auto`). Nooit stil: elke poging staat met
//! wie/wat/wanneer in het actielogboek, zonder de tekst of de opname.
//!
//! De sleutel gaat alleen in de Authorization-header; nooit in het adres, een foutmelding of het logboek.

use std::time::Duration;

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
/// Langste hint met eigen woorden (zoals de Whisper-hint, `spraakwoorden::MAX_HINT_CHARS`).
const MAX_PROMPT_CHARS: usize = crate::spraakwoorden::MAX_HINT_CHARS;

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
        return Err("\"alleen gratis AI op deze computer\" staat aan; niets naar internet gestuurd".into());
    }
    if key.is_none_or(|k| k.trim().is_empty()) {
        return Err("geen OpenAI-sleutel in de keyring; niets verstuurd".into());
    }
    Ok(())
}

fn status_text(code: u16) -> String {
    match code {
        401 | 403 => format!("OpenAI weigert de sleutel ({code}); controleer hem bij Instellingen → AI"),
        413 => "de opname is te groot voor OpenAI (413)".into(),
        429 => "OpenAI: te veel aanvragen of geen tegoed meer (429)".into(),
        400 => "OpenAI begreep de aanvraag niet (400)".into(),
        c if c >= 500 => format!("OpenAI heeft een storing ({c})"),
        c => format!("OpenAI gaf een fout ({c})"),
    }
}

/// Een veld of bestand in een multipart-body. Waarden zijn gecontroleerde ARNET-tekst (model, taal,
/// hint zonder stuurtekens), dus er kan geen grens of kopregel in zitten.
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
pub fn transcribe(base: &str, key: &str, model: &str, wav: &[u8], lang: &str, prompt: &str, timeout: Duration) -> Result<String, String> {
    if !valid_model(model) {
        return Err(format!("onbekend OpenAI-model voor spraak: {model}"));
    }
    if wav.len() > MAX_BYTES {
        return Err(format!("de opname is te groot voor OpenAI (maximaal {} MB)", MAX_BYTES / 1024 / 1024));
    }
    if key.trim().is_empty() || key.chars().any(|c| c.is_control()) {
        return Err("geen geldige OpenAI-sleutel; niets verstuurd".into());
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
        Err(ureq::Error::Status(code, _)) => return Err(status_text(code)),
        // Geen internet, geen antwoord binnen de tijd, of een proxy die weigert. De melding van ureq bevat
        // hooguit het adres (zonder sleutel).
        Err(ureq::Error::Transport(t)) => {
            let timed_out = t.to_string().to_lowercase().contains("timed out") || t.to_string().to_lowercase().contains("timeout");
            return Err(if timed_out {
                format!("OpenAI antwoordde niet binnen {} s (time-out)", timeout.as_secs())
            } else {
                format!("OpenAI is niet bereikbaar (geen internet?): {}", t.kind())
            });
        }
    };
    let v: serde_json::Value = resp.into_json().map_err(|_| "OpenAI gaf een onleesbaar antwoord".to_string())?;
    let text = v.get("text").and_then(|t| t.as_str()).ok_or("OpenAI gaf geen tekst terug")?;
    Ok(text.to_string())
}

/// Eén regel in het actielogboek per online poging: wie (ARIA), wat (model, uitkomst), wanneer (tijd van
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

    #[test]
    fn standaard_uit_en_nooit_zonder_sleutel_of_bij_alleen_lokaal() {
        assert!(!Settings::default().voice_stt_online, "standaard uit");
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
        for (code, woord) in [("401 Unauthorized", "weigert de sleutel"), ("429 Too Many Requests", "geen tegoed"), ("413 Payload Too Large", "te groot"), ("500 Internal Server Error", "storing")] {
            let (url, _) = server(vec![(code, vec![], r#"{"error":{"message":"Incorrect API key provided: sk-test-nep..."}}"#.into())]);
            let e = transcribe(&url, NEP, DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err();
            assert!(e.contains(woord), "{code}: {e}");
            assert!(!e.contains("sk-test"), "sleutel of foutbericht van OpenAI nooit in de melding: {e}");
        }
        let (url, _) = server(vec![("200 OK", vec![], "geen json".into())]);
        assert!(transcribe(&url, NEP, DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err().contains("onleesbaar"));
    }

    #[test]
    fn te_groot_geen_sleutel_of_onbekend_model_wordt_niet_verstuurd() {
        // Poort 9 luistert niet: als er toch iets verstuurd werd, zou de fout "niet bereikbaar" zijn.
        let big = vec![0u8; MAX_BYTES + 1];
        assert!(transcribe("http://127.0.0.1:9", NEP, DEFAULT_MODEL, &big, "nl", "", TIMEOUT).unwrap_err().contains("te groot"));
        assert!(transcribe("http://127.0.0.1:9", " ", DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err().contains("geen geldige"));
        assert!(transcribe("http://127.0.0.1:9", NEP, "gpt-4o", b"RIFF", "nl", "", TIMEOUT).unwrap_err().contains("onbekend"));
        assert!(transcribe("http://127.0.0.1:9", NEP, DEFAULT_MODEL, b"RIFF", "nl", "", TIMEOUT).unwrap_err().contains("niet bereikbaar"));
    }

    #[test]
    fn time_out_als_openai_niet_antwoordt() {
        // Neemt de verbinding aan, maar antwoordt nooit.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let hold = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            std::thread::sleep(Duration::from_secs(3));
            drop(s);
        });
        let start = std::time::Instant::now();
        let e = transcribe(&url, NEP, DEFAULT_MODEL, b"RIFF", "nl", "", Duration::from_secs(1)).unwrap_err();
        assert!(e.contains("time-out"), "{e}");
        assert!(start.elapsed() < Duration::from_secs(3));
        hold.join().unwrap();
    }

    #[test]
    fn logboekregel_zonder_tekst_of_sleutel() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        record(&p, DEFAULT_MODEL, 2.04, Ok(()));
        record(&p, DEFAULT_MODEL, 1.0, Err("OpenAI weigert de sleutel (401)"));
        let log = crate::store::read_log(&p, 10).unwrap();
        assert_eq!(log.len(), 2);
        assert_eq!((log[0].actor.as_str(), log[0].action.as_str()), ("ARIA", "Spraakherkenning online (OpenAI)"));
        assert!(log[0].detail.starts_with("mislukt: OpenAI weigert de sleutel (401)") && log[0].detail.contains("lokale herkenning"));
        assert!(log[1].detail.starts_with("gelukt · gpt-4o-mini-transcribe · opname 2.0 s"));
    }
}
