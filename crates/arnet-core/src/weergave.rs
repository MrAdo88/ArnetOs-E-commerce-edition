//! Weergave-voorkeuren van de interface (B73): licht of donker, dichtheid, ingeklapte zijbalk,
//! vastgepinde pagina's, welke blokken op Home staan, beweging en de naam in de begroeting.
//!
//! Bewust een eigen bestand naast `instellingen.json`: deze keuzes veranderen vaak met één klik
//! (zijbalk inklappen, iets vastpinnen) en mogen een half ingevuld formulier bij Instellingen
//! nooit overschrijven. Ze raken geen geld, sleutels of agents; daarom geen regel in het
//! actielogboek per klik. Een beschadigd bestand geeft de standaardweergave (nooit een lege app).

use crate::store::{read_json, write_json, Paths};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const THEMES: [&str; 3] = ["donker", "licht", "systeem"];
pub const DENSITIES: [&str; 2] = ["ruim", "compact"];
/// Blokken op Home die de gebruiker kan verbergen of verplaatsen.
pub const BLOCKS: [&str; 8] = ["vandaag", "agents", "activiteit", "snelstart", "aanbevolen", "bedrijf", "systeem", "browser"];
/// Tekstgroottes (B211).
pub const TEXT_SIZES: [&str; 3] = ["normaal", "groot", "extra"];
/// B574: ingebouwde lettertypes (100% lokaal/offline).
pub const FONTS: [&str; 5] = ["inter", "atkinson", "lexend", "jakarta", "systeem"];
/// B574: regel- en alinea-afstand in de chat en lange teksten.
pub const READING_SPACES: [&str; 2] = ["normaal", "ruim"];
/// B574: kleurstijl voor rollen in de chat (neongroene huisstijl blijft altijd behouden).
pub const CHAT_COLORS: [&str; 3] = ["neon", "contrast", "rustig"];
pub const MAX_PINNED: usize = 12;
/// Talen van de interface (B100); "" = nog niet gekozen of "volgt de interfacetaal".
pub const LANGUAGES: [&str; 4] = ["", "nl", "en", "ar"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weergave {
    pub theme: String,
    pub density: String,
    /// Tekstgrootte in de hele app (B211): "normaal", "groot" (aanbevolen, standaard) of "extra".
    pub text_size: String,
    /// B574: lettertype: "inter" (standaard), "atkinson" (extra leesbaar), "lexend", "jakarta" of "systeem".
    pub font_family: String,
    /// B574: leesruimte (regel- en alinea-afstand): "ruim" (standaard) of "normaal".
    pub reading_space: String,
    /// B574: kleurrollen in de chat (neongroen voor eigen tekst blijft): "neon" (standaard), "contrast" of "rustig".
    pub chat_colors: String,
    pub sidebar_collapsed: bool,
    /// Rechterbalk (Actieve agents, ARNET Voice, gesprek; B82) ingeklapt.
    pub rail_collapsed: bool,
    /// Pagina-ID's (bijv. "invoices") in Snel starten en bovenaan de zijbalk.
    pub pinned: Vec<String>,
    /// Bewegende agents en overgangen. Uit = rustig scherm (ook als het systeem minder beweging vraagt).
    pub motion: bool,
    /// Avataranimaties (B74): de portretten van de agents bewegen met hun toestand. Uit = stilstaand.
    pub avatar_motion: bool,
    /// Avatar van ARIA uit de Avatar Collection (bijv. "maya"); leeg = het vaste portret.
    /// Alleen een uiterlijk: geen rol, recht of werkstroom.
    pub aria_avatar: String,
    /// Hoe ARIA getoond wordt (B228): "2d" (vast portret), "2.5d" (levend met diepte) of "3d"
    /// (personage uit de collectie). Leeg = zoals voorheen: 3D als er een personage gekozen is.
    pub aria_weergave: String,
    /// Kwaliteit van de 3D-weergave (B229): "auto" (standaard), "eco", "balanced" of "ultra".
    pub visual_kwaliteit: String,
    /// Startscherm (Welcome Hub, B256) bij het openen van de app tonen. Standaard aan.
    pub startup_hub: bool,
    pub hidden_blocks: Vec<String>,
    pub block_order: Vec<String>,
    /// Naam in de begroeting ("Goedemiddag, Sanne"); leeg = zonder naam.
    pub display_name: String,
    pub assistant_name: String,
    /// Spraak (B83): antwoorden voorlezen nadat je met je stem iets vroeg.
    pub voice_reply: bool,
    /// Gekozen stem ("" = automatisch, in de taal van het antwoord).
    pub voice_id: String,
    /// Spreektempo 0,5–2 (1 = normaal).
    pub voice_speed: f32,
    /// Taal van wat je zegt: "auto", "nl", "en" of "ar".
    pub voice_lang: String,
    /// De gebruiker heeft uitgelegd gekregen en bevestigd wanneer de microfoon aan staat.
    pub voice_mic_ok: bool,
    /// Onderbreken met je stem (B183): de microfoon (met echo-onderdrukking) luistert ook terwijl ARIA
    /// spreekt; praat je erdoorheen, dan stopt ARIA en wordt wat je zegt de nieuwe vraag. Standaard uit.
    pub voice_barge_in: bool,
    /// Meeschrijven met Kroko-ASR NL (B375): tijdens het praten de tussentekst tonen. Standaard uit; werkt
    /// alleen als het model gedownload is. De eindtekst komt altijd van Parakeet of Whisper.
    pub voice_live_kroko: bool,
    /// Eigen stem en tempo per agent (Voice Studio, B83); sleutel = agent-id of "aria".
    pub voice_profiles: BTreeMap<String, VoiceProfile>,
    /// Voice Library (B178): instellingen per stemprofiel (voice_01..voice_08).
    pub voice_library: BTreeMap<String, LibraryVoice>,
    /// Standaard stemprofiel uit de Voice Library; "" = zoals voorheen (de gekozen lokale stem).
    pub voice_default: String,
    /// Aanpas-studio (B109): eigen uiterlijk bovenop het gekozen personage; sleutel = agent-id of "aria".
    /// Alleen een uiterlijk: geen rol, recht of werkstroom.
    pub avatar_custom: BTreeMap<String, AvatarCustom>,
    /// Teams fase C (B100): taal van de interface. "" = nog niet gekozen (de app stelt dan de
    /// systeemtaal voor); "nl", "en" of "ar" (rechts naar links).
    pub ui_language: String,
    /// Voorkeurstaal voor gesprekken met ARIA en de agents. "" = gelijk aan de interfacetaal.
    /// ARIA antwoordt nog steeds in de taal van je vraag; dit is de taal bij twijfel.
    pub chat_language: String,
    /// Taal van zakelijke content (posts, mails, offertes). "" = gelijk aan de interfacetaal.
    pub content_language: String,
    /// Tijdzone (IANA, bijv. "Europe/Amsterdam"). "" = die van de computer.
    pub timezone: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceProfile {
    /// "" = de standaardstem.
    pub voice_id: String,
    pub speed: f32,
    /// Stemprofiel uit de Voice Library (B178); "" = de standaard.
    pub library: String,
}

impl Default for VoiceProfile {
    fn default() -> Self {
        Self { voice_id: String::new(), speed: 1.0, library: String::new() }
    }
}

/// Instellingen van één stemprofiel in de Voice Library (B178). ElevenLabs-velden doen alleen iets als
/// ElevenLabs aan staat en bevestigd is; anders spreekt de gratis lokale stem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryVoice {
    /// ElevenLabs-stem-ID (zelf ingevuld of via Voice Design gemaakt); "" = geen.
    pub elevenlabs_voice_id: String,
    /// ElevenLabs-model; "" = het voorgestelde model van het profiel.
    pub model: String,
    pub stability: f32,
    pub similarity: f32,
    /// Expressiviteit (ElevenLabs "style"); boven 0 kan het iets vertragen.
    pub style: f32,
    /// Eigen lokale stem (Piper/Mac); "" = automatisch per taal.
    pub local_voice: String,
}

impl Default for LibraryVoice {
    fn default() -> Self {
        Self { elevenlabs_voice_id: String::new(), model: String::new(), stability: 0.5, similarity: 0.75, style: 0.0, local_voice: String::new() }
    }
}

pub const MAX_VOICE_PROFILES: usize = 40;

/// Eigen keuzes in de aanpas-studio. Leeg of -1 = zoals het gekozen personage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AvatarCustom {
    /// Kleuren als "#rrggbb"; "" = van het personage.
    pub skin: String,
    pub hair: String,
    pub eye: String,
    pub cloth: String,
    pub accent: String,
    /// "", "short", "long", "curly", "braids", "bun" of "hijab".
    pub hair_style: String,
    /// -1 of 0–3.
    pub hair_variant: i8,
    /// -1 of 0–4 (pak, hoodie, T-shirt, coltrui, tech-jack).
    pub outfit: i8,
    /// -1 (personage), 0 (uit) of 1 (aan).
    pub glasses: i8,
    pub headphones: i8,
    pub earrings: i8,
    /// -1 of 0–2 (geen, stoppels, vol).
    pub beard: i8,
}

impl Default for AvatarCustom {
    fn default() -> Self {
        Self { skin: String::new(), hair: String::new(), eye: String::new(), cloth: String::new(), accent: String::new(), hair_style: String::new(), hair_variant: -1, outfit: -1, glasses: -1, headphones: -1, earrings: -1, beard: -1 }
    }
}

pub const MAX_AVATAR_CUSTOM: usize = 80;
const HAIR_STYLES: [&str; 7] = ["", "short", "long", "curly", "braids", "bun", "hijab"];

fn hex_color(s: &str) -> bool {
    s.is_empty() || (s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()))
}

impl AvatarCustom {
    fn valid(&self) -> bool {
        [&self.skin, &self.hair, &self.eye, &self.cloth, &self.accent].iter().all(|c| hex_color(c))
            && HAIR_STYLES.contains(&self.hair_style.as_str())
            && (-1..=3).contains(&self.hair_variant)
            && (-1..=4).contains(&self.outfit)
            && [self.glasses, self.headphones, self.earrings].iter().all(|v| (-1..=1).contains(v))
            && (-1..=2).contains(&self.beard)
    }
}

impl Default for Weergave {
    fn default() -> Self {
        Self {
            theme: "donker".into(),
            density: "ruim".into(),
            text_size: "groot".into(),
            font_family: "inter".into(),
            reading_space: "ruim".into(),
            chat_colors: "neon".into(),
            sidebar_collapsed: false,
            rail_collapsed: false,
            pinned: Vec::new(),
            motion: true,
            avatar_motion: true,
            aria_avatar: String::new(),
            aria_weergave: String::new(),
            visual_kwaliteit: "auto".into(),
            startup_hub: true,
            hidden_blocks: Vec::new(),
            block_order: BLOCKS.iter().map(|b| b.to_string()).collect(),
            display_name: String::new(),
            assistant_name: "ARIA".into(),
            voice_reply: true,
            voice_id: String::new(),
            voice_speed: 1.0,
            voice_lang: "auto".into(),
            voice_mic_ok: false,
            voice_barge_in: false,
            voice_live_kroko: false,
            voice_profiles: BTreeMap::new(),
            voice_library: BTreeMap::new(),
            voice_default: String::new(),
            avatar_custom: BTreeMap::new(),
            ui_language: String::new(),
            chat_language: String::new(),
            content_language: String::new(),
            timezone: String::new(),
        }
    }
}

fn page_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 40 && s.chars().all(|c| c.is_ascii_lowercase() || c == '-' || c == '_')
}

fn plain_text(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(char::is_control)
}

impl Weergave {
    /// Taal voor gesprekken: de eigen keuze, anders de interfacetaal ("" = nog niets gekozen).
    pub fn chat_lang(&self) -> &str {
        if self.chat_language.is_empty() { &self.ui_language } else { &self.chat_language }
    }

    /// Taal voor de spraakherkenning (B239). "auto" liet Whisper per stukje gokken, waardoor Nederlands en Engels
    /// door elkaar kwamen; nu: de eigen keuze, anders de gesprekstaal, anders Nederlands.
    pub fn stt_lang(&self) -> &str {
        let ok = |l: &str| ["nl", "en", "ar"].contains(&l);
        if ok(&self.voice_lang) {
            &self.voice_lang
        } else if ok(self.chat_lang()) {
            self.chat_lang()
        } else {
            "nl"
        }
    }

    /// Taal voor zakelijke content: de eigen keuze, anders de interfacetaal.
    pub fn content_lang(&self) -> &str {
        if self.content_language.is_empty() { &self.ui_language } else { &self.content_language }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !THEMES.contains(&self.theme.as_str()) {
            return Err("Kies donker, licht of systeem".into());
        }
        if !TEXT_SIZES.contains(&self.text_size.as_str()) {
            return Err("Kies tekstgrootte normaal, groot of extra groot".into());
        }
        if !FONTS.contains(&self.font_family.as_str()) {
            return Err("Kies lettertype inter, atkinson, lexend, jakarta of systeem".into());
        }
        if !READING_SPACES.contains(&self.reading_space.as_str()) {
            return Err("Kies leesruimte normaal of ruim".into());
        }
        if !CHAT_COLORS.contains(&self.chat_colors.as_str()) {
            return Err("Kies chat-kleuren neon, contrast of rustig".into());
        }
        if !DENSITIES.contains(&self.density.as_str()) {
            return Err("Kies ruim of compact".into());
        }
        if self.pinned.len() > MAX_PINNED {
            return Err(format!("Je kunt maximaal {MAX_PINNED} apps vastpinnen"));
        }
        if !self.pinned.iter().all(|p| page_id(p)) {
            return Err("Onbekende pagina bij vastgepinde apps".into());
        }
        if !self.hidden_blocks.iter().chain(&self.block_order).all(|b| BLOCKS.contains(&b.as_str())) {
            return Err("Onbekend blok op Home".into());
        }
        if !plain_text(&self.display_name, 40) {
            return Err("Je naam mag maximaal 40 tekens zijn".into());
        }
        let name = self.assistant_name.trim();
        if name.is_empty() || !plain_text(name, 20) {
            return Err("De naam van de assistent is 1 tot 20 tekens".into());
        }
        if !(0.5..=2.0).contains(&self.voice_speed) {
            return Err("Het spreektempo is 0,5 tot 2".into());
        }
        if !["auto", "nl", "en", "ar"].contains(&self.voice_lang.as_str()) {
            return Err("Kies automatisch, Nederlands, Engels of Arabisch".into());
        }
        if !self.aria_avatar.is_empty() && !page_id(&self.aria_avatar) {
            return Err("Onbekende avatar voor de assistent".into());
        }
        if !["auto", "eco", "balanced", "ultra"].contains(&self.visual_kwaliteit.as_str()) {
            return Err("Kies 3D-kwaliteit automatisch, Eco, Balanced of Ultra".into());
        }
        if !["", "2d", "2.5d", "3d"].contains(&self.aria_weergave.as_str()) {
            return Err("Kies 2D, 2.5D of 3D voor de assistent".into());
        }
        if !plain_text(&self.voice_id, 80) {
            return Err("Onbekende stem".into());
        }
        for lang in [&self.ui_language, &self.chat_language, &self.content_language] {
            if !LANGUAGES.contains(&lang.as_str()) {
                return Err("Kies Nederlands, Engels of Arabisch".into());
            }
        }
        if !self.timezone.is_empty() && self.timezone.parse::<chrono_tz::Tz>().is_err() {
            return Err(format!("Onbekende tijdzone: {}", self.timezone));
        }
        if self.voice_profiles.len() > MAX_VOICE_PROFILES {
            return Err("Te veel stemprofielen".into());
        }
        for (agent, prof) in &self.voice_profiles {
            if !page_id(agent) || !plain_text(&prof.voice_id, 80) {
                return Err("Onbekende agent of stem in een stemprofiel".into());
            }
            if !(0.5..=2.0).contains(&prof.speed) {
                return Err("Het spreektempo is 0,5 tot 2".into());
            }
            if !prof.library.is_empty() && !crate::stembibliotheek::profiles().iter().any(|p| p.id == prof.library) {
                return Err("Onbekend stemprofiel bij een agent".into());
            }
        }
        if !self.voice_default.is_empty() && !crate::stembibliotheek::profiles().iter().any(|p| p.id == self.voice_default) {
            return Err("Onbekend standaard stemprofiel".into());
        }
        for (id, v) in &self.voice_library {
            if !crate::stembibliotheek::profiles().iter().any(|p| &p.id == id) {
                return Err("Onbekend stemprofiel in de Voice Library".into());
            }
            if !v.elevenlabs_voice_id.is_empty() && !crate::elevenlabs::valid_voice_id(&v.elevenlabs_voice_id) {
                return Err("Ongeldige ElevenLabs-stem-ID".into());
            }
            if !v.model.is_empty() && !crate::elevenlabs::MODELS.contains(&v.model.as_str()) {
                return Err("Onbekend ElevenLabs-model".into());
            }
            if [v.stability, v.similarity, v.style].iter().any(|x| !x.is_finite() || !(0.0..=1.0).contains(x)) {
                return Err("Stability, similarity en expressiviteit lopen van 0 tot 1".into());
            }
            if !v.local_voice.is_empty() && !crate::spraak::is_known_local_voice(&v.local_voice) {
                return Err("Onbekende lokale stem".into());
            }
        }
        if self.avatar_custom.len() > MAX_AVATAR_CUSTOM {
            return Err("Te veel aangepaste avatars".into());
        }
        for (who, custom) in &self.avatar_custom {
            if !page_id(who) || !custom.valid() {
                return Err("Onbekende keuze in de aanpas-studio".into());
            }
        }
        Ok(())
    }

    /// Dubbele waarden weg en blokken die in een oudere volgorde ontbreken achteraan erbij,
    /// zodat een nieuw blok na een update nooit onvindbaar is.
    fn normalized(mut self) -> Self {
        dedup(&mut self.pinned);
        dedup(&mut self.hidden_blocks);
        dedup(&mut self.block_order);
        for b in BLOCKS {
            if !self.block_order.iter().any(|x| x == b) {
                self.block_order.push(b.to_string());
            }
        }
        self.display_name = self.display_name.trim().to_string();
        self.assistant_name = self.assistant_name.trim().to_string();
        self
    }
}

fn dedup(list: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    list.retain(|x| seen.insert(x.clone()));
}

fn file(paths: &Paths) -> PathBuf {
    paths.global_config_dir().join("weergave.json")
}

pub fn load(paths: &Paths) -> Weergave {
    match read_json::<Weergave>(&file(paths)) {
        Ok(w) if w.validate().is_ok() => w.normalized(),
        _ => Weergave::default(),
    }
}

pub fn save(paths: &Paths, new: &Weergave) -> Result<Weergave, String> {
    let w = new.clone().normalized();
    w.validate()?;
    write_json(&file(paths), &w)?;
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            config_dir: dir.path().join("config"),
            data_dir: dir.path().join("data"),
        };
        (dir, paths)
    }

    #[test]
    fn talen_en_tijdzone_b100() {
        let (_d, p) = temp();
        let w = load(&p);
        assert_eq!((w.ui_language.as_str(), w.chat_lang(), w.timezone.as_str()), ("", "", ""), "nog niets gekozen");
        let ar = Weergave { ui_language: "ar".into(), timezone: "Asia/Dubai".into(), ..w.clone() };
        let saved = save(&p, &ar).unwrap();
        assert_eq!((saved.chat_lang(), saved.content_lang()), ("ar", "ar"), "standaard volgen gesprek en content de interface");
        let los = Weergave { chat_language: "en".into(), content_language: "nl".into(), ..saved };
        let saved = save(&p, &los).unwrap();
        assert_eq!((saved.ui_language.as_str(), saved.chat_lang(), saved.content_lang()), ("ar", "en", "nl"), "apart instelbaar");
        for bad in [
            Weergave { ui_language: "fr".into(), ..w.clone() },
            Weergave { chat_language: "xx".into(), ..w.clone() },
            Weergave { timezone: "Mars/Olympus".into(), ..w.clone() },
        ] {
            assert!(save(&p, &bad).is_err());
        }
        // Oud bestand zonder deze velden: blijft werken.
        std::fs::write(p.global_config_dir().join("weergave.json"), r#"{"theme":"licht"}"#).unwrap();
        assert_eq!(load(&p).ui_language, "");
        // B239: spraakherkenning nooit meer op "auto" (gaf Nederlands en Engels door elkaar)
        let d = Weergave::default();
        assert_eq!(d.stt_lang(), "nl", "niets gekozen: Nederlands");
        assert_eq!(Weergave { ui_language: "en".into(), ..d.clone() }.stt_lang(), "en", "volgt de taal van ARNET");
        assert_eq!(Weergave { ui_language: "en".into(), voice_lang: "nl".into(), ..d.clone() }.stt_lang(), "nl", "eigen keuze gaat voor");
    }

    #[test]
    fn standaard_en_bewaren() {
        let (_d, p) = temp();
        let w = load(&p);
        assert_eq!(w, Weergave::default());
        assert_eq!(w.block_order.len(), BLOCKS.len());
        let mut nieuw = w.clone();
        nieuw.theme = "licht".into();
        nieuw.pinned = vec!["invoices".into(), "webshop".into(), "invoices".into()];
        nieuw.display_name = "  Sanne ".into();
        let saved = save(&p, &nieuw).unwrap();
        assert_eq!(saved.pinned, vec!["invoices", "webshop"]);
        assert_eq!(saved.display_name, "Sanne");
        assert_eq!(load(&p), saved);
    }

    #[test]
    fn tekstgrootte_standaard_groot_en_oude_bestanden_krijgen_hem_ook_b211() {
        let (_d, p) = temp();
        assert_eq!(load(&p).text_size, "groot");
        // Een bestand van vóór B211 (zonder text_size) houdt alles en krijgt "groot".
        let mut old = serde_json::to_value(Weergave { theme: "licht".into(), ..Weergave::default() }).unwrap();
        old.as_object_mut().unwrap().remove("text_size");
        let w: Weergave = serde_json::from_value(old).unwrap();
        assert_eq!((w.theme.as_str(), w.text_size.as_str()), ("licht", "groot"));
        let saved = save(&p, &Weergave { text_size: "extra".into(), ..Weergave::default() }).unwrap();
        assert_eq!(load(&p).text_size, saved.text_size);
    }

    #[test]
    fn foute_keuzes_worden_geweigerd() {
        let (_d, p) = temp();
        let ok = Weergave::default();
        for bad in [
            Weergave { theme: "paars".into(), ..ok.clone() },
            Weergave {
                density: "piepklein".into(),
                ..ok.clone()
            },
            Weergave { text_size: "reuze".into(), ..ok.clone() },
            Weergave {
                pinned: (b'a'..=b'm').map(|c| format!("p{}", c as char)).collect(),
                ..ok.clone()
            },
            Weergave {
                pinned: vec!["../etc".into()],
                ..ok.clone()
            },
            Weergave {
                hidden_blocks: vec!["onbekend".into()],
                ..ok.clone()
            },
            Weergave {
                assistant_name: "   ".into(),
                ..ok.clone()
            },
            Weergave {
                display_name: "a\u{7}b".into(),
                ..ok.clone()
            },
            Weergave { voice_speed: 3.0, ..ok.clone() },
            Weergave { voice_speed: f32::NAN, ..ok.clone() },
            Weergave { voice_lang: "fr".into(), ..ok.clone() },
            Weergave { voice_profiles: [("../x".to_string(), VoiceProfile::default())].into(), ..ok.clone() },
            Weergave { avatar_custom: [("../x".to_string(), AvatarCustom::default())].into(), ..ok.clone() },
            Weergave { avatar_custom: [("aria".to_string(), AvatarCustom { skin: "rood".into(), ..AvatarCustom::default() })].into(), ..ok.clone() },
            Weergave { avatar_custom: [("aria".to_string(), AvatarCustom { skin: "#12345g".into(), ..AvatarCustom::default() })].into(), ..ok.clone() },
            Weergave { avatar_custom: [("aria".to_string(), AvatarCustom { outfit: 9, ..AvatarCustom::default() })].into(), ..ok.clone() },
            Weergave { avatar_custom: [("aria".to_string(), AvatarCustom { hair_style: "mohawk".into(), ..AvatarCustom::default() })].into(), ..ok.clone() },
            Weergave { voice_profiles: [("marketing".to_string(), VoiceProfile { voice_id: String::new(), speed: 9.0, library: String::new() })].into(), ..ok.clone() },
        ] {
            assert!(save(&p, &bad).is_err(), "{bad:?}");
        }
        assert_eq!(load(&p), Weergave::default(), "niets bewaard");
    }

    #[test]
    fn beschadigd_of_oud_bestand_geeft_een_bruikbare_weergave() {
        let (_d, p) = temp();
        std::fs::create_dir_all(&p.config_dir).unwrap();
        std::fs::write(file(&p), "{kapot").unwrap();
        assert_eq!(load(&p), Weergave::default());
        // Oude volgorde zonder nieuwere blokken: die komen er achteraan bij.
        std::fs::write(file(&p), r#"{"block_order":["agents","vandaag"],"theme":"licht"}"#).unwrap();
        let w = load(&p);
        assert_eq!(&w.block_order[..2], &["agents", "vandaag"]);
        assert_eq!(w.block_order.len(), BLOCKS.len());
        assert_eq!(w.theme, "licht");
        assert_eq!(w.assistant_name, "ARIA");
        assert!(w.avatar_motion, "oud bestand zonder het veld: avataranimaties aan");
        assert_eq!(w.aria_avatar, "", "oud bestand zonder het veld: vast portret");
        assert_eq!(w.aria_weergave, "", "oud bestand zonder het veld: weergave zoals voorheen");
        // Weergave van ARIA (B228): alleen 2D, 2.5D of 3D; de keuze blijft bewaard.
        let keuze = Weergave { aria_weergave: "2.5d".into(), ..Weergave::default() };
        save(&p, &keuze).unwrap();
        assert_eq!(load(&p).aria_weergave, "2.5d");
        assert!(Weergave { aria_weergave: "4d".into(), ..Weergave::default() }.validate().is_err());
        // 3D-kwaliteit (B229): oud bestand = automatisch; alleen de vier standen.
        assert_eq!(w.visual_kwaliteit, "auto");
        assert!(Weergave { visual_kwaliteit: "max".into(), ..Weergave::default() }.validate().is_err());
        let eco = Weergave { visual_kwaliteit: "eco".into(), ..Weergave::default() };
        save(&p, &eco).unwrap();
        assert_eq!(load(&p).visual_kwaliteit, "eco");
        // Startscherm (B256): oud bestand zonder het veld = aan; uitzetten blijft bewaard.
        assert!(w.startup_hub);
        let uit = Weergave { startup_hub: false, ..Weergave::default() };
        save(&p, &uit).unwrap();
        assert!(!load(&p).startup_hub);
    }

    #[test]
    fn aanpas_studio_keuzes_blijven_bewaard() {
        let (_d, p) = temp();
        let custom = AvatarCustom { skin: "#8a5136".into(), hair: "#AABBCC".into(), hair_style: "curly".into(), hair_variant: 2, outfit: 1, glasses: 1, beard: 0, ..AvatarCustom::default() };
        let w = Weergave { aria_avatar: "maya".into(), avatar_custom: [("aria".to_string(), custom.clone()), ("marketing".to_string(), AvatarCustom::default())].into(), ..Weergave::default() };
        save(&p, &w).unwrap();
        let back = load(&p);
        assert_eq!(back.avatar_custom.get("aria"), Some(&custom), "na herstart nog hetzelfde");
        assert_eq!(back.aria_avatar, "maya");
        // Oud bestand zonder het veld: geen aanpassingen, niets kwijt.
        assert!(Weergave::default().avatar_custom.is_empty());
        let old: Weergave = serde_json::from_str(r#"{"theme":"licht"}"#).unwrap();
        assert!(old.avatar_custom.is_empty());
        let part: AvatarCustom = serde_json::from_str(r##"{"skin":"#112233"}"##).unwrap();
        assert_eq!((part.outfit, part.glasses, part.hair_variant), (-1, -1, -1), "ontbrekende keuzes = zoals het personage");
    }

    #[test]
    fn voice_library_controles_en_oude_instellingen_blijven_geldig() {
        // B178: een bestaand bestand zonder Voice Library laadt gewoon (migratie zonder verlies).
        let oud: Weergave = serde_json::from_str(r#"{"voice_id":"nl_NL-pim-medium","voice_speed":1.2,"voice_profiles":{"marketing":{"voice_id":"nl_NL-ronnie-medium","speed":1.1}}}"#).unwrap();
        assert!(oud.validate().is_ok());
        assert_eq!(oud.voice_profiles["marketing"].library, "");
        assert!(oud.voice_library.is_empty() && oud.voice_default.is_empty());
        let mut w = Weergave { voice_default: "voice_01".into(), ..Weergave::default() };
        w.voice_library.insert("voice_01".into(), LibraryVoice { elevenlabs_voice_id: "21m00Tcm4TlvDq8ikWAM".into(), model: "eleven_v4".into(), ..LibraryVoice::default() });
        w.voice_profiles.insert("aria".into(), VoiceProfile { library: "voice_05".into(), ..VoiceProfile::default() });
        assert!(w.validate().is_ok());
        let bad = |f: fn(&mut Weergave)| {
            let mut x = w.clone();
            f(&mut x);
            x.validate().is_err()
        };
        assert!(bad(|x| x.voice_default = "voice_99".into()));
        assert!(bad(|x| { x.voice_library.insert("voice_02".into(), LibraryVoice { stability: 2.0, ..LibraryVoice::default() }); }));
        assert!(bad(|x| { x.voice_library.insert("voice_02".into(), LibraryVoice { model: "eleven_turbo_v2".into(), ..LibraryVoice::default() }); }));
        assert!(bad(|x| { x.voice_library.insert("voice_02".into(), LibraryVoice { elevenlabs_voice_id: "../x".into(), ..LibraryVoice::default() }); }));
        assert!(bad(|x| { x.voice_profiles.insert("aria".into(), VoiceProfile { library: "voice_9".into(), ..VoiceProfile::default() }); }));
    }

    #[test]
    fn b574_lettertype_leesruimte_en_chat_kleuren_blijven_bewaard() {
        let (_d, p) = temp();
        // Oud weergave.json zonder de drie nieuwe velden: geldige standaarden.
        let oud: Weergave = serde_json::from_str(r#"{"theme":"donker","text_size":"groot"}"#).unwrap();
        assert!(oud.validate().is_ok());
        assert_eq!((oud.font_family.as_str(), oud.reading_space.as_str(), oud.chat_colors.as_str()), ("inter", "ruim", "neon"));

        let w = Weergave { font_family: "atkinson".into(), reading_space: "normaal".into(), chat_colors: "contrast".into(), ..Weergave::default() };
        save(&p, &w).unwrap();
        let terug = load(&p);
        assert_eq!((terug.font_family.as_str(), terug.reading_space.as_str(), terug.chat_colors.as_str()), ("atkinson", "normaal", "contrast"));

        assert!(Weergave { font_family: "comic-sans".into(), ..Weergave::default() }.validate().is_err());
        assert!(Weergave { reading_space: "enorm".into(), ..Weergave::default() }.validate().is_err());
        assert!(Weergave { chat_colors: "regenboog".into(), ..Weergave::default() }.validate().is_err());
    }
}
