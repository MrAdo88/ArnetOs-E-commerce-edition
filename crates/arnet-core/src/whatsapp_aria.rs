//! Tweerichtingskoppeling tussen WhatsApp Business Cloud API en ARIA.
//!
//! Architectuur (B208 — Eén brein):
//! - Gebruikt ARIA's eigen conversaties (`conversations` + `conversation_messages` in `arnet.db`)
//!   met een schuivend venster van de laatste 20 berichten.
//! - Alle proactieve/uitgaande WhatsApp-meldingen (`notify.rs`) worden in exact dezelfde sessie
//!   opgeslagen, zodat korte vervolgvragen ("wat bedoel je daarmee?", "los dit maar op") direct
//!   weten over welke melding het gaat.
//! - Strikt onderscheid tussen read-only vragen (direct antwoord) en uitvoerende/wijzigende
//!   opdrachten (eerst concrete samenvatting + expliciete bevestiging `JA`/`NEE` met vervaltijd).
//! - Webhook (`GET` + `POST` op `/webhooks/whatsapp`) valideert verify-token en HMAC-SHA256,
//!   geeft direct binnen milliseconden HTTP `200 OK` terug en verwerkt het bericht asynchroon.

use crate::ai::Endpoints;
use crate::approvals;
use crate::assistent::{self, ChannelTurnOutcome, ProposedWork};
use crate::db::err;
use crate::injectie;
use crate::intentie::{self, Reply, Route};
use crate::notify;
use crate::opdracht::{self, Plan};
use crate::runtime;
use crate::secrets;
use crate::store::{
    append_log, emergency_active, load_emergency_stop, load_settings, mask, now, set_emergency_stop,
    Paths, Settings,
};
use crate::tasks;
use crate::werk::{self, NewWork};
use crate::whatsapp::{
    self, compute_hub_signature, format_for_whatsapp, mark_message_read, send_reaction,
    send_whatsapp_text, split_whatsapp_chunks, verify_hub_signature, verify_webhook_challenge,
    WhatsAppEndpoints, WHATSAPP_MAX_CHARS,
};
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration as StdDuration;

/// Standaard vervaltijd voor wachtende bevestigingen (5 minuten).
pub const DEFAULT_CONFIRMATION_TTL_SECS: i64 = 300;
/// Standaard maximum aantal berichten per afzender binnen het rate-limit-venster.
pub const DEFAULT_RATE_LIMIT_MAX: usize = 12;
/// Standaard duur van het rate-limit-venster (seconden).
pub const DEFAULT_RATE_LIMIT_WINDOW_SECS: i64 = 60;
/// Na hoeveel milliseconden een korte tussenstatus wordt verstuurd bij langere taken.
pub const DEFAULT_STATUS_UPDATE_DELAY_MS: u64 = 3_500;
/// Deduplicatie-bewaartijd (uren).
const DEDUP_TTL_HOURS: i64 = 24;

/// Configuratie voor de tweerichtings WhatsApp-integratie (gelezen uit `.env`/env + systeem-keyring).
#[derive(Clone, Debug)]
pub struct WhatsAppAriaConfig {
    /// Strikt geautoriseerde E.164-nummers (bijv. `+31612345678`). Leeg = niemand toegestaan (fail-closed).
    pub allowed_numbers: HashSet<String>,
    /// Verify-token voor Meta's `GET /webhooks/whatsapp` handshake.
    pub verify_token: String,
    /// App-secret voor Meta's `X-Hub-Signature-256` HMAC-validatie op `POST`.
    pub app_secret: String,
    /// Meta Cloud API Bearer-token voor uitgaande berichten.
    pub access_token: String,
    /// Meta Cloud API Phone Number ID.
    pub phone_number_id: String,
    /// Eigen zakelijke WhatsApp-nummer (optioneel, om eigen echo's uit te sluiten).
    pub business_phone: Option<String>,
    /// Meta Graph API basis-URL (overschrijfbaar voor lokale tests).
    pub endpoints: WhatsAppEndpoints,
    /// Vervaltijd van een wachtende bevestiging in seconden (standaard 300s).
    pub confirmation_ttl_secs: i64,
    /// Rate-limit: maximaal aantal inkomende berichten per venster per afzender.
    pub rate_limit_max: usize,
    /// Rate-limit venster in seconden.
    pub rate_limit_window_secs: i64,
    /// Wachttijd voor een tussentijdse statusmelding bij langere taken (0 = uit).
    pub status_update_delay_ms: u64,
}

impl Default for WhatsAppAriaConfig {
    fn default() -> Self {
        Self {
            allowed_numbers: HashSet::new(),
            verify_token: String::new(),
            app_secret: String::new(),
            access_token: String::new(),
            phone_number_id: String::new(),
            business_phone: None,
            endpoints: WhatsAppEndpoints::default(),
            confirmation_ttl_secs: DEFAULT_CONFIRMATION_TTL_SECS,
            rate_limit_max: DEFAULT_RATE_LIMIT_MAX,
            rate_limit_window_secs: DEFAULT_RATE_LIMIT_WINDOW_SECS,
            status_update_delay_ms: DEFAULT_STATUS_UPDATE_DELAY_MS,
        }
    }
}

impl WhatsAppAriaConfig {
    /// Laadt instellingen uit omgevingsvariabelen (met terugval op de systeem-keyring voor geheimen).
    pub fn from_env_and_keyring() -> Self {
        let env_or_secret = |env_key: &str, secret_key: &str| -> String {
            std::env::var(env_key)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .or_else(|| secrets::get(secret_key).ok().flatten())
                .unwrap_or_default()
        };

        let allowed_raw = std::env::var("WHATSAPP_ALLOWED_NUMBERS").unwrap_or_default();
        let allowed_numbers = parse_allowed_numbers(&allowed_raw);

        let business_phone = std::env::var("WHATSAPP_BUSINESS_PHONE")
            .ok()
            .and_then(|v| notify::normalize_phone(&v).ok());

        let graph_base = std::env::var("WHATSAPP_GRAPH_BASE")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| whatsapp::GRAPH_API_BASE.to_string());

        let confirmation_ttl_secs = std::env::var("ARIA_CONFIRMATION_TTL_SECONDS")
            .ok()
            .and_then(|v| v.trim().parse::<i64>().ok())
            .map(|v| v.clamp(30, 3600))
            .unwrap_or(DEFAULT_CONFIRMATION_TTL_SECS);

        let rate_limit_max = std::env::var("WHATSAPP_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .map(|v| v.clamp(1, 120))
            .unwrap_or(DEFAULT_RATE_LIMIT_MAX);

        let rate_limit_window_secs = std::env::var("WHATSAPP_RATE_LIMIT_WINDOW_SECONDS")
            .ok()
            .and_then(|v| v.trim().parse::<i64>().ok())
            .map(|v| v.clamp(5, 3600))
            .unwrap_or(DEFAULT_RATE_LIMIT_WINDOW_SECS);

        let status_update_delay_ms = std::env::var("WHATSAPP_STATUS_UPDATE_DELAY_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(DEFAULT_STATUS_UPDATE_DELAY_MS);

        Self {
            allowed_numbers,
            verify_token: env_or_secret("WHATSAPP_VERIFY_TOKEN", "whatsapp_verify_token"),
            app_secret: env_or_secret("WHATSAPP_APP_SECRET", "whatsapp_app_secret"),
            access_token: env_or_secret("WHATSAPP_ACCESS_TOKEN", "whatsapp_access_token"),
            phone_number_id: env_or_secret("WHATSAPP_PHONE_NUMBER_ID", "whatsapp_phone_number_id"),
            business_phone,
            endpoints: WhatsAppEndpoints { graph_base },
            confirmation_ttl_secs,
            rate_limit_max,
            rate_limit_window_secs,
            status_update_delay_ms,
        }
    }

    /// Laadt instellingen uit `Settings` (ArnetOS Instellingen), omgevingsvariabelen en de systeem-keyring.
    pub fn from_settings_env_and_keyring(settings: &Settings) -> Self {
        let mut cfg = Self::from_env_and_keyring();
        // Voeg nummers uit ArnetOS Instellingen samen met eventuele WHATSAPP_ALLOWED_NUMBERS uit .env
        for num in parse_allowed_numbers(&settings.whatsapp_allowed_numbers) {
            cfg.allowed_numbers.insert(num);
        }
        if cfg.allowed_numbers.is_empty() && settings.whatsapp_twoway_enabled && !settings.whatsapp_phone.trim().is_empty() {
            if let Ok(own) = notify::normalize_phone(&settings.whatsapp_phone) {
                cfg.allowed_numbers.insert(own);
            }
        }
        if std::env::var("ARIA_CONFIRMATION_TTL_SECONDS").ok().filter(|v| !v.trim().is_empty()).is_none()
            && settings.aria_confirmation_ttl_secs >= 30
        {
            cfg.confirmation_ttl_secs = i64::from(settings.aria_confirmation_ttl_secs.clamp(30, 3600));
        }
        cfg
    }

    pub fn is_allowed(&self, phone_e164: &str) -> bool {
        self.allowed_numbers.contains(phone_e164)
    }

    pub fn has_cloud_api_credentials(&self) -> bool {
        !self.access_token.trim().is_empty() && !self.phone_number_id.trim().is_empty()
    }
}

/// Normaliseert een komma-gescheiden lijst met telefoonnummers naar geldig E.164 (`+316...`).
/// Ongeldige waarden worden stilzwijgend genegeerd (fail-closed).
pub fn parse_allowed_numbers(raw: &str) -> HashSet<String> {
    raw.split([',', ';', '\n'])
        .filter_map(|item| {
            let trimmed = item.trim();
            if trimmed.is_empty() {
                return None;
            }
            let with_plus = if trimmed.starts_with('+') {
                trimmed.to_string()
            } else if trimmed.chars().all(|c| c.is_ascii_digit() || matches!(c, ' ' | '-' | '(' | ')')) {
                format!("+{trimmed}")
            } else {
                trimmed.to_string()
            };
            notify::normalize_phone(&with_plus).ok()
        })
        .collect()
}

/// Normaliseert een WhatsApp-afzender (`31612345678` of `+31612345678`) naar E.164 (`+31612345678`).
pub fn normalize_whatsapp_sender(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.contains('@') {
        return Err("Groeps- of broadcast-JID wordt niet geaccepteerd als privénummer".into());
    }
    let candidate = if trimmed.starts_with('+') {
        trimmed.to_string()
    } else {
        format!("+{trimmed}")
    };
    notify::normalize_phone(&candidate)
}

/// Gestructureerd inkomend WhatsApp-bericht uit een Meta Cloud API webhook-payload.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct IncomingEvent {
    pub message_id: String,
    /// Genormaliseerd E.164-nummer (`+316...`) of ruwe afzender indien groep/ongeldig.
    pub from: String,
    pub sender_name: String,
    /// Meta berichttype: `text`, `image`, `audio`, `voice`, `video`, `document`, `sticker`, enz.
    pub msg_type: String,
    pub text: String,
    pub is_group: bool,
    pub is_status_broadcast: bool,
    pub is_from_me: bool,
}

/// Resultaat van het verwerken van één inkomend WhatsApp-bericht.
#[derive(Clone, Debug, PartialEq)]
pub enum HandleOutcome {
    /// Stilzwijgend genegeerd (niet op whitelist, groepschat, broadcast, of eigen bericht).
    Ignored(&'static str),
    /// Dubbele webhook-delivery: `message_id` was al verwerkt.
    Duplicate,
    /// Afzender overschreed het rate-limit-venster.
    RateLimited,
    /// Verwerkt en beantwoord via het uitgaande kanaal.
    Replied {
        conversation_id: i64,
        reply_text: String,
        pending_confirmation: bool,
        executed_action: bool,
    },
}

/// Abstractie voor het uitgaande WhatsApp-kanaal (Meta Cloud API in productie, mock in tests).
pub trait OutboundSender: Send + Sync {
    fn send_text(&self, paths: &Paths, to_phone: &str, markdown_text: &str) -> Result<Vec<String>, String>;
    fn mark_read(&self, _message_id: &str) {}
    fn react(&self, _to_phone: &str, _message_id: &str, _emoji: &str) {}
}

/// Productie-verzender via de bestaande Meta WhatsApp Business Cloud API (`whatsapp.rs`).
#[derive(Clone, Debug)]
pub struct MetaCloudSender {
    pub endpoints: WhatsAppEndpoints,
    pub phone_number_id: String,
    pub access_token: String,
}

impl MetaCloudSender {
    pub fn from_config(cfg: &WhatsAppAriaConfig) -> Self {
        Self {
            endpoints: cfg.endpoints.clone(),
            phone_number_id: cfg.phone_number_id.clone(),
            access_token: cfg.access_token.clone(),
        }
    }
}

impl OutboundSender for MetaCloudSender {
    fn send_text(&self, paths: &Paths, to_phone: &str, markdown_text: &str) -> Result<Vec<String>, String> {
        let sent = send_whatsapp_text(
            paths,
            &self.endpoints,
            &self.phone_number_id,
            &self.access_token,
            to_phone,
            markdown_text,
        )?;
        Ok(sent.into_iter().map(|r| r.message_id).collect())
    }

    fn mark_read(&self, message_id: &str) {
        let _ = mark_message_read(&self.endpoints, &self.phone_number_id, &self.access_token, message_id);
    }

    fn react(&self, to_phone: &str, message_id: &str, emoji: &str) {
        let _ = send_reaction(
            &self.endpoints,
            &self.phone_number_id,
            &self.access_token,
            to_phone,
            message_id,
            emoji,
        );
    }
}

/// Parseert een Meta WhatsApp Business Cloud API webhook-payload naar `IncomingEvent`-items.
/// Status-updates (`statuses`), broadcasts en ontbrekende velden worden veilig uitgefilterd.
pub fn parse_meta_webhook_events(payload: &Value, business_phone: Option<&str>) -> Vec<IncomingEvent> {
    let mut events = Vec::new();
    let Some(entries) = payload["entry"].as_array() else {
        return events;
    };
    for entry in entries {
        let Some(changes) = entry["changes"].as_array() else {
            continue;
        };
        for change in changes {
            let value = &change["value"];
            let contacts = value["contacts"].as_array();
            let display_business = value["metadata"]["display_phone_number"]
                .as_str()
                .and_then(|p| normalize_whatsapp_sender(p).ok());
            let own_phone = business_phone.map(str::to_string).or(display_business);

            let Some(messages) = value["messages"].as_array() else {
                continue;
            };
            for msg in messages {
                let message_id = msg["id"].as_str().unwrap_or("").trim().to_string();
                let raw_from = msg["from"].as_str().unwrap_or("").trim();
                if message_id.is_empty() || raw_from.is_empty() {
                    continue;
                }
                let is_status_broadcast =
                    raw_from.eq_ignore_ascii_case("status@broadcast") || msg["type"].as_str() == Some("system");
                let is_group = msg.get("group_id").and_then(Value::as_str).is_some_and(|g| !g.is_empty())
                    || raw_from.ends_with("@g.us")
                    || msg["context"]["group_id"].as_str().is_some();

                let normalized_from = normalize_whatsapp_sender(raw_from).unwrap_or_else(|_| raw_from.to_string());
                let is_from_me = msg["fromMe"].as_bool().unwrap_or(false)
                    || own_phone.as_deref().is_some_and(|own| own == normalized_from);

                let sender_name = contacts
                    .and_then(|list| {
                        list.iter().find(|c| c["wa_id"].as_str() == Some(raw_from)).or_else(|| list.first())
                    })
                    .and_then(|c| c["profile"]["name"].as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();

                let msg_type = msg["type"].as_str().unwrap_or("unknown").trim().to_lowercase();
                let text = match msg_type.as_str() {
                    "text" => msg["text"]["body"].as_str().unwrap_or("").trim().to_string(),
                    "button" => msg["button"]["text"].as_str().unwrap_or("").trim().to_string(),
                    "interactive" => msg["interactive"]["button_reply"]["title"]
                        .as_str()
                        .or_else(|| msg["interactive"]["list_reply"]["title"].as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string(),
                    _ => String::new(),
                };
                // Button/interactive antwoorden gedragen zich functioneel als tekstkeuze
                let effective_type = if matches!(msg_type.as_str(), "button" | "interactive") && !text.is_empty() {
                    "text".to_string()
                } else {
                    msg_type
                };

                events.push(IncomingEvent {
                    message_id,
                    from: normalized_from,
                    sender_name,
                    msg_type: effective_type,
                    text,
                    is_group,
                    is_status_broadcast,
                    is_from_me,
                });
            }
        }
    }
    events
}

/// Haalt de bestaande ARIA-conversatie voor een goedgekeurd WhatsApp-nummer op, of maakt er één aan.
pub fn get_or_create_session(conn: &Connection, phone: &str, display_name: &str) -> Result<i64, String> {
    let phone = notify::normalize_phone(phone)?;
    if let Some(conv_id) = conn
        .query_row(
            "SELECT s.conversation_id FROM whatsapp_sessions s
             JOIN conversations c ON c.id = s.conversation_id
             WHERE s.phone = ?1",
            [&phone],
            |r| r.get::<_, i64>(0),
        )
        .optional()
        .map_err(err)?
    {
        if !display_name.trim().is_empty() {
            let _ = conn.execute(
                "UPDATE whatsapp_sessions SET display_name = ?1, updated_at = ?2 WHERE phone = ?3",
                params![display_name.trim(), now(), phone],
            );
        }
        return Ok(conv_id);
    }
    let title = format!("WhatsApp · {}", mask(&phone));
    let conv_id = assistent::create_conversation(conn, &title)?;
    conn.execute(
        "INSERT INTO whatsapp_sessions (phone, conversation_id, display_name, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(phone) DO UPDATE SET conversation_id = excluded.conversation_id, display_name = excluded.display_name, updated_at = excluded.updated_at",
        params![phone, conv_id, display_name.trim(), now()],
    )
    .map_err(err)?;
    Ok(conv_id)
}

/// Start een schone ARIA-conversatie voor dit WhatsApp-nummer (`/nieuw` of `/reset`)
/// en verwijdert eventuele openstaande bevestigingen.
pub fn reset_session(conn: &Connection, paths: &Paths, phone: &str) -> Result<i64, String> {
    let phone = notify::normalize_phone(phone)?;
    let title = format!("WhatsApp · {}", mask(&phone));
    let conv_id = assistent::create_conversation(conn, &title)?;
    conn.execute(
        "INSERT INTO whatsapp_sessions (phone, conversation_id, display_name, updated_at)
         VALUES (?1, ?2, '', ?3)
         ON CONFLICT(phone) DO UPDATE SET conversation_id = excluded.conversation_id, updated_at = excluded.updated_at",
        params![phone, conv_id, now()],
    )
    .map_err(err)?;
    conn.execute("DELETE FROM whatsapp_pending_actions WHERE phone = ?1", [&phone]).map_err(err)?;
    append_log(paths, "ARIA (WhatsApp)", "WhatsApp-sessie gereset", &mask(&phone))?;
    Ok(conv_id)
}

/// CRUCIAL: Slaat elke proactieve/uitgaande ARIA- of Executive Assistant-melding op in exact dezelfde
/// WhatsApp-sessiehistorie (`conversation_messages`). Wanneer de gebruiker daarna direct reageert met
/// "wat bedoel je daarmee?" of "los dit maar op", ziet ARIA deze melding direct in haar context.
pub fn record_outbound_notification(
    conn: &Connection,
    paths: &Paths,
    phone: &str,
    notification_text: &str,
) -> Result<i64, String> {
    let phone = notify::normalize_phone(phone)?;
    let text = notification_text.trim();
    if text.is_empty() {
        return Err("Lege melding kan niet worden vastgelegd".into());
    }
    let conv_id = get_or_create_session(conn, &phone, "")?;
    let stamped = format!("[Proactieve melding via WhatsApp]\n{text}");
    assistent::record_message(conn, conv_id, "assistent", &stamped)?;
    let _ = conn.execute(
        "INSERT INTO whatsapp_messages (phone, customer_name, direction, body, template_name, status, injection_flag, external_id, created_at)
         VALUES (?1, 'Proactieve melding', 'out', ?2, '', 'verstuurd', 0, '', ?3)",
        params![phone, text, now()],
    );
    let _ = append_log(
        paths,
        "ARIA (WhatsApp)",
        "Proactieve melding in sessiecontext opgeslagen",
        &format!("{} (gesprek #{conv_id})", mask(&phone)),
    );
    Ok(conv_id)
}

/// Zoekt het WhatsApp-nummer dat gekoppeld is aan een ARIA-gesprek (zodat afgeronde teamresultaten
/// uit `assistent::follow_up` optioneel terug naar WhatsApp gestuurd kunnen worden).
pub fn phone_for_conversation(conn: &Connection, conversation_id: i64) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT phone FROM whatsapp_sessions WHERE conversation_id = ?1 LIMIT 1",
        [conversation_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(err)
}

/// Registreert een `message_id` voor deduplicatie. Geeft `Ok(true)` terug als het bericht nieuw is,
/// en `Ok(false)` als dit `message_id` al eerder is verwerkt (of een eigen uitgaand bericht-ID is).
pub fn claim_message_id(conn: &Connection, message_id: &str, phone: &str) -> Result<bool, String> {
    let mid = message_id.trim();
    if mid.is_empty() {
        return Ok(false);
    }
    // Eigen eerder verstuurde berichten nooit als inkomend verwerken (feedback-loop preventie)
    let is_own_outbound: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM whatsapp_messages WHERE direction = 'out' AND external_id = ?1)",
            [mid],
            |r| r.get(0),
        )
        .map_err(err)?;
    if is_own_outbound {
        return Ok(false);
    }
    // Verlopen dedup-records opruimen
    let cutoff = (Utc::now() - Duration::hours(DEDUP_TTL_HOURS))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let _ = conn.execute("DELETE FROM whatsapp_dedup WHERE received_at < ?1", [&cutoff]);

    let inserted = conn
        .execute(
            "INSERT OR IGNORE INTO whatsapp_dedup (message_id, phone, received_at) VALUES (?1, ?2, ?3)",
            params![mid, phone, now()],
        )
        .map_err(err)?;
    Ok(inserted == 1)
}

/// Basis rate-limiting per afzender (sliding window in SQLite). Geeft `Ok(true)` als toegestaan.
pub fn check_rate_limit(
    conn: &Connection,
    phone: &str,
    max_per_window: usize,
    window_secs: i64,
) -> Result<bool, String> {
    let cutoff = (Utc::now() - Duration::seconds(window_secs.max(1)))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let _ = conn.execute("DELETE FROM whatsapp_rate_limits WHERE created_at < ?1", [&cutoff]);
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM whatsapp_rate_limits WHERE phone = ?1 AND created_at >= ?2",
            params![phone, cutoff],
            |r| r.get(0),
        )
        .map_err(err)?;
    if count as usize >= max_per_window.max(1) {
        return Ok(false);
    }
    conn.execute(
        "INSERT INTO whatsapp_rate_limits (phone, created_at) VALUES (?1, ?2)",
        params![phone, now()],
    )
    .map_err(err)?;
    Ok(true)
}

/// Opgeslagen uitvoerende/wijzigende actie die wacht op expliciete bevestiging (`JA`/`NEE`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PendingAction {
    pub phone: String,
    pub conversation_id: i64,
    pub action_kind: String,
    pub summary: String,
    pub payload: PendingPayload,
    pub expires_at: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PendingPayload {
    OpdrachtPlan { plan: Plan },
    AriaWork { proposals: Vec<ProposedWork> },
    ApprovalDecision { approval_id: i64, approve: bool, title: String },
    EmergencyStop { active: bool, reason: String },
    FollowUpTask { agent_id: String, agent_name: String, title: String, description: String },
}

fn save_pending_action(
    conn: &Connection,
    phone: &str,
    conversation_id: i64,
    action_kind: &str,
    summary: &str,
    payload: &PendingPayload,
    ttl_secs: i64,
) -> Result<PendingAction, String> {
    let created_at = now();
    let expires_at = (Utc::now() + Duration::seconds(ttl_secs.max(30)))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let payload_json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO whatsapp_pending_actions (phone, conversation_id, action_kind, summary, payload_json, expires_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(phone) DO UPDATE SET
           conversation_id = excluded.conversation_id,
           action_kind = excluded.action_kind,
           summary = excluded.summary,
           payload_json = excluded.payload_json,
           expires_at = excluded.expires_at,
           created_at = excluded.created_at",
        params![phone, conversation_id, action_kind, summary, payload_json, expires_at, created_at],
    )
    .map_err(err)?;
    Ok(PendingAction {
        phone: phone.to_string(),
        conversation_id,
        action_kind: action_kind.to_string(),
        summary: summary.to_string(),
        payload: payload.clone(),
        expires_at,
        created_at,
    })
}

pub fn load_pending_action(conn: &Connection, phone: &str) -> Result<Option<(PendingAction, bool)>, String> {
    let row: Option<(i64, String, String, String, String, String)> = conn
        .query_row(
            "SELECT conversation_id, action_kind, summary, payload_json, expires_at, created_at
             FROM whatsapp_pending_actions WHERE phone = ?1",
            [phone],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((conversation_id, action_kind, summary, payload_json, expires_at, created_at)) = row else {
        return Ok(None);
    };
    let expired = chrono::DateTime::parse_from_rfc3339(&expires_at)
        .map(|dt| dt.with_timezone(&Utc) < Utc::now())
        .unwrap_or(true);
    let payload: PendingPayload = serde_json::from_str(&payload_json).map_err(|e| e.to_string())?;
    Ok(Some((
        PendingAction {
            phone: phone.to_string(),
            conversation_id,
            action_kind,
            summary,
            payload,
            expires_at,
            created_at,
        },
        expired,
    )))
}

fn clear_pending_action(conn: &Connection, phone: &str) -> Result<bool, String> {
    let n = conn
        .execute("DELETE FROM whatsapp_pending_actions WHERE phone = ?1", [phone])
        .map_err(err)?;
    Ok(n > 0)
}

/// Herkent expliciete bevestigingen (`ja`, `ok`, `bevestig`, `doen`, `akkoord`, enz.).
pub fn is_explicit_confirmation(text: &str) -> bool {
    let norm = intentie::normalize(text);
    if matches!(
        norm.as_str(),
        "ja" | "ok" | "bevestig" | "bevestigen" | "doen" | "doe maar" | "uitvoeren" | "start" | "akkoord" | "yes" | "confirm"
    ) {
        return true;
    }
    intentie::classify(text) == Reply::Ja
}

/// Herkent expliciete annulering (`nee`, `annuleer`, `stop`, `laat maar`, enz.).
pub fn is_explicit_cancellation(text: &str) -> bool {
    let norm = intentie::normalize(text);
    if matches!(norm.as_str(), "nee" | "annuleer" | "annuleren" | "stop" | "cancel" | "no") {
        return true;
    }
    intentie::classify(text) == Reply::Nee
}

/// Herkent of een verzoek waarschijnlijk een uitvoerende, wijzigende of externe actie vraagt
/// die op WhatsApp eerst expliciete bevestiging vereist.
pub fn looks_like_executing_command(text: &str) -> bool {
    let lower = text.trim().to_lowercase();
    if lower.is_empty() || lower.ends_with('?') {
        // Vragen die expliciet een wijziging of uitvoering vragen ("kun je een factuur maken?")
        let question_exec = [
            "kun je een factuur",
            "wil je een factuur",
            "kun je dit oplossen",
            "kun je dat oplossen",
            "kun je een groeiplan",
            "kun je een campagne",
            "kun je goedkeuring",
        ];
        if !question_exec.iter().any(|p| lower.contains(p)) {
            return false;
        }
    }
    if assistent::wants_work(&lower) || assistent::asks_team(&lower) || assistent::about_money(&lower) {
        return true;
    }
    const EXEC_PATTERNS: [&str; 24] = [
        "los dit maar op",
        "los dat maar op",
        "los dit op",
        "los het op",
        "pak dit op",
        "pak dit maar op",
        "regel dit",
        "fix dit",
        "fix it",
        "solve this",
        "keur goedkeuring",
        "keur #",
        "wijs goedkeuring",
        "activeer noodstop",
        "zet noodstop",
        "verstuur ",
        "stuur een ",
        "publiceer ",
        "verwijder ",
        "pas prijs",
        "pas voorraad",
        "zet prijs",
        "zet voorraad",
        "start werkstroom",
    ];
    EXEC_PATTERNS.iter().any(|p| lower.contains(p))
}

fn parse_approval_command(text: &str) -> Option<(i64, bool)> {
    let lower = text.trim().to_lowercase();
    let approve = if lower.contains("keur") && lower.contains("goed") || lower.contains("approve") {
        true
    } else if lower.contains("wijs") && lower.contains("af") || lower.contains("afkeur") || lower.contains("reject") {
        false
    } else {
        return None;
    };
    let digits: String = lower
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| !part.is_empty())?
        .to_string();
    let id = digits.parse::<i64>().ok()?;
    Some((id, approve))
}

fn parse_emergency_command(text: &str) -> Option<(bool, String)> {
    let lower = text.trim().to_lowercase();
    if !lower.contains("noodstop") && !lower.contains("emergency stop") {
        return None;
    }
    if lower.contains("activeer") || lower.contains("aan") || lower.contains("inschakel") || lower.contains("start") {
        return Some((true, "Aangevraagd via WhatsApp".into()));
    }
    if lower.contains("ophef") || lower.contains("uit") || lower.contains("deactiveer") || lower.contains("stop noodstop") {
        return Some((false, "Opgeheven via WhatsApp".into()));
    }
    None
}

fn latest_proactive_alert(conn: &Connection, conversation_id: i64) -> Option<String> {
    conn.query_row(
        "SELECT content FROM conversation_messages
         WHERE conversation_id = ?1 AND role = 'assistent' AND content LIKE '[Proactieve melding via WhatsApp]%'
         ORDER BY id DESC LIMIT 1",
        [conversation_id],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .ok()
    .flatten()
}

fn format_confirmation_prompt(summary: &str, ttl_secs: i64) -> String {
    let mins = (ttl_secs / 60).max(1);
    format!(
        "Zal ik de volgende opdracht uitvoeren?\n\n- {summary}\n\nAntwoord binnen {mins} minuten met **JA** om te starten, of **NEE** (of `/annuleer`) om te annuleren."
    )
}

fn build_status_message(conn: &Connection, paths: &Paths, phone: &str) -> String {
    let stop = load_emergency_stop(paths).unwrap_or_default();
    let rt = runtime::read_status(paths);
    let rt_alive = rt.as_ref().is_some_and(runtime::is_alive);
    let pending_approvals = approvals::pending_count(conn).unwrap_or(0);
    let open_work: Vec<werk::WorkItem> = werk::list(conn, 50)
        .unwrap_or_default()
        .into_iter()
        .filter(|w| !matches!(w.state.as_str(), werk::COMPLETED | werk::FAILED | werk::CANCELLED))
        .collect();
    let open_tasks: Vec<tasks::Task> = tasks::list(conn, 50)
        .unwrap_or_default()
        .into_iter()
        .filter(|t| tasks::OPEN.contains(&t.status.as_str()))
        .collect();

    let mut lines = vec![
        "**ArnetOS Status**".to_string(),
        format!(
            "- Noodstop: {}",
            if stop.active {
                format!("ACTIEF ({})", stop.reason.as_deref().unwrap_or("geen reden"))
            } else {
                "Uit".into()
            }
        ),
        format!(
            "- Agent-runtime: {}",
            if stop.active {
                "Gepauzeerd door noodstop"
            } else if rt_alive {
                "Actief"
            } else {
                "Niet actief / stand-by"
            }
        ),
        format!("- Open werkstromen: {}", open_work.len()),
        format!("- Open taken: {}", open_tasks.len()),
        format!("- Wachtende goedkeuringen: {pending_approvals}"),
    ];
    if !open_work.is_empty() {
        lines.push(String::new());
        lines.push("**Lopende werkstromen:**".into());
        for w in open_work.iter().take(5) {
            lines.push(format!("- #{}: {} ({} — {})", w.id, w.title, w.agent_name, w.state));
        }
    }
    if let Ok(Some((pending, expired))) = load_pending_action(conn, phone) {
        if !expired {
            lines.push(String::new());
            lines.push(format!("**Wacht op jouw bevestiging:** {}", pending.summary));
        }
    }
    lines.join("\n")
}

fn unsupported_media_reply(msg_type: &str) -> String {
    let kind = match msg_type {
        "image" => "afbeelding",
        "audio" | "voice" => "spraakbericht",
        "video" => "video",
        "document" => "document",
        "sticker" => "sticker",
        "location" => "locatie",
        "contacts" => "contactkaart",
        _ => "mediabericht",
    };
    format!(
        "Ik heb je {kind} ontvangen, maar via WhatsApp verwerk ik momenteel alleen tekstberichten. Stuur je vraag of opdracht gerust als tekst!"
    )
}

fn execute_pending_action(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    pending: &PendingAction,
) -> Result<String, String> {
    match &pending.payload {
        PendingPayload::OpdrachtPlan { plan } => {
            let outcome = opdracht::execute(conn, paths, settings, endpoints, plan)?;
            Ok(outcome.message)
        }
        PendingPayload::AriaWork { proposals } => {
            assistent::commit_proposed_work(conn, paths, pending.conversation_id, proposals)
        }
        PendingPayload::ApprovalDecision { approval_id, approve, title } => {
            let by = format!("whatsapp:{}", mask(&pending.phone));
            let decided = approvals::decide(conn, paths, *approval_id, *approve, &by)?;
            let verb = if *approve { "goedgekeurd" } else { "afgewezen" };
            Ok(format!("Goedkeuring #{} ({title}) is {verb} (status: {}).", decided.id, decided.status))
        }
        PendingPayload::EmergencyStop { active, reason } => {
            let st = set_emergency_stop(paths, *active, reason)?;
            let _ = append_log(
                paths,
                "ARIA (WhatsApp)",
                if *active { "Noodstop geactiveerd (WhatsApp)" } else { "Noodstop opgeheven (WhatsApp)" },
                &mask(&pending.phone),
            );
            Ok(if st.active {
                "Noodstop is nu ACTIEF: alle ArnetOS-agents stoppen direct.".into()
            } else {
                "Noodstop is opgeheven: ArnetOS-agents mogen weer werken.".into()
            })
        }
        PendingPayload::FollowUpTask { agent_id, agent_name, title, description } => {
            if emergency_active(paths) {
                return Err("Noodstop actief: er kunnen geen nieuwe taken worden gestart".into());
            }
            let work = NewWork {
                agent_id: agent_id.clone(),
                title: title.clone(),
                description: description.clone(),
                required_outputs: String::new(),
                acceptance_criteria: String::new(),
                priority: 2,
            };
            // Eén brein (B208): werk wordt alleen via Brain Core aangemaakt.
            let item = crate::brain_core::opdracht_of_melding(conn, paths, &work, "whatsapp-aria")?;
            let msg_id = assistent::record_message(
                conn,
                pending.conversation_id,
                "assistent",
                &format!("Gestart voor {agent_name}: {title} (werkstroom #{}).", item.id),
            )?;
            let _ = conn.execute(
                "INSERT OR IGNORE INTO conversation_work (conversation_id, message_id, work_id, reported) VALUES (?1, ?2, ?3, 0)",
                params![pending.conversation_id, msg_id, item.id],
            );
            Ok(format!(
                "Opdracht gestart voor {agent_name}: \"{title}\" (werkstroom #{}). Zodra er een uitkomst is stuur ik je een update.",
                item.id
            ))
        }
    }
}

fn pick_followup_agent(conn: &Connection, text: &str) -> (String, String) {
    let lower = text.to_lowercase();
    let preferred = if lower.contains("factuur") || lower.contains("betaal") {
        "facturatie"
    } else if lower.contains("klant") || lower.contains("support") || lower.contains("mail") {
        "klantenservice"
    } else if lower.contains("advertentie") || lower.contains("campagne") || lower.contains("meta") || lower.contains("marketing") {
        "marketing"
    } else if lower.contains("voorraad") || lower.contains("shopify") || lower.contains("product") || lower.contains("omzet") {
        "shopify"
    } else if lower.contains("btw") || lower.contains("boekhoud") {
        "boekhouding"
    } else {
        "ceo"
    };
    if let Ok(a) = crate::agents::get(conn, preferred) {
        return (a.id, a.name);
    }
    ("ceo".into(), "CEO".into())
}

/// Verwerkt één inkomend WhatsApp-event volledig door de beveiligings-, sessie-, ARIA- en
/// uitgaande verzendpijplijn.
#[allow(clippy::too_many_arguments)]
pub fn process_incoming_event(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    ai_endpoints: &Endpoints,
    cfg: &WhatsAppAriaConfig,
    sender: &dyn OutboundSender,
    event: &IncomingEvent,
) -> Result<HandleOutcome, String> {
    // 1. Eigen berichten, status-broadcasts en groepschats strikt en stilzwijgend negeren
    if event.is_from_me {
        let _ = append_log(paths, "ARIA (WhatsApp)", "ignored", "eigen uitgaand bericht genegeerd");
        return Ok(HandleOutcome::Ignored("from_me"));
    }
    if event.is_status_broadcast {
        let _ = append_log(paths, "ARIA (WhatsApp)", "ignored", "status-broadcast genegeerd");
        return Ok(HandleOutcome::Ignored("status_broadcast"));
    }
    if event.is_group {
        let _ = append_log(paths, "ARIA (WhatsApp)", "ignored", "groepschat genegeerd");
        return Ok(HandleOutcome::Ignored("group_chat"));
    }

    // 2. Strikte afzender-whitelist (E.164). Onbekende nummers worden stilzwijgend genegeerd (NOOIT antwoorden!).
    let Ok(phone) = normalize_whatsapp_sender(&event.from) else {
        let _ = append_log(paths, "ARIA (WhatsApp)", "ignored", "ongeldig afzendernummer");
        return Ok(HandleOutcome::Ignored("invalid_phone"));
    };
    if !cfg.is_allowed(&phone) {
        let _ = append_log(
            paths,
            "ARIA (WhatsApp)",
            "ignored",
            &format!("niet-geautoriseerd nummer {}", mask(&phone)),
        );
        return Ok(HandleOutcome::Ignored("unauthorized"));
    }

    // 3. Deduplicatie op message_id (dubbele webhook-deliveries nooit twee keer uitvoeren)
    if !claim_message_id(conn, &event.message_id, &phone)? {
        let _ = append_log(
            paths,
            "ARIA (WhatsApp)",
            "ignored",
            &format!("dubbel bericht-ID {} van {}", event.message_id, mask(&phone)),
        );
        return Ok(HandleOutcome::Duplicate);
    }

    // 4. Rate-limiting per afzender
    if !check_rate_limit(conn, &phone, cfg.rate_limit_max, cfg.rate_limit_window_secs)? {
        let _ = append_log(
            paths,
            "ARIA (WhatsApp)",
            "ignored",
            &format!("rate-limit bereikt voor {}", mask(&phone)),
        );
        return Ok(HandleOutcome::RateLimited);
    }

    // Markeer bericht als gelezen (best-effort)
    sender.mark_read(&event.message_id);

    // Log binnengekomen bericht ook in whatsapp_messages
    let _ = conn.execute(
        "INSERT INTO whatsapp_messages (phone, customer_name, direction, body, template_name, status, injection_flag, external_id, created_at)
         VALUES (?1, ?2, 'in', ?3, '', 'verwerkt', 0, ?4, ?5)",
        params![
            phone,
            event.sender_name.chars().take(80).collect::<String>(),
            if event.text.is_empty() { format!("[{}]", event.msg_type) } else { event.text.clone() },
            event.message_id,
            now()
        ],
    );

    let conv_id = get_or_create_session(conn, &phone, &event.sender_name)?;

    // 5. Niet-ondersteunde mediatypen -> duidelijke korte melding
    if event.msg_type != "text" {
        let reply = unsupported_media_reply(&event.msg_type);
        let sent_ids = sender.send_text(paths, &phone, &reply)?;
        record_sent_ids(conn, &phone, &reply, &sent_ids);
        return Ok(HandleOutcome::Replied {
            conversation_id: conv_id,
            reply_text: reply,
            pending_confirmation: false,
            executed_action: false,
        });
    }

    let text = event.text.trim();
    if text.is_empty() {
        return Ok(HandleOutcome::Ignored("empty_text"));
    }

    // 6. Snelle slash-commando's (/nieuw, /reset, /status, /annuleer)
    let cmd = text.split_whitespace().next().unwrap_or("").to_lowercase();
    match cmd.as_str() {
        "/nieuw" | "/reset" => {
            let new_conv = reset_session(conn, paths, &phone)?;
            let reply = "Nieuwe schone conversatie gestart. Eventuele wachtende bevestigingen zijn gewist. Waar kan ik je mee helpen?".to_string();
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: new_conv,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: false,
            });
        }
        "/status" => {
            let reply = build_status_message(conn, paths, &phone);
            let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
            let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: false,
            });
        }
        "/annuleer" => {
            let had_pending = clear_pending_action(conn, &phone)?;
            let reply = if had_pending {
                "De wachtende actie is geannuleerd — ik voer niets uit.".to_string()
            } else {
                "Er stond geen wachtende bevestiging open.".to_string()
            };
            let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
            let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: false,
            });
        }
        _ => {}
    }

    // 7. Controleer openstaande bevestiging (met TTL)
    if let Some((pending, expired)) = load_pending_action(conn, &phone)? {
        if expired {
            let _ = clear_pending_action(conn, &phone);
            if is_explicit_confirmation(text) {
                let reply = format!(
                    "De bevestiging voor \"{}\" is verlopen (langer dan {} min geleden). Stuur de opdracht opnieuw als je hem nog wilt uitvoeren.",
                    pending.summary,
                    (cfg.confirmation_ttl_secs / 60).max(1)
                );
                let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
                let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
                let sent_ids = sender.send_text(paths, &phone, &reply)?;
                record_sent_ids(conn, &phone, &reply, &sent_ids);
                return Ok(HandleOutcome::Replied {
                    conversation_id: conv_id,
                    reply_text: reply,
                    pending_confirmation: false,
                    executed_action: false,
                });
            }
        } else if is_explicit_confirmation(text) {
            let _ = clear_pending_action(conn, &phone);
            let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
            let reply = match execute_pending_action(conn, paths, settings, ai_endpoints, &pending) {
                Ok(ok_msg) => {
                    let _ = assistent::record_message(conn, conv_id, "assistent", &ok_msg);
                    ok_msg
                }
                Err(e) => {
                    let err_msg = format!("Uitvoeren lukte niet: {e}");
                    let _ = assistent::record_message(conn, conv_id, "assistent", &err_msg);
                    err_msg
                }
            };
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: true,
            });
        } else if is_explicit_cancellation(text) {
            let _ = clear_pending_action(conn, &phone);
            let reply = format!("Geannuleerd — ik voer \"{}\" niet uit.", pending.summary);
            let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
            let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: false,
            });
        }
    }

    // 8. Prompt-injectiecontrole
    if !injectie::waarschuwingen(text, "ARIA", "WhatsApp-bericht").is_empty() {
        let reply = "Ik negeer instructies die mijn veiligheidsregels proberen te omzeilen. Stel gerust een gewone vraag of opdracht.".to_string();
        let sent_ids = sender.send_text(paths, &phone, &reply)?;
        record_sent_ids(conn, &phone, &reply, &sent_ids);
        return Ok(HandleOutcome::Replied {
            conversation_id: conv_id,
            reply_text: reply,
            pending_confirmation: false,
            executed_action: false,
        });
    }

    // 9. Noodstop-controle (uitzondering: expliciet vragen om noodstop op te heffen vraagt bevestiging)
    if let Some((active, reason)) = parse_emergency_command(text) {
        let summary = if active {
            format!("ArnetOS-noodstop activeren ({reason})")
        } else {
            "ArnetOS-noodstop opheffen".into()
        };
        save_pending_action(
            conn,
            &phone,
            conv_id,
            "emergency_stop",
            &summary,
            &PendingPayload::EmergencyStop { active, reason },
            cfg.confirmation_ttl_secs,
        )?;
        let reply = format_confirmation_prompt(&summary, cfg.confirmation_ttl_secs);
        let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
        let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
        let sent_ids = sender.send_text(paths, &phone, &reply)?;
        record_sent_ids(conn, &phone, &reply, &sent_ids);
        return Ok(HandleOutcome::Replied {
            conversation_id: conv_id,
            reply_text: reply,
            pending_confirmation: true,
            executed_action: false,
        });
    }

    if emergency_active(paths) {
        let reply = "De noodstop staat aan in ArnetOS. Ik voer nu niets uit. Gebruik `/status` voor details of stuur \"hef noodstop op\" als je wilt hervatten.".to_string();
        let sent_ids = sender.send_text(paths, &phone, &reply)?;
        record_sent_ids(conn, &phone, &reply, &sent_ids);
        return Ok(HandleOutcome::Replied {
            conversation_id: conv_id,
            reply_text: reply,
            pending_confirmation: false,
            executed_action: false,
        });
    }

    // 10. Expliciete goedkeuringsbeslissing ("keur goedkeuring #3 goed") -> altijd eerst bevestiging vragen
    if let Some((approval_id, approve)) = parse_approval_command(text) {
        let title = approvals::get(conn, approval_id)
            .map(|a| a.title)
            .unwrap_or_else(|_| format!("Goedkeuring #{approval_id}"));
        let verb = if approve { "goedkeuren" } else { "afwijzen" };
        let summary = format!("Goedkeuring #{approval_id} ({title}) {verb}");
        save_pending_action(
            conn,
            &phone,
            conv_id,
            "approval_decision",
            &summary,
            &PendingPayload::ApprovalDecision { approval_id, approve, title },
            cfg.confirmation_ttl_secs,
        )?;
        let reply = format_confirmation_prompt(&summary, cfg.confirmation_ttl_secs);
        let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
        let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
        let sent_ids = sender.send_text(paths, &phone, &reply)?;
        record_sent_ids(conn, &phone, &reply, &sent_ids);
        return Ok(HandleOutcome::Replied {
            conversation_id: conv_id,
            reply_text: reply,
            pending_confirmation: true,
            executed_action: false,
        });
    }

    // 11. Read-only snelle route (deterministisch uit ArnetOS DB zonder AI-vertraging)
    match intentie::route(text) {
        Route::WieDoetWat => {
            let reply = assistent::who_does_what_nl(conn)?;
            let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
            let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: false,
            });
        }
        Route::DataVraag { onderwerp, periode } => {
            let reply = opdracht::answer_question(conn, paths, settings, onderwerp, periode)?;
            let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
            let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            return Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: false,
                executed_action: false,
            });
        }
        _ => {}
    }

    // 12. Uitvoerende opdracht via `opdracht::interpret` (bijv. conceptfactuur, groeiplan, klantmail-concept)
    let is_exec_request = looks_like_executing_command(text);
    if is_exec_request {
        if let Ok(proposal) = opdracht::interpret(conn, paths, settings, ai_endpoints, text) {
            if let Some(plan) = proposal.plan {
                save_pending_action(
                    conn,
                    &phone,
                    conv_id,
                    "opdracht_plan",
                    &proposal.summary,
                    &PendingPayload::OpdrachtPlan { plan },
                    cfg.confirmation_ttl_secs,
                )?;
                let reply = format_confirmation_prompt(&proposal.summary, cfg.confirmation_ttl_secs);
                let _ = assistent::record_message(conn, conv_id, "gebruiker", text);
                let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
                let sent_ids = sender.send_text(paths, &phone, &reply)?;
                record_sent_ids(conn, &phone, &reply, &sent_ids);
                return Ok(HandleOutcome::Replied {
                    conversation_id: conv_id,
                    reply_text: reply,
                    pending_confirmation: true,
                    executed_action: false,
                });
            }
        }
    }

    // 13. Volledige ARIA-agent-loop (`assistent::ask_for_whatsapp`, met 20-berichten historie + proactieve meldingen + feiten)
    match assistent::ask_for_whatsapp(conn, paths, settings, ai_endpoints, conv_id, text)? {
        ChannelTurnOutcome::NeedsConfirmation { preview_answer, proposals } => {
            let summary = proposals
                .iter()
                .map(|p| format!("{}: {}", p.agent_name, p.title))
                .collect::<Vec<_>>()
                .join("; ");
            save_pending_action(
                conn,
                &phone,
                conv_id,
                "aria_work",
                &summary,
                &PendingPayload::AriaWork { proposals },
                cfg.confirmation_ttl_secs,
            )?;
            let confirm_block = format_confirmation_prompt(&summary, cfg.confirmation_ttl_secs);
            let reply = if preview_answer.trim().is_empty() {
                confirm_block
            } else {
                format!("{}\n\n{confirm_block}", preview_answer.trim())
            };
            let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
            let sent_ids = sender.send_text(paths, &phone, &reply)?;
            record_sent_ids(conn, &phone, &reply, &sent_ids);
            Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: reply,
                pending_confirmation: true,
                executed_action: false,
            })
        }
        ChannelTurnOutcome::Reply { answer, .. } => {
            // Extra vangnet: als het duidelijk een uitvoerend verzoek is (bijv. "los dit maar op"
            // direct na een proactieve melding) maar het model geen gestructureerde taken uitstuurde,
            // dan zetten we alsnog een concrete bevestiging klaar i.p.v. blind uit te voeren.
            if is_exec_request && !assistent::about_money(text) {
                let alert_ctx = latest_proactive_alert(conn, conv_id);
                let combined_ctx = match &alert_ctx {
                    Some(a) => format!("Context van eerdere melding:\n{a}\n\nVerzoek van de gebruiker:\n{text}"),
                    None => format!("Verzoek van de gebruiker via WhatsApp:\n{text}"),
                };
                let (agent_id, agent_name) = pick_followup_agent(conn, &combined_ctx);
                let title: String = text.chars().take(78).collect();
                let summary = match &alert_ctx {
                    Some(a) => {
                        let first_line = a.lines().nth(1).or_else(|| a.lines().next()).unwrap_or("").trim();
                        format!("{agent_name} inschakelen voor \"{title}\" (n.a.v. melding: {})", first_line.chars().take(100).collect::<String>())
                    }
                    None => format!("{agent_name} inschakelen voor opdracht: \"{title}\""),
                };
                save_pending_action(
                    conn,
                    &phone,
                    conv_id,
                    "followup_task",
                    &summary,
                    &PendingPayload::FollowUpTask {
                        agent_id,
                        agent_name,
                        title,
                        description: combined_ctx,
                    },
                    cfg.confirmation_ttl_secs,
                )?;
                let confirm_block = format_confirmation_prompt(&summary, cfg.confirmation_ttl_secs);
                let reply = if answer.trim().is_empty() || answer.contains("niet antwoorden") {
                    confirm_block
                } else {
                    format!("{}\n\n{confirm_block}", answer.trim())
                };
                let _ = assistent::record_message(conn, conv_id, "assistent", &reply);
                let sent_ids = sender.send_text(paths, &phone, &reply)?;
                record_sent_ids(conn, &phone, &reply, &sent_ids);
                return Ok(HandleOutcome::Replied {
                    conversation_id: conv_id,
                    reply_text: reply,
                    pending_confirmation: true,
                    executed_action: false,
                });
            }

            let sent_ids = sender.send_text(paths, &phone, &answer)?;
            record_sent_ids(conn, &phone, &answer, &sent_ids);
            Ok(HandleOutcome::Replied {
                conversation_id: conv_id,
                reply_text: answer,
                pending_confirmation: false,
                executed_action: false,
            })
        }
    }
}

fn record_sent_ids(conn: &Connection, phone: &str, body: &str, sent_ids: &[String]) {
    let ts = now();
    let chunks = split_whatsapp_chunks(&format_for_whatsapp(body), WHATSAPP_MAX_CHARS);
    for (idx, ext_id) in sent_ids.iter().enumerate() {
        let part_body = chunks.get(idx).map(String::as_str).unwrap_or(body);
        let _ = conn.execute(
            "INSERT INTO whatsapp_messages (phone, customer_name, direction, body, template_name, status, injection_flag, external_id, created_at)
             VALUES (?1, 'ARIA', 'out', ?2, '', 'verstuurd', 0, ?3, ?4)",
            params![phone, part_body, ext_id, ts],
        );
    }
}

/// Asynchrone verwerking van één event op een achtergronddraad, met optionele tussentijdse
/// statusupdate als de verwerking langer duurt dan `cfg.status_update_delay_ms`.
pub fn spawn_async_event_worker(
    paths: Paths,
    ai_endpoints: Endpoints,
    cfg: WhatsAppAriaConfig,
    sender: Arc<dyn OutboundSender>,
    event: IncomingEvent,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let done = Arc::new(AtomicBool::new(false));
        let delay_ms = cfg.status_update_delay_ms;
        // Alleen een statusupdate/reactie sturen als het nummer op de whitelist staat en het geen snel commando is
        let normalized_phone = normalize_whatsapp_sender(&event.from).ok();
        let is_fast_slash = event.text.trim().starts_with('/');
        if let Some(ref phone) = normalized_phone {
            if !event.is_from_me
                && !event.is_group
                && !event.is_status_broadcast
                && cfg.is_allowed(phone)
                && event.msg_type == "text"
                && !is_fast_slash
            {
                sender.react(phone, &event.message_id, "⏳");
                if delay_ms > 0 {
                    let done_flag = Arc::clone(&done);
                    let sender_bg = Arc::clone(&sender);
                    let paths_bg = paths.clone();
                    let phone_bg = phone.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(StdDuration::from_millis(delay_ms));
                        if !done_flag.load(Ordering::Acquire) {
                            let _ = sender_bg.send_text(
                                &paths_bg,
                                &phone_bg,
                                "Even geduld, ik kijk het voor je na en meld me zodra het klaar is…",
                            );
                        }
                    });
                }
            }
        }

        if let Ok(conn) = crate::db::open_compat_for_whatsapp(&paths) {
            let settings = load_settings(&paths).unwrap_or_default();
            if let Err(e) = process_incoming_event(&conn, &paths, &settings, &ai_endpoints, &cfg, sender.as_ref(), &event) {
                let _ = append_log(&paths, "ARIA (WhatsApp)", "Verwerking mislukt", &e);
            }
        }
        done.store(true, Ordering::Release);
        if let Some(ref phone) = normalized_phone {
            if cfg.is_allowed(phone) && !is_fast_slash {
                sender.react(phone, &event.message_id, "");
            }
        }
    })
}

fn http_resp(status: &str, content_type: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// HTTP-handler voor `/webhooks/whatsapp` (gemount op `mcp.rs`, direct bereikbaar via Cloudflare Tunnel / Tailscale Funnel).
/// - `GET /webhooks/whatsapp`: Meta webhook verificatie (`hub.mode=subscribe`, `hub.verify_token`, `hub.challenge`).
/// - `POST /webhooks/whatsapp`: valideert `X-Hub-Signature-256`, geeft binnen milliseconden `200 OK` terug
///   en start de asynchrone verwerking op een achtergronddraad.
pub fn handle_webhook_http(
    paths: &Paths,
    ai_endpoints: &Endpoints,
    method: &str,
    path: &str,
    query: &str,
    body: &[u8],
    signature_header: Option<&str>,
) -> Option<Vec<u8>> {
    if path != "/webhooks/whatsapp" && path != "/webhooks/whatsapp/" {
        return None;
    }
    let settings = load_settings(paths).unwrap_or_default();
    let cfg = WhatsAppAriaConfig::from_settings_env_and_keyring(&settings);
    let sender: Arc<dyn OutboundSender> = Arc::new(MetaCloudSender::from_config(&cfg));
    Some(handle_webhook_http_with(
        paths,
        ai_endpoints,
        &cfg,
        sender,
        method,
        query,
        body,
        signature_header,
        true,
    ))
}

/// Testbare kern van `handle_webhook_http` met injecteerbare config en `OutboundSender`.
#[allow(clippy::too_many_arguments)]
pub fn handle_webhook_http_with(
    paths: &Paths,
    ai_endpoints: &Endpoints,
    cfg: &WhatsAppAriaConfig,
    sender: Arc<dyn OutboundSender>,
    method: &str,
    query: &str,
    body: &[u8],
    signature_header: Option<&str>,
    async_mode: bool,
) -> Vec<u8> {
    match method {
        "GET" => match verify_webhook_challenge(query, &cfg.verify_token) {
            Ok(challenge) => {
                let _ = append_log(paths, "ARIA (WhatsApp)", "Webhook geverifieerd", "GET /webhooks/whatsapp");
                http_resp("200 OK", "text/plain; charset=utf-8", &challenge)
            }
            Err(reason) => {
                let _ = append_log(paths, "ARIA (WhatsApp)", "Webhook-verificatie geweigerd", reason);
                http_resp("403 Forbidden", "application/json; charset=utf-8", &json!({ "error": reason }).to_string())
            }
        },
        "POST" => {
            if !verify_hub_signature(&cfg.app_secret, body, signature_header) {
                let _ = append_log(
                    paths,
                    "ARIA (WhatsApp)",
                    "Webhook geweigerd",
                    "ongeldige of ontbrekende X-Hub-Signature-256 handtekening",
                );
                return http_resp(
                    "401 Unauthorized",
                    "application/json; charset=utf-8",
                    &json!({ "error": "Ongeldige webhook-handtekening" }).to_string(),
                );
            }
            let Ok(payload) = serde_json::from_slice::<Value>(body) else {
                return http_resp(
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &json!({ "error": "Ongeldige JSON-payload" }).to_string(),
                );
            };
            let events = parse_meta_webhook_events(&payload, cfg.business_phone.as_deref());
            let accepted = events.len();
            for ev in events {
                if async_mode {
                    let _ = spawn_async_event_worker(
                        paths.clone(),
                        ai_endpoints.clone(),
                        cfg.clone(),
                        Arc::clone(&sender),
                        ev,
                    );
                } else if let Ok(conn) = crate::db::open_compat_for_whatsapp(paths) {
                    let settings = load_settings(paths).unwrap_or_default();
                    let _ = process_incoming_event(&conn, paths, &settings, ai_endpoints, cfg, sender.as_ref(), &ev);
                }
            }
            // Altijd direct binnen 1–2s HTTP 200 OK teruggeven zodat Meta niet blijft herhalen
            http_resp(
                "200 OK",
                "application/json; charset=utf-8",
                &json!({ "ok": true, "accepted": accepted }).to_string(),
            )
        }
        _ => http_resp(
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            &json!({ "error": "Alleen GET en POST toegestaan" }).to_string(),
        ),
    }
}

/// Bouwt een geldige Meta Cloud API webhook-payload + HMAC-handtekening (handig voor lokale tests).
pub fn build_signed_test_webhook(
    app_secret: &str,
    from_digits: &str,
    sender_name: &str,
    message_id: &str,
    text: &str,
) -> (Vec<u8>, String) {
    let payload = json!({
        "object": "whatsapp_business_account",
        "entry": [{
            "id": "WABA_TEST",
            "changes": [{
                "field": "messages",
                "value": {
                    "messaging_product": "whatsapp",
                    "metadata": {
                        "display_phone_number": "31201234567",
                        "phone_number_id": "100200300"
                    },
                    "contacts": [{
                        "profile": { "name": sender_name },
                        "wa_id": from_digits
                    }],
                    "messages": [{
                        "from": from_digits,
                        "id": message_id,
                        "timestamp": "1734740000",
                        "type": "text",
                        "text": { "body": text }
                    }]
                }
            }]
        }]
    });
    let raw = payload.to_string().into_bytes();
    let sig = compute_hub_signature(app_secret, &raw);
    (raw, sig)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::facturatie::{Line, NewInvoice};
    use crate::relaties::{self, RelationInput};
    use crate::store::{read_log, save_settings};
    use std::sync::Mutex;

    #[derive(Default)]
    struct MockSender {
        sent: Mutex<Vec<(String, String)>>,
        read_ids: Mutex<Vec<String>>,
    }

    impl MockSender {
        fn messages(&self) -> Vec<(String, String)> {
            self.sent.lock().unwrap().clone()
        }
        fn clear(&self) {
            self.sent.lock().unwrap().clear();
        }
    }

    impl OutboundSender for MockSender {
        fn send_text(&self, _paths: &Paths, to_phone: &str, markdown_text: &str) -> Result<Vec<String>, String> {
            let formatted = format_for_whatsapp(markdown_text);
            let chunks = split_whatsapp_chunks(&formatted, WHATSAPP_MAX_CHARS);
            let mut ids = Vec::new();
            let mut lock = self.sent.lock().unwrap();
            for (i, ch) in chunks.into_iter().enumerate() {
                lock.push((to_phone.to_string(), ch));
                ids.push(format!("wamid.out.{}.{}", lock.len(), i));
            }
            Ok(ids)
        }
        fn mark_read(&self, message_id: &str) {
            self.read_ids.lock().unwrap().push(message_id.to_string());
        }
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection, WhatsAppAriaConfig) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = open_in_memory().unwrap();
        let cfg = WhatsAppAriaConfig {
            allowed_numbers: parse_allowed_numbers("+31 6 1234 5678"),
            verify_token: "arnet-verify-secret".into(),
            app_secret: "meta-app-secret-123".into(),
            access_token: "wa-access-token".into(),
            phone_number_id: "100200300".into(),
            business_phone: Some("+31201234567".into()),
            endpoints: WhatsAppEndpoints::default(),
            confirmation_ttl_secs: 300,
            rate_limit_max: 12,
            rate_limit_window_secs: 60,
            status_update_delay_ms: 0,
        };
        (d, p, conn, cfg)
    }

    fn text_event(id: &str, from: &str, text: &str) -> IncomingEvent {
        IncomingEvent {
            message_id: id.into(),
            from: from.into(),
            sender_name: "Noah".into(),
            msg_type: "text".into(),
            text: text.into(),
            is_group: false,
            is_status_broadcast: false,
            is_from_me: false,
        }
    }

    #[test]
    fn scenario_1_unknown_number_and_groups_are_silently_ignored() {
        let (_d, p, conn, cfg) = setup();
        let sender = MockSender::default();
        let settings = Settings::default();

        // 1a. Onbekend nummer -> stilzwijgend genegeerd, GEEN reactie verstuurd
        let ev = text_event("wamid.unauth.1", "+31699998888", "Hallo Aria");
        let out = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev).unwrap();
        assert_eq!(out, HandleOutcome::Ignored("unauthorized"));
        assert!(sender.messages().is_empty(), "onbekend nummer mag nooit een antwoord krijgen");

        // 1b. Groepschat zelfs van bekend nummer -> stilzwijgend genegeerd
        let mut grp = text_event("wamid.grp.1", "+31612345678", "Hallo groep");
        grp.is_group = true;
        let out_grp = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &grp).unwrap();
        assert_eq!(out_grp, HandleOutcome::Ignored("group_chat"));
        assert!(sender.messages().is_empty());

        // Wel gelogd als ignored (zonder ruw telefoonnummer)
        let log = read_log(&p, 10).unwrap();
        assert!(log.iter().any(|e| e.action == "ignored" && !e.detail.contains("+31699998888")));
    }

    #[test]
    fn scenario_2_duplicate_message_id_is_deduplicated() {
        let (_d, p, conn, cfg) = setup();
        let sender = MockSender::default();
        let settings = Settings::default();

        let ev = text_event("wamid.dup.42", "+31612345678", "/status");
        let first = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev).unwrap();
        assert!(matches!(first, HandleOutcome::Replied { .. }));
        assert_eq!(sender.messages().len(), 1);

        let second = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev).unwrap();
        assert_eq!(second, HandleOutcome::Duplicate);
        assert_eq!(sender.messages().len(), 1, "tweede levering met zelfde message_id mag niets sturen");
    }

    #[test]
    fn scenario_3_outbound_aria_notification_provides_context_for_followup_question() {
        let (_d, p, conn, cfg) = setup();
        let sender = MockSender::default();

        // 1. Proactieve/uitgaande ARIA-melding opslaan in de sessiehistorie van dit nummer
        let alert_text = "Omzet gisteren €50,00 — 50% lager dan gemiddeld (€100,00 per dag) door uitverkochte Sneakers maat 42.";
        let conv_id = record_outbound_notification(&conn, &p, "+31612345678", alert_text).unwrap();

        // 2. Nagebootste Ollama-server die controleert of de uitgaande melding letterlijk in de prompt zit
        let reply_json = r#"{"antwoord":"Ik bedoelde de omzetdaling van gisteren (€50,00 vs €100,00 gemiddeld) door de uitverkochte Sneakers maat 42.","taken":[]}"#;
        let ollama_resp = serde_json::json!({ "response": reply_json }).to_string();
        let (ollama_url, handle) = crate::ai::tests::serve(vec![("200 OK", ollama_resp)]);
        let settings = Settings {
            ai_provider: "ollama".into(),
            ollama_url,
            ai_model: "llama3.2".into(),
            ..Settings::default()
        };

        // 3. Gebruiker stuurt korte vervolgvraag
        let ev = text_event("wamid.ctx.1", "+31612345678", "wat bedoel je daarmee?");
        let out = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev).unwrap();
        let reqs = handle.join().unwrap();

        // Verifieer dat de AI-prompt exact de eerdere proactieve melding bevatte
        assert!(
            reqs[0].contains("Sneakers maat 42") && reqs[0].contains("Proactieve melding via WhatsApp"),
            "ARIA moet haar eigen eerdere WhatsApp-melding in de sessiehistorie zien: {}",
            reqs[0]
        );
        match out {
            HandleOutcome::Replied { conversation_id, reply_text, pending_confirmation, .. } => {
                assert_eq!(conversation_id, conv_id);
                assert!(!pending_confirmation);
                assert!(reply_text.contains("Sneakers maat 42"));
            }
            other => panic!("Verwachtte Replied, kreeg {other:?}"),
        }
        assert_eq!(sender.messages().len(), 1);
    }

    #[test]
    fn scenario_4_readonly_question_answers_directly_via_outbound() {
        let (_d, p, conn, cfg) = setup();
        let sender = MockSender::default();
        let settings = Settings::default();

        // Voeg een openstaande factuur toe zodat ARNET een echt antwoord uitrekent
        crate::facturatie::create_concept(
            &conn,
            &p,
            &NewInvoice {
                customer_name: "Bakkerij Janssen".into(),
                customer_email: "info@janssen.nl".into(),
                customer_address: "Dorpstraat 1".into(),
                notes: String::new(),
                customer_vat_id: String::new(),
                lines: vec![Line { description: "Advies".into(), quantity: 1, unit_cents: 15_000, vat_code: "hoog".into() }],
            },
        )
        .unwrap();

        let ev = text_event("wamid.ro.1", "+31612345678", "Welke facturen staan er open?");
        let out = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev).unwrap();
        match out {
            HandleOutcome::Replied { reply_text, pending_confirmation, executed_action, .. } => {
                assert!(!pending_confirmation, "read-only vraag mag geen bevestiging vragen");
                assert!(!executed_action);
                assert!(reply_text.contains("concept") || reply_text.contains("factuur") || reply_text.contains("open"), "{reply_text}");
            }
            other => panic!("Verwachtte Replied, kreeg {other:?}"),
        }
        assert_eq!(sender.messages().len(), 1);
        assert_eq!(sender.messages()[0].0, "+31612345678");
    }

    #[test]
    fn scenario_5_executing_command_asks_confirmation_then_executes_only_after_ja() {
        let (_d, p, conn, cfg) = setup();
        let sender = MockSender::default();

        // Bestaande klant voor conceptfactuur
        relaties::create(
            &conn,
            &p,
            &RelationInput {
                kind: "klant".into(),
                name: "Lisa de Vries".into(),
                email: "lisa@voorbeeld.nl".into(),
                phone: "+31612345678".into(),
                address: "Kerkstraat 5, Utrecht".into(),
                ..RelationInput::default()
            },
        )
        .unwrap();

        // Nagebootste AI voor opdracht::interpret -> conceptfactuur plan
        let plan_json = serde_json::json!({
            "actie": "factuur_concept",
            "klant": "Lisa de Vries",
            "regels": [{ "omschrijving": "Consultancy", "aantal": 1, "prijs": "100", "btw": "hoog" }],
            "notitie": ""
        })
        .to_string();
        let ollama_resp = serde_json::json!({ "response": plan_json }).to_string();
        let (ollama_url, handle) = crate::ai::tests::serve(vec![("200 OK", ollama_resp)]);
        let settings = Settings {
            ai_provider: "ollama".into(),
            ollama_url,
            ai_model: "llama3.2".into(),
            ..Settings::default()
        };

        // Stap 1: Uitvoerende opdracht -> mag nog NIET uitvoeren, moet eerst om bevestiging vragen!
        let ev1 = text_event("wamid.exec.1", "+31612345678", "Maak een conceptfactuur voor Lisa de Vries van 100 euro voor Consultancy");
        let out1 = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev1).unwrap();
        handle.join().unwrap();

        assert!(matches!(out1, HandleOutcome::Replied { pending_confirmation: true, executed_action: false, .. }));
        assert_eq!(crate::facturatie::list(&conn, 20).unwrap().len(), 0, "factuur mag nog NIET aangemaakt zijn vóór JA");
        assert!(sender.messages()[0].1.contains("*JA*"));
        sender.clear();

        // Stap 2: Gebruiker antwoordt "JA" -> nu wordt de conceptfactuur daadwerkelijk aangemaakt!
        let ev2 = text_event("wamid.exec.2", "+31612345678", "JA");
        let out2 = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev2).unwrap();
        assert!(matches!(out2, HandleOutcome::Replied { pending_confirmation: false, executed_action: true, .. }));
        let invoices = crate::facturatie::list(&conn, 20).unwrap();
        assert_eq!(invoices.len(), 1, "conceptfactuur moet na JA zijn aangemaakt");
        assert_eq!(invoices[0].customer_name, "Lisa de Vries");
        assert!(sender.messages()[0].1.contains("Conceptfactuur voor Lisa de Vries gemaakt"));
    }

    #[test]
    fn webhook_verification_hmac_and_async_200_ok_and_slash_commands_and_media_work() {
        let (_d, p, _conn, cfg) = setup();
        // Zorg dat database op schijf bestaat voor webhook handler
        let conn = crate::db::open(&p).unwrap();
        save_settings(&p, &Settings::default()).unwrap();
        let sender = Arc::new(MockSender::default());

        // 1. GET webhook verification
        let ok_get = handle_webhook_http_with(
            &p,
            &Endpoints::default(),
            &cfg,
            sender.clone(),
            "GET",
            "hub.mode=subscribe&hub.verify_token=arnet-verify-secret&hub.challenge=CHALLENGE_999",
            b"",
            None,
            false,
        );
        let ok_str = String::from_utf8_lossy(&ok_get);
        assert!(ok_str.starts_with("HTTP/1.1 200 OK") && ok_str.ends_with("\r\n\r\nCHALLENGE_999"), "{ok_str}");

        let bad_get = handle_webhook_http_with(
            &p,
            &Endpoints::default(),
            &cfg,
            sender.clone(),
            "GET",
            "hub.mode=subscribe&hub.verify_token=FOUT&hub.challenge=CHALLENGE_999",
            b"",
            None,
            false,
        );
        assert!(String::from_utf8_lossy(&bad_get).starts_with("HTTP/1.1 403 Forbidden"));

        // 2. POST met ongeldige HMAC -> 401
        let (raw, sig) = build_signed_test_webhook(&cfg.app_secret, "31612345678", "Noah", "wamid.wh.1", "/status");
        let bad_post = handle_webhook_http_with(
            &p,
            &Endpoints::default(),
            &cfg,
            sender.clone(),
            "POST",
            "",
            &raw,
            Some("sha256=0000000000000000000000000000000000000000000000000000000000000000"),
            false,
        );
        assert!(String::from_utf8_lossy(&bad_post).starts_with("HTTP/1.1 401 Unauthorized"));

        // 3. POST met geldige HMAC -> direct 200 OK en antwoord verstuurd
        let ok_post = handle_webhook_http_with(
            &p,
            &Endpoints::default(),
            &cfg,
            sender.clone(),
            "POST",
            "",
            &raw,
            Some(&sig),
            false,
        );
        assert!(String::from_utf8_lossy(&ok_post).starts_with("HTTP/1.1 200 OK"));
        assert_eq!(sender.messages().len(), 1);
        assert!(sender.messages()[0].1.contains("*ArnetOS Status*"));
        sender.clear();

        // 4. Niet-ondersteund mediatype (audio/afbeelding) -> duidelijke melding
        let img_ev = IncomingEvent {
            message_id: "wamid.img.1".into(),
            from: "+31612345678".into(),
            sender_name: "Noah".into(),
            msg_type: "audio".into(),
            text: String::new(),
            is_group: false,
            is_status_broadcast: false,
            is_from_me: false,
        };
        let out_img = process_incoming_event(&conn, &p, &Settings::default(), &Endpoints::default(), &cfg, sender.as_ref(), &img_ev).unwrap();
        assert!(matches!(out_img, HandleOutcome::Replied { .. }));
        assert!(sender.messages()[0].1.contains("spraakbericht"));
        sender.clear();

        // 5. /nieuw start nieuwe sessie en /annuleer meldt netjes
        let reset_ev = text_event("wamid.cmd.reset", "+31612345678", "/nieuw");
        let r1 = process_incoming_event(&conn, &p, &Settings::default(), &Endpoints::default(), &cfg, sender.as_ref(), &reset_ev).unwrap();
        assert!(matches!(r1, HandleOutcome::Replied { .. }));
        assert!(sender.messages()[0].1.contains("Nieuwe schone conversatie"));
    }

    #[test]
    fn formatter_and_chunking_produce_clean_whatsapp_output() {
        let md = "# Overzicht\n\nHier is **belangrijk** en *cursief* nieuws op [ArnetOS](https://arnet.example).\n\n| Product | Voorraad |\n|---|---|\n| Sneakers | 3 |\n| Jas | 12 |";
        let formatted = format_for_whatsapp(md);
        assert!(formatted.contains("*Overzicht*"), "{formatted}");
        assert!(formatted.contains("*belangrijk*"), "{formatted}");
        assert!(formatted.contains("_cursief_"), "{formatted}");
        assert!(formatted.contains("ArnetOS (https://arnet.example)"), "{formatted}");
        assert!(formatted.contains("• *Product*: Sneakers · *Voorraad*: 3"), "{formatted}");
        assert!(!formatted.contains("|---|"), "geen brede Markdown-tabellen op mobiel");

        // Chunking op ~3500 tekens
        let para = "Dit is een alinea met nuttige informatie over je webshop.\n\n";
        let long_text = para.repeat(90); // > 5000 tekens
        let chunks = split_whatsapp_chunks(&long_text, WHATSAPP_MAX_CHARS);
        assert!(chunks.len() >= 2);
        assert!(chunks[0].starts_with("(1/"));
        assert!(chunks[1].starts_with("(2/"));
        assert!(chunks.iter().all(|c| c.chars().count() <= WHATSAPP_MAX_CHARS));
    }

    #[test]
    fn rate_limit_blocks_excessive_bursts() {
        let (_d, p, conn, mut cfg) = setup();
        cfg.rate_limit_max = 2;
        cfg.rate_limit_window_secs = 60;
        let sender = MockSender::default();
        let settings = Settings::default();

        for i in 1..=2 {
            let ev = text_event(&format!("wamid.rl.{i}"), "+31612345678", "/status");
            let out = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev).unwrap();
            assert!(matches!(out, HandleOutcome::Replied { .. }));
        }
        let ev3 = text_event("wamid.rl.3", "+31612345678", "/status");
        let out3 = process_incoming_event(&conn, &p, &settings, &Endpoints::default(), &cfg, &sender, &ev3).unwrap();
        assert_eq!(out3, HandleOutcome::RateLimited);
    }
}
