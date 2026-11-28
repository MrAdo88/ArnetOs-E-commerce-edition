//! Voice Library (B178): acht stemprofielen voor ARIA en de agents, bovenop de bestaande spraak (B83, B177).
//!
//! Een profiel is een karakter (bijv. "Documentary Deep NL"), geen opname. Wie er echt spreekt:
//! - **ElevenLabs** (optioneel, betaald) als jij daar een stem-ID voor hebt ingesteld of ontworpen, ElevenLabs
//!   aan staat, bevestigd is, een sleutel in de keyring staat en de maandgrens niet bereikt is (`elevenlabs.rs`);
//! - anders de **gratis lokale stem** (Piper of Mac-stem) die het best past bij taal en geslacht;
//! - bestaat die niet (bijv. Arabisch lokaal), dan zegt ARNET dat: geen verzonnen of vaste voorbeeldaudio.
//!
//! Geen stemklonen en geen herkenbare imitatie van bestaande personen: de ontwerpteksten beschrijven een
//! eigen stem en sluiten imitatie uitdrukkelijk uit. Toonhoogte instellen kan bij geen van beide aanbieders.

use crate::spraak;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    /// Geschikt voor gesprekken (lage vertraging).
    pub realtime: bool,
    pub note: String,
    /// Talen die ARNET gebruikt en die het model volgens ElevenLabs ondersteunt.
    pub languages: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub character: String,
    /// "man" of "vrouw" (voor de lokale terugval).
    pub gender: String,
    /// Voorgesteld ElevenLabs-model.
    pub model: String,
    /// Beschrijving voor ElevenLabs Voice Design (een eigen stem, geen imitatie).
    pub design_prompt: String,
}

#[derive(Deserialize)]
struct Data {
    models: Vec<ModelInfo>,
    profiles: Vec<Profile>,
}

/// Profielen en modellen uit `data/stemmen.json` (gedeeld met de demo-backend). Kosten: ElevenLabs rekent
/// per teken volgens jouw abonnement; Flash is volgens ElevenLabs de helft goedkoper per teken dan Multilingual v2.
fn data() -> Data {
    serde_json::from_str(include_str!("../data/stemmen.json")).expect("data/stemmen.json is geldig (test controleert dit)")
}

pub fn models() -> Vec<ModelInfo> {
    data().models
}

pub fn profiles() -> Vec<Profile> {
    data().profiles
}

const NO_IMITATION: &str = " Original voice: avoid the recognizable vocal identity of any real broadcaster, actor or public figure.";

/// Ontwerptekst voor Voice Design, altijd met de regel tegen imitatie.
pub fn design_prompt(id: &str) -> Option<String> {
    profiles().into_iter().find(|p| p.id == id).map(|p| if p.design_prompt.contains("recognizable vocal identity") { p.design_prompt } else { format!("{}{NO_IMITATION}", p.design_prompt) })
}

/// Testtekst uit de opdracht (Documentary Deep NL); 100–1000 tekens zoals ElevenLabs vraagt.
pub const DOCUMENTARY_TEST: &str = "Het begon als een doodgewone avond. Niemand vermoedde op dat moment wat er enkele uren later zou gebeuren. Maar één klein detail veranderde uiteindelijk het hele onderzoek.";

/// Beste gratis lokale stem voor dit profiel en deze taal, als die bestaat (geen Arabische lokale stem).
pub fn local_voice(profile: &Profile, lang: &str) -> Option<&'static str> {
    let pick = |ids: &[&'static str]| ids.iter().copied().find(|id| spraak::voice(id).is_ok());
    match (lang, profile.gender.as_str()) {
        ("nl", "man") => pick(if profile.id == "voice_01" || profile.id == "voice_07" { &["nl_NL-pim-medium", "nl_NL-ronnie-medium"] } else { &["nl_NL-ronnie-medium", "nl_NL-pim-medium"] }),
        ("nl", _) => pick(&["nl_BE-nathalie-medium"]),
        ("en", "man") => pick(&["en_US-joe-medium", "en_US-bryce-medium", "jarvis-medium"]),
        ("en", "vrouw") => pick(&["en_GB-cori-medium", "en_US-kristin-medium", "en_GB-alba-medium"]),
        _ => None,
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Route {
    /// "elevenlabs", "lokaal" of "geen".
    pub provider: &'static str,
    /// ElevenLabs-stem-ID of lokale stem-ID; leeg bij "geen".
    pub voice: String,
    pub model: String,
    /// Uitleg in gewone taal (waarom deze route).
    pub reason: String,
}

/// Wie spreekt dit profiel in deze taal? `el_voice` = ingestelde ElevenLabs-stem-ID (leeg = geen),
/// `el_ready` = ElevenLabs mag nu (aan, bevestigd, sleutel, binnen de grens), `installed` = lokaal
/// geïnstalleerde stemmen, `local_override` = zelf gekozen lokale stem.
pub fn route(profile: &Profile, lang: &str, el_voice: &str, model: &str, el_ready: Result<(), String>, installed: &[String], local_override: &str) -> Route {
    let model = if model.is_empty() { profile.model.as_str() } else { model };
    let el_lang = models().iter().any(|m| m.id == model && m.languages.iter().any(|l| l == lang));
    if !el_voice.is_empty() && el_lang && el_ready.is_ok() {
        return Route { provider: "elevenlabs", voice: el_voice.into(), model: model.into(), reason: "ElevenLabs (betaald, door jou ingesteld)".into() };
    }
    let why_not_el = if el_voice.is_empty() { "geen ElevenLabs-stem ingesteld".to_string() } else { el_ready.err().unwrap_or_else(|| "taal niet ondersteund door dit model".into()) };
    let local = if !local_override.is_empty()
        && (spraak::voice(local_override).is_ok_and(|v| v.lang == lang)
            || crate::spraak_sherpa::supertonic_voice(local_override).is_some()
            || installed.iter().any(|i| i == local_override))
    {
        Some(local_override)
    } else if lang == "ar" {
        let preferred = if profile.gender == "man" { "supertonic-m1" } else { "supertonic-f1" };
        if installed.iter().any(|i| i == preferred) { Some(preferred) } else { local_voice(profile, lang) }
    } else {
        local_voice(profile, lang)
    };
    match local {
        Some(v) if installed.iter().any(|i| i == v) => Route { provider: "lokaal", voice: v.into(), model: String::new(), reason: format!("Gratis lokale stem ({why_not_el})") },
        Some(v) => Route { provider: "geen", voice: String::new(), model: String::new(), reason: format!("Lokale stem {v} is nog niet geïnstalleerd ({why_not_el})") },
        None => Route { provider: "geen", voice: String::new(), model: String::new(), reason: format!("Geen gratis lokale stem voor deze taal en dit profiel ({why_not_el})") },
    }
}

pub const LANGS: [&str; 3] = ["nl", "en", "ar"];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ProfileView {
    pub profile: Profile,
    pub design_prompt: String,
    pub settings: crate::weergave::LibraryVoice,
    /// Per taal (nl, en, ar): wie spreekt er nu en waarom.
    pub routes: Vec<(String, Route)>,
    pub rights: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overview {
    pub models: Vec<ModelInfo>,
    pub profiles: Vec<ProfileView>,
    /// `None` = ElevenLabs mag nu; anders de reden waarom niet.
    pub elevenlabs_blocked: Option<String>,
    pub has_key: bool,
    pub month_chars: u64,
    pub max_chars: u64,
    pub default_profile: String,
    /// "piper", "macos" of "geen".
    pub local_engine: String,
    pub not_supported: Vec<&'static str>,
}

/// Mag ElevenLabs nu (los van de stem)? Zelfde voorwaarden als `elevenlabs::allowed`, plus de sleutel.
pub fn elevenlabs_ready(paths: &crate::store::Paths, settings: &crate::store::Settings, has_key: bool) -> Result<(), String> {
    let probe = crate::store::Settings { elevenlabs_voice_id: "AAAAAAAAAAAAAAAAAAAA".into(), ..settings.clone() };
    crate::elevenlabs::allowed(paths, &probe, 1)?;
    if !has_key {
        return Err("Zet eerst je ElevenLabs-sleutel in Voice Studio → Snelheid van gesprekken → ElevenLabs".into());
    }
    Ok(())
}

/// Overzicht voor het scherm. `status` = de echte spraakstand (geïnstalleerde stemmen, motor).
pub fn overview(paths: &crate::store::Paths, settings: &crate::store::Settings, w: &crate::weergave::Weergave, status: &spraak::SpeechStatus, has_key: bool) -> Overview {
    let ready = elevenlabs_ready(paths, settings, has_key);
    let installed: Vec<String> = status.voices.iter().filter(|v| v.installed).map(|v| v.id.clone()).collect();
    let profiles = profiles()
        .into_iter()
        .map(|p| {
            let cfg = w.voice_library.get(&p.id).cloned().unwrap_or_default();
            let routes = LANGS
                .iter()
                .map(|lang| {
                    let mut r = route(&p, lang, &cfg.elevenlabs_voice_id, &cfg.model, ready.clone(), &installed, &cfg.local_voice);
                    // Op de Mac spreken de ingebouwde Mac-stemmen (geen Piper): de eerste in deze taal.
                    if r.provider != "elevenlabs" && status.tts_engine == "macos" {
                        if let Some(v) = status.voices.iter().find(|v| v.installed && v.lang == *lang) {
                            r = Route { provider: "lokaal", voice: v.id.clone(), model: String::new(), reason: format!("Gratis Mac-stem ({})", v.label) };
                        }
                    }
                    (lang.to_string(), r)
                })
                .collect();
            let local_license = local_voice(&p, "nl").and_then(|v| spraak::voice(v).ok()).map(|v| v.license).unwrap_or("–");
            ProfileView {
                design_prompt: design_prompt(&p.id).unwrap_or_default(),
                rights: format!(
                    "Lokaal: {local_license}, gratis en ook voor klanten bruikbaar. ElevenLabs: een stem in jouw eigen account; commercieel gebruik hangt af van je ElevenLabs-abonnement. Controleer dat vóór je de stem aan klanten levert; ARNET levert geen ElevenLabs-stem mee."
                ),
                settings: cfg,
                routes,
                profile: p,
            }
        })
        .collect();
    let usage = crate::elevenlabs::usage(paths);
    Overview {
        models: models(),
        profiles,
        elevenlabs_blocked: ready.err(),
        has_key,
        month_chars: usage.chars,
        max_chars: settings.elevenlabs_max_chars as u64,
        default_profile: w.voice_default.clone(),
        local_engine: status.tts_engine.clone(),
        not_supported: vec!["Toonhoogte: kan bij Piper, Mac-stemmen en ElevenLabs niet worden ingesteld.", "Arabisch lokaal: er is geen Piper-stem met een vrije licentie; Arabisch kan alleen via ElevenLabs."],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str) -> Profile {
        profiles().into_iter().find(|x| x.id == id).unwrap()
    }

    #[test]
    fn acht_profielen_met_eigen_ontwerp_zonder_imitatie() {
        let all = profiles();
        assert_eq!(all.len(), 8);
        let ids: Vec<_> = all.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, ["voice_01", "voice_02", "voice_03", "voice_04", "voice_05", "voice_06", "voice_07", "voice_08"]);
        assert_eq!(p("voice_01").name, "Documentary Deep NL");
        for x in &all {
            let d = design_prompt(&x.id).unwrap();
            assert!(d.contains("recognizable vocal identity"), "{}: regel tegen imitatie ontbreekt", x.id);
            assert!(!d.to_lowercase().contains("langenberg"), "geen naam van een bestaand persoon");
            assert!(models().iter().any(|m| m.id == x.model), "{}: onbekend model", x.id);
        }
        assert!((100..=1000).contains(&DOCUMENTARY_TEST.chars().count()));
    }

    #[test]
    fn lokale_terugval_per_taal_en_geslacht() {
        assert_eq!(local_voice(&p("voice_01"), "nl"), Some("nl_NL-pim-medium"));
        assert_eq!(local_voice(&p("voice_05"), "nl"), Some("nl_BE-nathalie-medium"));
        assert_eq!(local_voice(&p("voice_05"), "en"), Some("en_GB-cori-medium"));
        assert_eq!(local_voice(&p("voice_03"), "en"), Some("en_US-joe-medium"));
        assert_eq!(local_voice(&p("voice_05"), "ar"), None, "geen lokale Arabische stem met vrije licentie");
    }

    #[test]
    fn route_elevenlabs_alleen_als_het_mag_anders_eerlijk_lokaal_of_geen() {
        let inst = vec!["nl_NL-pim-medium".to_string()];
        let ok: Result<(), String> = Ok(());
        let r = route(&p("voice_01"), "nl", "21m00Tcm4TlvDq8ikWAM", "", ok.clone(), &inst, "");
        assert_eq!((r.provider, r.model.as_str()), ("elevenlabs", "eleven_v4"));
        // Niet bevestigd: gratis lokaal, met de reden.
        let r = route(&p("voice_01"), "nl", "21m00Tcm4TlvDq8ikWAM", "", Err("Bevestig eerst dat ElevenLabs geld kost".into()), &inst, "");
        assert_eq!((r.provider, r.voice.as_str()), ("lokaal", "nl_NL-pim-medium"));
        assert!(r.reason.contains("geld kost"));
        // Geen stem-ID: lokaal; lokale stem niet geïnstalleerd: "geen" met uitleg.
        assert_eq!(route(&p("voice_02"), "nl", "", "", ok.clone(), &inst, "").provider, "geen");
        assert_eq!(route(&p("voice_01"), "nl", "", "", ok.clone(), &inst, "").provider, "lokaal");
        // Arabisch: alleen ElevenLabs, lokaal bestaat niet.
        assert_eq!(route(&p("voice_05"), "ar", "21m00Tcm4TlvDq8ikWAM", "eleven_flash_v2_5", ok.clone(), &inst, "").provider, "elevenlabs");
        let r = route(&p("voice_05"), "ar", "", "", ok, &inst, "");
        assert!(r.provider == "geen" && r.reason.contains("Geen gratis lokale stem"));
    }

    #[test]
    fn overzicht_eerlijk_zonder_elevenlabs_en_met_mac_stemmen() {
        let d = tempfile::tempdir().unwrap();
        let paths = crate::store::Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let settings = crate::store::Settings::default();
        let mut w = crate::weergave::Weergave::default();
        w.voice_library.insert("voice_01".into(), crate::weergave::LibraryVoice { elevenlabs_voice_id: "21m00Tcm4TlvDq8ikWAM".into(), ..Default::default() });
        let st = |engine: &str, voices: Vec<spraak::VoiceInfo>| spraak::SpeechStatus { stt_program: true, stt_models: vec![], stt_ready: true, tts_engine: engine.into(), tts_engine_installed: true, tts_engine_size: 0, voices, tts_ready: true, vad: None, kroko: None, kroko_program: false, barge_vad: false };
        let vi = |id: &str, lang: &str| spraak::VoiceInfo { id: id.into(), label: id.into(), lang: lang.into(), size: 0, license: "x".into(), installed: true };
        let o = overview(&paths, &settings, &w, &st("piper", vec![vi("nl_NL-pim-medium", "nl")]), false);
        assert_eq!(o.profiles.len(), 8);
        assert!(o.elevenlabs_blocked.as_deref().unwrap().contains("staat niet aan"), "standaard nooit betaald");
        let doc = &o.profiles[0];
        let nl = &doc.routes.iter().find(|(l, _)| l == "nl").unwrap().1;
        assert_eq!((nl.provider, nl.voice.as_str()), ("lokaal", "nl_NL-pim-medium"), "ElevenLabs uit → gratis lokaal");
        assert!(doc.rights.contains("abonnement"));
        // Mac: de ingebouwde Nederlandse Mac-stem spreekt, niet "niet geïnstalleerd".
        let o = overview(&paths, &settings, &w, &st("macos", vec![vi("Xander", "nl")]), false);
        let nl = &o.profiles[1].routes.iter().find(|(l, _)| l == "nl").unwrap().1;
        assert_eq!((nl.provider, nl.voice.as_str()), ("lokaal", "Xander"));
        assert_eq!(o.not_supported.len(), 2);
    }
}
