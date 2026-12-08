//! Tauri-commando's voor spraak (B83, fase C). Alleen doorgeven aan de kern (`arnet_core::spraak`).
//! Geluid gaat als base64 heen en weer; er wordt niets bewaard.

use super::{blocking, paths};
use arnet_core::spraak::{self, SpeechStatus};
use arnet_core::store;
use base64::Engine;

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

/// B433 (Harness 2.0): leg een spraakstap-meting best-effort vast in de kern (`tool_timings`),
/// zonder spraak ooit te laten falen als de database bezet is.
fn record_timing(p: &store::Paths, step: &str, ms: i64, ok: bool) {
    if let Ok(conn) = arnet_core::db::open(p) {
        let _ = arnet_core::werk::record_speech_timing(&conn, step, ms, ok);
    }
}

#[tauri::command]
pub async fn voice_status() -> Result<SpeechStatus, String> {
    let p = paths()?;
    blocking(move || Ok(spraak::status(&p))).await
}

/// Meeschrijven met Kroko NL (B375): nieuwe opname, stuk opname (WAV als base64) → tussentekst, einde.
#[tauri::command]
pub async fn voice_live_begin() -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::spraak_kroko::begin(&p)).await
}

#[tauri::command]
pub async fn voice_live_push(audio: String) -> Result<String, String> {
    let wav = b64().decode(audio.as_bytes()).map_err(|_| "De opname is beschadigd".to_string())?;
    let p = paths()?;
    blocking(move || arnet_core::spraak_kroko::push(&p, &wav)).await
}

/// Opname klaar: de stream goedkoop vrijgeven (de eindtekst komt van Parakeet of Whisper).
#[tauri::command]
pub async fn voice_live_end() -> Result<String, String> {
    let p = paths()?;
    blocking(move || arnet_core::spraak_kroko::stop(&p).map(|_| String::new())).await
}

/// Onderbreken op spraakdetectie (B377): ARIA begint te praten, stuk microfoongeluid → praat er iemand, klaar.
#[tauri::command]
pub async fn voice_barge_begin() -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::spraak_onderbreken::begin(&p)).await
}

#[tauri::command]
pub async fn voice_barge_push(audio: String) -> Result<bool, String> {
    let wav = b64().decode(audio.as_bytes()).map_err(|_| "Het geluid is beschadigd".to_string())?;
    let p = paths()?;
    blocking(move || arnet_core::spraak_onderbreken::push(&p, &wav)).await
}

#[tauri::command]
pub async fn voice_barge_end() -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::spraak_onderbreken::stop(&p)).await
}

/// Eigen woorden voor de spraakherkenning (B371): overzicht, toevoegen, verwijderen.
#[tauri::command]
pub async fn voice_words() -> Result<arnet_core::spraakwoorden::VoiceWords, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || arnet_core::spraakwoorden::overview(&p, &settings.company_name)).await
}

#[tauri::command]
pub async fn voice_words_add(word: String) -> Result<arnet_core::spraakwoorden::VoiceWords, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        arnet_core::spraakwoorden::add(&p, &word)?;
        arnet_core::spraakwoorden::overview(&p, &settings.company_name)
    })
    .await
}

/// Keuzes: hint voor Whisper, namen uit Relaties (B371).
#[tauri::command]
pub async fn voice_words_options(whisper_hint: bool, relaties: bool) -> Result<arnet_core::spraakwoorden::VoiceWords, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        arnet_core::spraakwoorden::set_options(&p, whisper_hint, relaties)?;
        arnet_core::spraakwoorden::overview(&p, &settings.company_name)
    })
    .await
}

#[tauri::command]
pub async fn voice_words_remove(word: String) -> Result<arnet_core::spraakwoorden::VoiceWords, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        arnet_core::spraakwoorden::remove(&p, &word)?;
        arnet_core::spraakwoorden::overview(&p, &settings.company_name)
    })
    .await
}

/// Taalmodel voor spraakherkenning downloaden (na een klik: Whisper-modellen of Parakeet TDT v3).
#[tauri::command]
pub async fn voice_install_stt(model: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || spraak::install_stt(&p, &model)).await
}

#[tauri::command]
pub async fn voice_install_engine() -> Result<(), String> {
    let p = paths()?;
    blocking(move || spraak::install_engine(&p)).await
}

#[tauri::command]
pub async fn voice_install_voice(id: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || spraak::install_voice(&p, &id)).await
}

/// Eigen Piper-stem (`.onnx` + `.onnx.json`, bijv. van piperhub.org of Hugging Face) installeren.
#[tauri::command]
pub async fn voice_install_custom(id: String, onnx_url: String, json_url: Option<String>) -> Result<spraak::VoiceInfo, String> {
    let p = paths()?;
    blocking(move || spraak::install_custom_voice(&p, &id, &onnx_url, json_url.as_deref())).await
}

/// B224: echte voortgang van lopende spraakdownloads (bytes gedaan / totaal), voor de laadbalk.
#[tauri::command]
pub fn voice_download_progress() -> Vec<arnet_core::subtitles::DownloadProgress> {
    arnet_core::subtitles::download_progress()
}

#[tauri::command]
pub async fn voice_remove_voice(id: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || spraak::remove_voice(&p, &id)).await
}

/// Opname (WAV, 16 kHz mono, base64) omzetten naar tekst.
#[tauri::command]
pub async fn voice_transcribe(audio: String, lang: String) -> Result<String, String> {
    if audio.len() > spraak::MAX_RECORDING_BYTES * 4 / 3 + 8 {
        return Err("De opname is te lang (maximaal 2 minuten)".into());
    }
    let wav = b64().decode(audio.as_bytes()).map_err(|_| "De opname is beschadigd".to_string())?;
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let started = std::time::Instant::now();
        let res = spraak::transcribe_auto(&p, &settings, &wav, &lang);
        let ms = res.as_ref().map(|t| i64::try_from(t.ms).unwrap_or(i64::MAX)).unwrap_or_else(|_| i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
        record_timing(&p, "spraak.luisteren", ms, res.is_ok());
        res.map(|t| t.text)
    })
    .await
}

/// Zoals `voice_transcribe`, met model, motor en rekentijd voor de stemdiagnose (B177). `local_only` (B388):
/// nooit online, ook als online herkenning aan staat ("Hey ARIA" en tussenstukken van het meeschrijven).
#[tauri::command]
pub async fn voice_transcribe_timed(audio: String, lang: String, local_only: Option<bool>) -> Result<spraak::Transcript, String> {
    if audio.len() > spraak::MAX_RECORDING_BYTES * 4 / 3 + 8 {
        return Err("De opname is te lang (maximaal 2 minuten)".into());
    }
    let wav = b64().decode(audio.as_bytes()).map_err(|_| "De opname is beschadigd".to_string())?;
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let started = std::time::Instant::now();
        let res = spraak::transcribe_auto_opts(&p, &settings, &wav, &lang, local_only.unwrap_or(false));
        let ms = res.as_ref().map(|t| i64::try_from(t.ms).unwrap_or(i64::MAX)).unwrap_or_else(|_| i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
        record_timing(&p, "spraak.luisteren", ms, res.is_ok());
        res
    })
    .await
}

/// Tekst voorlezen; geeft WAV (base64) terug om in de app af te spelen.
#[tauri::command]
pub async fn voice_speak(text: String, voice: String, speed: f32) -> Result<String, String> {
    let p = paths()?;
    let wav = blocking(move || {
        let started = std::time::Instant::now();
        let res = spraak::speak(&p, &voice, &text, speed);
        let ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
        record_timing(&p, "spraak.voorlezen", ms, res.is_ok());
        res
    })
    .await?;
    Ok(b64().encode(wav))
}

/// Voice-over (Voice Studio): inspreken en als WAV bewaren in de ARNET-videomap. Geeft het pad.
#[tauri::command]
pub async fn voice_save(text: String, voice: String, speed: f32) -> Result<String, String> {
    let p = paths()?;
    blocking(move || spraak::save_voiceover(&p, &arnet_core::video::default_output_dir(), &voice, &text, speed).map(|path| path.to_string_lossy().into_owned())).await
}

/// ElevenLabs-stream (B177): telt op bij elke nieuwe zin of onderbreking; een lopende stream stopt
/// zodra het getal verandert (geen betaalde tekst die doorloopt na onderbreken).
static EL_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Eén zin via ElevenLabs (alleen als de gebruiker dat koos en bevestigde); geluid in stukjes
/// (PCM 16 bit mono, base64) via het kanaal.
#[tauri::command]
pub async fn voice_speak_stream(text: String, lang: String, speed: f32, voice: Option<arnet_core::elevenlabs::VoiceOpts>, on_audio: tauri::ipc::Channel<String>) -> Result<arnet_core::elevenlabs::StreamStats, String> {
    use std::sync::atomic::Ordering;
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    let gen = EL_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    blocking(move || {
        let started = std::time::Instant::now();
        let mut send = |chunk: &[u8]| EL_GEN.load(Ordering::SeqCst) == gen && on_audio.send(b64().encode(chunk)).is_ok();
        let res = arnet_core::elevenlabs::speak_stream(&p, &settings, arnet_core::elevenlabs::API, &text, speed, &lang, voice.as_ref(), &mut send);
        let ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
        record_timing(&p, "spraak.voorlezen_stream", ms, res.is_ok());
        res
    })
    .await
}

/// Lopende ElevenLabs-stream meteen stoppen (onderbreken).
#[tauri::command]
pub fn voice_speak_cancel() {
    EL_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

/// Verbruik van ElevenLabs deze maand (tekens).
#[tauri::command]
pub fn elevenlabs_usage() -> Result<arnet_core::elevenlabs::Usage, String> {
    Ok(arnet_core::elevenlabs::usage(&paths()?))
}

/// Verbruik van online spraakherkenning (OpenAI) deze maand (seconden opname, B388).
#[tauri::command]
pub fn voice_online_usage() -> Result<arnet_core::spraak_online::Usage, String> {
    Ok(arnet_core::spraak_online::usage(&paths()?))
}

// --- Voice Library (B178) ---

/// Overzicht: 8 stemprofielen, modellen, wie er per taal echt spreekt, rechten en verbruik.
#[tauri::command]
pub async fn voice_library() -> Result<arnet_core::stembibliotheek::Overview, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let w = arnet_core::weergave::load(&p);
        let status = spraak::status(&p);
        let has_key = arnet_core::secrets::get(arnet_core::elevenlabs::SECRET).ok().flatten().is_some();
        Ok(arnet_core::stembibliotheek::overview(&p, &settings, &w, &status, has_key))
    })
    .await
}

/// ElevenLabs Voice Design: kost tegoed. Alleen met `confirm = true` (de gebruiker klikte op de knop met de
/// kostenmelding), ElevenLabs bevestigd ("dit kost geld") en een sleutel in de keyring.
#[tauri::command]
pub async fn voice_design(profile: String, text: String, confirm: bool) -> Result<Vec<arnet_core::elevenlabs::DesignPreview>, String> {
    if !confirm {
        return Err("Voice Design kost tegoed bij ElevenLabs; bevestig eerst".into());
    }
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    if !settings.elevenlabs_ok {
        return Err("Bevestig eerst in Voice Studio dat ElevenLabs geld kost".into());
    }
    let prompt = arnet_core::stembibliotheek::design_prompt(&profile).ok_or("Onbekend stemprofiel")?;
    let key = arnet_core::secrets::get(arnet_core::elevenlabs::SECRET)?.ok_or("Zet eerst je ElevenLabs-sleutel in Voice Studio → Snelheid van gesprekken → ElevenLabs")?;
    let text = if text.trim().is_empty() { arnet_core::stembibliotheek::DOCUMENTARY_TEST.to_string() } else { text };
    let out = blocking(move || arnet_core::elevenlabs::design(arnet_core::elevenlabs::API, &key, &prompt, &text)).await?;
    store::append_log(&p, "gebruiker", "ElevenLabs Voice Design gebruikt (betaald)", &profile)?;
    Ok(out)
}

/// Gekozen ontwerp bewaren in je ElevenLabs-account en als stem van dit profiel in de Voice Library.
#[tauri::command]
pub async fn voice_design_save(profile: String, generated_voice_id: String) -> Result<String, String> {
    let p = paths()?;
    let prof = arnet_core::stembibliotheek::profiles().into_iter().find(|x| x.id == profile).ok_or("Onbekend stemprofiel")?;
    let prompt = arnet_core::stembibliotheek::design_prompt(&profile).unwrap_or_default();
    let key = arnet_core::secrets::get(arnet_core::elevenlabs::SECRET)?.ok_or("Zet eerst je ElevenLabs-sleutel in Voice Studio → Snelheid van gesprekken → ElevenLabs")?;
    let name = format!("ARNET {}", prof.name);
    let id = blocking(move || arnet_core::elevenlabs::save_design(arnet_core::elevenlabs::API, &key, &name, &prompt.chars().take(1000).collect::<String>(), &generated_voice_id)).await?;
    let mut w = arnet_core::weergave::load(&p);
    let entry = w.voice_library.entry(profile.clone()).or_default();
    entry.elevenlabs_voice_id = id.clone();
    if entry.model.is_empty() {
        entry.model = prof.model.clone();
    }
    arnet_core::weergave::save(&p, &w)?;
    store::append_log(&p, "gebruiker", "Ontworpen stem bewaard in de Voice Library", &profile)?;
    Ok(id)
}
