//! ElevenLabs als optionele, betaalde stem voor ARIA (B177).
//!
//! Alleen als de gebruiker dat zelf kiest: stem "ElevenLabs" + vinkje "dit kost geld" + eigen sleutel
//! in de keyring + een maandgrens in tekens die nooit wordt overschreden. Geen enkele stille
//! betaalde aanvraag en nooit als terugval: als ElevenLabs faalt, neemt Piper (gratis, lokaal) het over.
//! Het geluid komt in stukjes binnen (streaming, PCM 16 bit mono 22050 Hz), zodat de app al kan
//! afspelen terwijl de rest nog komt. ElevenLabs vervangt alleen de stem, niet ARNET Brain of de AI.

use std::io::Read;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::store::{Paths, Settings};

pub const API: &str = "https://api.elevenlabs.io";
/// Snelste model van ElevenLabs (Flash v2.5, meertalig, ook Nederlands en Arabisch).
pub const MODEL: &str = "eleven_flash_v2_5";
pub const SECRET: &str = "elevenlabs_api_key";
pub const SAMPLE_RATE: u32 = 22_050;
const OUTPUT: &str = "pcm_22050";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct StreamStats {
    /// Tijd tot het eerste stukje geluid (ms).
    pub first_chunk_ms: u64,
    pub bytes: usize,
    /// Tekens die ElevenLabs rekent voor deze zin.
    pub chars: u64,
    pub sample_rate: u32,
    /// Tekens deze maand, inclusief deze zin.
    pub month_chars: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Usage {
    /// "2026-11"
    pub month: String,
    pub chars: u64,
}

fn usage_file(paths: &Paths) -> PathBuf {
    paths.data_dir.join("elevenlabs-verbruik.json")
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
        .unwrap_or(Usage { month, chars: 0 })
}

fn add_usage(paths: &Paths, chars: u64) -> Result<u64, String> {
    let mut u = usage(paths);
    u.chars += chars;
    std::fs::create_dir_all(&paths.data_dir).map_err(|e| e.to_string())?;
    std::fs::write(usage_file(paths), serde_json::to_string(&u).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(u.chars)
}

/// Stem-ID van ElevenLabs: alleen letters en cijfers (nooit een pad of adres).
pub fn valid_voice_id(id: &str) -> bool {
    (10..=40).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Mag ARNET deze zin bij ElevenLabs laten maken? Zo niet: de reden in gewone taal.
pub fn allowed(paths: &Paths, settings: &Settings, chars: u64) -> Result<(), String> {
    if settings.voice_tts_provider != "elevenlabs" {
        return Err("ElevenLabs staat niet aan (Voice Studio → Stem)".into());
    }
    if !settings.elevenlabs_ok {
        return Err("Bevestig eerst in Voice Studio dat ElevenLabs geld kost".into());
    }
    if !valid_voice_id(&settings.elevenlabs_voice_id) {
        return Err("Kies eerst een ElevenLabs-stem (stem-ID) in Voice Studio".into());
    }
    let used = usage(paths).chars;
    if used + chars > settings.elevenlabs_max_chars as u64 {
        return Err(format!(
            "De maandgrens voor ElevenLabs is bereikt ({used} van {} tekens); ARNET gebruikt Piper",
            settings.elevenlabs_max_chars
        ));
    }
    Ok(())
}

fn status_text(code: u16) -> String {
    match code {
        401 | 403 => "ElevenLabs weigert de sleutel (controleer hem in Voice Studio → Snelheid van gesprekken → ElevenLabs)".into(),
        402 => "ElevenLabs: tegoed op of abonnement verlopen".into(),
        422 => "ElevenLabs begreep de aanvraag niet (stem-ID of tekst)".into(),
        429 => "ElevenLabs: te veel aanvragen of limiet bereikt; probeer het zo opnieuw".into(),
        c => format!("ElevenLabs gaf een fout ({c})"),
    }
}

/// Stem en instellingen uit de Voice Library (B178). Zonder: de algemene stem-ID en Flash v2.5.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VoiceOpts {
    pub voice_id: String,
    pub model: String,
    /// 0–1; ontbreekt = de opgeslagen instelling van de stem bij ElevenLabs.
    pub stability: Option<f32>,
    pub similarity: Option<f32>,
    /// Expressiviteit 0–1 (kan iets vertragen als hij boven 0 staat).
    pub style: Option<f32>,
}

/// Modellen die ARNET voor uitspraak kent (gecontroleerd op de documentatie van ElevenLabs, 18-11-2026).
pub const MODELS: [&str; 5] = ["eleven_flash_v2_5", "eleven_v4_turbo", "eleven_v4", "eleven_multilingual_v2", "eleven_v3"];

fn unit(v: Option<f32>) -> Result<Option<f32>, String> {
    match v {
        Some(x) if !x.is_finite() || !(0.0..=1.0).contains(&x) => Err("Instellingen van de stem lopen van 0 tot 1".into()),
        o => Ok(o),
    }
}

pub fn check_opts(o: &VoiceOpts) -> Result<(), String> {
    if !valid_voice_id(&o.voice_id) {
        return Err("Ongeldige ElevenLabs-stem".into());
    }
    if !MODELS.contains(&o.model.as_str()) {
        return Err("Onbekend ElevenLabs-model".into());
    }
    unit(o.stability)?;
    unit(o.similarity)?;
    unit(o.style)?;
    Ok(())
}

/// De aanvraag voor één zin (los te testen). `language_code` alleen waar het model dat ondersteunt.
pub fn request_body(text: &str, speed: f32, lang: &str, opts: Option<&VoiceOpts>) -> serde_json::Value {
    let model = opts.map(|o| o.model.as_str()).unwrap_or(MODEL);
    let mut vs = serde_json::json!({ "speed": if speed.is_finite() { speed.clamp(0.7, 1.2) } else { 1.0 } });
    if let Some(o) = opts {
        if let Some(x) = o.stability {
            vs["stability"] = serde_json::json!(x);
        }
        if let Some(x) = o.similarity {
            vs["similarity_boost"] = serde_json::json!(x);
        }
        if let Some(x) = o.style {
            vs["style"] = serde_json::json!(x);
        }
    }
    let mut body = serde_json::json!({ "text": text, "model_id": model, "voice_settings": vs });
    if ["nl", "en", "ar"].contains(&lang) && model != "eleven_multilingual_v2" {
        body["language_code"] = serde_json::json!(lang);
    }
    body
}

/// Eén zin laten uitspreken en het geluid in stukjes doorgeven. `on_chunk` geeft `false` terug om te
/// stoppen (onderbreken): dan wordt de verbinding meteen gesloten. Stukjes zijn altijd een even aantal
/// bytes (hele 16-bit samples).
// Elk argument is een losse, gecontroleerde invoer van één aanvraag; bundelen maakt de tests minder leesbaar.
#[allow(clippy::too_many_arguments)]
pub fn stream(base: &str, key: &str, voice_id: &str, text: &str, speed: f32, lang: &str, opts: Option<&VoiceOpts>, on_chunk: &mut dyn FnMut(&[u8]) -> bool) -> Result<(u64, usize), String> {
    if !valid_voice_id(voice_id) {
        return Err("Ongeldige ElevenLabs-stem".into());
    }
    if let Some(o) = opts {
        check_opts(o)?;
    }
    let body = request_body(text, speed, lang, opts);
    let start = Instant::now();
    let resp = crate::http::agent(Duration::from_secs(30))
        .post(&format!("{base}/v1/text-to-speech/{voice_id}/stream?output_format={OUTPUT}"))
        .set("xi-api-key", key)
        .set("Accept", "application/octet-stream")
        .send_json(body);
    let resp = match resp {
        Ok(r) => r,
        Err(ureq::Error::Status(code, _)) => return Err(status_text(code)),
        Err(e) => return Err(format!("ElevenLabs is niet bereikbaar: {e}")),
    };
    let mut reader = resp.into_reader();
    let mut buf = [0u8; 4096];
    let mut carry: Option<u8> = None;
    let mut first = None;
    let mut total = 0usize;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("ElevenLabs: verbinding verbroken ({e})"))?;
        if n == 0 {
            break;
        }
        first.get_or_insert_with(|| start.elapsed().as_millis() as u64);
        let mut chunk = Vec::with_capacity(n + 1);
        if let Some(b) = carry.take() {
            chunk.push(b);
        }
        chunk.extend_from_slice(&buf[..n]);
        if chunk.len() % 2 == 1 {
            carry = chunk.pop();
        }
        total += chunk.len();
        if !chunk.is_empty() && !on_chunk(&chunk) {
            break;
        }
    }
    if total == 0 {
        return Err("ElevenLabs stuurde geen geluid".into());
    }
    Ok((first.unwrap_or(0), total))
}

/// Volledige weg met alle controles: aan, bevestigd, sleutel in de keyring, binnen de maandgrens.
#[allow(clippy::too_many_arguments)]
pub fn speak_stream(paths: &Paths, settings: &Settings, base: &str, text: &str, speed: f32, lang: &str, opts: Option<&VoiceOpts>, on_chunk: &mut dyn FnMut(&[u8]) -> bool) -> Result<StreamStats, String> {
    let text = crate::spraak::spoken_text(text);
    if text.is_empty() {
        return Err("Er is geen tekst om voor te lezen".into());
    }
    let chars = text.chars().count() as u64;
    // Met een stem uit de Voice Library telt die stem-ID; de andere voorwaarden blijven gelijk.
    let effective = match opts {
        Some(o) => Settings { elevenlabs_voice_id: o.voice_id.clone(), ..settings.clone() },
        None => settings.clone(),
    };
    allowed(paths, &effective, chars)?;
    let key = crate::secrets::get(SECRET)?.ok_or("Zet eerst je ElevenLabs-sleutel in Voice Studio → Snelheid van gesprekken → ElevenLabs")?;
    let (first_chunk_ms, bytes) = stream(base, &key, &effective.elevenlabs_voice_id, &text, speed, lang, opts, on_chunk)?;
    // ElevenLabs rekent de tekens zodra de aanvraag is aangenomen, ook bij onderbreken.
    let month_chars = add_usage(paths, chars)?;
    Ok(StreamStats { first_chunk_ms, bytes, chars, sample_rate: SAMPLE_RATE, month_chars })
}

// --- Voice Design (B178): betaald, alleen na uitdrukkelijke bevestiging per keer ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DesignPreview {
    pub generated_voice_id: String,
    /// Voorbeeld als base64 (mp3), om af te spelen vóór je kiest.
    pub audio_base64: String,
    pub media_type: String,
    pub duration_secs: f64,
}

/// Stem ontwerpen uit een beschrijving (`POST /v1/text-to-voice/design`). Kost tegoed bij ElevenLabs.
/// `text` moet 100–1000 tekens zijn (ElevenLabs-regel).
pub fn design(base: &str, key: &str, description: &str, text: &str) -> Result<Vec<DesignPreview>, String> {
    let (d, t) = (description.trim(), text.trim());
    if d.chars().count() < 20 || d.chars().count() > 1000 {
        return Err("De beschrijving van de stem is 20 tot 1000 tekens".into());
    }
    if !(100..=1000).contains(&t.chars().count()) {
        return Err("De voorbeeldtekst is 100 tot 1000 tekens (regel van ElevenLabs)".into());
    }
    let resp = crate::http::agent(Duration::from_secs(120))
        .post(&format!("{base}/v1/text-to-voice/design?output_format=mp3_44100_128"))
        .set("xi-api-key", key)
        .send_json(serde_json::json!({ "voice_description": d, "text": t, "model_id": "eleven_multilingual_ttv_v2" }));
    let v: serde_json::Value = match resp {
        Ok(r) => r.into_json().map_err(|e| format!("ElevenLabs: onleesbaar antwoord ({e})"))?,
        Err(ureq::Error::Status(code, _)) => return Err(status_text(code)),
        Err(e) => return Err(format!("ElevenLabs is niet bereikbaar: {e}")),
    };
    let previews: Vec<DesignPreview> = v["previews"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|p| {
            let id = p["generated_voice_id"].as_str()?;
            if !valid_voice_id(id) && !(id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
                return None;
            }
            Some(DesignPreview {
                generated_voice_id: id.to_string(),
                audio_base64: p["audio_base_64"].as_str()?.to_string(),
                media_type: p["media_type"].as_str().unwrap_or("audio/mpeg").to_string(),
                duration_secs: p["duration_secs"].as_f64().unwrap_or(0.0),
            })
        })
        .collect();
    if previews.is_empty() {
        return Err("ElevenLabs gaf geen voorbeelden".into());
    }
    Ok(previews)
}

/// Gekozen voorbeeld bewaren als stem in je ElevenLabs-account (`POST /v1/text-to-voice`); geeft de stem-ID.
pub fn save_design(base: &str, key: &str, name: &str, description: &str, generated_voice_id: &str) -> Result<String, String> {
    let resp = crate::http::agent(Duration::from_secs(60))
        .post(&format!("{base}/v1/text-to-voice"))
        .set("xi-api-key", key)
        .send_json(serde_json::json!({ "voice_name": name, "voice_description": description, "generated_voice_id": generated_voice_id, "labels": { "bron": "ARNET Voice Library" } }));
    let v: serde_json::Value = match resp {
        Ok(r) => r.into_json().map_err(|e| format!("ElevenLabs: onleesbaar antwoord ({e})"))?,
        Err(ureq::Error::Status(code, _)) => return Err(status_text(code)),
        Err(e) => return Err(format!("ElevenLabs is niet bereikbaar: {e}")),
    };
    let id = v["voice_id"].as_str().unwrap_or("");
    if !valid_voice_id(id) {
        return Err("ElevenLabs gaf geen geldige stem-ID terug".into());
    }
    Ok(id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    fn aan() -> Settings {
        Settings { voice_tts_provider: "elevenlabs".into(), elevenlabs_ok: true, elevenlabs_voice_id: "21m00Tcm4TlvDq8ikWAM".into(), elevenlabs_max_chars: 100, ..Settings::default() }
    }

    #[test]
    fn nooit_zonder_keuze_bevestiging_stem_of_binnen_de_grens() {
        let (_d, p) = paths();
        assert!(allowed(&p, &Settings::default(), 10).unwrap_err().contains("staat niet aan"));
        assert!(allowed(&p, &Settings { elevenlabs_ok: false, ..aan() }, 10).unwrap_err().contains("geld kost"));
        assert!(allowed(&p, &Settings { elevenlabs_voice_id: "../x".into(), ..aan() }, 10).unwrap_err().contains("stem"));
        assert!(allowed(&p, &aan(), 100).is_ok());
        add_usage(&p, 95).unwrap();
        assert!(allowed(&p, &aan(), 10).unwrap_err().contains("maandgrens"));
        assert_eq!(usage(&p).chars, 95);
        // Een nieuwe maand begint bij 0.
        std::fs::write(usage_file(&p), r#"{"month":"2000-01","chars":999}"#).unwrap();
        assert_eq!(usage(&p).chars, 0);
    }

    #[test]
    fn streamt_in_hele_samples_met_sleutel_model_en_formaat() {
        let (url, seen) = server(vec![("200 OK", vec![], "ABCDEFGHI".into())]);
        let mut got = Vec::new();
        let (first, bytes) = stream(&url, "geheim", "21m00Tcm4TlvDq8ikWAM", "Hallo.", 1.0, "nl", None, &mut |c| {
            got.extend_from_slice(c);
            true
        })
        .unwrap();
        assert_eq!(bytes, 8, "het losse laatste byte is geen hele sample");
        assert_eq!(got, b"ABCDEFGH");
        assert!(first < 30_000);
        let s = seen.lock().unwrap();
        let (m, path, head, _) = &s[0];
        assert_eq!(m, "POST");
        assert_eq!(path, "/v1/text-to-speech/21m00Tcm4TlvDq8ikWAM/stream?output_format=pcm_22050");
        assert!(head.to_lowercase().contains("xi-api-key: geheim"));
        assert!(head.contains("eleven_flash_v2_5") && head.contains("\"language_code\":\"nl\""));
    }

    #[test]
    fn foutcodes_in_gewone_taal_en_onderbreken_stopt() {
        for (code, woord) in [("401 Unauthorized", "sleutel"), ("429 Too Many Requests", "te veel"), ("402 Payment Required", "tegoed")] {
            let (url, _) = server(vec![(code, vec![], "{}".into())]);
            let e = stream(&url, "k", "21m00Tcm4TlvDq8ikWAM", "Hoi.", 1.0, "nl", None, &mut |_| true).unwrap_err();
            assert!(e.contains(woord), "{code}: {e}");
        }
        let (url, _) = server(vec![("200 OK", vec![], "x".repeat(20_000))]);
        let mut calls = 0;
        let (_, bytes) = stream(&url, "k", "21m00Tcm4TlvDq8ikWAM", "Hoi.", 1.0, "nl", None, &mut |_| {
            calls += 1;
            false
        })
        .unwrap();
        assert_eq!(calls, 1, "na 'stop' geen stukjes meer");
        assert!(bytes < 20_000);
        assert!(stream("http://127.0.0.1:9", "k", "../../etc", "Hoi.", 1.0, "nl", None, &mut |_| true).unwrap_err().contains("Ongeldige"));
    }

    #[test]
    fn stemopties_in_de_aanvraag_en_taalcode_alleen_waar_het_model_dat_kan() {
        let o = VoiceOpts { voice_id: "21m00Tcm4TlvDq8ikWAM".into(), model: "eleven_v4".into(), stability: Some(0.4), similarity: Some(0.8), style: Some(0.2) };
        let b = request_body("Hoi.", 1.0, "nl", Some(&o));
        assert_eq!(b["model_id"], "eleven_v4");
        assert_eq!(b["language_code"], "nl");
        assert_eq!(b["voice_settings"]["stability"].as_f64().unwrap() as f32, 0.4);
        assert_eq!(b["voice_settings"]["similarity_boost"].as_f64().unwrap() as f32, 0.8);
        assert_eq!(b["voice_settings"]["style"].as_f64().unwrap() as f32, 0.2);
        let m2 = VoiceOpts { model: "eleven_multilingual_v2".into(), ..o.clone() };
        assert!(request_body("Hoi.", 1.0, "nl", Some(&m2)).get("language_code").is_none(), "multilingual v2 kent geen taalcode");
        // Zonder bibliotheek: Flash v2.5 zoals voorheen, geen extra instellingen.
        let plain = request_body("Hoi.", 1.0, "ar", None);
        assert_eq!(plain["model_id"], MODEL);
        assert!(plain["voice_settings"].get("stability").is_none());
        assert!(check_opts(&VoiceOpts { stability: Some(1.5), ..o.clone() }).is_err());
        assert!(check_opts(&VoiceOpts { model: "eleven_turbo_v2".into(), ..o.clone() }).is_err(), "verouderd/onbekend model");
    }

    #[test]
    fn voice_design_ontwerpen_en_bewaren_tegen_nagebootste_server() {
        let preview = json_body(serde_json::json!({"previews": [{"generated_voice_id": "gen123ABC", "audio_base_64": "AAAA", "media_type": "audio/mpeg", "duration_secs": 4.2, "language": "nl"}], "text": "x"}));
        let saved = json_body(serde_json::json!({"voice_id": "NieuweStem1234567890", "name": "ARNET Documentary Deep NL"}));
        let (url, seen) = server(vec![preview, saved]);
        let tekst = "Het begon als een doodgewone avond. Niemand vermoedde op dat moment wat er enkele uren later zou gebeuren. Maar één klein detail veranderde uiteindelijk het hele onderzoek.";
        let p = design(&url, "geheim", "Original mature Dutch male documentary narrator voice", tekst).unwrap();
        assert_eq!(p[0].generated_voice_id, "gen123ABC");
        let id = save_design(&url, "geheim", "ARNET Documentary Deep NL", "Original mature Dutch male documentary narrator voice", &p[0].generated_voice_id).unwrap();
        assert_eq!(id, "NieuweStem1234567890");
        let seen = seen.lock().unwrap();
        assert!(seen[0].1.starts_with("/v1/text-to-voice/design"), "{:?}", seen[0].1);
        assert_eq!(seen[1].1, "/v1/text-to-voice");
        assert!(seen[0].2.contains("eleven_multilingual_ttv_v2"));
        assert!(design(&url, "k", "kort", tekst).is_err(), "beschrijving te kort");
        assert!(design(&url, "k", "Original mature Dutch male documentary narrator voice", "te kort").is_err(), "tekst 100–1000 tekens");
    }

    fn json_body(v: serde_json::Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }
}
