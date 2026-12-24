//! Lokale opslag van ARNET OS: instellingen, noodstop en actielogboek.
//!
//! Bestanden (per gebruiker):
//!   ~/.config/arnet-os/instellingen.json   — alleen import van installaties vóór schema 35
//!   ~/.config/arnet-os/noodstop.json       — noodstop; de agent-runtime MOET dit lezen
//!   ~/.local/share/arnet-os/actielogboek.jsonl — één regel per actie, alleen toevoegen
//!   ~/.local/share/arnet-os/arnet.db       — instellingen, taken, goedkeuringen, agents (SQLite)
//!   ~/.local/share/arnet-os/runtime.json   — hartslag van de agent-runtime

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

pub const AI_PROVIDERS: [&str; 10] = ["ollama", "openai", "anthropic", "gemini", "mistral", "openrouter", "groq", "deepseek", "xai", "compatibel"];

#[derive(Clone)]
pub struct Paths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
}

impl Paths {
    /// De mappen van de workspace waarmee dit proces werkt (B87). Zonder gekozen workspace (of
    /// bij een bestaande installatie) zijn dat precies de oude mappen.
    pub fn for_user() -> Result<Self, String> {
        let root = Self::root()?;
        let id = crate::werkruimte::active_id(&root);
        Ok(root.workspace(&id))
    }

    /// De gedeelde mappen van ARNET (zonder workspace).
    pub fn root() -> Result<Self, String> {
        let config = dirs::config_dir().ok_or("Geen configuratiemap gevonden")?;
        let data = dirs::data_dir().ok_or("Geen gegevensmap gevonden")?;
        Ok(Self {
            config_dir: config.join("arnet-os"),
            data_dir: data.join("arnet-os"),
        })
    }

    /// Mappen van een workspace onder deze (gedeelde) mappen. De standaardworkspace = deze mappen.
    pub fn workspace(&self, id: &str) -> Self {
        if id == crate::werkruimte::DEFAULT {
            return self.clone();
        }
        Self { config_dir: self.config_dir.join("werkruimtes").join(id), data_dir: self.data_dir.join("werkruimtes").join(id) }
    }

    /// Gedeelde configuratiemap (weergave, account, editie, register, noodstop), ook vanuit een workspace.
    pub fn global_config_dir(&self) -> PathBuf {
        match self.config_dir.parent() {
            Some(parent) if parent.file_name().is_some_and(|n| n == "werkruimtes") => parent.parent().map(Path::to_path_buf).unwrap_or_else(|| self.config_dir.clone()),
            _ => self.config_dir.clone(),
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config_dir.join("instellingen.json")
    }

    /// Eén noodstop voor alle workspaces (B87).
    pub fn emergency_file(&self) -> PathBuf {
        self.global_config_dir().join("noodstop.json")
    }

    pub fn log_file(&self) -> PathBuf {
        self.data_dir.join("actielogboek.jsonl")
    }

    pub fn db_file(&self) -> PathBuf {
        self.data_dir.join("arnet.db")
    }

    pub fn runtime_file(&self) -> PathBuf {
        self.data_dir.join("runtime.json")
    }
}

fn default_whatsapp_webhook_port() -> u16 {
    8766
}

fn default_aria_confirmation_ttl_secs() -> u32 {
    300
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Opaque versie voor optimistische conflictcontrole; nooit door de gebruiker wijzigen.
    #[serde(default)]
    pub revision: String,
    pub ai_provider: String,
    /// Leeg = standaardmodel van de aanbieder (zie `ai::default_model`).
    pub ai_model: String,
    pub ollama_url: String,
    /// User opt-in: local-only AI advice on completed internal research; default OFF.
    pub autonomous_reasoning_local: bool,
    /// B230 (Harness 2.0): alleen gratis AI op deze computer (Ollama). Geen enkele aanroep naar een
    /// betaalde of online AI, ook niet als reservemodel of overname. Standaard uit.
    pub ai_local_only: bool,
    /// Lokaal (Ollama-)model per rol voor modelkeuze "auto" (`modelkeuze::Rollen`): klein = Dunky,
    /// midden = The Mule, groot = Dark Horse. Leeg = ARNET kiest zelf uit wat er op de computer staat.
    /// ARNET-modellen fase 3: mogen afgeschermde werkverslagen van deze gebruiker in een trainingsbestand
    /// (`werkverslag::export_training`)? Standaard uit; zonder dit wordt er niets voor training klaargezet.
    pub training_toestemming: bool,
    /// Leerbank deel B (B290): mag ARNET opgeschoonde opdrachten klaarzetten om te delen met de leerbank?
    /// Standaard uit, en los van `training_toestemming`. In deze versie wordt er niets verstuurd.
    pub leerbank_delen: bool,
    /// Neural FastPath fase 1 (`resourcemonitor`): bij weinig vrij werkgeheugen eigen caches legen en in de
    /// noodstand achtergrondwerk laten wachten dat een lokaal model moet laden. Standaard uit; meten gebeurt altijd.
    pub geheugen_bescherming: bool,
    /// Neural FastPath fase 1: bij een uitgevallen of te kleine NVIDIA-kaart laat ARNET Ollama alleen de processor
    /// gebruiken. Standaard uit: dan kiest Ollama zelf.
    pub gpu_beveiliging: bool,
    /// Drempels in MB vrij werkgeheugen, van ruim naar krap (normaal, voorzichtig, opruimen, nood).
    pub geheugen_drempels_mb: [u32; 4],
    /// Neural FastPath fase 2 (`fastpath`): een klein overzicht per sessie bijhouden, zodat ARIA na een herstart nog
    /// weet wat ze het laatst vond. Standaard uit.
    pub fastpath_sessie: bool,
    /// Neural FastPath fase 2: uitleg van begrippen en algemene sjablonen hergebruiken zonder de AI. Standaard uit.
    pub fastpath_cache: bool,
    /// Neural FastPath fase 3: zeker herkende vragen over de eigen stand beantwoordt ARNET zelf, zonder AI. Standaard uit.
    pub fastpath_router: bool,
    /// Neural FastPath fase 4 (`fastpath_lokaal`): het lokale model geladen houden (vast contextvenster, laadtijd
    /// meetellen bij "auto", modellenlijst kort bewaren). Standaard uit.
    pub fastpath_context: bool,
    /// Neural FastPath fase 4: achtergrondwerk wacht even op een lokale vraag van de gebruiker. Standaard uit.
    pub fastpath_wachtrij: bool,
    /// Neural FastPath fase 5: overzichten van de laatste gesprekken vooraf klaarzetten, zonder AI. Alleen met
    /// `fastpath_sessie`. Standaard uit.
    pub fastpath_voorspelling: bool,
    /// Grenzen van de antwoordcache: aantal antwoorden, MB en dagen houdbaar.
    pub fastpath_cache_max: u32,
    pub fastpath_cache_mb: u32,
    pub fastpath_cache_dagen: u32,
    /// ARIA kijkt concepten na (ronde 3, optie B, `nakijken`): bij een goedkeuring met een tekstconcept (mail, bericht,
    /// antwoord aan een klant) doet ARNET één AI-nakijkronde met de goedgekeurde herinneringen en winkelregels. Kost één
    /// AI-vraag per concept. Standaard uit.
    pub aria_nakijken: bool,
    /// Hoeveel concepten ARIA per lokale dag nakijkt (1 tot 500); daarboven "niet nagekeken (daglimiet)".
    pub aria_nakijken_daglimiet: u32,
    pub ai_rol_klein: String,
    pub ai_rol_midden: String,
    pub ai_rol_groot: String,
    /// Adres van een eigen OpenAI-compatibele AI (aanbieder "compatibel"), bijv. LM Studio:
    /// "http://localhost:1234/v1". Leeg = niet ingesteld.
    pub ai_compat_url: String,
    pub supabase_url: String,
    /// Proxy voor internetverbindingen op een bedrijfsnetwerk, bijv. "http://proxy.bedrijf.nl:8080"
    /// (leeg = geen, of de proxy uit de omgevingsvariabelen; zie `http.rs`).
    pub proxy_url: String,
    /// Map met softwareprojecten voor het engineering-team (B64); leeg = ~/Projecten.
    pub projects_dir: String,
    /// Lokale broncodemap van ArnetOS zelf (B245); leeg = automatisch herkennen.
    #[serde(default)]
    pub arnet_source_dir: String,
    /// B381: zonder lokale broncodemap leest ARIA de broncode via GitHub (alleen lezen): `eigenaar/repo`, leeg = uit.
    #[serde(default = "arnet_github_repo")]
    pub arnet_source_github: String,
    /// Tak op GitHub voor het lezen van de broncode (standaard main).
    #[serde(default = "arnet_github_branch")]
    pub arnet_source_github_branch: String,
    /// Map voor de AI-modellen van de Creative Studio (B65); leeg = in de gegevensmap van ARNET.
    pub studio_models_dir: String,
    /// Map voor gemaakte afbeeldingen en video's; leeg = ~/Afbeeldingen/ARNET Studio.
    pub studio_output_dir: String,
    /// Zuinig met videogeheugen (onderdelen tijdelijk in het werkgeheugen; trager).
    pub studio_low_memory: bool,
    pub demo_mode: bool,
    /// Shopify-winkel, bijv. "mijnwinkel.myshopify.com" (leeg = niet gekoppeld).
    pub shopify_shop: String,
    /// Client-ID van de Dev Dashboard-app (niet geheim; het secret staat in de keyring).
    pub shopify_client_id: String,
    /// Eigen WhatsApp-nummer met landcode, bijv. "+31612345678" (leeg = geen WhatsApp).
    pub whatsapp_phone: String,
    /// Tweerichtings-chat met ARIA via Meta WhatsApp Business Cloud API inschakelen.
    #[serde(default)]
    pub whatsapp_twoway_enabled: bool,
    /// Strikte afzender-whitelist voor tweerichtings-WhatsApp (komma-gescheiden E.164-nummers; leeg = alleen `whatsapp_phone`).
    #[serde(default)]
    pub whatsapp_allowed_numbers: String,
    /// Publieke HTTPS-basis-URL voor de Meta webhook (bijv. Cloudflare Tunnel `https://...`).
    #[serde(default)]
    pub whatsapp_public_url: String,
    /// Lokale poort voor de WhatsApp-webhook (standaard 8766; 1024–65535).
    #[serde(default = "default_whatsapp_webhook_port")]
    pub whatsapp_webhook_port: u16,
    /// Vervaltijd (seconden) voor bevestiging van uitvoerende/wijzigende opdrachten via WhatsApp (standaard 300s).
    #[serde(default = "default_aria_confirmation_ttl_secs")]
    pub aria_confirmation_ttl_secs: u32,
    pub notify_desktop: bool,
    /// Stille uren (lokale tijd): van `quiet_from` tot `quiet_until` geen meldingen.
    /// Gelijk = geen stille uren.
    pub quiet_from: u8,
    pub quiet_until: u8,
    pub notify_approvals: bool,
    pub notify_budget: bool,
    pub notify_sales: bool,
    pub notify_stock: bool,
    pub notify_briefing: bool,
    /// Herinnering aan de btw-aangifte (maand na elk kwartaal).
    pub notify_tax: bool,
    // Bedrijfsgegevens voor facturen (verplicht op een Nederlandse factuur).
    pub company_name: String,
    /// Adres, meerdere regels.
    pub company_address: String,
    pub company_kvk: String,
    pub company_vat_id: String,
    pub company_iban: String,
    /// Afzender van facturen; antwoorden van klanten komen hier binnen.
    pub company_email: String,
    pub invoice_payment_days: u32,
    // Uitgaande e-mail (eigen mailbox, SMTP). Het wachtwoord staat in de keyring.
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    // Klantenservice: inkomende e-mail lezen (IMAP, zelfde account en wachtwoord als SMTP).
    pub support_enabled: bool,
    pub imap_host: String,
    pub imap_port: u16,
    /// Conceptantwoorden met AI laten schrijven (kost geld bij OpenAI/Claude; gratis met Ollama).
    pub support_ai: bool,
    pub notify_support: bool,
    /// Meta-advertentieaccount, bijv. "act_1234567890" (leeg = niet gekoppeld). Alleen lezen.
    pub meta_ad_account_id: String,
    /// Marketingconcepten met AI laten schrijven (kost geld bij OpenAI/Claude; gratis met Ollama).
    pub marketing_ai: bool,
    pub notify_marketing: bool,
    /// Dropshipping: melding als een betaalde bestelling zoveel dagen niet besteld/verzonden is.
    pub dropship_stale_days: i64,
    /// Dropshipping: waarschuwing onder deze marge (procent van de prijs zonder btw).
    pub dropship_min_margin_pct: i64,
    /// Levertijd die de winkel klanten belooft (werkdagen niet meegeteld: gewone dagen).
    pub promised_delivery_days: i64,
    pub notify_dropship: bool,
    /// Stream-agent: OBS meelezen via de ingebouwde WebSocket-server van OBS (alleen lezen).
    pub obs_enabled: bool,
    pub obs_url: String,
    /// Twitch-kanaal waarvan de chat meegelezen wordt (leeg = uit). Alleen lezen.
    pub twitch_channel: String,
    pub notify_stream: bool,
    /// Taalmodel voor ondertitels: "base", "small" of "turbo".
    pub subtitle_model: String,
    /// Onderdelen van een koppeling die de gebruiker heeft uitgezet (B99), bijv. "google.mail".
    /// ARNET leest dan niets meer uit dat onderdeel (afgedwongen in apps_gebruik).
    pub apps_off: Vec<String>,
    /// ARIA-acties (B102), niveau 1: schermen, officiële websites en bekende mappen openen.
    pub aria_navigeren: bool,
    /// Niveau 2: gegevens lezen via een koppeling (bijv. lopende Meta-campagnes) als je erom vraagt.
    pub aria_lezen: bool,
    /// Programma's die ARIA mag starten (B123): id's uit `desktop_apps::installed`, alleen na
    /// "Toestaan" door de gebruiker. Leeg = ARIA start geen geïnstalleerde programma's.
    pub aria_apps_allowed: Vec<String>,
    /// Mappen die de gebruiker voor agents heeft vrijgegeven (B258, `computer.rs`). Leeg = agents komen
    /// nergens buiten de eigen mappen van ARNET en de map Projecten.
    pub computer_folders: Vec<crate::computer::Grant>,
    /// Programma's die agents in een vrijgegeven map mogen draaien (B261), uit de vaste lijst
    /// `computer::PROGRAMS`. Leeg = geen opdrachten. Elke opdracht wacht op goedkeuring.
    pub computer_programs: Vec<String>,
    /// Bediening met muis en toetsenbord (B268): standaard uit. Aan = agents mogen, na goedkeuring per
    /// reeks stappen, een programma bedienen dat de gebruiker voor ARIA heeft toegestaan.
    pub computer_control: bool,
    /// Niveau 3 (B126): ARIA mag op jouw verzoek opdrachten aan je agents geven. De agent werkt met
    /// zijn eigen rechten, budget en goedkeuringen.
    pub aria_opdrachten: bool,
    /// Niveau 4 (B129): ARIA mag projectmappen maken en bestanden kopiëren, verplaatsen (na
    /// bevestiging, met ongedaan maken) en hernoemen, en toegestane programma's sluiten. Standaard uit.
    pub aria_beheren: bool,
    /// Plaats voor "wat voor weer is het?" als de gebruiker er geen noemt (B156). Leeg = vragen.
    pub weer_plaats: String,
    /// Growth Commander: OAuth-client-ID (type "Desktop-app") uit het eigen Google Cloud-project.
    /// Het client-secret en de vernieuwingssleutel staan in de keyring.
    pub youtube_client_id: String,
    /// GA4-property-ID (alleen cijfers), leeg = niet gekoppeld. Alleen lezen.
    pub ga4_property_id: String,
    /// Search Console-eigendom: "sc-domain:winkel.nl" of "https://winkel.nl/". Alleen lezen.
    pub search_console_site: String,
    /// Stop-loss per Meta-campagne: uitgaven in 7 dagen vanaf dit bedrag… (0 = uit)
    pub stop_loss_cents: i64,
    /// …met een opbrengst per uitgegeven euro (ROAS × 100) onder dit getal. 100 = ROAS 1,0.
    pub stop_loss_min_roas_pct: i64,
    /// Bij stop-loss meteen pauzeren zonder te wachten op goedkeuring (vooraf toegestaan; standaard uit).
    pub stop_loss_auto_pause: bool,
    /// Growth Commander-werkstand: adviseur | geassisteerd | autopilot (zie growth::MODES).
    pub growth_mode: String,
    /// Autopilot: hoeveel geplande video's hij per dag zelf mag plaatsen (0–5).
    pub growth_autopilot_max_per_day: i64,
    /// TikTok-app (developers.tiktok.com): client key, niet geheim. Het secret staat in de keyring.
    pub tiktok_client_key: String,
    /// Pinterest-app (developers.pinterest.com): app-ID, niet geheim. Het secret staat in de keyring.
    pub pinterest_app_id: String,
    /// Pins in de testomgeving (sandbox) maken: niemand ziet ze. Standaard aan (Trial-toegang).
    pub pinterest_sandbox: bool,
    /// Microsoft-app (Entra, desktop): toepassings-ID, niet geheim (B71).
    pub microsoft_client_id: String,
    /// Facebook-pagina-ID voor posts (B71); de paginasleutel staat in de keyring.
    pub meta_page_id: String,
    /// Welkomstwizard gezien of overgeslagen (B69). Nieuwe installatie: nee. Een bestaand
    /// instellingenbestand zonder dit veld is van een bestaande gebruiker: die krijgt hem niet.
    #[serde(default = "welcome_seen")]
    pub welcome_done: bool,
    /// Eenvoudige weergave: alleen de belangrijkste pagina's in het menu (B69, standaard uit).
    pub simple_view: bool,
    /// AI-koppeling (MCP, B72): externe assistenten mogen ARNET-gereedschap gebruiken. Standaard uit.
    pub mcp_enabled: bool,
    /// Rechten van de AI-koppeling: "lezen", "taken", "voorstellen" (zie `mcp::SCOPES`).
    pub mcp_scopes: Vec<String>,
    /// Spraakherkenning voor gesprekken met ARIA (B177): "snel" (standaard; vlot genoeg voor een gesprek)
    /// of "nauwkeurig" (het zwaarste geïnstalleerde model, zoals vóór B177).
    pub voice_stt_mode: String,
    /// Vast taalmodel voor spraak ("base", "small", "turbo"); leeg = ARNET kiest bij de modus.
    pub voice_stt_model: String,
    /// Spraakherkenning op de videokaart (B183): Metal op een Mac met Apple-chip, Vulkan op Windows en
    /// Linux. Standaard uit (nog niet op een echte videokaart getest); werkt hij niet, dan de processor.
    pub voice_stt_gpu: bool,
    /// Online spraakherkenning via OpenAI (B388, spraakplan fase 7). Standaard uit; alleen aan te zetten met
    /// een OpenAI-sleutel in de keyring. Mislukt het, dan de lokale herkenning (`spraak_online`).
    pub voice_stt_online: bool,
    /// Transcriptiemodel van OpenAI (`spraak_online::MODELS`); leeg = `gpt-4o-mini-transcribe`.
    pub voice_stt_online_model: String,
    /// Harde maandgrens voor online herkenning in minuten opname (B388); daarboven verstaat ARNET lokaal.
    pub voice_stt_online_max_min: u32,
    /// Stem voor ARIA (B177): "lokaal" (Piper of Mac-stem, gratis) of "elevenlabs" (betaald, optioneel).
    pub voice_tts_provider: String,
    /// ElevenLabs: de gebruiker heeft bevestigd dat dit geld kost. Zonder dit vinkje nooit een aanvraag.
    pub elevenlabs_ok: bool,
    /// ElevenLabs-stem (stem-ID uit je ElevenLabs-account).
    pub elevenlabs_voice_id: String,
    /// Harde maandgrens in tekens; daarboven gebruikt ARNET Piper.
    pub elevenlabs_max_chars: u32,
    /// Online-variant van de AI-koppeling (HTTP op 127.0.0.1, met toegangssleutel). Standaard uit.
    pub mcp_http_enabled: bool,
    pub mcp_http_port: u16,
    /// Publiek https-adres van de online koppeling (B121), bijv. van Tailscale Funnel. Leeg = alleen
    /// op deze computer. Alleen dan bestaan de inlogpagina (OAuth) en de metadata.
    pub mcp_public_url: String,
    /// Zoekmachine van ARNET Browser (zie `browser::SEARCH_ENGINES`).
    pub browser_engine: String,
}

fn welcome_seen() -> bool {
    true
}

fn arnet_github_repo() -> String {
    crate::broncode_github::DEFAULT_REPO.into()
}

fn arnet_github_branch() -> String {
    "main".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            revision: String::new(),
            ai_provider: "ollama".into(),
            ai_model: String::new(),
            ollama_url: "http://localhost:11434".into(),
            autonomous_reasoning_local: false,
            ai_local_only: false,
            training_toestemming: false,
            leerbank_delen: false,
            geheugen_bescherming: false,
            gpu_beveiliging: false,
            geheugen_drempels_mb: crate::resourcemonitor::DREMPELS_MB,
            fastpath_sessie: false,
            fastpath_cache: false,
            fastpath_router: false,
            fastpath_context: false,
            fastpath_wachtrij: false,
            fastpath_voorspelling: false,
            fastpath_cache_max: crate::fastpath::MAX_ANTWOORDEN,
            fastpath_cache_mb: crate::fastpath::MAX_MB,
            fastpath_cache_dagen: crate::fastpath::MAX_DAGEN,
            aria_nakijken: false,
            aria_nakijken_daglimiet: crate::nakijken::STANDAARD_DAGLIMIET,
            ai_rol_klein: String::new(),
            ai_rol_midden: String::new(),
            ai_rol_groot: String::new(),
            ai_compat_url: String::new(),
            supabase_url: String::new(),
            proxy_url: String::new(),
            projects_dir: String::new(),
            arnet_source_dir: String::new(),
            arnet_source_github: arnet_github_repo(),
            arnet_source_github_branch: arnet_github_branch(),
            studio_models_dir: String::new(),
            studio_output_dir: String::new(),
            studio_low_memory: false,
            demo_mode: true,
            shopify_shop: String::new(),
            shopify_client_id: String::new(),
            whatsapp_phone: String::new(),
            whatsapp_twoway_enabled: false,
            whatsapp_allowed_numbers: String::new(),
            whatsapp_public_url: String::new(),
            whatsapp_webhook_port: default_whatsapp_webhook_port(),
            aria_confirmation_ttl_secs: default_aria_confirmation_ttl_secs(),
            notify_desktop: true,
            quiet_from: 22,
            quiet_until: 8,
            notify_approvals: true,
            notify_budget: true,
            notify_sales: true,
            notify_stock: true,
            notify_briefing: true,
            notify_tax: true,
            company_name: String::new(),
            company_address: String::new(),
            company_kvk: String::new(),
            company_vat_id: String::new(),
            company_iban: String::new(),
            company_email: String::new(),
            invoice_payment_days: 14,
            smtp_host: String::new(),
            smtp_port: 587,
            smtp_username: String::new(),
            support_enabled: false,
            imap_host: String::new(),
            imap_port: 993,
            support_ai: false,
            notify_support: true,
            ga4_property_id: String::new(),
            search_console_site: String::new(),
            stop_loss_cents: 0,
            stop_loss_min_roas_pct: 100,
            stop_loss_auto_pause: false,
            growth_mode: "adviseur".into(),
            growth_autopilot_max_per_day: 1,
            tiktok_client_key: String::new(),
            pinterest_app_id: String::new(),
            pinterest_sandbox: true,
            microsoft_client_id: String::new(),
            meta_page_id: String::new(),
            welcome_done: false,
            simple_view: false,
            voice_stt_mode: "snel".into(),
            voice_stt_model: String::new(),
            voice_stt_gpu: false,
            voice_stt_online: false,
            voice_stt_online_model: String::new(),
            voice_stt_online_max_min: 60,
            voice_tts_provider: "lokaal".into(),
            elevenlabs_ok: false,
            elevenlabs_voice_id: String::new(),
            elevenlabs_max_chars: 10_000,
            mcp_enabled: false,
            mcp_scopes: vec!["lezen".to_string()],
            mcp_http_enabled: false,
            mcp_http_port: 8765,
            mcp_public_url: String::new(),
            browser_engine: "duckduckgo".into(),
            youtube_client_id: String::new(),
            meta_ad_account_id: String::new(),
            marketing_ai: false,
            notify_marketing: true,
            dropship_stale_days: 2,
            dropship_min_margin_pct: 15,
            promised_delivery_days: 10,
            notify_dropship: true,
            obs_enabled: false,
            obs_url: "ws://127.0.0.1:4455".into(),
            twitch_channel: String::new(),
            notify_stream: true,
            subtitle_model: "base".into(),
            apps_off: Vec::new(),
            aria_navigeren: true,
            aria_lezen: true,
            aria_apps_allowed: Vec::new(),
            computer_folders: Vec::new(),
            computer_programs: Vec::new(),
            computer_control: false,
            aria_opdrachten: true,
            aria_beheren: false,
            weer_plaats: String::new(),
        }
    }
}

/// Onderdelen van koppelingen die apart aan en uit kunnen (B99).
pub const APP_FEATURES: [&str; 6] = ["google.mail", "google.agenda", "google.bestanden", "microsoft.mail", "microsoft.agenda", "microsoft.bestanden"];

impl Settings {
    /// Staat dit onderdeel van een koppeling aan? (Standaard aan.)
    pub fn app_on(&self, app: &str, feature: &str) -> bool {
        let key = format!("{app}.{feature}");
        !self.apps_off.contains(&key)
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Some(bad) = self.apps_off.iter().find(|x| !APP_FEATURES.contains(&x.as_str())) {
            return Err(format!("Onbekend onderdeel van een koppeling: {bad}"));
        }
        let ms = self.microsoft_client_id.trim();
        if !ms.is_empty() && !(ms.len() == 36 && ms.chars().all(|c| c.is_ascii_hexdigit() || c == '-')) {
            return Err("De toepassings-ID van Microsoft ziet eruit als 12345678-abcd-1234-abcd-1234567890ab (Entra → App-registraties → Overzicht)".into());
        }
        if !self.meta_page_id.is_empty() && !(self.meta_page_id.len() <= 30 && self.meta_page_id.chars().all(|c| c.is_ascii_digit())) {
            return Err("Het Facebook-pagina-ID bestaat alleen uit cijfers (Facebook-pagina → Info → Pagina-transparantie)".into());
        }
        if !(1..=crate::nakijken::MAX_DAGLIMIET).contains(&self.aria_nakijken_daglimiet) {
            return Err(format!("Concepten nakijken: kies een daglimiet van 1 tot {}", crate::nakijken::MAX_DAGLIMIET));
        }
        if !AI_PROVIDERS.contains(&self.ai_provider.as_str()) {
            return Err(format!("Onbekende AI-aanbieder: {}", self.ai_provider));
        }
        if !(self.ollama_url.starts_with("http://") || self.ollama_url.starts_with("https://")) {
            return Err("Ollama-adres moet beginnen met http:// of https://".into());
        }
        let compat = self.ai_compat_url.trim();
        if !compat.is_empty() && !((compat.starts_with("http://") || compat.starts_with("https://")) && compat.len() <= 300 && !compat.chars().any(char::is_whitespace)) {
            return Err("Het adres van je eigen AI begint met http:// of https://, bijv. http://localhost:1234/v1".into());
        }
        if !crate::browser::SEARCH_ENGINES.iter().any(|(id, ..)| *id == self.browser_engine) {
            return Err("Onbekende zoekmachine".into());
        }
        if !crate::resourcemonitor::geldige_drempels(&self.geheugen_drempels_mb) {
            return Err("De geheugendrempels moeten van hoog naar laag lopen, met minstens 256 MB voor de laatste".into());
        }
        if !crate::fastpath::geldige_grenzen(self) {
            return Err("Grenzen van de antwoordcache: 10 tot 5000 antwoorden, 1 tot 100 MB en 1 tot 30 dagen".into());
        }
        if self.mcp_http_port < 1024 {
            return Err("Kies voor de AI-koppeling een poort van 1024 of hoger".into());
        }
        if !crate::desktop_apps::valid_allowed(&self.aria_apps_allowed) {
            return Err("Ongeldige lijst met programma's voor ARIA".into());
        }
        if !crate::computer::valid_grants(&self.computer_folders) {
            return Err("Ongeldige lijst met vrijgegeven mappen".into());
        }
        if !crate::computer::valid_programs(&self.computer_programs) {
            return Err("Ongeldige lijst met toegestane programma's".into());
        }
        if !self.mcp_public_url.is_empty() && !valid_public_url(&self.mcp_public_url) {
            return Err("Het online adres moet https://<naam> zijn, zonder pad (bijv. https://pc.voorbeeld.ts.net)".into());
        }
        if self.mcp_scopes.iter().any(|s| !crate::mcp::SCOPES.iter().any(|(id, _)| id == s)) {
            return Err("Onbekend recht voor de AI-koppeling".into());
        }
        if self.ai_provider == "compatibel" && compat.is_empty() {
            return Err("Vul het adres van je eigen AI in (bijv. http://localhost:1234/v1 voor LM Studio)".into());
        }
        if self.ai_model.len() > 100 || self.ai_model.chars().any(char::is_whitespace) {
            return Err("Ongeldige modelnaam".into());
        }
        if [&self.ai_rol_klein, &self.ai_rol_midden, &self.ai_rol_groot].iter().any(|m| !crate::modelkeuze::geldige_rolnaam(m)) {
            return Err("Een model voor een rol (klein, midden, groot) heeft geen spaties en is hooguit 100 tekens".into());
        }
        if [&self.ai_rol_klein, &self.ai_rol_midden, &self.ai_rol_groot].iter().any(|m| crate::modelkeuze::eigen_proefmodel(m)) {
            return Err("Dunky (proefversie) kan geen rol krijgen: ARNET kiest het niet zelf, omdat het in een proef met ARIA acties verzon. Kies Dunky zelf bij een agent om het te proberen.".into());
        }
        if !self.shopify_shop.is_empty() && !cfg!(test) {
            crate::shopify::normalize_shop(&self.shopify_shop)?;
        }
        if self.shopify_client_id.len() > 200 || self.shopify_client_id.chars().any(char::is_whitespace) {
            return Err("Ongeldig Shopify Client-ID".into());
        }
        if !self.whatsapp_phone.is_empty() {
            crate::notify::normalize_phone(&self.whatsapp_phone)?;
        }
        if !self.whatsapp_allowed_numbers.trim().is_empty() {
            for raw in self.whatsapp_allowed_numbers.split([',', ';', '\n']) {
                let item = raw.trim();
                if !item.is_empty() {
                    crate::notify::normalize_phone(item)
                        .map_err(|_| format!("Ongeldig toegestaan WhatsApp-nummer ({item}): gebruik + en landcode, bijv. +31612345678"))?;
                }
            }
        }
        if !self.whatsapp_public_url.trim().is_empty() && !valid_public_url(self.whatsapp_public_url.trim().trim_end_matches('/')) {
            return Err("Publieke WhatsApp webhook-URL moet een geldig https://-adres zijn".into());
        }
        if self.whatsapp_webhook_port < 1024 {
            return Err("Kies voor de WhatsApp-webhook een poort van 1024 of hoger".into());
        }
        if !(30..=3600).contains(&self.aria_confirmation_ttl_secs) {
            return Err("Bevestigingstijd WhatsApp moet tussen 30 en 3600 seconden liggen".into());
        }
        if !self.company_email.is_empty() && !valid_email(&self.company_email) {
            return Err("Ongeldig e-mailadres van het bedrijf".into());
        }
        if !self.company_iban.is_empty() && normalize_iban(&self.company_iban).is_none() {
            return Err("Ongeldig IBAN (controleer de cijfers)".into());
        }
        if !["snel", "nauwkeurig"].contains(&self.voice_stt_mode.as_str()) {
            return Err("Spraakherkenning: kies snel of nauwkeurig".into());
        }
        if !self.voice_stt_model.is_empty() && !crate::spraak::valid_stt_model(&self.voice_stt_model) {
            return Err("Onbekend taalmodel voor spraak".into());
        }
        if !self.voice_stt_online_model.is_empty() && !crate::spraak_online::valid_model(&self.voice_stt_online_model) {
            return Err("Onbekend OpenAI-model voor spraakherkenning".into());
        }
        if self.voice_stt_online_max_min > crate::spraak_online::MAX_LIMIT_MIN {
            return Err(format!("Maandgrens online herkenning: maximaal {} minuten", crate::spraak_online::MAX_LIMIT_MIN));
        }
        if !["lokaal", "elevenlabs"].contains(&self.voice_tts_provider.as_str()) {
            return Err("Stem: kies lokaal of ElevenLabs".into());
        }
        if !self.elevenlabs_voice_id.is_empty() && !crate::elevenlabs::valid_voice_id(&self.elevenlabs_voice_id) {
            return Err("Ongeldige ElevenLabs-stem-ID (alleen letters en cijfers)".into());
        }
        if self.elevenlabs_max_chars > 1_000_000 {
            return Err("Maandgrens ElevenLabs: maximaal 1.000.000 tekens".into());
        }
        if !(1..=90).contains(&self.invoice_payment_days) {
            return Err("Betaaltermijn moet tussen 1 en 90 dagen liggen".into());
        }
        if !self.ga4_property_id.is_empty() && !(self.ga4_property_id.len() <= 20 && self.ga4_property_id.chars().all(|c| c.is_ascii_digit())) {
            return Err("Het GA4-property-ID bestaat alleen uit cijfers (Analytics → Beheer → Property-details)".into());
        }
        let site = self.search_console_site.trim();
        if !site.is_empty() && !(site.starts_with("sc-domain:") || site.starts_with("https://") || site.starts_with("http://")) {
            return Err("Search Console-eigendom: gebruik sc-domain:jouwdomein.nl of https://jouwdomein.nl/".into());
        }
        if self.stop_loss_cents < 0 || !(0..=1_000).contains(&self.stop_loss_min_roas_pct) {
            return Err("Stop-loss: bedrag kan niet negatief zijn en de minimale ROAS ligt tussen 0 en 10".into());
        }
        if !crate::growth::MODES.contains(&self.growth_mode.as_str()) {
            return Err("Onbekende werkstand voor Groei: kies adviseur, geassisteerd of autopilot".into());
        }
        if !(0..=5).contains(&self.growth_autopilot_max_per_day) {
            return Err("Autopilot: het aantal video's per dag ligt tussen 0 en 5".into());
        }
        if self.tiktok_client_key.contains(char::is_whitespace) || self.tiktok_client_key.len() > 100 {
            return Err("De TikTok client key bestaat uit letters en cijfers, zonder spaties (developers.tiktok.com → je app)".into());
        }
        if !self.pinterest_app_id.is_empty() && !(self.pinterest_app_id.len() <= 30 && self.pinterest_app_id.chars().all(|c| c.is_ascii_digit())) {
            return Err("Het Pinterest app-ID bestaat alleen uit cijfers (developers.pinterest.com → My apps)".into());
        }
        if !self.youtube_client_id.is_empty() && !self.youtube_client_id.trim().ends_with(".apps.googleusercontent.com") {
            return Err("Het YouTube-client-ID eindigt op .apps.googleusercontent.com (Google Cloud → Inloggegevens)".into());
        }
        if !self.meta_ad_account_id.is_empty() && crate::marketing::normalize_account(&self.meta_ad_account_id).is_none() {
            return Err("Ongeldig advertentieaccount: gebruik het nummer uit Meta Advertentiebeheer, bijv. act_1234567890".into());
        }
        if !(1..=30).contains(&self.dropship_stale_days) {
            return Err("Het aantal dagen voor een stilliggende bestelling moet tussen 1 en 30 liggen".into());
        }
        if !(0..=90).contains(&self.dropship_min_margin_pct) {
            return Err("De minimale marge moet tussen 0 en 90 procent liggen".into());
        }
        if !(1..=90).contains(&self.promised_delivery_days) {
            return Err("De beloofde levertijd moet tussen 1 en 90 dagen liggen".into());
        }
        if crate::subtitles::model(&self.subtitle_model).is_err() {
            return Err("Kies een taalmodel voor ondertitels".into());
        }
        if !self.obs_url.starts_with("ws://") || self.obs_url.chars().any(char::is_whitespace) {
            return Err("Het OBS-adres moet beginnen met ws:// (standaard ws://127.0.0.1:4455)".into());
        }
        if !self.twitch_channel.is_empty() && crate::stream::normalize_channel(&self.twitch_channel).is_none() {
            return Err("Ongeldig Twitch-kanaal: gebruik je kanaalnaam, bijv. arnetshop".into());
        }
        if self.imap_host.chars().any(|c| c.is_whitespace() || c == '/') {
            return Err("Ongeldige server voor inkomende e-mail".into());
        }
        if self.smtp_host.chars().any(|c| c.is_whitespace() || c == '/') {
            return Err("Ongeldige e-mailserver".into());
        }
        if self.quiet_from > 23 || self.quiet_until > 23 {
            return Err("Stille uren moeten tussen 0 en 23 liggen".into());
        }
        if !self.supabase_url.is_empty() && !self.supabase_url.starts_with("https://") {
            return Err("Supabase-adres moet beginnen met https://".into());
        }
        crate::http::validate_proxy(&self.proxy_url)?;
        if !self.studio_output_dir.trim().is_empty() && !std::path::Path::new(self.studio_output_dir.trim()).is_absolute() {
            return Err("Uitvoermap Studio: geef een volledig pad".into());
        }
        if !self.studio_models_dir.trim().is_empty() && !std::path::Path::new(self.studio_models_dir.trim()).is_absolute() {
            return Err("Modelmap: geef een volledig pad (bijv. D:\\ARNET\\modellen)".into());
        }
        if !self.projects_dir.trim().is_empty() && !std::path::Path::new(self.projects_dir.trim()).is_absolute() {
            return Err("Projectmap: geef een volledig pad, bijv. C:\\Users\\naam\\Projecten of /home/naam/Projecten".into());
        }
        if !self.arnet_source_dir.trim().is_empty() && !std::path::Path::new(self.arnet_source_dir.trim()).is_absolute() {
            return Err("ArnetOS-broncodemap: geef een volledig pad naar de lokale ArnetOS-repository".into());
        }
        if !self.arnet_source_github.trim().is_empty() {
            crate::github::check_repo(&self.arnet_source_github).map_err(|e| format!("ArnetOS-broncode op GitHub: {e}"))?;
        }
        crate::broncode_github::check_branch(&self.arnet_source_github_branch).map_err(|e| format!("ArnetOS-broncode op GitHub: {e}"))?;
        Ok(())
    }

    /// Beschrijft per veld wat er veranderd is, voor het actielogboek.
    pub fn diff(&self, new: &Settings) -> Vec<String> {
        let mut changes = Vec::new();
        let mut cmp = |name: &str, old: String, new: String| {
            if old != new {
                changes.push(format!("{name}: {} → {}", show(&old), show(&new)));
            }
        };
        // URL userinfo, paths, query strings and fragments may contain API keys.
        // Log only the origin, never credentials or path/query/fragment secrets.
        let redact_url = |url: &str| {
            if url.is_empty() { return String::new(); }
            let Some((scheme, rest)) = url.split_once("://") else { return "[adres afgeschermd]".into(); };
            let authority_end = rest.find(&['/', '?', '#'][..]).unwrap_or(rest.len());
            let authority = &rest[..authority_end];
            // An '@' after the authority means a password with an unencoded '/', '?' or '#'
            // cut it short: what looks like host:port is then really user:password.
            if rest[authority_end..].contains('@') { return "[adres afgeschermd]".into(); }
            let (host, had_userinfo) = match authority.rsplit_once('@') {
                Some((_, host)) => (host, true),
                None => (authority, false),
            };
            let origin = if had_userinfo {
                format!("{scheme}://***@{host}")
            } else {
                format!("{scheme}://{host}")
            };
            if authority_end < rest.len() { format!("{origin}/***") } else { origin }
        };
        // Preserve audit events when a change affects only hidden values.
        let redacted_change = |old_raw: &str, new_raw: &str, old_safe: String, new_safe: String| {
            if old_raw != new_raw && old_safe == new_safe {
                (old_safe, format!("{new_safe} [afgeschermde wijziging]"))
            } else {
                (old_safe, new_safe)
            }
        };
        let url_change = |old: &str, new: &str| {
            redacted_change(old, new, redact_url(old), redact_url(new))
        };
        cmp("AI-aanbieder", self.ai_provider.clone(), new.ai_provider.clone());
        cmp("AI-model", self.ai_model.clone(), new.ai_model.clone());
        cmp("Opdrachten gebruiken voor training van ARNET-modellen", onoff(self.training_toestemming), onoff(new.training_toestemming));
        cmp("Bijdragen aan de leerbank (opgeschoond klaarzetten)", onoff(self.leerbank_delen), onoff(new.leerbank_delen));
        cmp("Geheugenbescherming", onoff(self.geheugen_bescherming), onoff(new.geheugen_bescherming));
        cmp("Videokaartbeveiliging", onoff(self.gpu_beveiliging), onoff(new.gpu_beveiliging));
        cmp("Sessiegeheugen", onoff(self.fastpath_sessie), onoff(new.fastpath_sessie));
        cmp("Antwoorden hergebruiken", onoff(self.fastpath_cache), onoff(new.fastpath_cache));
        cmp("Vaste vragen zonder AI", onoff(self.fastpath_router), onoff(new.fastpath_router));
        cmp("Lokaal model geladen houden", onoff(self.fastpath_context), onoff(new.fastpath_context));
        cmp("Jouw vraag gaat voor", onoff(self.fastpath_wachtrij), onoff(new.fastpath_wachtrij));
        cmp("Laatste gesprekken klaarzetten", onoff(self.fastpath_voorspelling), onoff(new.fastpath_voorspelling));
        cmp("Geheugendrempels (MB)", format!("{:?}", self.geheugen_drempels_mb), format!("{:?}", new.geheugen_drempels_mb));
        cmp("Hergebruikte antwoorden: hoogstens", self.fastpath_cache_max.to_string(), new.fastpath_cache_max.to_string());
        cmp("Hergebruikte antwoorden: MB", self.fastpath_cache_mb.to_string(), new.fastpath_cache_mb.to_string());
        cmp("Hergebruikte antwoorden: dagen", self.fastpath_cache_dagen.to_string(), new.fastpath_cache_dagen.to_string());
        cmp("ARIA kijkt concepten na", onoff(self.aria_nakijken), onoff(new.aria_nakijken));
        cmp("Concepten nakijken: per dag hoogstens", self.aria_nakijken_daglimiet.to_string(), new.aria_nakijken_daglimiet.to_string());
        cmp("Model voor rol klein", self.ai_rol_klein.clone(), new.ai_rol_klein.clone());
        cmp("Model voor rol midden", self.ai_rol_midden.clone(), new.ai_rol_midden.clone());
        cmp("Model voor rol groot", self.ai_rol_groot.clone(), new.ai_rol_groot.clone());
        let (old, new_url) = url_change(&self.ollama_url, &new.ollama_url);
        cmp("Ollama-adres", old, new_url);
        cmp("Autonoom lokaal AI-advies", onoff(self.autonomous_reasoning_local), onoff(new.autonomous_reasoning_local));
        let (old, new_url) = url_change(&self.supabase_url, &new.supabase_url);
        cmp("Supabase-adres", old, new_url);
        let (old, new_url) = url_change(&self.proxy_url, &new.proxy_url);
        cmp("Proxy", old, new_url);
        let (old, new_url) = url_change(&self.ai_compat_url, &new.ai_compat_url);
        cmp("Eigen AI-adres", old, new_url);
        cmp("Projectmap", self.projects_dir.clone(), new.projects_dir.clone());
        cmp("ArnetOS-broncodemap", self.arnet_source_dir.clone(), new.arnet_source_dir.clone());
        cmp("ArnetOS-broncode via GitHub", self.arnet_source_github.clone(), new.arnet_source_github.clone());
        cmp("Tak voor de ArnetOS-broncode", self.arnet_source_github_branch.clone(), new.arnet_source_github_branch.clone());
        cmp("Modelmap Studio", self.studio_models_dir.clone(), new.studio_models_dir.clone());
        cmp("Uitvoermap Studio", self.studio_output_dir.clone(), new.studio_output_dir.clone());
        cmp("Studio zuinig met videogeheugen", onoff(self.studio_low_memory), onoff(new.studio_low_memory));
        cmp("Demo-modus", onoff(self.demo_mode), onoff(new.demo_mode));
        cmp("Uitgezette onderdelen van koppelingen", self.apps_off.join(", "), new.apps_off.join(", "));
        cmp("ARIA mag navigeren", onoff(self.aria_navigeren), onoff(new.aria_navigeren));
        cmp("ARIA mag lezen via koppelingen", onoff(self.aria_lezen), onoff(new.aria_lezen));
        cmp("ARIA mag opdrachten aan agents geven", onoff(self.aria_opdrachten), onoff(new.aria_opdrachten));
        cmp("ARIA mag bestanden beheren en programma's sluiten", onoff(self.aria_beheren), onoff(new.aria_beheren));
        cmp("Programma's die ARIA mag starten", self.aria_apps_allowed.len().to_string(), new.aria_apps_allowed.len().to_string());
        // Pad én niveau vergelijken: anders wordt "wijzigen aan/uit" bij een bestaande map niet opgeslagen
        // (gevonden met de test van B264; alleen het aantal mappen vergelijken was fout).
        let folders = |s: &Settings| s.computer_folders.iter().map(|g| format!("{} ({})", g.path, if g.schrijven { "lezen en wijzigen" } else { "alleen lezen" })).collect::<Vec<_>>().join(", ");
        cmp("Mappen vrijgegeven voor agents", folders(self), folders(new));
        cmp("Programma's die agents mogen draaien", self.computer_programs.join(", "), new.computer_programs.join(", "));
        cmp("Bediening met muis en toetsenbord", onoff(self.computer_control), onoff(new.computer_control));
        cmp("Shopify-winkel", self.shopify_shop.clone(), new.shopify_shop.clone());
        cmp("Shopify Client-ID", self.shopify_client_id.clone(), new.shopify_client_id.clone());
        let (old, new_phone) = redacted_change(
            &self.whatsapp_phone, &new.whatsapp_phone,
            mask(&self.whatsapp_phone), mask(&new.whatsapp_phone),
        );
        cmp("WhatsApp-nummer", old, new_phone);
        cmp("WhatsApp tweerichting met ARIA", onoff(self.whatsapp_twoway_enabled), onoff(new.whatsapp_twoway_enabled));
        let (old_wl, new_wl) = redacted_change(
            &self.whatsapp_allowed_numbers,
            &new.whatsapp_allowed_numbers,
            format!("{} nummer(s)", crate::whatsapp_aria::parse_allowed_numbers(&self.whatsapp_allowed_numbers).len()),
            format!("{} nummer(s)", crate::whatsapp_aria::parse_allowed_numbers(&new.whatsapp_allowed_numbers).len()),
        );
        cmp("WhatsApp whitelist", old_wl, new_wl);
        cmp("WhatsApp publieke webhook-URL", self.whatsapp_public_url.clone(), new.whatsapp_public_url.clone());
        cmp("WhatsApp webhook-poort", self.whatsapp_webhook_port.to_string(), new.whatsapp_webhook_port.to_string());
        cmp("WhatsApp bevestigingstijd (s)", self.aria_confirmation_ttl_secs.to_string(), new.aria_confirmation_ttl_secs.to_string());
        cmp("Bureaubladmeldingen", onoff(self.notify_desktop), onoff(new.notify_desktop));
        cmp("Stille uren", quiet(self), quiet(new));
        cmp("Melding: goedkeuringen", onoff(self.notify_approvals), onoff(new.notify_approvals));
        cmp("Melding: budgetten", onoff(self.notify_budget), onoff(new.notify_budget));
        cmp("Melding: omzetdaling", onoff(self.notify_sales), onoff(new.notify_sales));
        cmp("Melding: voorraad", onoff(self.notify_stock), onoff(new.notify_stock));
        cmp("Melding: briefing", onoff(self.notify_briefing), onoff(new.notify_briefing));
        cmp("Melding: btw-aangifte", onoff(self.notify_tax), onoff(new.notify_tax));
        cmp("Bedrijfsnaam", self.company_name.clone(), new.company_name.clone());
        cmp("Bedrijfsadres", self.company_address.replace('\n', ", "), new.company_address.replace('\n', ", "));
        cmp("KvK-nummer", self.company_kvk.clone(), new.company_kvk.clone());
        cmp("Btw-nummer", self.company_vat_id.clone(), new.company_vat_id.clone());
        cmp("IBAN", self.company_iban.clone(), new.company_iban.clone());
        cmp("E-mail bedrijf", self.company_email.clone(), new.company_email.clone());
        cmp("Betaaltermijn (dagen)", self.invoice_payment_days.to_string(), new.invoice_payment_days.to_string());
        cmp("E-mailserver", format!("{}:{}", self.smtp_host, self.smtp_port), format!("{}:{}", new.smtp_host, new.smtp_port));
        cmp("E-mail gebruikersnaam", self.smtp_username.clone(), new.smtp_username.clone());
        cmp("Klantenservice", onoff(self.support_enabled), onoff(new.support_enabled));
        cmp("Server inkomende e-mail", format!("{}:{}", self.imap_host, self.imap_port), format!("{}:{}", new.imap_host, new.imap_port));
        cmp("Klantenservice met AI", onoff(self.support_ai), onoff(new.support_ai));
        cmp("Melding: klantvragen", onoff(self.notify_support), onoff(new.notify_support));
        cmp("Meta-advertentieaccount", self.meta_ad_account_id.clone(), new.meta_ad_account_id.clone());
        cmp("YouTube-client-ID", self.youtube_client_id.clone(), new.youtube_client_id.clone());
        cmp("GA4-property", self.ga4_property_id.clone(), new.ga4_property_id.clone());
        let (old, new_url) = if self.search_console_site.contains("://") || new.search_console_site.contains("://") {
            url_change(&self.search_console_site, &new.search_console_site)
        } else {
            (self.search_console_site.clone(), new.search_console_site.clone())
        };
        cmp("Search Console-eigendom", old, new_url);
        cmp("Stop-loss (centen per 7 dagen)", self.stop_loss_cents.to_string(), new.stop_loss_cents.to_string());
        cmp("Stop-loss minimale ROAS (%)", self.stop_loss_min_roas_pct.to_string(), new.stop_loss_min_roas_pct.to_string());
        cmp("Stop-loss automatisch pauzeren", self.stop_loss_auto_pause.to_string(), new.stop_loss_auto_pause.to_string());
        cmp("Groei: werkstand", self.growth_mode.clone(), new.growth_mode.clone());
        cmp("TikTok client key", self.tiktok_client_key.clone(), new.tiktok_client_key.clone());
        cmp("Pinterest app-ID", self.pinterest_app_id.clone(), new.pinterest_app_id.clone());
        cmp("Pinterest testomgeving (sandbox)", onoff(self.pinterest_sandbox), onoff(new.pinterest_sandbox));
        cmp("Microsoft-app (client-ID)", self.microsoft_client_id.clone(), new.microsoft_client_id.clone());
        cmp("Facebook-pagina-ID", self.meta_page_id.clone(), new.meta_page_id.clone());
        cmp("Welkomstwizard afgerond", onoff(self.welcome_done), onoff(new.welcome_done));
        cmp("Eenvoudige weergave", onoff(self.simple_view), onoff(new.simple_view));
        cmp("Spraakherkenning", self.voice_stt_mode.clone(), new.voice_stt_mode.clone());
        cmp("Stem voor ARIA", self.voice_tts_provider.clone(), new.voice_tts_provider.clone());
        cmp("ElevenLabs bevestigd (kost geld)", onoff(self.elevenlabs_ok), onoff(new.elevenlabs_ok));
        cmp("ElevenLabs-stem", self.elevenlabs_voice_id.clone(), new.elevenlabs_voice_id.clone());
        cmp("ElevenLabs-maandgrens (tekens)", self.elevenlabs_max_chars.to_string(), new.elevenlabs_max_chars.to_string());
        cmp("Online spraakherkenning (OpenAI)", onoff(self.voice_stt_online), onoff(new.voice_stt_online));
        cmp("OpenAI-model voor spraak", if self.voice_stt_online_model.is_empty() { crate::spraak_online::DEFAULT_MODEL.into() } else { self.voice_stt_online_model.clone() }, if new.voice_stt_online_model.is_empty() { crate::spraak_online::DEFAULT_MODEL.into() } else { new.voice_stt_online_model.clone() });
        cmp("Maandgrens online spraakherkenning (minuten)", self.voice_stt_online_max_min.to_string(), new.voice_stt_online_max_min.to_string());
        cmp("Spraakherkenning op de videokaart", onoff(self.voice_stt_gpu), onoff(new.voice_stt_gpu));
        cmp("Taalmodel voor spraak", if self.voice_stt_model.is_empty() { "automatisch".into() } else { self.voice_stt_model.clone() }, if new.voice_stt_model.is_empty() { "automatisch".into() } else { new.voice_stt_model.clone() });
        cmp("AI-koppeling (MCP)", onoff(self.mcp_enabled), onoff(new.mcp_enabled));
        cmp("AI-koppeling: rechten", self.mcp_scopes.join(", "), new.mcp_scopes.join(", "));
        cmp("AI-koppeling online-variant", onoff(self.mcp_http_enabled), onoff(new.mcp_http_enabled));
        cmp("AI-koppeling poort", self.mcp_http_port.to_string(), new.mcp_http_port.to_string());
        cmp("AI-koppeling online adres", self.mcp_public_url.clone(), new.mcp_public_url.clone());
        cmp("Zoekmachine browser", self.browser_engine.clone(), new.browser_engine.clone());
        cmp("Groei: autopilot video's per dag", self.growth_autopilot_max_per_day.to_string(), new.growth_autopilot_max_per_day.to_string());
        cmp("Marketing met AI", onoff(self.marketing_ai), onoff(new.marketing_ai));
        cmp("Melding: advertentie-advies", onoff(self.notify_marketing), onoff(new.notify_marketing));
        cmp("Dropshipping: bestelling stil na (dagen)", self.dropship_stale_days.to_string(), new.dropship_stale_days.to_string());
        cmp("Dropshipping: minimale marge (%)", self.dropship_min_margin_pct.to_string(), new.dropship_min_margin_pct.to_string());
        cmp("Beloofde levertijd (dagen)", self.promised_delivery_days.to_string(), new.promised_delivery_days.to_string());
        cmp("Melding: dropshipping", onoff(self.notify_dropship), onoff(new.notify_dropship));
        cmp("OBS meelezen", onoff(self.obs_enabled), onoff(new.obs_enabled));
        let (old, new_url) = url_change(&self.obs_url, &new.obs_url);
        cmp("OBS-adres", old, new_url);
        cmp("Twitch-kanaal", self.twitch_channel.clone(), new.twitch_channel.clone());
        cmp("Melding: livestream", onoff(self.notify_stream), onoff(new.notify_stream));
        cmp("Taalmodel ondertitels", self.subtitle_model.clone(), new.subtitle_model.clone());
        changes
    }
}

fn show(value: &str) -> String {
    if value.is_empty() { "(leeg)".into() } else { value.into() }
}

/// Eenvoudige controle: iets@domein.tld, zonder spaties.
pub fn valid_email(s: &str) -> bool {
    let Some((user, domain)) = s.split_once('@') else { return false };
    !user.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && !s.chars().any(char::is_whitespace) && s.len() <= 254
}

/// IBAN zonder spaties in hoofdletters, als de controlecijfers kloppen (mod 97).
pub fn normalize_iban(s: &str) -> Option<String> {
    let iban: String = s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    if !(15..=34).contains(&iban.len()) || !iban.chars().all(|c| c.is_ascii_alphanumeric()) || !iban[..2].chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let rearranged = format!("{}{}", &iban[4..], &iban[..4]);
    let mut rest: u32 = 0;
    for c in rearranged.chars() {
        let v = c.to_digit(36)?;
        for d in v.to_string().chars() {
            rest = (rest * 10 + d.to_digit(10)?) % 97;
        }
    }
    (rest == 1).then_some(iban)
}

/// Telefoonnummer in het logboek alleen gedeeltelijk tonen: +316•••••678.
pub fn mask(phone: &str) -> String {
    let chars: Vec<char> = phone.chars().collect();
    // Count actual digits, not formatting. Spaces, brackets and '+' must not
    // turn a short number into a partially disclosed long number in audit logs.
    if chars.iter().filter(|c| c.is_numeric()).count() <= 7 {
        // Short numbers used to be logged verbatim, exposing the entire contact.
        // Keep formatting characters but never reveal digits in a short number.
        return chars.into_iter().map(|c| if c.is_numeric() { '•' } else { c }).collect();
    }
    let hidden = chars.len() - 7;
    format!("{}{}{}", chars[..4].iter().collect::<String>(), "•".repeat(hidden), chars[chars.len() - 3..].iter().collect::<String>())
}

fn quiet(s: &Settings) -> String {
    if s.quiet_from == s.quiet_until { "geen".into() } else { format!("{}:00–{}:00", s.quiet_from, s.quiet_until) }
}

fn onoff(value: bool) -> String {
    if value { "aan".into() } else { "uit".into() }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmergencyStop {
    pub active: bool,
    pub since: Option<String>,
    pub reason: Option<String>,
    /// Wanneer de noodstop het laatst aan ging; blijft staan na het opheffen. Een goedkeuring voor een hele opdracht
    /// van vóór dit moment telt niet meer (`werk::opdracht_goedgekeurd`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub laatst: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub time: String,
    pub actor: String,
    pub action: String,
    pub detail: String,
}

/// `https://host` (met hoogstens een poort), zonder pad, gebruiker of rare tekens.
pub fn valid_public_url(u: &str) -> bool {
    let Some(host) = u.strip_prefix("https://") else { return false };
    !host.is_empty() && host.len() <= 253 && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b':') && !host.starts_with(['.', '-', ':'])
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Tijdstip `minutes` minuten geleden, in hetzelfde formaat als `now()` (om te vergelijken).
pub fn minutes_ago(minutes: i64) -> String {
    (chrono::Utc::now() - chrono::Duration::minutes(minutes)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Een verzending die zo lang na de goedkeuring nog niet is afgerond, is afgebroken (herstart, crash).
pub const STALE_SEND_MINUTES: i64 = 10;

pub(crate) fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> Result<T, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{} is beschadigd: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("Kan {} niet lezen: {e}", path.display())),
    }
}

/// Schrijft eerst naar een tijdelijk bestand en hernoemt dan, zodat een lezer
/// (bijv. de agent-runtime) nooit een half geschreven bestand ziet.
pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let dir = path.parent().ok_or("Ongeldig pad")?;
    fs::create_dir_all(dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", dir.display()))?;
    // Windows kan concurrerende vervangingen van hetzelfde doel weigeren, ook
    // met unieke stagingbestanden. Eén eigen lock per doel serialiseert alleen
    // deze publicatie; gebruik niet de instellingenlock die de aanroeper kan houden.
    use fs2::FileExt;
    let name = path.file_name().ok_or("Ongeldige bestandsnaam")?.to_string_lossy();
    let publish_lock = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(dir.join(format!(".{name}.publish.lock"))).map_err(|e| e.to_string())?;
    publish_lock.lock_exclusive().map_err(|e| format!("Opslagvergrendeling mislukt: {e}"))?;
    // Uniek tijdelijk bestand in dezelfde map: parallelle schrijvers mogen niet elkaars
    // vaste .tmp-bestand overschrijven of verwijderen. Persist vervangt het doel atomisch.
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| format!("Kan {} niet aanmaken: {e}", dir.display()))?;
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    tmp.write_all(text.as_bytes()).map_err(|e| format!("Tijdelijke opslag mislukt: {e}"))?;
    tmp.as_file().sync_all().map_err(|e| format!("Tijdelijke opslag synchroniseren mislukt: {e}"))?;
    tmp.persist(path).map_err(|e| format!("Kan {} niet opslaan: {e}", path.display()))?;
    Ok(())
}

pub fn load_settings(paths: &Paths) -> Result<Settings, String> {
    if paths.db_file().try_exists().map_err(|e| e.to_string())? {
        let conn = rusqlite::Connection::open_with_flags(paths.db_file(), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(crate::db::err)?;
        conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(crate::db::err)?;
        return settings_from(&conn, paths);
    }
    read_json(&paths.settings_file())
}

fn settings_from(conn: &rusqlite::Connection, paths: &Paths) -> Result<Settings, String> {
    use rusqlite::OptionalExtension;
    let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='settings_state')", [], |r| r.get(0)).map_err(crate::db::err)?;
    if exists {
        let raw: Option<String> = conn.query_row("SELECT payload FROM settings_state WHERE id=1", [], |r| r.get(0)).optional().map_err(crate::db::err)?;
        if let Some(raw) = raw {
            return serde_json::from_str(&raw).map(zonder_proefrollen).map_err(|e| format!("Instellingen in de database zijn beschadigd: {e}"));
        }
    }
    // Alleen de eerste keer: oudere installaties gebruiken instellingen.json.
    read_json(&paths.settings_file()).map(zonder_proefrollen)
}

/// B360: een eigen proefmodel (Dunky) als rol werd vroeger ingesteld (B346), maar "auto" kiest het niet meer. Zo'n
/// rol wordt bij het inlezen leeg, zodat de instellingen niet tonen wat niet gebeurt; opslaan bewaart dan de lege rol.
fn zonder_proefrollen(mut s: Settings) -> Settings {
    for rol in [&mut s.ai_rol_klein, &mut s.ai_rol_midden, &mut s.ai_rol_groot] {
        if crate::modelkeuze::eigen_proefmodel(rol) {
            rol.clear();
        }
    }
    s
}

pub(crate) fn store_settings_in(conn: &rusqlite::Connection, settings: &Settings) -> Result<(), String> {
    use rand_core::RngCore;
    let mut next = settings.clone();
    let mut nonce = [0u8; 16];
    rand_core::OsRng.try_fill_bytes(&mut nonce).map_err(|e| e.to_string())?;
    next.revision = nonce.iter().map(|b| format!("{b:02x}")).collect();
    let raw = serde_json::to_string(&next).map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO settings_state(id, payload) VALUES(1, ?1) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload", [raw]).map_err(crate::db::err)?;
    Ok(())
}

/// Serialiseer alle instellingenwrites in dit desktopproces.
static SETTINGS_WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Vergrendel ook tussen afzonderlijke desktopprocessen. Het lockbestand blijft bestaan;
/// het OS geeft de exclusieve lock automatisch vrij wanneer het proces eindigt.
fn settings_process_lock(paths: &Paths) -> Result<std::fs::File, String> {
    use fs2::FileExt;
    fs::create_dir_all(&paths.config_dir).map_err(|e| e.to_string())?;
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.config_dir.join("instellingen.lock")).map_err(|e| e.to_string())?;
    file.lock_exclusive().map_err(|e| format!("Instellingenvergrendeling mislukt: {e}"))?;
    Ok(file)
}

pub(crate) struct SettingsWriteGuard {
    _thread: std::sync::MutexGuard<'static, ()>,
    _process: std::fs::File,
}

pub(crate) fn settings_write_lock(paths: &Paths) -> Result<SettingsWriteGuard, String> {
    let thread = SETTINGS_WRITES.lock().map_err(|_| "Instellingenopslag is geblokkeerd".to_string())?;
    let process = settings_process_lock(paths)?;
    Ok(SettingsWriteGuard { _thread: thread, _process: process })
}

/// Volledige vervanging vereist de versie die de aanroeper heeft gelezen.
pub fn save_settings(paths: &Paths, new: &Settings) -> Result<Vec<String>, String> {
    let _lock = settings_write_lock(paths)?;
    save_settings_locked(paths, new)
}

/// Patches zonder revision zijn expliciete server-side wijzigingen op de laatste versie.
/// De desktop stuurt altijd de gelezen revision mee, ook voor één veld.
pub fn patch_settings(paths: &Paths, patch: &serde_json::Map<String, serde_json::Value>) -> Result<Vec<String>, String> {
    let _lock = settings_write_lock(paths)?;
    let current = load_settings(paths)?;
    let mut object = serde_json::to_value(&current).map_err(|e| e.to_string())?;
    let map = object.as_object_mut().ok_or("Instellingen hebben geen geldig objectformaat")?;
    for (key, value) in patch {
        if !map.contains_key(key) { return Err(format!("Onbekende instelling: {key}")); }
        map.insert(key.clone(), value.clone());
    }
    let next: Settings = serde_json::from_value(object).map_err(|e| format!("Ongeldige instelling: {e}"))?;
    save_settings_locked(paths, &next)
}

/// B388: online spraakherkenning stuurt je stem naar OpenAI en kost geld; aanzetten kan alleen als de
/// OpenAI-sleutel er is. De keyring wordt alleen gelezen bij aanzetten, niet bij elke andere wijziging.
fn online_needs_key(old: &Settings, new: &Settings, has_key: &dyn Fn() -> Result<bool, String>) -> Result<(), String> {
    if new.voice_stt_online && !old.voice_stt_online && !has_key()? {
        return Err("Zet eerst je OpenAI-sleutel in de keyring (Instellingen → AI) voordat je online herkenning aanzet".into());
    }
    Ok(())
}

fn save_settings_locked(paths: &Paths, new: &Settings) -> Result<Vec<String>, String> {
    new.validate()?;
    let conn = crate::db::open(paths)?;
    let tx = rusqlite::Transaction::new_unchecked(&conn, rusqlite::TransactionBehavior::Immediate).map_err(crate::db::err)?;
    let old = settings_from(&tx, paths)?;
    if new.revision != old.revision {
        return Err("Instellingen zijn intussen door een ander venster of proces gewijzigd. Laad de instellingen opnieuw en probeer nogmaals.".into());
    }
    // Een modelnaam hoort bij één aanbieder. Wisselt de aanbieder en blijft het oude model staan, dan
    // vraagt ARNET bijvoorbeeld Ollama om een OpenAI-model en mislukt elke vraag met "model not found"
    // (klanttest CORE-004). Het model gaat dan terug naar het standaardmodel van de nieuwe aanbieder.
    let cleared;
    let new = if new.ai_provider != old.ai_provider && new.ai_model == old.ai_model && !new.ai_model.trim().is_empty() {
        cleared = Settings { ai_model: String::new(), ..new.clone() };
        &cleared
    } else {
        new
    };
    online_needs_key(&old, new, &|| Ok(crate::secrets::get(crate::spraak_online::SECRET)?.is_some_and(|k| !k.trim().is_empty())))?;
    // Aan- of uitzetten heft een pauze na een geweigerde sleutel of "geen tegoed" op (zelf opnieuw proberen).
    if new.voice_stt_online != old.voice_stt_online {
        crate::spraak_online::clear_pause(paths);
    }
    let changes = old.diff(new);
    // Importeer ook ongewijzigde oude JSON, zodat volgende restores één bron hebben.
    // Vergelijk de instellingen zelf: `diff` is een lijst voor het logboek en kan een nieuw veld missen.
    if *new != old || old.revision.is_empty() {
        store_settings_in(&tx, new)?;
    }
    tx.commit().map_err(crate::db::err)?;
    crate::http::set_proxy(&new.proxy_url);
    if let Err(e) = crate::fastpath::uitgezet(paths, &old, new) {
        append_log(paths, "ARNET", "Snelle opslag niet gewist", &e)?;
    }
    for change in &changes {
        append_log(paths, "gebruiker", "Instelling gewijzigd", change)?;
    }
    Ok(changes)
}

pub fn load_emergency_stop(paths: &Paths) -> Result<EmergencyStop, String> {
    read_json(&paths.emergency_file())
}

/// Staat de noodstop aan? Bij een onleesbaar bestand geldt de noodstop als AAN:
/// bij twijfel mogen agents niets doen.
pub fn emergency_active(paths: &Paths) -> bool {
    load_emergency_stop(paths).map(|s| s.active).unwrap_or(true)
}

pub fn set_emergency_stop(paths: &Paths, active: bool, reason: &str) -> Result<EmergencyStop, String> {
    // Inschakelen blijft onmiddellijk mogelijk. Uitschakelen mag niet tussen de
    // controle en de commit van een lopend herstel komen.
    let _restore_lock = if active { None } else { Some(settings_write_lock(paths)?) };
    let reason = reason.trim();
    let state = if active {
        EmergencyStop {
            active: true,
            since: Some(now()),
            reason: Some(if reason.is_empty() { "Geen reden opgegeven".into() } else { reason.into() }),
            laatst: Some(now()),
        }
    } else {
        // Onleesbaar bestand: dan telt nu als laatste noodstop (bij twijfel opnieuw vragen).
        let laatst = load_emergency_stop(paths).map(|s| s.laatst.or(s.since)).unwrap_or_else(|_| Some(now()));
        EmergencyStop { laatst, ..EmergencyStop::default() }
    };
    write_json(&paths.emergency_file(), &state)?;
    if active {
        crate::volledige_toegang::noodstop();
        // B546: ook de goedkeuring om terminalopdrachten zelf te draaien vervalt.
        crate::aria_terminal::taak_intrekken(None);
    }
    let (action, detail) = if active {
        ("Noodstop geactiveerd", state.reason.clone().unwrap_or_default())
    } else {
        ("Noodstop opgeheven", if reason.is_empty() { String::new() } else { reason.into() })
    };
    append_log(paths, "gebruiker", action, &detail)?;
    Ok(state)
}

static LOG_WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) struct LogWriteGuard {
    _thread: std::sync::MutexGuard<'static, ()>,
    _process: std::fs::File,
}

/// Logwriters en herstelpublicatie gebruiken dezelfde lock. Geen instellingenlock
/// vanuit deze code nemen: de vaste volgorde is instellingen -> logboek -> SQLite.
pub(crate) fn log_write_lock(paths: &Paths) -> Result<LogWriteGuard, String> {
    use fs2::FileExt;
    let thread = LOG_WRITES.lock().map_err(|_| "Logboekopslag is geblokkeerd".to_string())?;
    fs::create_dir_all(&paths.data_dir).map_err(|e| e.to_string())?;
    let process = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.data_dir.join("actielogboek.lock")).map_err(|e| e.to_string())?;
    process.lock_exclusive().map_err(|e| format!("Logboekvergrendeling mislukt: {e}"))?;
    Ok(LogWriteGuard { _thread: thread, _process: process })
}

pub fn append_log(paths: &Paths, actor: &str, action: &str, detail: &str) -> Result<(), String> {
    let _lock = log_write_lock(paths)?;
    crate::backup::recover_pending_log_locked(paths)?;
    fs::create_dir_all(&paths.data_dir)
        .map_err(|e| format!("Kan {} niet aanmaken: {e}", paths.data_dir.display()))?;
    let entry = LogEntry {
        time: now(),
        actor: actor.into(),
        action: action.into(),
        detail: detail.into(),
    };
    let line = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths.log_file())
        .map_err(|e| format!("Kan actielogboek niet openen: {e}"))?;
    file.write_all(format!("{line}\n").as_bytes()).map_err(|e| format!("Kan niet naar actielogboek schrijven: {e}"))?;
    file.sync_data().map_err(|e| format!("Kan actielogboek niet synchroniseren: {e}"))
}

/// De laatste `limit` regels, nieuwste eerst. Onleesbare regels worden overgeslagen.
pub fn read_log(paths: &Paths, limit: usize) -> Result<Vec<LogEntry>, String> {
    let _lock = log_write_lock(paths)?;
    crate::backup::recover_pending_log_locked(paths)?;
    let file = match fs::File::open(paths.log_file()) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("Kan actielogboek niet lezen: {e}")),
    };
    // Read raw lines: one invalid UTF-8 byte must not hide later audit events.
    // Unlike map_while(Result::ok), genuine I/O failures must be reported.
    let mut entries = Vec::new();
    for line in BufReader::new(file).split(b'\n') {
        let line = line.map_err(|e| format!("Kan actielogboek niet volledig lezen: {e}"))?;
        if let Ok(entry) = serde_json::from_slice::<LogEntry>(&line) {
            entries.push(entry);
        }
    }
    entries.reverse();
    entries.truncate(limit);
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iban_and_email_checks() {
        assert_eq!(normalize_iban("nl91 abna 0417 1643 00").as_deref(), Some("NL91ABNA0417164300"));
        assert!(normalize_iban("NL92ABNA0417164300").is_none(), "verkeerd controlegetal");
        assert!(normalize_iban("1234").is_none());
        assert!(valid_email("info@winkel.nl") && !valid_email("info@winkel") && !valid_email("in fo@winkel.nl") && !valid_email("@winkel.nl"));
    }

    fn temp_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            config_dir: dir.path().join("config"),
            data_dir: dir.path().join("data"),
        };
        (dir, paths)
    }

    /// Via dezelfde weg als de app (`patch_settings`), steeds één instelling: bewaard én in het logboek.
    #[test]
    fn elke_fastpath_instelling_wordt_los_bewaard() {
        let (_d, p) = temp_paths();
        save_settings(&p, &load_settings(&p).unwrap()).unwrap();
        let begin = serde_json::to_value(load_settings(&p).unwrap()).unwrap();
        let mut fout = Vec::new();
        for (k, v) in begin.as_object().unwrap().iter().filter(|(k, _)| k.starts_with("fastpath_") || ["geheugen_bescherming", "gpu_beveiliging", "geheugen_drempels_mb"].contains(&k.as_str())) {
            let nieuw = match v {
                serde_json::Value::Bool(b) => serde_json::json!(!b),
                serde_json::Value::Number(n) => serde_json::json!(n.as_u64().unwrap() - 1),
                _ => serde_json::json!([5000, 3000, 2000, 1000]),
            };
            let gemeld = patch_settings(&p, serde_json::json!({ k.as_str(): nieuw }).as_object().unwrap()).unwrap();
            if serde_json::to_value(load_settings(&p).unwrap()).unwrap()[k] != nieuw || gemeld.len() != 1 {
                fout.push(k.clone());
            }
        }
        assert!(fout.is_empty(), "niet bewaard of niet gemeld: {fout:?}");
    }

    #[test]
    fn dunky_als_rol_wordt_bij_inlezen_leeg_en_nieuw_geweigerd() {
        // B360: een rol "dunky:v0.7" uit B346 (het vinkje) blokkeert niets en toont niet wat niet gebeurt.
        let (_d, p) = temp_paths();
        save_settings(&p, &load_settings(&p).unwrap()).unwrap();
        let conn = crate::db::open(&p).unwrap();
        let oud = Settings { ai_rol_klein: "dunky:v0.7".into(), ai_rol_midden: "qwen2.5:7b".into(), ..load_settings(&p).unwrap() };
        store_settings_in(&conn, &oud).unwrap();
        let s = load_settings(&p).unwrap();
        assert_eq!((s.ai_rol_klein.as_str(), s.ai_rol_midden.as_str()), ("", "qwen2.5:7b"));
        save_settings(&p, &s).unwrap();
        let nieuw = Settings { ai_rol_klein: "dunky:v0.7".into(), ..load_settings(&p).unwrap() };
        assert!(nieuw.validate().unwrap_err().contains("Dunky (proefversie) kan geen rol krijgen"));
    }

    #[test]
    fn stop_release_process_worker() {
        let Ok(root) = std::env::var("ARNET_TEST_STOP_RELEASE_ROOT") else { return };
        let root = std::path::PathBuf::from(root);
        let paths = Paths { config_dir: root.join("config"), data_dir: root.join("data") };
        std::fs::write(root.join("stop-worker-ready"), b"ready").unwrap();
        set_emergency_stop(&paths, false, "na herstel").unwrap();
    }

    #[test]
    fn stop_deactivation_waits_for_restore_across_processes_but_activation_is_immediate() {
        let (dir, paths) = temp_paths();
        set_emergency_stop(&paths, true, "voor herstel").unwrap();
        let restore_lock = settings_write_lock(&paths).unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "store::tests::stop_release_process_worker", "--nocapture"])
            .env("ARNET_TEST_STOP_RELEASE_ROOT", dir.path()).spawn().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !dir.path().join("stop-worker-ready").exists() {
            assert!(child.try_wait().unwrap().is_none(), "worker stopte voor de poging");
            assert!(std::time::Instant::now() < deadline, "worker startte niet op tijd");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(child.try_wait().unwrap().is_none(), "uitschakelen moet achter herstel wachten");
        assert!(emergency_active(&paths));
        // Met dezelfde herstellock nog vast blijft noodstop AAN zetten mogelijk.
        assert!(set_emergency_stop(&paths, true, "onmiddellijk stoppen").unwrap().active);
        drop(restore_lock);
        assert!(child.wait().unwrap().success());
        assert!(!emergency_active(&paths));
    }

    #[test]
    fn stale_process_worker() {
        let Ok(root) = std::env::var("ARNET_TEST_SETTINGS_ROOT") else { return };
        let root = std::path::PathBuf::from(root);
        let paths = Paths { config_dir: root.join("config"), data_dir: root.join("data") };
        let snapshot: Settings = serde_json::from_str(&std::fs::read_to_string(root.join("stale.json")).unwrap()).unwrap();
        assert!(save_settings(&paths, &snapshot).unwrap_err().contains("intussen"));
        assert_eq!(load_settings(&paths).unwrap().company_name, "Ander proces");
    }

    #[test]
    fn parallel_process_worker() {
        let Ok(root) = std::env::var("ARNET_TEST_PARALLEL_SETTINGS") else { return };
        let root = std::path::PathBuf::from(root);
        let paths = Paths { config_dir: root.join("config"), data_dir: root.join("data") };
        for _ in 0..10 {
            patch_settings(&paths, serde_json::json!({"simple_view": true}).as_object().unwrap()).unwrap();
        }
    }

    #[test]
    fn concurrent_process_patches_preserve_independent_fields() {
        let (dir, paths) = temp_paths();
        save_settings(&paths, &Settings::default()).unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "store::tests::parallel_process_worker", "--nocapture"])
            .env("ARNET_TEST_PARALLEL_SETTINGS", dir.path()).spawn().unwrap();
        for _ in 0..10 {
            patch_settings(&paths, serde_json::json!({"company_name": "Parallel proces"}).as_object().unwrap()).unwrap();
        }
        assert!(child.wait().unwrap().success());
        let saved = load_settings(&paths).unwrap();
        assert_eq!(saved.company_name, "Parallel proces");
        assert!(saved.simple_view);
    }

    #[test]
    fn stale_full_save_and_patch_are_rejected_across_processes() {
        let (dir, paths) = temp_paths();
        let stale = load_settings(&paths).unwrap();
        save_settings(&paths, &Settings { company_name: "Ander proces".into(), ..stale.clone() }).unwrap();
        std::fs::write(dir.path().join("stale.json"), serde_json::to_vec(&stale).unwrap()).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "store::tests::stale_process_worker", "--nocapture"])
            .env("ARNET_TEST_SETTINGS_ROOT", dir.path()).status().unwrap();
        assert!(status.success());
        let patch = serde_json::json!({"revision": stale.revision, "simple_view": true});
        assert!(patch_settings(&paths, patch.as_object().unwrap()).unwrap_err().contains("intussen"));
        let current = load_settings(&paths).unwrap();
        assert!(!current.simple_view);
        let patch = serde_json::json!({"revision": current.revision, "simple_view": true});
        patch_settings(&paths, patch.as_object().unwrap()).unwrap();
        assert_eq!(load_settings(&paths).unwrap().company_name, "Ander proces");
        assert!(load_settings(&paths).unwrap().simple_view);
    }

    #[test]
    fn legacy_json_is_imported_once_and_database_errors_do_not_fall_back() {
        let (_dir, paths) = temp_paths();
        write_json(&paths.settings_file(), &Settings { company_name: "Oude JSON".into(), ..Settings::default() }).unwrap();
        let mut settings = load_settings(&paths).unwrap();
        settings.simple_view = true;
        save_settings(&paths, &settings).unwrap();
        std::fs::write(paths.settings_file(), "{kapot").unwrap();
        assert_eq!(load_settings(&paths).unwrap().company_name, "Oude JSON");
        let conn = crate::db::open(&paths).unwrap();
        conn.execute("UPDATE settings_state SET payload='{kapot'", []).unwrap();
        assert!(load_settings(&paths).unwrap_err().contains("beschadigd"));
    }

    #[test]
    fn malformed_utf8_log_line_does_not_hide_later_entries() {
        let (_dir, paths) = temp_paths();
        append_log(&paths, "test", "first", "ok").unwrap();
        let mut file = OpenOptions::new().append(true).open(paths.log_file()).unwrap();
        file.write_all(b"\xff\xfe\n").unwrap();
        file.sync_all().unwrap();
        append_log(&paths, "test", "second", "ok").unwrap();

        let entries = read_log(&paths, 10).unwrap();
        assert_eq!(entries.len(), 2, "later audit events must remain visible");
        assert_eq!(entries[0].action, "second");
        assert_eq!(entries[1].action, "first");
    }

    #[test]
    fn defaults_when_nothing_saved() {
        let (_d, paths) = temp_paths();
        assert_eq!(load_settings(&paths).unwrap(), Settings::default());
        assert!(!load_emergency_stop(&paths).unwrap().active);
        assert!(read_log(&paths, 10).unwrap().is_empty());
    }

    #[test]
    fn proxy_wordt_gecontroleerd_en_wachtwoord_nooit_gelogd() {
        let bad = Settings { proxy_url: "proxy.bedrijf.nl:8080".into(), ..Settings::default() };
        assert!(bad.validate().unwrap_err().contains("http://"));
        let new = Settings { proxy_url: "http://jan:geheim@proxy.bedrijf.nl:8080".into(), ..Settings::default() };
        assert!(new.validate().is_ok());
        let changes = Settings::default().diff(&new);
        assert!(changes.iter().any(|c| c.contains("Proxy") && c.contains("http://***@proxy.bedrijf.nl:8080")), "{changes:?}");
        assert!(changes.iter().all(|c| !c.contains("geheim")), "{changes:?}");
    }

    #[test]
    fn url_credentials_and_query_tokens_never_enter_audit_diff() {
        let new = Settings {
            ollama_url: "http://user:ollama-secret@127.0.0.1:11434/api?token=ollama-token".into(),
            supabase_url: "https://db.example.test/rest/v1?apikey=supabase-secret".into(),
            proxy_url: "http://user:proxy-secret@proxy.example.test:8080/path?auth=proxy-token".into(),
            ai_compat_url: "http://user:compat-secret@localhost:1234/v1?api_key=compat-token".into(),
            obs_url: "ws://user:obs-secret@127.0.0.1:4455/ws?password=obs-token".into(),
            search_console_site: "https://user:search-secret@search.example.test/site?key=search-token".into(),
            ..Settings::default()
        };
        let changes = Settings::default().diff(&new);
        let log = changes.join("\n");
        for secret in [
            "ollama-secret", "ollama-token", "supabase-secret", "proxy-secret",
            "proxy-token", "compat-secret", "compat-token", "obs-secret",
            "obs-token", "search-secret", "search-token",
        ] {
            assert!(!log.contains(secret), "URL secret leaked into settings audit diff: {secret}");
        }
        assert!(log.contains("http://***@127.0.0.1:11434/***"), "{log}");
        assert!(log.contains("https://db.example.test/***"), "{log}");
        assert!(log.contains("http://***@proxy.example.test:8080/***"), "{log}");

        // Changing only a hidden token must still produce an audit event.
        let previous = Settings {
            ollama_url: "http://127.0.0.1:11434/api?token=first-secret".into(),
            ..Settings::default()
        };
        let next = Settings {
            ollama_url: "http://127.0.0.1:11434/api?token=second-secret".into(),
            ..Settings::default()
        };
        let token_change = previous.diff(&next).join("\n");
        assert!(token_change.contains("Ollama-adres"), "{token_change}");
        assert!(token_change.contains("[afgeschermde wijziging]"), "{token_change}");
        assert!(!token_change.contains("first-secret") && !token_change.contains("second-secret"));
    }

    #[test]
    fn unencoded_password_delimiters_never_leak_into_audit_diff() {
        for url in [
            "http://alice:1234#9@proxy.example.test:8080",
            "http://alice:1234/9@proxy.example.test:8080",
            "http://alice:1234?9@proxy.example.test:8080",
        ] {
            let changes = Settings::default().diff(&Settings { proxy_url: url.into(), ..Settings::default() });
            let log = changes.join("\n");
            assert!(log.contains("Proxy"), "{log}");
            for secret in ["alice", "1234"] {
                assert!(!log.contains(secret), "URL userinfo leaked into settings audit diff: {log}");
            }
        }
    }

    #[test]
    fn korte_whatsapp_nummers_lekken_niet_in_actielogboek() {
        assert_eq!(mask("1234567"), "•••••••");
        assert_eq!(mask("+316"), "+•••");
        assert_eq!(mask("+٣١٦"), "+•••");
        // Previously formatting pushed a five-digit contact over the 7-character
        // threshold, exposing every digit through the 4+3 visible positions.
        assert_eq!(mask("+31 (6) 12"), "+•• (•) ••");
        assert_eq!(mask("+٣١ (٦) ١٢"), "+•• (•) ••");
        let changes = Settings::default().diff(&Settings {
            whatsapp_phone: "1234567".into(),
            ..Settings::default()
        });
        assert!(changes.iter().any(|line| line.contains("WhatsApp-nummer")));
        assert!(changes.iter().all(|line| !line.contains("1234567")), "{changes:?}");
    }

    #[test]
    fn changed_hidden_whatsapp_digits_still_produce_audit_event() {
        // Before the fix both numbers reduced to the same masked string,
        // so Settings::diff silently dropped the change.
        for (before, after) in [
            ("1234567", "7654321"),
            ("+31612345678", "+31687654678"),
        ] {
            let old = Settings { whatsapp_phone: before.into(), ..Settings::default() };
            let new = Settings { whatsapp_phone: after.into(), ..Settings::default() };
            let changes = old.diff(&new);
            let audit = changes.join("\n");
            assert!(audit.contains("WhatsApp-nummer"), "{audit}");
            assert!(audit.contains("[afgeschermde wijziging]"), "{audit}");
            assert!(!audit.contains(before) && !audit.contains(after), "{audit}");
        }
    }

    #[test]
    fn parallelle_json_schrijvers_hebben_geen_gedeelde_tmp_bestandsnaam() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("instellingen.json");
        let workers: Vec<_> = (0..12).map(|i| {
            let path = path.clone();
            std::thread::spawn(move || write_json(&path, &serde_json::json!({"revision": i})))
        }).collect();
        for worker in workers { worker.join().unwrap().unwrap(); }
        let stored: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(stored["revision"].as_i64().is_some(), "eindbestand moet leesbare JSON bevatten");
    }

    #[test]
    fn wissel_van_ai_aanbieder_neemt_het_oude_model_niet_mee() {
        let (_d, paths) = temp_paths();
        let patch = |pairs: &[(&str, &str)]| {
            let mut m = serde_json::Map::new();
            for (k, v) in pairs {
                m.insert((*k).into(), serde_json::json!(v));
            }
            patch_settings(&paths, &m).unwrap()
        };
        patch(&[("ai_provider", "openai"), ("ai_model", "gpt-test-model")]);
        assert_eq!(load_settings(&paths).unwrap().ai_model, "gpt-test-model", "samen gekozen: het model blijft");
        // Alleen de aanbieder wisselt: het OpenAI-model mag niet bij Ollama blijven staan.
        let changes = patch(&[("ai_provider", "ollama")]);
        let saved = load_settings(&paths).unwrap();
        assert_eq!((saved.ai_provider.as_str(), saved.ai_model.as_str()), ("ollama", ""));
        assert!(changes.iter().any(|c| c.starts_with("AI-model: gpt-test-model")), "{changes:?}");
        // Een model kiezen bij dezelfde aanbieder blijft gewoon werken.
        patch(&[("ai_model", "qwen2.5:3b")]);
        assert_eq!(load_settings(&paths).unwrap().ai_model, "qwen2.5:3b");
    }

    #[test]
    fn online_spraakherkenning_alleen_aan_met_openai_sleutel() {
        let uit = Settings::default();
        let aan = Settings { voice_stt_online: true, ..Settings::default() };
        assert!(online_needs_key(&uit, &aan, &|| Ok(false)).unwrap_err().contains("OpenAI-sleutel"));
        assert!(online_needs_key(&uit, &aan, &|| Err("keyring dicht".into())).is_err(), "bij twijfel niet aan");
        assert!(online_needs_key(&uit, &aan, &|| Ok(true)).is_ok());
        // Al aan, of uitzetten: de keyring wordt niet gelezen.
        let nooit = || -> Result<bool, String> { panic!("keyring gelezen") };
        assert!(online_needs_key(&aan, &aan, &nooit).is_ok());
        assert!(online_needs_key(&aan, &uit, &nooit).is_ok());
        assert!(online_needs_key(&uit, &Settings { company_name: "X".into(), ..uit.clone() }, &nooit).is_ok());
        assert!(Settings { voice_stt_online_model: "gpt-4o".into(), ..Settings::default() }.validate().unwrap_err().contains("OpenAI-model"));
        assert!(Settings { voice_stt_online_model: "whisper-1".into(), ..Settings::default() }.validate().is_ok());
        assert!(Settings { voice_stt_online_max_min: 10_001, ..Settings::default() }.validate().unwrap_err().contains("Maandgrens online"));
        assert!(Settings { voice_stt_online_max_min: 0, ..Settings::default() }.validate().is_ok(), "0 = nooit online");
        assert!(uit.diff(&aan).iter().any(|c| c.contains("Online spraakherkenning (OpenAI)")));
    }

    #[test]
    fn partiele_instellingen_bewaren_andere_velden_en_weigeren_onbekende() {
        let (_d, paths) = temp_paths();
        let mut first = serde_json::Map::new();
        first.insert("microsoft_client_id".into(), serde_json::json!("12345678-abcd-1234-abcd-1234567890ab"));
        patch_settings(&paths, &first).unwrap();
        let mut second = serde_json::Map::new();
        second.insert("simple_view".into(), serde_json::json!(true));
        patch_settings(&paths, &second).unwrap();
        let saved = load_settings(&paths).unwrap();
        assert!(saved.simple_view);
        assert_eq!(saved.microsoft_client_id, "12345678-abcd-1234-abcd-1234567890ab");
        let mut invalid = serde_json::Map::new();
        invalid.insert("niet_bestaand".into(), serde_json::json!(123));
        assert!(patch_settings(&paths, &invalid).unwrap_err().contains("Onbekende instelling"));
        assert_eq!(load_settings(&paths).unwrap(), saved);
    }

    #[test]
    fn settings_round_trip_and_changes_are_logged() {
        let (_d, paths) = temp_paths();
        let new = Settings { ai_provider: "anthropic".into(), demo_mode: false, ..Settings::default() };
        let changes = save_settings(&paths, &new).unwrap();
        assert_eq!(changes, vec!["AI-aanbieder: ollama → anthropic", "Demo-modus: aan → uit"]);
        let saved = load_settings(&paths).unwrap();
        assert!(!saved.revision.is_empty());
        assert_eq!(saved.ai_provider, new.ai_provider);
        assert_eq!(saved.demo_mode, new.demo_mode);
        let log = read_log(&paths, 10).unwrap();
        assert_eq!(log.len(), 2);
        assert_eq!(log[0].detail, "Demo-modus: aan → uit");
        // Nogmaals hetzelfde opslaan levert geen nieuwe logregels op.
        assert!(save_settings(&paths, &saved).unwrap().is_empty());
        assert_eq!(read_log(&paths, 10).unwrap().len(), 2);
    }

    #[test]
    fn eigen_ai_adres_wordt_gecontroleerd() {
        let ok = Settings { ai_provider: "compatibel".into(), ai_compat_url: "http://localhost:1234/v1".into(), ..Settings::default() };
        assert!(ok.validate().is_ok());
        assert!(Settings { ai_compat_url: String::new(), ..ok.clone() }.validate().unwrap_err().contains("adres van je eigen AI"));
        assert!(Settings { ai_compat_url: "localhost:1234".into(), ..ok.clone() }.validate().is_err());
        for p in ["gemini", "mistral", "openrouter", "groq", "deepseek", "xai"] {
            assert!(Settings { ai_provider: p.into(), ..Settings::default() }.validate().is_ok(), "{p}");
        }
        let masked = Settings::default().diff(&Settings { ai_compat_url: "https://gebruiker:geheim@ai.bedrijf.nl/v1".into(), ..Settings::default() });
        assert!(masked.iter().any(|c| c.contains("***@ai.bedrijf.nl")) && masked.iter().all(|c| !c.contains("geheim")), "{masked:?}");
    }

    #[test]
    fn welkomstwizard_alleen_voor_nieuwe_gebruikers() {
        // Nieuwe installatie (geen instellingenbestand): wizard tonen, eenvoudige weergave uit.
        let (_d, paths) = temp_paths();
        let fresh = load_settings(&paths).unwrap();
        assert!(!fresh.welcome_done && !fresh.simple_view);
        // Bestaand bestand van vóór de wizard (veld ontbreekt): geen wizard.
        let old: Settings = serde_json::from_str(r#"{"ai_provider":"anthropic","demo_mode":false}"#).unwrap();
        assert!(old.welcome_done && !old.simple_view);
        let done = Settings { welcome_done: true, ..fresh };
        assert_eq!(save_settings(&paths, &done).unwrap(), vec!["Welkomstwizard afgerond: uit → aan"]);
        assert!(load_settings(&paths).unwrap().welcome_done);
    }

    #[test]
    fn invalid_settings_are_rejected() {
        let (_d, paths) = temp_paths();
        let bad_provider = Settings { ai_provider: "onbekend".into(), ..Settings::default() };
        assert!(save_settings(&paths, &bad_provider).is_err());
        let http_supabase = Settings { supabase_url: "http://x.supabase.co".into(), ..Settings::default() };
        assert!(save_settings(&paths, &http_supabase).is_err());
        assert!(read_log(&paths, 10).unwrap().is_empty());
    }

    #[test]
    fn corrupt_emergency_file_counts_as_active() {
        let (_d, paths) = temp_paths();
        assert!(!emergency_active(&paths));
        fs::create_dir_all(&paths.config_dir).unwrap();
        fs::write(paths.emergency_file(), "{kapot").unwrap();
        assert!(emergency_active(&paths));
    }

    #[test]
    fn emergency_stop_is_persisted_and_logged() {
        let (_d, paths) = temp_paths();
        let state = set_emergency_stop(&paths, true, "  Advertentiebudget loopt uit de hand ").unwrap();
        assert!(state.active);
        assert_eq!(state.reason.as_deref(), Some("Advertentiebudget loopt uit de hand"));
        assert_eq!(load_emergency_stop(&paths).unwrap(), state);

        set_emergency_stop(&paths, false, "").unwrap();
        assert!(!load_emergency_stop(&paths).unwrap().active);

        let log = read_log(&paths, 10).unwrap();
        assert_eq!(log[0].action, "Noodstop opgeheven");
        assert_eq!(log[1].action, "Noodstop geactiveerd");
    }

    #[test]
    fn log_limit_returns_newest_first_and_skips_corrupt_lines() {
        let (_d, paths) = temp_paths();
        for i in 0..5 {
            append_log(&paths, "test", "Actie", &i.to_string()).unwrap();
        }
        let mut f = OpenOptions::new().append(true).open(paths.log_file()).unwrap();
        writeln!(f, "geen json").unwrap();
        let log = read_log(&paths, 3).unwrap();
        assert_eq!(log.iter().map(|e| e.detail.as_str()).collect::<Vec<_>>(), ["4", "3", "2"]);
    }
}

