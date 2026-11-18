//! Tauri-commando's voor spraak (B83, fase C). Alleen doorgeven aan de kern (`arnet_core::spraak`).
//! Geluid gaat als base64 heen en weer; er wordt niets bewaard.

use super::{blocking, paths};
use arnet_core::spraak::{self, SpeechStatus};
use arnet_core::{store, subtitles};
use base64::Engine;

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

#[tauri::command]
pub async fn voice_status() -> Result<SpeechStatus, String> {
    let p = paths()?;
    blocking(move || Ok(spraak::status(&p))).await
}

/// Taalmodel voor spraakherkenning downloaden (na een klik; zelfde modellen als de ondertitels).
#[tauri::command]
pub async fn voice_install_stt(model: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || subtitles::download_model(&p, &model)).await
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
    blocking(move || spraak::transcribe_auto(&p, &settings, &wav, &lang).map(|t| t.text)).await
}

/// Zoals `voice_transcribe`, met model, motor en rekentijd voor de stemdiagnose (B165).
#[tauri::command]
pub async fn voice_transcribe_timed(audio: String, lang: String) -> Result<spraak::Transcript, String> {
    if audio.len() > spraak::MAX_RECORDING_BYTES * 4 / 3 + 8 {
        return Err("De opname is te lang (maximaal 2 minuten)".into());
    }
    let wav = b64().decode(audio.as_bytes()).map_err(|_| "De opname is beschadigd".to_string())?;
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || spraak::transcribe_auto(&p, &settings, &wav, &lang)).await
}

/// Tekst voorlezen; geeft WAV (base64) terug om in de app af te spelen.
#[tauri::command]
pub async fn voice_speak(text: String, voice: String, speed: f32) -> Result<String, String> {
    let p = paths()?;
    let wav = blocking(move || spraak::speak(&p, &voice, &text, speed)).await?;
    Ok(b64().encode(wav))
}

/// Voice-over (Voice Studio): inspreken en als WAV bewaren in de ARNET-videomap. Geeft het pad.
#[tauri::command]
pub async fn voice_save(text: String, voice: String, speed: f32) -> Result<String, String> {
    let p = paths()?;
    blocking(move || spraak::save_voiceover(&p, &arnet_core::video::default_output_dir(), &voice, &text, speed).map(|path| path.to_string_lossy().into_owned())).await
}

/// ElevenLabs-stream (B165): telt op bij elke nieuwe zin of onderbreking; een lopende stream stopt
/// zodra het getal verandert (geen betaalde tekst die doorloopt na onderbreken).
static EL_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Eén zin via ElevenLabs (alleen als de gebruiker dat koos en bevestigde); geluid in stukjes
/// (PCM 16 bit mono, base64) via het kanaal.
#[tauri::command]
pub async fn voice_speak_stream(text: String, lang: String, speed: f32, on_audio: tauri::ipc::Channel<String>) -> Result<arnet_core::elevenlabs::StreamStats, String> {
    use std::sync::atomic::Ordering;
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    let gen = EL_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    blocking(move || {
        let mut send = |chunk: &[u8]| EL_GEN.load(Ordering::SeqCst) == gen && on_audio.send(b64().encode(chunk)).is_ok();
        arnet_core::elevenlabs::speak_stream(&p, &settings, arnet_core::elevenlabs::API, &text, speed, &lang, &mut send)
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
