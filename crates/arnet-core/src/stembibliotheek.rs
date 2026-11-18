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
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ModelInfo {
    pub id: &'static str,
    pub name: &'static str,
    /// Geschikt voor gesprekken (lage vertraging).
    pub realtime: bool,
    pub note: &'static str,
    /// Talen die ARNET gebruikt en die het model volgens ElevenLabs ondersteunt.
    pub languages: Vec<&'static str>,
}

/// Gecontroleerd op elevenlabs.io/docs/overview/models (18-11-2026). Kosten: ElevenLabs rekent per teken
/// volgens jouw abonnement; Flash is volgens ElevenLabs de helft goedkoper per teken dan Multilingual v2.
pub fn models() -> Vec<ModelInfo> {
    let all = vec!["nl", "en", "ar"];
    vec![
        ModelInfo { id: "eleven_flash_v2_5", name: "Flash v2.5", realtime: true, note: "Snelst en goedkoopst per teken (±100 ms). Standaard voor gesprekken.", languages: all.clone() },
        ModelInfo { id: "eleven_v4_turbo", name: "v4 Turbo", realtime: true, note: "Expressiever, ook realtime (±100 ms).", languages: all.clone() },
        ModelInfo { id: "eleven_v4", name: "v4", realtime: false, note: "Meest expressief; voor voice-overs en documentaires (niet voor gesprekken).", languages: all.clone() },
        ModelInfo { id: "eleven_multilingual_v2", name: "Multilingual v2", realtime: false, note: "Stabiel en natuurlijk; duurder per teken dan Flash.", languages: all.clone() },
        ModelInfo { id: "eleven_v3", name: "v3", realtime: false, note: "Expressief, max. 5.000 tekens per keer.", languages: all },
    ]
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub character: &'static str,
    /// "man" of "vrouw" (voor de lokale terugval).
    pub gender: &'static str,
    /// Voorgesteld ElevenLabs-model.
    pub model: &'static str,
    /// Beschrijving voor ElevenLabs Voice Design (een eigen stem, geen imitatie).
    pub design_prompt: &'static str,
}

const NO_IMITATION: &str = " Original voice: avoid the recognizable vocal identity of any real broadcaster, actor or public figure.";

pub fn profiles() -> Vec<Profile> {
    vec![
        Profile { id: "voice_01", name: "Documentary Deep NL", character: "Diepe Nederlandse documentairestem", gender: "man", model: "eleven_v4",
            design_prompt: "Create an original mature Dutch male documentary narrator voice with a naturally deep, warm baritone, subtle grain, excellent articulation, measured pacing and calm authority. Neutral Netherlands Dutch accent. The delivery should feel trustworthy, grounded and quietly cinematic, with realistic pauses and understated suspense. Maintain natural conversational warmth, avoiding theatrical exaggeration, artificial bass processing, robotic rhythm or the recognizable vocal identity of any real broadcaster or performer. The voice must also work naturally for everyday AI assistant conversations." },
        Profile { id: "voice_02", name: "Dutch News", character: "Neutrale, professionele Nederlandse nieuwslezer", gender: "man", model: "eleven_flash_v2_5",
            design_prompt: "A neutral, professional Dutch male news presenter voice, clear standard Netherlands Dutch, even pacing, calm and trustworthy, no regional accent." },
        Profile { id: "voice_03", name: "Jarvis", character: "Rustige, futuristische en intelligente mannenstem", gender: "man", model: "eleven_flash_v2_5",
            design_prompt: "A calm, intelligent, slightly futuristic male AI assistant voice, smooth mid-low tone, precise diction, polite and composed, suitable for English and Dutch." },
        Profile { id: "voice_04", name: "Atlas", character: "Warme, overtuigende en vriendelijke mannenstem", gender: "man", model: "eleven_flash_v2_5",
            design_prompt: "A warm, friendly and persuasive male voice, confident but approachable, natural conversational rhythm, Dutch and English." },
        Profile { id: "voice_05", name: "Aria", character: "Natuurlijke en expressieve vrouwelijke AI-assistent", gender: "vrouw", model: "eleven_flash_v2_5",
            design_prompt: "A natural, expressive young adult female AI assistant voice, warm and lively, clear articulation, friendly and helpful, Dutch and English." },
        Profile { id: "voice_06", name: "Sophia", character: "Elegante, rustige en zakelijke vrouwenstem", gender: "vrouw", model: "eleven_flash_v2_5",
            design_prompt: "An elegant, calm and businesslike female voice, composed and articulate, mid tone, suited for professional briefings in Dutch and English." },
        Profile { id: "voice_07", name: "Cinematic", character: "Krachtige en dramatische vertelstem", gender: "man", model: "eleven_v4",
            design_prompt: "A powerful, dramatic cinematic narrator voice, deep and resonant, controlled intensity, suited for trailers and storytelling, without exaggerated movie-trailer clichés." },
        Profile { id: "voice_08", name: "Casual", character: "Informele, spontane en menselijke stem", gender: "vrouw", model: "eleven_flash_v2_5",
            design_prompt: "A casual, spontaneous and very human-sounding female voice, relaxed and friendly, natural small hesitations, everyday conversational Dutch and English." },
    ]
}

/// Ontwerptekst voor Voice Design, altijd met de regel tegen imitatie.
pub fn design_prompt(id: &str) -> Option<String> {
    profiles().into_iter().find(|p| p.id == id).map(|p| if p.design_prompt.contains("recognizable vocal identity") { p.design_prompt.to_string() } else { format!("{}{NO_IMITATION}", p.design_prompt) })
}

/// Testtekst uit de opdracht (Documentary Deep NL); 100–1000 tekens zoals ElevenLabs vraagt.
pub const DOCUMENTARY_TEST: &str = "Het begon als een doodgewone avond. Niemand vermoedde op dat moment wat er enkele uren later zou gebeuren. Maar één klein detail veranderde uiteindelijk het hele onderzoek.";

/// Beste gratis lokale stem voor dit profiel en deze taal, als die bestaat (geen Arabische lokale stem).
pub fn local_voice(profile: &Profile, lang: &str) -> Option<&'static str> {
    let pick = |ids: &[&'static str]| ids.iter().copied().find(|id| spraak::voice(id).is_ok());
    match (lang, profile.gender) {
        ("nl", "man") => pick(if profile.id == "voice_01" || profile.id == "voice_07" { &["nl_NL-pim-medium", "nl_NL-ronnie-medium"] } else { &["nl_NL-ronnie-medium", "nl_NL-pim-medium"] }),
        ("nl", _) => pick(&["nl_BE-nathalie-medium"]),
        ("en", "vrouw") => pick(&["en_GB-cori-medium"]),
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
    let model = if model.is_empty() { profile.model } else { model };
    let el_lang = models().iter().any(|m| m.id == model && m.languages.contains(&lang));
    if !el_voice.is_empty() && el_lang {
        if el_ready.is_ok() {
            return Route { provider: "elevenlabs", voice: el_voice.into(), model: model.into(), reason: "ElevenLabs (betaald, door jou ingesteld)".into() };
        }
    }
    let why_not_el = if el_voice.is_empty() { "geen ElevenLabs-stem ingesteld".to_string() } else { el_ready.err().unwrap_or_else(|| "taal niet ondersteund door dit model".into()) };
    let local = if !local_override.is_empty() && spraak::voice(local_override).is_ok_and(|v| v.lang == lang) { Some(local_override) } else { local_voice(profile, lang) };
    match local {
        Some(v) if installed.iter().any(|i| i == v) => Route { provider: "lokaal", voice: v.into(), model: String::new(), reason: format!("Gratis lokale stem ({why_not_el})") },
        Some(v) => Route { provider: "geen", voice: String::new(), model: String::new(), reason: format!("Lokale stem {v} is nog niet geïnstalleerd ({why_not_el})") },
        None => Route { provider: "geen", voice: String::new(), model: String::new(), reason: format!("Geen gratis lokale stem voor deze taal en dit profiel ({why_not_el})") },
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
        let ids: Vec<_> = all.iter().map(|x| x.id).collect();
        assert_eq!(ids, ["voice_01", "voice_02", "voice_03", "voice_04", "voice_05", "voice_06", "voice_07", "voice_08"]);
        assert_eq!(p("voice_01").name, "Documentary Deep NL");
        for x in &all {
            let d = design_prompt(x.id).unwrap();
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
        assert_eq!(local_voice(&p("voice_03"), "en"), None, "geen lokale Engelse mannenstem");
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
}
