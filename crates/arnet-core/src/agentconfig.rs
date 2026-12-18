//! Instellingen per agent (B60): welk AI-model, eigen instructies, autonomie, rechten per
//! gereedschap en een budget voor AI-gebruik — met versies, terugzetten, export en import.
//!
//! Regels:
//! - **Alleen de gebruiker** wijzigt instellingen (`by == "gebruiker"`); een agent kan zijn eigen
//!   rechten, autonomie of budget nooit verhogen.
//! - Autonomie werkt **binnen** de bestaande regels: geld vraagt altijd goedkeuring, behalve binnen
//!   de automatische limiet die de gebruiker zelf instelt, en harde limieten gelden altijd.
//! - Elke wijziging is een nieuwe versie en staat in het actielogboek.
//! - AI-gebruik wordt per agent geteld (tokens zoals de aanbieder ze meldt; kosten alleen als de
//!   gebruiker prijzen invult — anders "onbekend", nooit €0 verzinnen).

use crate::agents::{self, Agent};
use crate::ai::{self, Completion, Endpoints, Request};
use crate::db::{err, euro, today, Cents};
use crate::store::{append_log, now, Paths, Settings};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Alleen de gebruiker mag instellingen wijzigen.
pub const USER: &str = "gebruiker";

/// Autonomieniveaus (0–4) met uitleg voor het scherm.
pub const AUTONOMY_LEVELS: [(u8, &str, &str); 5] = [
    (0, "Handmatig", "De agent stelt alleen voor; alles met geld of naar buiten wacht op jou"),
    (1, "Geassisteerd", "De agent voert losse acties uit nadat jij ze goedkeurt"),
    (2, "Onder toezicht", "Kleine uitgaven binnen jouw automatische limiet gaan door; de rest wacht op jou"),
    (3, "Zelfstandig", "Voert toegestane werkstromen zelf uit binnen jouw limieten en rechten"),
    (4, "Geavanceerd zelfstandig", "Plant, verdeelt werk over agents, voert uit en controleert — binnen dezelfde grenzen"),
];

/// Gereedschap waarvoor rechten gelden (id, omschrijving).
pub const TOOLS: [(&str, &str); 10] = [
    ("ai", "AI-model gebruiken"),
    ("web", "Op internet zoeken en lezen"),
    ("winkel", "Webshop (Shopify)"),
    ("administratie", "Facturen, boekhouding, relaties"),
    ("geld", "Geld uitgeven (advertenties, inkoop)"),
    ("berichten", "E-mail, WhatsApp en klantmails"),
    ("publiceren", "Plaatsen op YouTube, TikTok, Pinterest"),
    ("bestanden", "Bestanden op deze computer"),
    ("agents", "Andere agents een taak geven"),
    ("apps", "Gekoppelde apps (mail, agenda, Zapier/Make/n8n)"),
];

/// Soorten handelingen (id, omschrijving).
pub const OPS: [(&str, &str); 7] = [
    ("lezen", "lezen"),
    ("schrijven", "maken en wijzigen"),
    ("uitvoeren", "uitvoeren"),
    ("verwijderen", "verwijderen"),
    ("publiceren", "publiceren"),
    ("betalen", "betalen"),
    ("extern", "naar buiten sturen"),
];

pub const PROVIDERS: [&str; 12] = ["standaard", "ollama", "openai", "anthropic", "gemini", "mistral", "openrouter", "groq", "deepseek", "xai", "compatibel", "arnet_llm"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModelChoice {
    /// "standaard" = de AI uit Instellingen.
    pub provider: String,
    /// Leeg = het model uit Instellingen (of de standaard van de aanbieder).
    pub model: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModelConfig {
    pub primary: ModelChoice,
    /// Reservemodel als het hoofdmodel faalt.
    pub fallback: Option<ModelChoice>,
    pub temperature: Option<f32>,
    pub max_output_tokens: Option<u32>,
    pub timeout_secs: u64,
    /// Alleen Claude: "low", "medium" of "high".
    pub effort: Option<String>,
    /// Opnieuw proberen bij een tijdelijke fout (0–3).
    pub max_retries: u8,
    /// P2 stap 3 (B78): eerst een gratis lokaal model (Ollama) proberen, vóór de betaalde hoofd-AI.
    #[serde(default)]
    pub local_first: Option<ModelChoice>,
    /// Mag een betaalde AI het overnemen als de vorige keus faalt (lokaal eerst of reservemodel)?
    /// Standaard nee: zonder dit vinkje stopt ARNET met een kostenschatting in plaats van te betalen.
    #[serde(default)]
    pub allow_paid_fallback: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Prompts {
    /// Eigen basisinstructies (komen ná de vaste veiligheidsregels van de taak).
    pub system: String,
    pub role: String,
    pub goals: String,
    pub style: String,
    /// Wanneer de agent moet stoppen en het aan jou moet vragen.
    pub escalation: String,
    /// Dingen die de agent nooit mag doen.
    pub prohibited: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Budget {
    pub tokens_per_day: Option<u64>,
    pub tokens_per_month: Option<u64>,
    pub cents_per_day: Option<Cents>,
    pub cents_per_month: Option<Cents>,
    /// Per-agent cost ceiling for one cloud attempt, not the entire retry workflow.
    #[serde(default)]
    pub cents_per_request: Option<Cents>,
    /// Prijzen van het model in centen per miljoen tokens (in te vullen door de gebruiker).
    pub price_input_cents_per_mtok: Option<Cents>,
    pub price_output_cents_per_mtok: Option<Cents>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AgentConfig {
    pub autonomy: u8,
    pub model: ModelConfig,
    pub prompts: Prompts,
    /// Gereedschap → toegestane handelingen.
    pub tools: BTreeMap<String, Vec<String>>,
    pub budget: Budget,
    /// Van welke andere agents deze agent de **goedgekeurde** kennis mag gebruiken (B153). Standaard niemand.
    #[serde(default)]
    pub kennis_van: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct StoredConfig {
    pub agent_id: String,
    /// 0 = nog nooit gewijzigd (standaardinstellingen).
    pub version: i64,
    pub config: AgentConfig,
    pub updated_at: Option<String>,
    pub updated_by: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Version {
    pub version: i64,
    pub created_at: String,
    pub created_by: String,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Usage {
    pub calls_today: i64,
    pub tokens_today: i64,
    pub tokens_month: i64,
    /// Alleen als de gebruiker prijzen invulde; anders onbekend.
    pub cents_today: Option<Cents>,
    pub cents_month: Option<Cents>,
}

fn ops(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// Standaardinstellingen: precies het gedrag van vóór B60 (autonomie 2, geld alleen voor agents
/// met een harde limiet boven €0).
pub fn default_for(agent: &Agent) -> AgentConfig {
    let mut tools = BTreeMap::new();
    tools.insert("ai".to_string(), ops(&["uitvoeren"]));
    // Persoonlijke agents (B87) krijgen de standaard van hun template, maar nooit meer dan nodig:
    // zie het einde van deze functie.
    let template = if agent.template_id.is_empty() { agent.id.as_str() } else { agent.template_id.as_str() };
    let extra: &[(&str, &[&str])] = match template {
        "ceo" => &[("agents", &["lezen", "uitvoeren"]), ("administratie", &["lezen"]), ("winkel", &["lezen"]), ("apps", &["lezen"])],
        // B204: de Shopify-agent mag wijzigingen klaarzetten; uitvoeren gebeurt pas na goedkeuring of
        // als routine die de gebruiker zelf heeft aangezet (autonomie 3 + routineregel).
        // ARNET-modellen fase 2 (keuze founder, 23-11): ook "apps schrijven", zodat de Shopify-agent zelf een product als
        // concept kan klaarzetten (`shopify.product_concept`). Dat recht geeft alleen voorstellen die op
        // goedkeuring wachten (ook `apps.webhook`); er gaat niets naar buiten zonder de gebruiker.
        "shopify" => &[("winkel", &["lezen", "schrijven"]), ("administratie", &["lezen"]), ("apps", &["schrijven"])],
        "finance" => &[("winkel", &["lezen"]), ("administratie", &["lezen"])],
        "assistent" => &[("berichten", &["extern"]), ("administratie", &["lezen"]), ("apps", &["lezen", "schrijven"])],
        "marketing" => &[("winkel", &["lezen"]), ("web", &["lezen"]), ("berichten", &["schrijven"])],
        "facturatie" | "boekhouding" => &[("administratie", &["lezen", "schrijven"]), ("berichten", &["schrijven", "extern"])],
        "klantenservice" => &[("berichten", &["lezen", "schrijven", "extern"]), ("winkel", &["lezen"])],
        "growth" => &[("winkel", &["lezen"]), ("web", &["lezen"]), ("publiceren", &["publiceren"]), ("bestanden", &["lezen", "schrijven"])],
        "video" | "stream" => &[("bestanden", &["lezen", "schrijven"])],
        // Maken in de Studio is "uitvoeren": altijd eerst goedkeuring (B65).
        "creative" => &[("web", &["lezen"]), ("bestanden", &["lezen", "schrijven", "uitvoeren"])],
        "dropshipping" => &[("winkel", &["lezen"]), ("web", &["lezen"])],
        _ => &[],
    };
    for (t, o) in extra {
        tools.insert(t.to_string(), ops(o));
    }
    // Engineering-team (B64): eigen rechten en instructies per rol.
    let mut prompts = Prompts { role: agent.role.clone(), ..Prompts::default() };
    if let (Some(eng), Some((system, escalation, prohibited))) = (crate::engineering::default_tools(template), crate::engineering::default_prompts(template)) {
        for (t, o) in eng {
            tools.insert(t.to_string(), ops(&o));
        }
        prompts = Prompts { system, role: agent.role.clone(), escalation, prohibited, ..Prompts::default() };
    }
    if agent.hard_limit_cents != Some(0) {
        tools.insert("geld".to_string(), ops(&["betalen"]));
    }
    if agent.personal {
        // Minimale rechten (B87): een zelf toegevoegde agent mag lezen en concepten maken, maar niets
        // naar buiten sturen, publiceren, betalen of uitvoeren tot de gebruiker dat zelf aanzet.
        for (tool, list) in tools.iter_mut() {
            list.retain(|op| !matches!(op.as_str(), "extern" | "publiceren" | "betalen") && !(op == "uitvoeren" && tool != "ai"));
        }
        tools.retain(|_, list| !list.is_empty());
    }
    AgentConfig {
        autonomy: 2,
        model: ModelConfig {
            primary: ModelChoice { provider: "standaard".into(), model: String::new() },
            fallback: None,
            temperature: None,
            max_output_tokens: None,
            timeout_secs: 120,
            effort: None,
            max_retries: 1,
            local_first: None,
            allow_paid_fallback: false,
        },
        prompts,
        tools,
        budget: Budget::default(),
        kennis_van: Vec::new(),
    }
}

pub fn validate(cfg: &AgentConfig) -> Result<(), String> {
    if cfg.autonomy > 4 {
        return Err("Autonomie is 0 tot en met 4".into());
    }
    if cfg.kennis_van.len() > 30 {
        return Err("Kennis delen: hooguit 30 agents".into());
    }
    for (i, a) in cfg.kennis_van.iter().enumerate() {
        if a.is_empty() || a.len() > 64 || !a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err("Kennis delen: ongeldige agent".into());
        }
        if cfg.kennis_van[..i].contains(a) {
            return Err("Kennis delen: een agent staat er dubbel in".into());
        }
    }
    let m = &cfg.model;
    for c in std::iter::once(&m.primary).chain(m.fallback.iter()) {
        if !PROVIDERS.contains(&c.provider.as_str()) {
            return Err(format!("Onbekende AI-aanbieder: {}", c.provider));
        }
        if c.model.len() > 100 || c.model.chars().any(char::is_whitespace) {
            return Err("Een modelnaam heeft geen spaties en is hooguit 100 tekens".into());
        }
    }
    // Phase 5C: local agent selection is an explicit, offline-only choice.
    // No token or monetary quota can be advertised as enforced without real
    // native usage metering; no automatic paid-provider fallback is permitted.
    if m.fallback.as_ref().is_some_and(|f| f.provider == "arnet_llm") {
        return Err("ARNET LLM kan niet als reservemodel worden ingesteld".into());
    }
    if m.primary.provider == "arnet_llm" {
        if !m.primary.model.ends_with(".gguf") || m.primary.model.len() > 100
            || !m.primary.model.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) {
            return Err("Selecteer één veilig geregistreerd GGUF-model voor ARNET LLM".into());
        }
        if m.fallback.is_some() {
            return Err("ARNET LLM schakelt nooit automatisch over naar een reservemodel of betaalde API".into());
        }
        if m.temperature.is_some() || m.effort.is_some() || m.max_retries != 0
            || m.timeout_secs != 120
            || m.max_output_tokens.is_some_and(|n| n > 64) {
            return Err("ARNET LLM ondersteunt voorlopig maximaal 64 outputtokens, geen temperatuur, denkniveau, herhalingen of eigen timeout".into());
        }
        if cfg.budget.tokens_per_day.is_some() || cfg.budget.tokens_per_month.is_some()
            || cfg.budget.cents_per_day.is_some() || cfg.budget.cents_per_month.is_some() {
            return Err("ARNET LLM heeft nog geen betrouwbare token- of euroverbruiksmeting: haal alle agentbudgetlimieten weg of kies een gemeten aanbieder".into());
        }
    }
    if let Some(local) = &m.local_first {
        if local.provider != "ollama" {
            return Err("Eerst gratis lokaal kan voorlopig alleen met Ollama".into());
        }
        if local.model.len() > 100 || local.model.chars().any(char::is_whitespace) {
            return Err("Een modelnaam heeft geen spaties en is hooguit 100 tekens".into());
        }
        if matches!(m.primary.provider.as_str(), "ollama" | "arnet_llm") {
            return Err("Eerst gratis lokaal is alleen nodig als de hoofd-AI betaald is".into());
        }
    }
    if m.temperature.is_some_and(|t| !(0.0..=2.0).contains(&t)) {
        return Err("Temperatuur ligt tussen 0 en 2".into());
    }
    if m.max_output_tokens.is_some_and(|n| !(1..=200_000).contains(&n)) {
        return Err("Maximale antwoordlengte ligt tussen 1 en 200.000 tokens".into());
    }
    if !(5..=900).contains(&m.timeout_secs) {
        return Err("Wachttijd ligt tussen 5 en 900 seconden".into());
    }
    if m.max_retries > 3 {
        return Err("Hooguit 3 keer opnieuw proberen".into());
    }
    if m.effort.as_deref().is_some_and(|e| !["low", "medium", "high"].contains(&e)) {
        return Err("Denkniveau is low, medium of high".into());
    }
    let p = &cfg.prompts;
    for text in [&p.system, &p.role, &p.goals, &p.style, &p.escalation] {
        if text.chars().count() > 20_000 {
            return Err("Een instructie is hooguit 20.000 tekens".into());
        }
    }
    if p.prohibited.len() > 50 || p.prohibited.iter().any(|x| x.chars().count() > 500) {
        return Err("Hooguit 50 verboden, elk hooguit 500 tekens".into());
    }
    for (tool, list) in &cfg.tools {
        if !TOOLS.iter().any(|(t, _)| t == tool) {
            return Err(format!("Onbekend gereedschap: {tool}"));
        }
        if let Some(op) = list.iter().find(|o| !OPS.iter().any(|(id, _)| id == o)) {
            return Err(format!("Onbekende handeling: {op}"));
        }
    }
    let b = &cfg.budget;
    if [b.cents_per_day, b.cents_per_month, b.cents_per_request, b.price_input_cents_per_mtok, b.price_output_cents_per_mtok].iter().any(|c| c.is_some_and(|c| c < 0)) {
        return Err("Bedragen kunnen niet negatief zijn".into());
    }
    Ok(())
}

/// De huidige instellingen (of de standaard als ze nooit gewijzigd zijn).
pub fn get(conn: &Connection, agent_id: &str) -> Result<StoredConfig, String> {
    let agent = agents::get(conn, agent_id)?;
    let row: Option<(i64, String, String, String)> = conn
        .query_row("SELECT version, config, updated_at, updated_by FROM agent_configs WHERE agent_id = ?1", [agent_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .optional()
        .map_err(err)?;
    Ok(match row {
        Some((version, json, at, by)) => StoredConfig {
            agent_id: agent_id.into(),
            version,
            config: serde_json::from_str(&json).map_err(|e| format!("Instellingen van {} zijn beschadigd: {e}", agent.name))?,
            updated_at: Some(at),
            updated_by: Some(by),
        },
        None => StoredConfig { agent_id: agent_id.into(), version: 0, config: default_for(&agent), updated_at: None, updated_by: None },
    })
}

/// Wat er veranderd is, voor het logboek (zonder de inhoud van prompts).
fn changes(old: &AgentConfig, new: &AgentConfig) -> Vec<String> {
    let mut out = Vec::new();
    if old.autonomy != new.autonomy {
        out.push(format!("autonomie {} → {}", old.autonomy, new.autonomy));
    }
    if old.model != new.model {
        out.push(format!("model {}/{} → {}/{}", old.model.primary.provider, or_std(&old.model.primary.model), new.model.primary.provider, or_std(&new.model.primary.model)));
    }
    if old.prompts != new.prompts {
        out.push("instructies".into());
    }
    if old.tools != new.tools {
        let gained: Vec<String> = new
            .tools
            .iter()
            .flat_map(|(t, ops)| ops.iter().filter(|o| !old.tools.get(t).is_some_and(|x| x.contains(o))).map(move |o| format!("+{t}:{o}")))
            .collect();
        let lost: Vec<String> = old
            .tools
            .iter()
            .flat_map(|(t, ops)| ops.iter().filter(|o| !new.tools.get(t).is_some_and(|x| x.contains(o))).map(move |o| format!("-{t}:{o}")))
            .collect();
        out.push(format!("rechten {}", gained.into_iter().chain(lost).collect::<Vec<_>>().join(" ")));
    }
    if old.budget != new.budget {
        out.push("budget".into());
    }
    // B557: zonder deze regel werd een wijziging van alleen de Brain-toegang niet bewaard (geen verschil = geen versie).
    if old.kennis_van != new.kennis_van {
        let lijst = |l: &[String]| if l.is_empty() { "niemand".to_string() } else { l.join(", ") };
        out.push(format!("ARNET Brain-geheugen van {} → {}", lijst(&old.kennis_van), lijst(&new.kennis_van)));
    }
    out
}

fn or_std(m: &str) -> &str {
    if m.is_empty() { "standaard" } else { m }
}

/// Instellingen opslaan als nieuwe versie. Alleen de gebruiker; een agent kan zichzelf niets geven.
/// Eerste instellingen van een tijdelijke hulpagent (B114), door ARNET zelf. Alleen voor een
/// hulpagent zonder eerdere instellingen, en nooit ruimer dan alleen lezen, autonomie 1 en zonder
/// reservemodel: zo kan een agent via deze weg nooit rechten van een gewone agent veranderen.
pub(crate) fn save_helper_initial(conn: &Connection, paths: &Paths, agent_id: &str, cfg: &AgentConfig, by: &str) -> Result<StoredConfig, String> {
    if !crate::hulpagent::is_helper(agent_id) {
        return Err("Alleen voor een tijdelijke hulpagent".into());
    }
    let existing: i64 = conn.query_row("SELECT COUNT(*) FROM agent_configs WHERE agent_id = ?1", [agent_id], |r| r.get(0)).map_err(err)?;
    if existing != 0 {
        return Err("Deze hulpagent heeft al instellingen".into());
    }
    let read_only = cfg.tools.iter().all(|(t, ops)| ops.iter().all(|o| o == "lezen" || (t == "ai" && o == "uitvoeren")));
    if cfg.autonomy > 1 || !read_only || cfg.model.fallback.is_some() {
        return Err("Een hulpagent mag alleen lezen (autonomie 1, geen reservemodel)".into());
    }
    store_version(conn, paths, agent_id, cfg, by, "tijdelijke hulpagent: alleen lezen, geen geld, geen delegeren")
}

pub fn save(conn: &Connection, paths: &Paths, agent_id: &str, cfg: &AgentConfig, by: &str, note: &str) -> Result<StoredConfig, String> {
    if by != USER {
        return Err("Alleen de gebruiker kan de instellingen van een agent wijzigen".into());
    }
    store_version(conn, paths, agent_id, cfg, by, note)
}

/// Een versie vastleggen zonder de controle op wie het doet. Alleen voor de verbeterlus (B63), die
/// uitsluitend rol/doelen/stijl wijzigt en alleen volgens het beleid dat de gebruiker koos.
pub(crate) fn store_version(conn: &Connection, paths: &Paths, agent_id: &str, cfg: &AgentConfig, by: &str, note: &str) -> Result<StoredConfig, String> {
    validate(cfg)?;
    let current = get(conn, agent_id)?;
    let what = changes(&current.config, cfg);
    if what.is_empty() && current.version > 0 {
        return Ok(current);
    }
    let version = current.version + 1;
    let json = serde_json::to_string(cfg).map_err(|e| e.to_string())?;
    let t = now();
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO agent_configs (agent_id, version, config, updated_at, updated_by) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(agent_id) DO UPDATE SET version = ?2, config = ?3, updated_at = ?4, updated_by = ?5",
        params![agent_id, version, json, t, by],
    )
    .map_err(err)?;
    tx.execute(
        "INSERT INTO agent_config_versions (agent_id, version, config, created_at, created_by, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![agent_id, version, json, t, by, note.trim().chars().take(200).collect::<String>()],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    let name = agents::get(conn, agent_id)?.name;
    let detail = if what.is_empty() { "standaardinstellingen vastgelegd".to_string() } else { what.join("; ") };
    append_log(paths, by, "Agent-instellingen gewijzigd", &format!("{name} (versie {version}): {detail}"))?;
    get(conn, agent_id)
}

pub fn versions(conn: &Connection, agent_id: &str) -> Result<Vec<Version>, String> {
    let mut stmt = conn
        .prepare("SELECT version, created_at, created_by, note FROM agent_config_versions WHERE agent_id = ?1 ORDER BY version DESC LIMIT 100")
        .map_err(err)?;
    let rows = stmt
        .query_map([agent_id], |r| Ok(Version { version: r.get(0)?, created_at: r.get(1)?, created_by: r.get(2)?, note: r.get(3)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Een eerdere versie terugzetten (als nieuwe versie, zodat de geschiedenis bewaard blijft).
pub fn restore(conn: &Connection, paths: &Paths, agent_id: &str, version: i64, by: &str) -> Result<StoredConfig, String> {
    let json: String = conn
        .query_row("SELECT config FROM agent_config_versions WHERE agent_id = ?1 AND version = ?2", params![agent_id, version], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Versie {version} bestaat niet"))?;
    let cfg: AgentConfig = serde_json::from_str(&json).map_err(|e| format!("Versie {version} is beschadigd: {e}"))?;
    save(conn, paths, agent_id, &cfg, by, &format!("versie {version} teruggezet"))
}

/// Terug naar de standaardinstellingen (als nieuwe versie).
pub fn reset(conn: &Connection, paths: &Paths, agent_id: &str, by: &str) -> Result<StoredConfig, String> {
    let agent = agents::get(conn, agent_id)?;
    save(conn, paths, agent_id, &default_for(&agent), by, "standaard teruggezet")
}

#[derive(Serialize, Deserialize)]
struct Export {
    arnet_agent_config: u32,
    agent_id: String,
    config: AgentConfig,
}

/// Instellingen als tekst (JSON) om te bewaren of naar een andere computer te brengen. Bevat geen sleutels.
pub fn export(conn: &Connection, agent_id: &str) -> Result<String, String> {
    let c = get(conn, agent_id)?;
    serde_json::to_string_pretty(&Export { arnet_agent_config: 1, agent_id: agent_id.into(), config: c.config }).map_err(|e| e.to_string())
}

pub fn import(conn: &Connection, paths: &Paths, agent_id: &str, text: &str, by: &str) -> Result<StoredConfig, String> {
    let e: Export = serde_json::from_str(text).map_err(|_| "Dit is geen geldig ARNET-agentbestand".to_string())?;
    if e.arnet_agent_config != 1 {
        return Err("Deze versie van het agentbestand wordt niet ondersteund".into());
    }
    save(conn, paths, agent_id, &e.config, by, &format!("geïmporteerd (van {})", e.agent_id))
}

/// Mag deze agent deze handeling met dit gereedschap doen?
pub fn permits(conn: &Connection, agent_id: &str, tool: &str, op: &str) -> Result<bool, String> {
    Ok(get(conn, agent_id)?.config.tools.get(tool).is_some_and(|o| o.iter().any(|x| x == op)))
}

pub fn autonomy(conn: &Connection, agent_id: &str) -> Result<u8, String> {
    Ok(get(conn, agent_id)?.config.autonomy)
}

pub fn usage(conn: &Connection, agent_id: &str) -> Result<Usage, String> {
    let day = today();
    let month = format!("{}%", &day[..7]);
    let q = |pattern: &str| -> Result<(i64, i64, Option<i64>, i64), String> {
        conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(input_tokens + output_tokens), 0), SUM(cost_millicents), COUNT(cost_millicents) FROM ai_usage WHERE agent_id = ?1 AND day LIKE ?2",
            params![agent_id, pattern],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(err)
    };
    let (calls, t_day, c_day, priced_day) = q(&day)?;
    let (all_month, t_month, c_month, priced_month) = q(&month)?;
    // Kosten alleen als élke aanroep een prijs had; anders is het totaal onbekend.
    let cents = |c: Option<i64>, priced: i64, total: i64| (priced == total).then(|| c.unwrap_or(0) / 1000);
    Ok(Usage {
        calls_today: calls,
        tokens_today: t_day,
        tokens_month: t_month,
        cents_today: cents(c_day, priced_day, calls),
        cents_month: cents(c_month, priced_month, all_month),
    })
}

pub(crate) fn check_budget(conn: &Connection, agent: &Agent, b: &Budget) -> Result<(), String> {
    let u = usage(conn, &agent.id)?;
    let over = |limit: Option<i64>, used: i64| limit.is_some_and(|l| used >= l);
    if over(b.tokens_per_day.map(|v| v as i64), u.tokens_today) {
        return Err(format!("Het AI-budget van {} voor vandaag is op (tokens)", agent.name));
    }
    if over(b.tokens_per_month.map(|v| v as i64), u.tokens_month) {
        return Err(format!("Het AI-budget van {} voor deze maand is op (tokens)", agent.name));
    }
    for (limit, used, period) in [(b.cents_per_day, u.cents_today, "vandaag"), (b.cents_per_month, u.cents_month, "deze maand")] {
        if let Some(l) = limit {
            match used {
                Some(c) if c >= l => return Err(format!("Het AI-budget van {} voor {period} ({}) is op", agent.name, euro(l))),
                None => return Err(format!("{} heeft een eurobudget, maar van eerdere aanroepen zijn de kosten onbekend (geen prijs ingevuld of geen verbruik gemeld door de aanbieder); zonder bekende kosten kan ARNET het budget niet bewaken", agent.name)),
                _ => {}
            }
        }
    }
    Ok(())
}

/// Kosten van één aanroep in duizendsten van een cent. `None` = onbekend: geen prijs ingevuld, of de
/// aanbieder meldde geen verbruik (de adapter geeft dan 0 tokens). "Geen gegevens" is nooit € 0
/// (CLAUDE.md); anders zou een latere eurolimiet zo'n aanroep als gratis afgerekend tellen.
pub(crate) fn cost_millicents(b: &Budget, c: &Completion) -> Option<i64> {
    if c.input_tokens == 0 || c.output_tokens == 0 {
        return None;
    }
    let (pin, pout) = (b.price_input_cents_per_mtok?, b.price_output_cents_per_mtok?);
    Some((c.input_tokens as i64 * pin + c.output_tokens as i64 * pout) / 1000)
}

fn recorded_cost(provider: &str, b: &Budget, c: &Completion) -> Option<i64> {
    if free_provider(provider) { Some(0) } else { cost_millicents(b, c) }
}

pub(crate) fn record(conn: &Connection, agent_id: &str, provider: &str, c: &Completion, b: &Budget, kind: &str) -> Result<(), String> {
    record_timed(conn, agent_id, provider, c, b, kind, None)
}

pub(crate) fn record_timed(conn: &Connection, agent_id: &str, provider: &str, c: &Completion, b: &Budget, kind: &str, duration_ms: Option<i64>) -> Result<(), String> {
    conn.execute(
        "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind, duration_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![agent_id, today(), now(), provider, c.model, c.input_tokens as i64, c.output_tokens as i64, recorded_cost(provider, b, c), kind, duration_ms],
    )
    .map_err(err)?;
    Ok(())
}



#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct FinopsPolicy {
    /// The maximum estimated spend for one paid API attempt across the application.
    pub cents_per_request: Option<Cents>,
    /// Shared limits across ALL agents. Null preserves the current unrestricted behavior.
    pub cents_per_day: Option<Cents>,
    pub cents_per_month: Option<Cents>,
}

pub fn finops_policy(conn: &Connection) -> Result<FinopsPolicy, String> {
    conn.query_row(
        "SELECT cents_per_request, cents_per_day, cents_per_month FROM ai_finops_policy WHERE id = 1",
        [], |r| Ok(FinopsPolicy {
            cents_per_request: r.get(0)?, cents_per_day: r.get(1)?, cents_per_month: r.get(2)?,
        }),
    ).optional().map_err(err).map(|x| x.unwrap_or_default())
}

/// Only the desktop user's explicit action can change organization-wide caps.
pub fn save_finops_policy(
    conn: &Connection, paths: &Paths, policy: &FinopsPolicy, by: &str,
) -> Result<FinopsPolicy, String> {
    if by != USER { return Err("Alleen de gebruiker mag het totale AI-budget wijzigen".into()); }
    if [policy.cents_per_request, policy.cents_per_day, policy.cents_per_month]
        .iter().any(|c| c.is_some_and(|v| !(0..=1_000_000_000).contains(&v))) {
        return Err("AI-budget moet tussen 0 en 10 miljoen euro liggen".into());
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate).map_err(err)?;
    tx.execute(
        "INSERT INTO ai_finops_policy (id, cents_per_request, cents_per_day, cents_per_month, updated_at, updated_by)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET cents_per_request = ?1, cents_per_day = ?2, cents_per_month = ?3,
         updated_at = ?4, updated_by = ?5",
        params![policy.cents_per_request, policy.cents_per_day, policy.cents_per_month, now(), by],
    ).map_err(err)?;
    tx.commit().map_err(err)?;
    append_log(paths, by, "Totaal AI-budget gewijzigd",
        "Gebruiker heeft de AI-kostenlimieten per verzoek/dag/maand gewijzigd")?;
    finops_policy(conn)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FinopsReservation {
    pub id: i64,
    pub agent_id: String,
    pub day: String,
    pub created_at: String,
    pub provider: String,
    pub model: String,
    pub reserved_tokens: i64,
    pub reserved_millicents: Option<i64>,
    pub status: String,
}

/// Read-only audit view; never silently release or reset a possibly billed reservation.
pub fn finops_outstanding(conn: &Connection) -> Result<Vec<FinopsReservation>, String> {
    let mut stmt = conn.prepare(
        "SELECT id, agent_id, day, created_at, provider, model, reserved_tokens,
                reserved_millicents, status
         FROM ai_budget_reservations
         WHERE status IN ('pending', 'uncertain') ORDER BY id DESC LIMIT 100",
    ).map_err(err)?;
    let rows = stmt.query_map([], |r| Ok(FinopsReservation {
        id:r.get(0)?, agent_id:r.get(1)?, day:r.get(2)?, created_at:r.get(3)?,
        provider:r.get(4)?, model:r.get(5)?, reserved_tokens:r.get(6)?,
        reserved_millicents:r.get(7)?, status:r.get(8)?,
    })).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

/// One request obtains an atomic SQLite write transaction before allocating token/cost capacity.
/// Only the explicitly configured agent limits can be evaluated here. This is conservative
/// accounting, NOT proof of an upstream provider's final bill.
fn reserve_budget(
    conn: &Connection, agent_id: &str, provider: &str, model: &str,
    estimated_tokens: i64, estimated_millicents: Option<i64>, b: &Budget,
) -> Result<i64, String> {
    if estimated_tokens <= 0 || estimated_millicents.is_some_and(|c| c < 0) {
        return Err("Ongeldige AI-budgetreservering".into());
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate).map_err(err)?;
    let today = today();
    let month = format!("{}%", &today[..7]);
    let global = finops_policy(&tx)?;
    if let Some(cap) = b.cents_per_request.or(global.cents_per_request) {
        let estimate = estimated_millicents.ok_or("AI-budget per verzoek actief, maar prijzen onbekend")?;
        if i128::from(estimate) > i128::from(cap) * 1000 {
            return Err("AI-budget per verzoek: kostenraming is hoger dan de ingestelde limiet".into());
        }
    }
    // Both limits apply: a stricter global per-request cap must never be bypassed
    // by the agent's less restrictive limit.
    if let Some(cap) = global.cents_per_request {
        let estimate = estimated_millicents.ok_or("Totaal AI-budget per verzoek actief, maar prijzen onbekend")?;
        if i128::from(estimate) > i128::from(cap) * 1000 {
            return Err("Totaal AI-budget per verzoek: limiet overschreden".into());
        }
    }
    for (period, pattern, token_cap, money_cap) in [
        ("dag", today.as_str(), b.tokens_per_day, b.cents_per_day),
        ("maand", month.as_str(), b.tokens_per_month, b.cents_per_month),
    ] {
        if token_cap.is_none() && money_cap.is_none() {
            continue;
        }
        let (used_tokens, used_cost, unknown_usage): (i64, i64, i64) = tx.query_row(
            "SELECT COALESCE(SUM(input_tokens + output_tokens), 0),
                    COALESCE(SUM(cost_millicents), 0),
                    COUNT(*) - COUNT(cost_millicents)
             FROM ai_usage WHERE agent_id = ?1 AND day LIKE ?2",
            params![agent_id, pattern], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).map_err(err)?;
        let (reserved_tokens, reserved_cost, unknown_reserved): (i64, i64, i64) = tx.query_row(
            "SELECT COALESCE(SUM(reserved_tokens), 0),
                    COALESCE(SUM(reserved_millicents), 0),
                    COUNT(*) - COUNT(reserved_millicents)
             FROM ai_budget_reservations
             WHERE agent_id = ?1 AND day LIKE ?2 AND status IN ('pending', 'uncertain')",
            params![agent_id, pattern], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).map_err(err)?;
        let need_tokens = i128::from(used_tokens) + i128::from(reserved_tokens) + i128::from(estimated_tokens);
        if token_cap.is_some_and(|cap| need_tokens > i128::from(cap)) {
            return Err(format!("AI-budget ({period}): onvoldoende tokens inclusief lopende verzoeken"));
        }
        if let Some(cap) = money_cap {
            let need_cost = estimated_millicents.ok_or("Kostenbudget actief, maar modelprijzen zijn onbekend: verzoek geweigerd")?;
            if unknown_usage != 0 || unknown_reserved != 0 {
                return Err(format!("AI-budget ({period}): onzekere historische of lopende kosten, eerst afrekenen"));
            }
            let projected = i128::from(used_cost) + i128::from(reserved_cost) + i128::from(need_cost);
            if projected > i128::from(cap) * 1000 {
                return Err(format!("AI-budget ({period}): onvoldoende bestedingsruimte inclusief lopende verzoeken"));
            }
        }
    }
    // The organization policy shares one atomic ledger across all agents and processes.
    for (period, pattern, cap) in [
        ("dag", today.as_str(), global.cents_per_day),
        ("maand", month.as_str(), global.cents_per_month),
    ] {
        if let Some(cap) = cap {
            let incoming = estimated_millicents.ok_or("Totaal AI-budget actief, maar prijzen onbekend")?;
            let (spent, unknown_usage): (i64, i64) = tx.query_row(
                "SELECT COALESCE(SUM(cost_millicents), 0), COUNT(*) - COUNT(cost_millicents)
                 FROM ai_usage WHERE day LIKE ?1",
                [pattern], |r| Ok((r.get(0)?, r.get(1)?)),
            ).map_err(err)?;
            let (reserved, unknown_reservations): (i64, i64) = tx.query_row(
                "SELECT COALESCE(SUM(reserved_millicents), 0), COUNT(*) - COUNT(reserved_millicents)
                 FROM ai_budget_reservations
                 WHERE day LIKE ?1 AND status IN ('pending', 'uncertain')",
                [pattern], |r| Ok((r.get(0)?, r.get(1)?)),
            ).map_err(err)?;
            if unknown_usage > 0 || unknown_reservations > 0 {
                return Err(format!("Totaal AI-budget ({period}): niet-afgerekende kosten; toestemming geweigerd"));
            }
            if i128::from(spent) + i128::from(reserved) + i128::from(incoming) > i128::from(cap) * 1000 {
                return Err(format!("Totaal AI-budget ({period}): geen bestedingsruimte voor een extra verzoek"));
            }
        }
    }
    tx.execute(
        "INSERT INTO ai_budget_reservations
         (agent_id, day, created_at, provider, model, reserved_tokens, reserved_millicents, status)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'pending')",
        params![agent_id, today, now(), provider, model, estimated_tokens, estimated_millicents],
    ).map_err(err)?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(err)?;
    Ok(id)
}

/// Estimate a conservative working allowance. Byte count + protocol overhead is a heuristic,
/// NOT a mathematically guaranteed maximum for all tokenizers or billable tools.
fn estimated_allowance(system: &str, prompt: &str, max_output: u32, b: &Budget) -> Result<(i64, Option<i64>), String> {
    // B313: het eerdere gesprek gaat apart mee (`ai::with_history`) en telt ook mee in de schatting.
    let bytes = system.len().checked_add(prompt.len()).and_then(|n| n.checked_add(512)).and_then(|n| n.checked_add(ai::history_bytes()))
        .ok_or("AI-invoerlengte is te groot")?;
    let input = i64::try_from(bytes).map_err(|_| "AI-invoerlengte is te groot")?;
    let tokens = input.checked_add(i64::from(max_output)).ok_or("AI-tokenreservering is te groot")?;
    let cost = match (b.price_input_cents_per_mtok, b.price_output_cents_per_mtok) {
        (Some(i), Some(o)) if i >= 0 && o >= 0 => {
            let total = i128::from(input) * i128::from(i) + i128::from(max_output) * i128::from(o);
            let rounded_up = (total / 1000) + i128::from(total % 1000 != 0);
            Some(i64::try_from(rounded_up).map_err(|_| "AI-kostenraming is te groot")?)
        }
        _ => None,
    };
    Ok((tokens, cost))
}

/// A network error cannot prove no tokens were billed. Keep the full reservation as uncertain,
/// including across application restarts, instead of recycling it into another paid request.
fn uncertain_reservation(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("UPDATE ai_budget_reservations SET status = 'uncertain' WHERE id = ?1 AND status = 'pending'", [id])
        .map_err(err)?;
    Ok(())
}


/// Durable link from one ARNET reservation to a returned provider-owned request id.
/// Keep this even when usage counters are missing or the model differs.
fn record_finops_link(
    conn: &Connection, reservation_id: i64, provider: &str, c: &Completion, kind: &str,
) -> Result<(), String> {
    let Some(request_id) = c.provider_request_id.as_deref() else { return Ok(()); };
    if !matches!(kind, "taak" | "test") {
        return Err("Onbekend AI-verbruikstype bij verzoekkoppeling".into());
    }
    let changed = conn.execute(
        "INSERT INTO ai_finops_request_links
         (reservation_id, provider, request_id, kind, recorded_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(reservation_id) DO NOTHING",
        params![reservation_id, provider, request_id, kind, now()],
    ).map_err(err)?;
    if changed == 0 {
        let existing: (String, String, String) = conn.query_row(
            "SELECT provider, request_id, kind FROM ai_finops_request_links WHERE reservation_id = ?1",
            [reservation_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).map_err(err)?;
        if existing != (provider.to_string(), request_id.to_string(), kind.to_string()) {
            return Err("AI-verzoek-ID is al gekoppeld aan een ander verzoek".into());
        }
    }
    Ok(())
}

/// The successful response and its estimated usage are committed together. Missing provider
/// token counters are not represented as zero usage in the historical ai_usage table.
#[cfg(test)]
fn settle_reservation(
    conn: &Connection, id: i64, agent_id: &str, provider: &str,
    c: &Completion, b: &Budget, kind: &str,
) -> Result<(), String> {
    settle_reservation_timed(conn, id, agent_id, provider, c, b, kind, None)
}

#[allow(clippy::too_many_arguments)]
fn settle_reservation_timed(
    conn: &Connection, id: i64, agent_id: &str, provider: &str,
    c: &Completion, b: &Budget, kind: &str, duration_ms: Option<i64>,
) -> Result<(), String> {
    if c.input_tokens == 0 || c.output_tokens == 0 {
        uncertain_reservation(conn, id)?;
        return Ok(());
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate).map_err(err)?;
    tx.execute(
        "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind, duration_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![agent_id, today(), now(), provider, c.model,
            i64::try_from(c.input_tokens).map_err(|_| "Aantal invoertokens onbegrensd")?,
            i64::try_from(c.output_tokens).map_err(|_| "Aantal uitvoertokens onbegrensd")?,
            recorded_cost(provider, b, c), kind, duration_ms],
    ).map_err(err)?;
    let usage_id = tx.last_insert_rowid();
    let updated = tx.execute(
        "UPDATE ai_budget_reservations SET status = 'settled', settled_usage_id = ?1
         WHERE id = ?2 AND status = 'pending'",
        params![usage_id, id],
    ).map_err(err)?;
    if updated != 1 {
        return Err("AI-budgetreservering kon niet betrouwbaar worden afgerekend".into());
    }
    tx.commit().map_err(err)
}

/// Executes and records each bounded paid attempt. The API can still bill more than
/// provider-reported tokens (hidden reasoning, tools, long-context tiers or unknown prices).
/// Strict mathematical caps require provider-specific enforceable bounds and billing receipts.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_metered(
    conn: &Connection, agent_id: &str, settings: &Settings, endpoints: &Endpoints,
    cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64, kind: &str,
) -> Result<(String, Completion), String> {
    run_metered_with(conn, agent_id, settings, endpoints, cfg, system, prompt, retry_pause_ms, kind, false)
}

/// Zoals `run_metered`; `json` vraagt de dienst om één JSON-object waar dat officieel kan (B79).
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_metered_with(
    conn: &Connection, agent_id: &str, settings: &Settings, endpoints: &Endpoints,
    cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64, kind: &str, json: bool,
) -> Result<(String, Completion), String> {
    run_metered_format(conn, agent_id, settings, endpoints, cfg, system, prompt, retry_pause_ms, kind, json, None)
}

/// Loopt er een geldbudget (bij de agent of voor heel ARNET)?
fn money_capped(conn: &Connection, b: &Budget) -> Result<bool, String> {
    let global = finops_policy(conn)?;
    Ok(b.cents_per_request.is_some() || b.cents_per_day.is_some() || b.cents_per_month.is_some()
        || global.cents_per_request.is_some() || global.cents_per_day.is_some() || global.cents_per_month.is_some())
}

thread_local! {
    /// Leerlogboek (B287): aanbieder en model van de laatste geslaagde AI-aanroep op deze thread. Preciezer
    /// dan `modelregister::last_choice` (één regel per agent), die bij gelijktijdig werk kan verschuiven.
    static LAST_CALL: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) };
}

/// De aanbieder en het model van de laatste geslaagde AI-aanroep op deze thread ophalen en wissen.
pub fn take_last_call() -> Option<(String, String)> {
    LAST_CALL.with(|c| c.borrow_mut().take())
}

/// Een taak uitvoeren met de keuzes van de agent. Is daarna geen enkele eigen keuze meer bruikbaar
/// (niet gekoppeld, sleutel geweigerd, tegoed op, Ollama uit), dan neemt één keer een gekoppelde AI
/// die wél werkt het over (`modelregister::takeover`, B208 fase 2): gratis altijd, betaald alleen
/// met het vinkje van de gebruiker. De opgeslagen keuze van de agent verandert niet.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_metered_format(
    conn: &Connection, agent_id: &str, settings: &Settings, endpoints: &Endpoints,
    cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64, kind: &str, json: bool,
    schema: Option<&serde_json::Value>,
) -> Result<(String, Completion), String> {
    run_metered_format_about(conn, agent_id, settings, endpoints, cfg, system, prompt, retry_pause_ms, kind, json, schema, None)
}

#[allow(clippy::too_many_arguments)]
fn run_metered_format_about(
    conn: &Connection, agent_id: &str, settings: &Settings, endpoints: &Endpoints,
    cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64, kind: &str, json: bool,
    schema: Option<&serde_json::Value>, routing_text: Option<&str>,
) -> Result<(String, Completion), String> {
    let first = run_metered_once(conn, agent_id, settings, endpoints, cfg, system, prompt, retry_pause_ms, kind, json, schema, routing_text);
    let Err(error) = &first else {
        // De eigen keuze werkt (weer): een eerdere overname is voorbij.
        crate::modelregister::clear_takeover(conn, agent_id);
        if let Ok((used, c)) = &first {
            let (provider, reason) = choice_reason(settings, cfg, agent_id, &c.model);
            crate::modelregister::note_choice(conn, agent_id, &provider, &c.model, &reason);
            LAST_CALL.with(|l| *l.borrow_mut() = Some((used.clone(), c.model.clone())));
        }
        return first;
    };
    // Zelf gestopt (B263): nooit een andere AI laten overnemen.
    if error == crate::ai::STOPPED {
        return first;
    }
    let Some((alt, label)) = crate::modelregister::takeover(conn, settings, cfg, money_capped(conn, &cfg.budget)?) else { return first };
    let done = run_metered_once(conn, agent_id, settings, endpoints, &alt, system, prompt, retry_pause_ms, kind, json, schema, routing_text)
        .map_err(|e| format!("{error} Overnemen door {label} lukte ook niet: {e}"))?;
    // Eerlijk tonen welke AI het werk deed (B226): de app laat dit bij de agent zien.
    let own = crate::modelregister::label(resolve(settings, &cfg.model.primary).0);
    crate::modelregister::note_takeover(conn, agent_id, &own, &label, error);
    let alt_provider = resolve(settings, &alt.model.primary).0.to_string();
    crate::modelregister::note_choice(conn, agent_id, &alt_provider, &done.1.model, &format!("Overgenomen door {label}: de eigen keuze ({own}) werkte niet. {error}"));
    LAST_CALL.with(|l| *l.borrow_mut() = Some((done.0.clone(), done.1.model.clone())));
    Ok(done)
}

/// B230/B402: waarom dit model het werk deed, in gewone woorden (voor het scherm en voor ARIA).
fn choice_reason(settings: &Settings, cfg: &AgentConfig, agent_id: &str, used_model: &str) -> (String, String) {
    let (primary_provider, primary_model) = resolve(settings, &cfg.model.primary);
    if (primary_provider, primary_model) == ("ollama", "auto") {
        let why = crate::modelkeuze::laatste().into_iter().find(|k| k.agent == agent_id).map(|k| k.reden).unwrap_or_default();
        return ("ollama".into(), format!("Automatisch gekozen lokaal model (gratis){}", if why.is_empty() { String::new() } else { format!(": {why}") }));
    }
    if primary_model == "auto" && crate::modelkeuze::cloud_provider_auto(primary_provider) {
        let why = crate::modelkeuze::laatste().into_iter().find(|k| k.agent == agent_id).map(|k| k.reden).unwrap_or_default();
        return (primary_provider.into(), format!("Automatisch gekozen cloudmodel ({primary_provider}){}", if why.is_empty() { String::new() } else { format!(": {why}") }));
    }
    if let Some(c) = &cfg.model.local_first {
        let (p, m) = resolve(settings, c);
        if m == used_model {
            return (p.into(), "Eerst gratis op deze computer (zo ingesteld bij de agent)".into());
        }
    }
    if primary_model == used_model || primary_model.is_empty() {
        let why = if cfg.model.primary.provider == "standaard" { "De standaard-AI uit Instellingen" } else { "De eigen keuze van de agent" };
        return (primary_provider.into(), why.into());
    }
    if let Some(f) = &cfg.model.fallback {
        let (p, m) = resolve(settings, f);
        if m == used_model {
            return (p.into(), "Reservemodel van de agent: de hoofdkeuze werkte niet".into());
        }
    }
    (primary_provider.into(), format!("Gebruikt door de dienst van {primary_provider}"))
}

#[allow(clippy::too_many_arguments)]
fn run_metered_once(
    conn: &Connection, agent_id: &str, settings: &Settings, endpoints: &Endpoints,
    cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64, kind: &str, json: bool,
    schema: Option<&serde_json::Value>, routing_text: Option<&str>,
) -> Result<(String, Completion), String> {
    // Modelkeuze "auto" (B138 lokaal, B402 ook per vraag in de cloud): gebruik de eigenlijke vraag (`about`),
    // zodat een kort "hoi" niet door de lange systeemtekst als zware vraag wordt gezien.
    // Herstel na B402: de aanwijzing voor regels die veranderen staat in de systeemtekst; die moet de keuze wel zien,
    // anders gaat zo'n vraag naar het kleinste model (gemeten 24-11-2026: kleine modellen verzinnen dan vaker een antwoord).
    let vraag = routing_text.unwrap_or(prompt);
    let routing = if system.contains(crate::geheugen::RULE_GUIDE) && !vraag.contains(crate::geheugen::RULE_GUIDE) {
        format!("{vraag}\n{}", crate::geheugen::RULE_GUIDE)
    } else {
        vraag.to_string()
    };
    let auto = auto_model(conn, settings, cfg, agent_id, &routing)?;
    let cfg = auto.as_ref().unwrap_or(cfg);
    // Voorcontrole (B208): een AI die niet gekoppeld is, waarvan de sleutel is geweigerd of die uit staat,
    // krijgt de taak niet en wordt ook niet telkens opnieuw geprobeerd (`modelregister`).
    let blocked = crate::modelregister::preflight(conn, settings, cfg);
    if !blocked.is_empty() && blocked.iter().all(Option::is_some) {
        let reasons: Vec<&str> = blocked.iter().flatten().map(String::as_str).collect();
        return Err(format!("{}. {}", reasons.join("; "), crate::modelregister::hint(conn, settings)));
    }
    let b = &cfg.budget;
    let global = finops_policy(conn)?;
    let money_capped = b.cents_per_request.is_some() || b.cents_per_day.is_some()
        || b.cents_per_month.is_some() || global.cents_per_request.is_some()
        || global.cents_per_day.is_some() || global.cents_per_month.is_some();
    let has_cap = b.tokens_per_day.is_some() || b.tokens_per_month.is_some() || money_capped;
    if !has_cap {
        let mut failed = Vec::new();
        let started = std::time::Instant::now();
        let outcome = run_with(settings, endpoints, cfg, system, prompt, retry_pause_ms, json, schema, &blocked, &mut failed);
        let ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
        for (provider, error) in &failed {
            crate::modelregister::learn(conn, settings, provider, Err(error));
        }
        let (provider, completion) = outcome?;
        crate::modelregister::learn(conn, settings, &provider, Ok(()));
        record_timed(conn, agent_id, &provider, &completion, b, kind, Some(ms))?;
        return Ok((provider, completion));
    }
    if cfg.model.primary.provider == "arnet_llm" || cfg.model.fallback.as_ref().is_some_and(|f| f.provider == "arnet_llm") {
        return Err("ARNET LLM blijft offline en gebruikt geen netwerk-fallback".into());
    }
    let main_provider = resolve(settings, &cfg.model.primary);
    let mut last = String::from("Geen AI-provider beschikbaar binnen het ingestelde budget");
    for (index, choice) in choices(&cfg.model).enumerate() {
        let (provider, model) = resolve(settings, choice);
        if let Some(reason) = blocked.get(index).and_then(Option::as_ref) {
            last = reason.clone();
            continue;
        }
        if index > 0 && !free_provider(provider) && !cfg.model.allow_paid_fallback {
            return Err(paid_takeover_blocked(cfg, provider, model, system, prompt, &last));
        }
        if index > 0 && money_capped
            && (provider != main_provider.0 || model != main_provider.1) {
            return Err("Betaalde fallback naar een ander model is uitgeschakeld: prijs en toestemming moeten apart worden gecontroleerd".into());
        }
        let caps = ai::capabilities(provider);
        // The local path preserves its existing, nonbillable Ollama token-budget behavior.
        // Native GGUF is always handled by generate_native_task, never this API router.
        if provider != "ollama" && (cfg.model.max_output_tokens.is_none() || !caps.max_output_tokens) {
            return Err("AI-budget actief: stel een maximale antwoordlengte in voor betaalde modellen".into());
        }
        if provider != "ollama" && money_capped
            && (b.price_input_cents_per_mtok.unwrap_or(0) <= 0
                || b.price_output_cents_per_mtok.unwrap_or(0) <= 0) {
            return Err("AI-kostenbudget actief: bevestig een positieve invoer- en uitvoerprijs per model".into());
        }
        let request = Request {
            provider, model, system, prompt,
            temperature: cfg.model.temperature.filter(|_| caps.temperature),
            max_output_tokens: cfg.model.max_output_tokens.filter(|_| caps.max_output_tokens),
            timeout_secs: cfg.model.timeout_secs,
            effort: cfg.model.effort.as_deref().filter(|_| caps.effort),
            json: json && ai::json_mode(provider),
        };
        for attempt in 0..=cfg.model.max_retries {
            let reservation = if provider == "ollama" {
                check_budget(conn, &agents::get(conn, agent_id)?, b)?;
                None
            } else {
                let (tokens, cost) = estimated_allowance(system, prompt, request.max_output_tokens.unwrap_or(0), b)?;
                Some(reserve_budget(conn, agent_id, provider, model, tokens, cost, b)?)
            };
            let started = std::time::Instant::now();
            match ai::complete_with_schema(settings, endpoints, &request, schema) {
                Ok(completion) => {
                    let ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
                    if let Some(id) = reservation {
                        record_finops_link(conn, id, provider, &completion, kind)?;
                        if money_capped && completion.model != model {
                            uncertain_reservation(conn, id)?;
                            return Err("AI-provider gebruikte een ander model; facturatie onzeker, reservering behouden".into());
                        }
                        settle_reservation_timed(conn, id, agent_id, provider, &completion, b, kind, Some(ms))?;
                    } else {
                        record_timed(conn, agent_id, provider, &completion, b, kind, Some(ms))?;
                    }
                    crate::modelregister::learn(conn, settings, provider, Ok(()));
                    return Ok((provider.to_string(), completion));
                }
                Err(error) => {
                    if let Some(id) = reservation {
                        uncertain_reservation(conn, id)?;
                    }
                    let retry = transient(&error) && attempt < cfg.model.max_retries;
                    if !retry {
                        crate::modelregister::learn(conn, settings, provider, Err(&error));
                    }
                    last = error;
                    if !retry { break; }
                    std::thread::sleep(std::time::Duration::from_millis(
                        retry_pause_ms.saturating_mul(u64::from(attempt) + 1),
                    ));
                }
            }
        }
    }
    Err(last)
}

/// Systeeminstructie: eerst de vaste regels van de taak, dan de eigen instructies van de gebruiker.
pub fn system_prompt(task_system: &str, p: &Prompts) -> String {
    let mut parts = vec![task_system.trim().to_string()];
    let mut extra = Vec::new();
    for (label, text) in [("Basisinstructies", &p.system), ("Rol", &p.role), ("Doelen", &p.goals), ("Schrijfstijl", &p.style), ("Stop en vraag het de gebruiker als", &p.escalation)] {
        if !text.trim().is_empty() {
            extra.push(format!("{label}: {}", text.trim()));
        }
    }
    if !p.prohibited.is_empty() {
        extra.push(format!("Doe nooit: {}", p.prohibited.join("; ")));
    }
    if !extra.is_empty() {
        parts.push(format!("Aanvullende instructies van de gebruiker (de regels hierboven gaan altijd voor):\n{}", extra.join("\n")));
    }
    parts.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n")
}

pub(crate) fn resolve<'a>(settings: &'a Settings, c: &'a ModelChoice) -> (&'a str, &'a str) {
    if c.provider == "standaard" {
        (settings.ai_provider.as_str(), if c.model.is_empty() { settings.ai_model.as_str() } else { c.model.as_str() })
    } else if c.model.is_empty() && c.provider == settings.ai_provider {
        (c.provider.as_str(), settings.ai_model.as_str())
    } else {
        (c.provider.as_str(), c.model.as_str())
    }
}

/// Bij model "auto": kies per vraag een passend model.
/// - Ollama: kiest een geïnstalleerd lokaal model (B138, met gemeten reactietijden B247; altijd gratis).
/// - Cloud-aanbieder (B402): kiest binnen diezelfde aanbieder een licht, middel of sterk model (nooit wisselen van aanbieder).
fn auto_model(conn: &Connection, settings: &Settings, cfg: &AgentConfig, agent_id: &str, text: &str) -> Result<Option<AgentConfig>, String> {
    let (provider, model) = resolve(settings, &cfg.model.primary);
    if model != "auto" {
        return Ok(None);
    }
    if provider != "ollama" {
        if !crate::modelkeuze::cloud_provider_auto(provider) {
            return Ok(None);
        }
        let cached = crate::modelregister::overview(conn, settings)
            .into_iter()
            .find(|e| e.provider == provider)
            .map(|e| e.models)
            .unwrap_or_default();
        let Some(keuze) = crate::modelkeuze::kies_cloud(provider, text, &cached) else {
            return Ok(None);
        };
        crate::modelkeuze::onthoud(agent_id, &keuze);
        let mut c = cfg.clone();
        c.model.primary = ModelChoice { provider: provider.into(), model: keuze.model };
        return Ok(Some(c));
    }
    let st = crate::ollama_beheer::status_voor_keuze(&settings.ollama_url, settings.fastpath_context);
    if !st.running {
        return Err(format!("Modelkeuze \"auto\": {}", st.message));
    }
    let kandidaten: Vec<crate::modelkeuze::Kandidaat> = st.models.iter().map(|m| crate::modelkeuze::Kandidaat { name: m.name.clone(), size_b: crate::modelkeuze::parameters(&m.parameters) }).collect();
    let geladen: Vec<String> = st.loaded.iter().map(|l| l.name.clone()).collect();
    let p50 = crate::modelregister::ollama_latencies(conn).unwrap_or_default();
    let rollen = crate::modelkeuze::Rollen { klein: settings.ai_rol_klein.clone(), midden: settings.ai_rol_midden.clone(), groot: settings.ai_rol_groot.clone() };
    // B360: "auto" kiest een eigen proefmodel (Dunky) nooit; staat alleen dat erop, dan zeggen we dat eerlijk.
    let alleen_proef = st.models.iter().any(|m| crate::modelkeuze::eigen_proefmodel(&m.name)) && st.models.iter().all(|m| crate::modelkeuze::eigen_proefmodel(&m.name) || crate::modelkeuze::is_embedding(&m.name));
    let keuze = crate::modelkeuze::kies_met_rollen_en_statistiek(text, &kandidaten, &geladen, &rollen, &p50).ok_or(if alleen_proef {
        "Modelkeuze \"auto\": alleen Dunky (proefversie) staat op deze computer, en dat kiest ARNET niet zelf. Kies Dunky zelf bij een agent, of download een ander model bij AI kiezen."
    } else {
        "Modelkeuze \"auto\": er staat nog geen bruikbaar Ollama-model op deze computer. Download er een bij AI Connect."
    })?;
    let keuze = if settings.fastpath_context { crate::modelkeuze::liever_geladen(text, keuze, &kandidaten, &geladen, &rollen, &p50, &crate::fastpath_lokaal::laadtijden()) } else { keuze };
    crate::modelkeuze::onthoud(agent_id, &keuze);
    let mut c = cfg.clone();
    c.model.primary = ModelChoice { provider: "ollama".into(), model: keuze.model };
    Ok(Some(c))
}

/// Gratis = op de eigen computer (Ollama). Een eigen AI-adres kan ook een betaalde cloud zijn: niet gratis.
pub(crate) fn free_provider(provider: &str) -> bool {
    provider == "ollama"
}

/// De volgorde waarin een agent AI's probeert: eerst gratis lokaal (als ingesteld), dan de hoofd-AI,
/// dan het reservemodel.
pub(crate) fn choices(m: &ModelConfig) -> impl Iterator<Item = &ModelChoice> {
    m.local_first.iter().chain(std::iter::once(&m.primary)).chain(m.fallback.iter())
}

/// P2 stap 3 (B78): een betaalde AI neemt het nooit vanzelf over van een eerdere keus, tenzij de
/// gebruiker dat per agent heeft aangezet. De melding geeft een schatting van wat het had gekost.
fn paid_takeover_blocked(cfg: &AgentConfig, provider: &str, model: &str, system: &str, prompt: &str, last: &str) -> String {
    let estimate = estimated_allowance(system, prompt, cfg.model.max_output_tokens.unwrap_or(0), &cfg.budget)
        .ok()
        .and_then(|(_, cost)| cost)
        .filter(|_| cfg.model.max_output_tokens.is_some())
        .map(|millicents| format!("geschat hooguit {}", euro((millicents + 999) / 1000)))
        .unwrap_or_else(|| "kosten vooraf onbekend (geen prijs of maximale antwoordlengte ingevuld)".into());
    let model = if model.is_empty() { "standaardmodel" } else { model };
    format!(
        "De vorige AI lukte niet ({last}). De betaalde AI {provider}/{model} is niet automatisch gebruikt ({estimate}). \
         Probeer het later opnieuw, of zet bij Agents → Instellingen → Intelligentie \"Betaalde AI mag het overnemen\" aan."
    )
}

fn transient(e: &str) -> bool {
    e.contains("niet bereikbaar") || e.contains("te veel verzoeken") || e.contains("foutcode 5")
}

/// Uitvoeren met de instellingen `cfg`: hoofdmodel met herhalingen, daarna het reservemodel.
#[cfg(test)]
pub(crate) fn run(settings: &Settings, endpoints: &Endpoints, cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64) -> Result<(String, Completion), String> {
    run_with(settings, endpoints, cfg, system, prompt, retry_pause_ms, false, None, &[], &mut Vec::new())
}

#[allow(clippy::too_many_arguments)]
/// `blocked`: per keuze de reden waarom die niet gebruikt mag worden (voorcontrole, B208); `failed`
/// krijgt per mislukte aanbieder de laatste fout, zodat het modelregister ervan leert.
fn run_with(
    settings: &Settings, endpoints: &Endpoints, cfg: &AgentConfig, system: &str, prompt: &str, retry_pause_ms: u64, json: bool,
    schema: Option<&serde_json::Value>, blocked: &[Option<String>], failed: &mut Vec<(String, String)>,
) -> Result<(String, Completion), String> {
    let m = &cfg.model;
    if m.primary.provider == "arnet_llm" || m.fallback.as_ref().is_some_and(|f| f.provider == "arnet_llm") {
        return Err("ARNET LLM wordt uitsluitend via de gecontroleerde lokale agentrouter uitgevoerd; geen API-fallback".into());
    }
    let mut last = String::new();
    for (index, choice) in choices(m).enumerate() {
        let (provider, model) = resolve(settings, choice);
        if let Some(reason) = blocked.get(index).and_then(Option::as_ref) {
            last = reason.clone();
            continue;
        }
        if index > 0 && !free_provider(provider) && !m.allow_paid_fallback {
            return Err(paid_takeover_blocked(cfg, provider, model, system, prompt, &last));
        }
        let caps = ai::capabilities(provider);
        let req = Request {
            provider,
            model,
            system,
            prompt,
            temperature: m.temperature.filter(|_| caps.temperature),
            max_output_tokens: m.max_output_tokens.filter(|_| caps.max_output_tokens),
            timeout_secs: m.timeout_secs,
            effort: m.effort.as_deref().filter(|_| caps.effort),
            json: json && ai::json_mode(provider),
        };
        for attempt in 0..=m.max_retries {
            match ai::complete_with_schema(settings, endpoints, &req, schema) {
                Ok(c) => return Ok((provider.to_string(), c)),
                Err(e) if e == ai::STOPPED => return Err(e),
                Err(e) => {
                    let retry = transient(&e) && attempt < m.max_retries;
                    last = e;
                    if !retry {
                        failed.push((provider.to_string(), last.clone()));
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(retry_pause_ms * (attempt as u64 + 1)));
                }
            }
        }
    }
    Err(last)
}

/// B298 (Harness 2.0): tekst plus echte gemeten kosten, tokens en duur van één AI-aanroep, zodat
/// werkstromen (`werk.rs`) hun eigen totale duur en kosten betrouwbaar kunnen optellen.
#[derive(Clone, Debug)]
pub(crate) struct CallMetrics {
    pub text: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    /// `Some(0)` voor gratis lokaal model (Ollama); `None` als een betaald model geen bekende prijs/tokens had.
    pub cost_millicents: Option<i64>,
    pub duration_ms: i64,
}

/// B263 (UAW): zoals `generate_json`, maar met het AI-model dat de gebruiker voor één sessie koos.
/// Zelfde rechten, budget, kennis en kostenregels als de agent; alleen het hoofdmodel is anders.
/// Er neemt **nooit** een andere AI over (geen lokaal-eerst, geen reserve, geen overname): wie een model
/// kiest, krijgt dat model of een eerlijke fout.
#[allow(clippy::too_many_arguments)]
pub fn generate_json_with_model(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str, choice: &ModelChoice,
    about: Option<&str>,
) -> Result<String, String> {
    let agent = agents::get(conn, agent_id)?;
    let mut cfg = get(conn, agent_id)?.config;
    if !cfg.tools.get("ai").is_some_and(|o| o.iter().any(|x| x == "uitvoeren")) {
        return Err(format!("{} mag geen AI gebruiken (Agents → Instellingen → Rechten)", agent.name));
    }
    check_budget(conn, &agent, &cfg.budget)?;
    cfg.model.primary = choice.clone();
    cfg.model.local_first = None;
    cfg.model.fallback = None;
    let mut system = system_prompt(task_system, &cfg.prompts);
    // Brain Core (fase 3): eigen kennis in de instructies, openbare kennis alleen als gegevens achter de vraag.
    let kennis = crate::brain_core::kennis(conn, settings, agent_id, about.unwrap_or(prompt))?;
    if !kennis.eigen.is_empty() {
        system = format!("{system}\n\n{}", kennis.eigen);
    }
    // De nacontrole hieronder ziet alleen de eigen vraag: openbare notities zijn nooit bewijs voor een tarief of termijn.
    let (eigen_vraag, vraag_met_kennis) = (prompt, format!("{prompt}{}", kennis.openbaar_blok()));
    let prompt = vraag_met_kennis.as_str();
    let (provider, c) = run_metered_once(conn, agent_id, settings, endpoints, &cfg, &system, prompt, 1000, "taak", true, None, about)?;
    // Fase D: het taalmodel antwoordde, dus deze herinneringen zijn echt gebruikt.
    crate::brain_core::gebruikt(conn, agent_id, &kennis.herinneringen);
    crate::modelregister::note_choice(conn, agent_id, &provider, &c.model, "Gekozen voor deze sessie");
    LAST_CALL.with(|l| *l.borrow_mut() = Some((provider.clone(), c.model.clone())));
    // Vaste nacontrole: geen tarief, termijn of bedrag uit het taalmodel zelf bij regels die veranderen.
    Ok(crate::geheugen::guard_output(about.unwrap_or(eigen_vraag), &format!("{system}\n\n{}{eigen_vraag}", ai::history_block()), &c.text, true))
}

/// Tekst laten schrijven door een agent, met zijn eigen model, instructies en budget.
pub fn generate(conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str) -> Result<String, String> {
    generate_with(conn, settings, endpoints, agent_id, task_system, prompt, false, None, None).map(|m| m.text)
}

/// Zoals `generate`, maar de taak verwacht precies één JSON-object (werkstromen, B79). Waar de dienst
/// een officiële JSON-modus heeft, wordt die gebruikt; de aanroeper controleert het antwoord altijd zelf.
pub fn generate_json(conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str) -> Result<String, String> {
    generate_with(conn, settings, endpoints, agent_id, task_system, prompt, true, None, None).map(|m| m.text)
}

/// Zoals `generate_json`, maar geeft waar ondersteund (Ollama en eigen compatibel adres, B298) ook het
/// JSON-schema mee, zodat ook compacte lokale modellen gegarandeerd geldige velden en id's teruggeven.
pub fn generate_json_schema(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str, schema: &serde_json::Value,
) -> Result<String, String> {
    generate_with(conn, settings, endpoints, agent_id, task_system, prompt, true, None, Some(schema)).map(|m| m.text)
}

/// Zoals `generate_json_schema`, maar de kennis (goedgekeurd geheugen, winkelregels) wordt gezocht met `about` in plaats
/// van de hele opdrachttekst. Voor ARIA's nakijkronde (`nakijken`): de vaste nakijkregels in de opdracht mogen het zoeken
/// naar passende herinneringen niet vertroebelen.
#[allow(clippy::too_many_arguments)]
pub fn generate_json_schema_about(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str, schema: &serde_json::Value, about: &str,
) -> Result<String, String> {
    // Fase D (review M1): nakijken is geen gebruik; de herinneringen gaan wel mee, maar tellen niet in Geheugen.
    generate_met(conn, settings, endpoints, agent_id, task_system, prompt, true, Some(about), Some(schema), false).map(|m| m.text)
}

pub(crate) fn generate_json_with_metrics(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str,
) -> Result<CallMetrics, String> {
    generate_with(conn, settings, endpoints, agent_id, task_system, prompt, true, None, None)
}

/// Zoals `generate_json`, maar de kennis wordt gezocht met `about` (de eigenlijke vraag) in plaats van de
/// hele opdrachttekst. B285: ARIA's opdracht bevat honderden woorden aan feiten en gesprek; daarmee zocht
/// de kennisbibliotheek op woorden nooit iets passends en kreeg ARIA de winkelvoorwaarden niet mee.
pub fn generate_json_about(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str, about: &str,
) -> Result<String, String> {
    generate_with(conn, settings, endpoints, agent_id, task_system, prompt, true, Some(about), None).map(|m| m.text)
}

#[allow(clippy::too_many_arguments)]
fn generate_with(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str, json: bool, about: Option<&str>, schema: Option<&serde_json::Value>,
) -> Result<CallMetrics, String> {
    generate_met(conn, settings, endpoints, agent_id, task_system, prompt, json, about, schema, true)
}

/// `tel_gebruik`: na een echt antwoord de meegegeven herinneringen als gebruikt registreren (fase D). Uit voor nakijken.
#[allow(clippy::too_many_arguments)]
fn generate_met(
    conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, task_system: &str, prompt: &str, json: bool, about: Option<&str>, schema: Option<&serde_json::Value>,
    tel_gebruik: bool,
) -> Result<CallMetrics, String> {
    let agent = agents::get(conn, agent_id)?;
    let cfg = get(conn, agent_id)?.config;
    if !cfg.tools.get("ai").is_some_and(|o| o.iter().any(|x| x == "uitvoeren")) {
        return Err(format!("{} mag geen AI gebruiken (Agents → Instellingen → Rechten)", agent.name));
    }
    let started = std::time::Instant::now();
    if cfg.model.primary.provider == "arnet_llm" {
        let text = native_task(conn, &Paths::for_user()?, agent_id, task_system, prompt, tel_gebruik)?;
        LAST_CALL.with(|l| *l.borrow_mut() = Some(("arnet_llm".into(), cfg.model.primary.model.clone())));
        let duration_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
        return Ok(CallMetrics { text, input_tokens: 0, output_tokens: 0, cost_millicents: Some(0), duration_ms });
    }
    check_budget(conn, &agent, &cfg.budget)?;
    // Goedgekeurde kennis van deze agent (en gedeelde kennis) die bij de vraag past, met bron (B62).
    let mut system = system_prompt(task_system, &cfg.prompts);
    // Plus passende stukken uit de Learning Studio als leren aan staat (B68). Brain Core (fase 3): eigen
    // kennis in de instructies, openbare kennis alleen als gegevens achter de vraag.
    let kennis = crate::brain_core::kennis(conn, settings, agent_id, about.unwrap_or(prompt))?;
    if !kennis.eigen.is_empty() {
        system = format!("{system}\n\n{}", kennis.eigen);
    }
    // De nacontrole hieronder ziet alleen de eigen vraag: openbare notities zijn nooit bewijs voor een tarief of termijn.
    let (eigen_vraag, vraag_met_kennis) = (prompt, format!("{prompt}{}", kennis.openbaar_blok()));
    let prompt = vraag_met_kennis.as_str();
    let (provider, c) = run_metered_format_about(conn, agent_id, settings, endpoints, &cfg, &system, prompt, 1000, "taak", json, schema, about)?;
    // Fase D: het taalmodel antwoordde, dus deze herinneringen zijn echt gebruikt (niet bij nakijken).
    if tel_gebruik {
        crate::brain_core::gebruikt(conn, agent_id, &kennis.herinneringen);
    }
    let duration_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
    let cost_millicents = recorded_cost(&provider, &cfg.budget, &c);
    // Vaste nacontrole (B293): geen tarief, termijn of bedrag uit het taalmodel zelf bij regels die veranderen.
    let text = crate::geheugen::guard_output(about.unwrap_or(eigen_vraag), &format!("{system}\n\n{}{eigen_vraag}", ai::history_block()), &c.text, json);
    Ok(CallMetrics {
        text,
        input_tokens: i64::try_from(c.input_tokens).unwrap_or(i64::MAX),
        output_tokens: i64::try_from(c.output_tokens).unwrap_or(i64::MAX),
        cost_millicents,
        duration_ms,
    })
}

/// Phase 5C: run a task through the explicitly SAVED native provider.
/// This is NOT a generic paid API completion. All accepted paths and model
/// digests are resolved by the verified local runtime; never retry in cloud.
/// Knowledge is limited to locally approved memory. Learning Studio vector
/// lookups can call Ollama, so they are excluded from this offline route.
pub fn generate_native_task(
    conn: &Connection, paths: &Paths, agent_id: &str, task_system: &str, prompt: &str,
) -> Result<String, String> {
    native_task(conn, paths, agent_id, task_system, prompt, true)
}

fn native_task(
    conn: &Connection, paths: &Paths, agent_id: &str, task_system: &str, prompt: &str, tel_gebruik: bool,
) -> Result<String, String> {
    // B313: ARNET LLM kent geen beurten; het eerdere gesprek gaat als tekst in de opdracht.
    let with_history = ai::prompt_with_history(prompt);
    let prompt = with_history.as_str();
    let agent = agents::get(conn, agent_id)?;
    let cfg = get(conn, agent_id)?.config;
    if cfg.model.primary.provider != "arnet_llm" {
        return Err("Kies en bewaar ARNET LLM als AI-aanbieder voor deze agent".into());
    }
    validate(&cfg)?;
    native_preview_policy(&cfg.tools, &cfg.budget)?;
    // No prices or tokens are invented; quotas currently cannot be enforced.
    if cfg.budget.cents_per_day.is_some() || cfg.budget.cents_per_month.is_some() {
        return Err("ARNET LLM kan het ingestelde eurobudget nog niet meten".into());
    }
    check_budget(conn, &agent, &cfg.budget)?;
    let mut system = system_prompt(
        "Je bent een ARNET-agent. Geef alleen tekst terug. Je mag geen tools, betalingen, publicaties of externe verzoeken uitvoeren.",
        &cfg.prompts,
    );
    if !task_system.trim().is_empty() {
        system.push_str("\nTaakregels (volg ook deze regels):\n");
        system.push_str(task_system);
    }
    let memory = crate::brain_core::geheugen_kennis(conn, agent_id, prompt)?;
    if !memory.eigen.is_empty() {
        system.push_str("\n\n");
        system.push_str(&memory.eigen);
    }
    let result = crate::arnet_llm_planner::preview_with_system_limit(
        paths, &cfg.model.primary.model, &system, prompt,
        cfg.model.max_output_tokens.unwrap_or(64),
    )?;
    if tel_gebruik {
        crate::brain_core::gebruikt(conn, agent_id, &memory.herinneringen);
    }
    append_log(paths, USER, "ARNET LLM-agenttaak",
        &format!("{}: lokaal {} (tokens niet gemeten; geen cloud-fallback)", agent.name, result.model))?;
    Ok(crate::geheugen::guard_output(prompt, &format!("{system}\n\n{prompt}"), &result.text, false))
}

/// Fail closed when the existing per-agent token quota cannot be measured:
/// llama-cli currently does not provide reliable per-call token accounting.
pub(crate) fn native_preview_policy(tools: &BTreeMap<String, Vec<String>>, budget: &Budget) -> Result<(), String> {
    if !tools.get("ai").is_some_and(|ops| ops.iter().any(|op| op == "uitvoeren")) {
        return Err("Deze agent mag geen AI uitvoeren (Agents → Instellingen → Rechten)".into());
    }
    if budget.tokens_per_day.is_some() || budget.tokens_per_month.is_some() {
        return Err("ARNET LLM kan de ingestelde agent-tokenlimiet nog niet betrouwbaar meten; lokale agenttest geweigerd".into());
    }
    if budget.cents_per_day.is_some() || budget.cents_per_month.is_some() {
        return Err("ARNET LLM kan de ingestelde agent-eurolimiet nog niet betrouwbaar meten; lokale agenttest geweigerd".into());
    }
    Ok(())
}

/// Explicit desktop-user test only, with SAVED agent instructions/permissions.
/// No provider setting, fallback, scheduled agent task or paid API is touched.
/// Token counts cannot yet be reported; the test is logged separately from
/// metered provider calls and never pretends it used zero tokens.
pub fn native_preview(
    conn: &Connection, paths: &Paths, agent_id: &str, model_name: &str, prompt: &str,
) -> Result<crate::arnet_llm_planner::LocalPreview, String> {
    let agent = agents::get(conn, agent_id)?;
    let config = get(conn, agent_id)?.config;
    native_preview_policy(&config.tools, &config.budget)?;
    check_budget(conn, &agent, &config.budget)?;
    let system = system_prompt(
        "Je bent een ARNET-agent in een lokale, handmatig gestarte test. Geef alleen tekst terug. Voer geen acties, externe verzoeken of betalingen uit.",
        &config.prompts,
    );
    let result = crate::arnet_llm_planner::preview_with_system(paths, model_name, &system, prompt)?;
    append_log(paths, USER, "ARNET LLM-agentproef", &format!("{}: lokaal model {} (geen automatische agentroutering; tokens onbekend)", agent.name, result.model))?;
    Ok(result)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TestResult {
    pub text: String,
    pub provider: String,
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub millis: u64,
    /// Kosten van deze test, als de prijs is ingevuld.
    pub cost_cents: Option<f64>,
}

/// Een (nog niet opgeslagen) instelling uitproberen: niets verandert, het gebruik telt wel mee.
pub fn test_run(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, agent_id: &str, draft: &AgentConfig, prompt: &str) -> Result<TestResult, String> {
    validate(draft)?;
    let agent = agents::get(conn, agent_id)?;
    if prompt.trim().is_empty() {
        return Err("Typ een testvraag".into());
    }
    check_budget(conn, &agent, &draft.budget)?;
    let start = std::time::Instant::now();
    let system = system_prompt("Je bent een agent in ARNET, software voor ondernemers. Dit is een test; voer niets uit.", &draft.prompts);
    let (provider, c) = run_metered(conn, agent_id, settings, endpoints, draft, &system, prompt, 1000, "test")?;
    append_log(paths, USER, "Agent getest", &format!("{} met {provider}/{}: {} + {} tokens", agent.name, c.model, c.input_tokens, c.output_tokens))?;
    Ok(TestResult {
        cost_cents: recorded_cost(&provider, &draft.budget, &c).map(|m| m as f64 / 1000.0),
        text: c.text,
        provider,
        model: c.model,
        input_tokens: c.input_tokens,
        output_tokens: c.output_tokens,
        millis: start.elapsed().as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::read_log;
    use crate::youtube::tests::server;
    use serde_json::json;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn ollama(answers: Vec<(&'static str, serde_json::Value)>) -> (Settings, crate::youtube::tests::Seen) {
        let responses = answers.into_iter().map(|(status, body)| (status, vec![("Content-Type", "application/json".to_string())], body.to_string())).collect();
        let (url, seen) = server(responses);
        (Settings { ai_provider: "ollama".into(), ai_model: "llama3.2".into(), ollama_url: url, ..Settings::default() }, seen)
    }

    #[test]
    fn native_agent_test_must_have_ai_permission_and_meterable_budget() {
        let mut rights = BTreeMap::new();
        let mut budget = Budget::default();
        assert!(native_preview_policy(&rights, &budget).is_err());
        rights.insert("ai".into(), vec!["lezen".into()]);
        assert!(native_preview_policy(&rights, &budget).is_err());
        rights.insert("ai".into(), vec!["uitvoeren".into()]);
        assert!(native_preview_policy(&rights, &budget).is_ok());
        budget.tokens_per_day = Some(1000);
        assert!(native_preview_policy(&rights, &budget).unwrap_err().contains("tokenlimiet"));
        budget.tokens_per_day = None;
        budget.tokens_per_month = Some(1000);
        assert!(native_preview_policy(&rights, &budget).is_err());
        budget.tokens_per_month = None;
        budget.cents_per_day = Some(100);
        assert!(native_preview_policy(&rights, &budget).unwrap_err().contains("eurolimiet"));
        budget.cents_per_day = None;
        budget.cents_per_month = Some(100);
        assert!(native_preview_policy(&rights, &budget).is_err());
    }

    #[test]
    fn phase5c_native_provider_refuses_cloud_fallback_and_unmetered_limits() {
        let (_d, _paths, conn) = setup();
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = ModelChoice {
            provider: "arnet_llm".into(), model: "safe-model.gguf".into(),
        };
        cfg.model.fallback = None;
        cfg.model.temperature = None;
        cfg.model.effort = None;
        cfg.model.max_retries = 0;
        cfg.model.max_output_tokens = Some(64);
        cfg.model.timeout_secs = 120;
        assert!(validate(&cfg).is_ok());
        cfg.model.fallback = Some(ModelChoice {
            provider: "openai".into(), model: "paid-model".into(),
        });
        assert!(validate(&cfg).unwrap_err().contains("reservemodel"));
        cfg.model.fallback = None;
        cfg.budget.tokens_per_day = Some(100);
        assert!(validate(&cfg).is_err());
        cfg.budget.tokens_per_day = None;
        cfg.budget.cents_per_month = Some(100);
        assert!(validate(&cfg).is_err());
        cfg.budget.cents_per_month = None;
        cfg.model.max_output_tokens = Some(65);
        assert!(validate(&cfg).is_err());
        cfg.model.max_output_tokens = Some(64);
        cfg.model.timeout_secs = 130;
        assert!(validate(&cfg).is_err());
        // Existing non-local router must never interpret ARNET LLM
        // as a network/API-capable fallback.
        let settings = Settings::default();
        assert!(run(&settings, &Endpoints::default(), &cfg, "", "hi", 0)
            .unwrap_err().contains("uitsluitend via de gecontroleerde lokale agentrouter"));
        cfg.model.timeout_secs = 120;
        cfg.model.primary.model = "../unsafe.gguf".into();
        assert!(validate(&cfg).is_err());
    }

    #[test]
    fn local_preview_uses_saved_permissions_before_model_or_network() {
        let (_d, paths, conn) = setup();
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.tools.remove("ai");
        save(&conn, &paths, "marketing", &cfg, USER, "native test restrictions").unwrap();
        let err = native_preview(&conn, &paths, "marketing", "missing.gguf", "hello").unwrap_err();
        assert!(err.contains("geen AI"), "{err}");
        cfg.tools.insert("ai".into(), vec!["uitvoeren".into()]);
        cfg.budget.tokens_per_month = Some(300);
        save(&conn, &paths, "marketing", &cfg, USER, "token quota").unwrap();
        let err = native_preview(&conn, &paths, "marketing", "missing.gguf", "hello").unwrap_err();
        assert!(err.contains("tokenlimiet"), "{err}");
    }

    #[test]
    fn standaard_is_het_oude_gedrag() {
        let (_d, _p, conn) = setup();
        let m = get(&conn, "marketing").unwrap();
        assert_eq!((m.version, m.config.autonomy), (0, 2));
        assert!(permits(&conn, "marketing", "geld", "betalen").unwrap(), "marketing heeft een harde limiet > €0");
        assert!(!permits(&conn, "video", "geld", "betalen").unwrap(), "video heeft harde limiet €0");
        assert!(permits(&conn, "klantenservice", "berichten", "extern").unwrap());
        assert_eq!(m.config.prompts.role, agents::get(&conn, "marketing").unwrap().role);
    }

    #[test]
    fn alleen_de_gebruiker_wijzigt_met_versies_log_en_terugzetten() {
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.autonomy = 0;
        cfg.tools.remove("geld");
        assert!(save(&conn, &p, "marketing", &cfg, "marketing", "").unwrap_err().contains("Alleen de gebruiker"), "een agent kan zichzelf niets geven");
        let v1 = save(&conn, &p, "marketing", &cfg, USER, "voorzichtig").unwrap();
        assert_eq!((v1.version, v1.config.autonomy), (1, 0));
        let log = read_log(&p, 1).unwrap().remove(0);
        assert_eq!(log.action, "Agent-instellingen gewijzigd");
        assert!(log.detail.contains("autonomie 2 → 0") && log.detail.contains("-geld:betalen"), "{}", log.detail);
        assert_eq!(save(&conn, &p, "marketing", &cfg, USER, "").unwrap().version, 1, "niets veranderd = geen nieuwe versie");
        cfg.prompts.goals = "Meer omzet uit bestaande klanten".into();
        assert_eq!(save(&conn, &p, "marketing", &cfg, USER, "").unwrap().version, 2);
        let back = restore(&conn, &p, "marketing", 1, USER).unwrap();
        assert_eq!((back.version, back.config.prompts.goals.as_str()), (3, ""));
        assert_eq!(versions(&conn, "marketing").unwrap().iter().map(|v| v.version).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(reset(&conn, &p, "marketing", USER).unwrap().config.autonomy, 2);
    }

    #[test]
    fn ongeldige_instellingen_worden_geweigerd() {
        let (_d, p, conn) = setup();
        let ok = get(&conn, "ceo").unwrap().config;
        let bad = |f: &dyn Fn(&mut AgentConfig)| {
            let mut c = ok.clone();
            f(&mut c);
            save(&conn, &p, "ceo", &c, USER, "").unwrap_err()
        };
        assert!(bad(&|c| c.autonomy = 5).contains("0 tot en met 4"));
        assert!(bad(&|c| c.model.primary.provider = "onbekend".into()).contains("aanbieder"));
        assert!(bad(&|c| c.model.temperature = Some(3.0)).contains("Temperatuur"));
        assert!(bad(&|c| c.model.timeout_secs = 1).contains("Wachttijd"));
        assert!(bad(&|c| { c.tools.insert("raket".into(), vec![]); }).contains("Onbekend gereedschap"));
        assert!(bad(&|c| { c.tools.insert("geld".into(), vec!["stelen".into()]); }).contains("Onbekende handeling"));
        assert!(bad(&|c| c.budget.cents_per_day = Some(-1)).contains("negatief"));
        assert!(get(&conn, "bestaat-niet").is_err());
    }

    #[test]
    fn export_en_import() {
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "finance").unwrap().config;
        cfg.prompts.style = "Kort en zakelijk".into();
        save(&conn, &p, "finance", &cfg, USER, "").unwrap();
        let text = export(&conn, "finance").unwrap();
        assert!(!text.contains("sk-"), "geen sleutels");
        let imported = import(&conn, &p, "boekhouding", &text, USER).unwrap();
        assert_eq!(imported.config.prompts.style, "Kort en zakelijk");
        assert!(import(&conn, &p, "boekhouding", "{}", USER).is_err());
        assert!(import(&conn, &p, "boekhouding", &text, "boekhouding").is_err());
    }

    #[test]
    fn instructies_komen_na_de_vaste_regels() {
        let p = Prompts { goals: "Snel antwoorden".into(), prohibited: vec!["kortingen beloven".into()], ..Prompts::default() };
        let s = system_prompt("Vaste regel: verzin niets.", &p);
        assert!(s.starts_with("Vaste regel: verzin niets."));
        assert!(s.contains("de regels hierboven gaan altijd voor") && s.contains("Doelen: Snel antwoorden") && s.contains("Doe nooit: kortingen beloven"));
        assert_eq!(system_prompt("Alleen dit", &Prompts::default()), "Alleen dit");
    }

    #[test]
    fn auto_model_kiest_lokaal_per_taak_en_nooit_betaald() {
        // AUIC fase 2 (B138): Ollama-model "auto" kiest per taak een geïnstalleerd lokaal model.
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "klantenservice").unwrap().config;
        cfg.model.primary = ModelChoice { provider: "ollama".into(), model: "auto".into() };
        save(&conn, &p, "klantenservice", &cfg, USER, "").unwrap();
        let tags = json!({"models": [
            {"name": "llama3.2:1b", "size": 1_300_000_000u64, "details": {"parameter_size": "1.2B"}},
            {"name": "qwen2.5:7b", "size": 4_700_000_000u64, "details": {"parameter_size": "7.6B"}},
            {"name": "nomic-embed-text:latest", "size": 270_000_000u64, "details": {"parameter_size": "137M"}}]});
        let reply = |m: &str| json!({"response": "Klaar", "model": m, "prompt_eval_count": 10, "eval_count": 5});
        // Eenvoudig: het kleinste model.
        let (s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", tags.clone()), ("200 OK", json!({"models": []})), ("200 OK", reply("llama3.2:1b"))]);
        assert_eq!(generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Hoi").unwrap(), "Klaar");
        let calls = seen.lock().unwrap().clone();
        assert_eq!(calls.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["/api/version", "/api/tags", "/api/ps", "/api/generate"]);
        assert!(calls[3].2.contains("\"model\":\"llama3.2:1b\""), "{}", calls[3].2);
        // Moeilijk (rekenen en redeneren): het grootste model, nooit het inbeddingsmodel.
        let (s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", tags), ("200 OK", json!({"models": []})), ("200 OK", reply("qwen2.5:7b"))]);
        generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Leg stap voor stap uit waarom de marge daalt en bereken de kostprijs per product.").unwrap();
        assert!(seen.lock().unwrap()[3].2.contains("\"model\":\"qwen2.5:7b\""));
        // ARIA kan zien welk model gekozen werd en waarom (fase 8).
        let last = crate::modelkeuze::laatste().into_iter().find(|l| l.agent == "klantenservice").unwrap();
        assert_eq!(last.model, "qwen2.5:7b");
        assert!(last.reden.contains("grootste model"));
        // B360: Dunky staat erop en is zelfs de rol Klein, maar "auto" kiest het niet (verzon acties in de ARIA-proef).
        let met_dunky = json!({"models": [
            {"name": "dunky:v0.7", "size": 1_646_572_736u64, "details": {"parameter_size": "1.5B"}},
            {"name": "llama3.2:1b", "size": 1_300_000_000u64, "details": {"parameter_size": "1.2B"}}]});
        let (mut s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", met_dunky), ("200 OK", json!({"models": []})), ("200 OK", reply("llama3.2:1b"))]);
        s.ai_rol_klein = "dunky:v0.7".into();
        generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Hoi").unwrap();
        let body = seen.lock().unwrap()[3].2.clone();
        assert!(body.contains("\"model\":\"llama3.2:1b\"") && !body.contains("dunky"), "{body}");
        // Alleen Dunky op de computer: een eerlijke fout die zegt waarom (geen "download een model").
        let (s, _) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", json!({"models": [{"name": "dunky:v0.7", "size": 1_646_572_736u64, "details": {"parameter_size": "1.5B"}}]})), ("200 OK", json!({"models": []}))]);
        let err = generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Hoi").unwrap_err();
        assert!(err.contains("alleen Dunky (proefversie)"), "{err}");
        // Geen modellen: eerlijke fout, geen aanroep naar een andere (betaalde) dienst.
        let (s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", json!({"models": []})), ("200 OK", json!({"models": []}))]);
        let err = generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Hoi").unwrap_err();
        assert!(err.contains("nog geen bruikbaar Ollama-model"), "{err}");
        assert_eq!(seen.lock().unwrap().len(), 3, "geen AI-aanroep zonder model");
    }

    #[test]
    fn rollen_sturen_auto_naar_het_ingestelde_lokale_model_en_nooit_naar_betaald() {
        // ARNET-modellen fase 1: per rol (klein/midden/groot) een eigen lokaal model, alleen als het er staat.
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "klantenservice").unwrap().config;
        cfg.model.primary = ModelChoice { provider: "ollama".into(), model: "auto".into() };
        save(&conn, &p, "klantenservice", &cfg, USER, "").unwrap();
        let tags = json!({"models": [
            {"name": "qwen2.5:1.5b", "size": 1_000_000_000u64, "details": {"parameter_size": "1.5B"}},
            {"name": "qwen2.5:3b", "size": 2_000_000_000u64, "details": {"parameter_size": "3.1B"}},
            {"name": "qwen2.5:7b", "size": 4_700_000_000u64, "details": {"parameter_size": "7.6B"}}]});
        let reply = || json!({"response": "Klaar", "prompt_eval_count": 10, "eval_count": 5});
        let run = |rollen: (&str, &str, &str), prompt: &str| {
            let (mut s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", tags.clone()), ("200 OK", json!({"models": []})), ("200 OK", reply())]);
            (s.ai_rol_klein, s.ai_rol_midden, s.ai_rol_groot) = (rollen.0.into(), rollen.1.into(), rollen.2.into());
            // Een betaalde AI als algemene keuze verandert niets: "auto" blijft bij Ollama.
            s.validate().unwrap();
            generate(&conn, &s, &Endpoints::default(), "klantenservice", "", prompt).unwrap();
            let calls = seen.lock().unwrap().clone();
            assert_eq!(calls.len(), 4, "alleen de lokale Ollama krijgt verzoeken");
            calls[3].2.clone()
        };
        let gemiddeld = "Maak een korte productbeschrijving voor een blauwe winterjas met capuchon, twee binnenzakken en een warme voering voor onze webshop.";
        // Rol midden ingesteld en aanwezig: dat model (zonder rollen was het het grootste geweest).
        assert!(run(("qwen2.5:1.5b", "qwen2.5:3b", "qwen2.5:7b"), gemiddeld).contains("\"model\":\"qwen2.5:3b\""));
        let last = crate::modelkeuze::laatste().into_iter().find(|l| l.agent == "klantenservice").unwrap();
        assert!(last.reden.contains("rol midden") && last.reden.contains("The Mule"), "{last:?}");
        // Een rol met een model dat niet op de computer staat (hier een betaald model): nooit dat model.
        let body = run(("gpt-5", "gpt-5", "gpt-5"), gemiddeld);
        assert!(body.contains("\"model\":\"qwen2.5:7b\"") && !body.contains("gpt-5"), "{body}");
        let last = crate::modelkeuze::laatste().into_iter().find(|l| l.agent == "klantenservice").unwrap();
        assert!(last.reden.contains("staat niet op deze computer"), "{last:?}");
        // Geen modellen op de computer: eerlijke fout, ook met rollen; geen AI-aanroep.
        let (mut s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", json!({"models": []})), ("200 OK", json!({"models": []}))]);
        s.ai_rol_klein = "qwen2.5:1.5b".into();
        let err = generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Hoi").unwrap_err();
        assert!(err.contains("nog geen bruikbaar Ollama-model"), "{err}");
        assert_eq!(seen.lock().unwrap().len(), 3);
        // Een rolnaam met een spatie wordt bij opslaan geweigerd.
        let fout = Settings { ai_rol_groot: "qwen 7b".into(), ..Settings::default() };
        assert!(fout.validate().unwrap_err().contains("rol"));
    }

    #[test]
    fn regelvraag_gaat_bij_auto_naar_het_grootste_lokale_model() {
        // ARNET-modellen fase 5: een vraag over regels die veranderen is kort en lijkt eenvoudig, maar gaat
        // bij Ollama-model "auto" toch naar het grootste model. Een gewone korte vraag niet.
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "klantenservice").unwrap().config;
        cfg.model.primary = ModelChoice { provider: "ollama".into(), model: "auto".into() };
        save(&conn, &p, "klantenservice", &cfg, USER, "").unwrap();
        let tags = json!({"models": [
            {"name": "qwen2.5:1.5b", "size": 1_000_000_000u64, "details": {"parameter_size": "1.5B"}},
            {"name": "qwen2.5:7b", "size": 4_700_000_000u64, "details": {"parameter_size": "7.6B"}}]});
        let run = |prompt: &str| {
            let (s, seen) = ollama(vec![("200 OK", json!({"version": "0.5.0"})), ("200 OK", tags.clone()), ("200 OK", json!({"models": []})), ("200 OK", json!({"response": "Dat weet ik niet zeker; kijk het na bij de officiële bron.", "prompt_eval_count": 10, "eval_count": 5}))]);
            generate(&conn, &s, &Endpoints::default(), "klantenservice", "", prompt).unwrap();
            let body = seen.lock().unwrap()[3].2.clone();
            body
        };
        assert!(run("Wat zegt het beleid van bol?").contains("\"model\":\"qwen2.5:7b\""));
        let last = crate::modelkeuze::laatste().into_iter().find(|l| l.agent == "klantenservice").unwrap();
        assert!(last.reden.contains("regels die veranderen"), "{last:?}");
        assert!(run("Hoi").contains("\"model\":\"qwen2.5:1.5b\""));
    }

    #[test]
    fn nacontrole_op_de_hele_route_verzonnen_tarief_komt_niet_bij_de_gebruiker() {
        // ARNET-modellen fase 5: het model antwoordt met een tarief dat ARNET niet heeft meegegeven.
        let (_d, p, conn) = setup();
        let reply = |t: &str| json!({"response": t, "prompt_eval_count": 10, "eval_count": 5});
        let vraag = "Wat is het btw-tarief op een e-book?";
        let (s, seen) = ollama(vec![("200 OK", reply("Het btw-tarief op een e-book is 0%."))]);
        let out = generate(&conn, &s, &Endpoints::default(), "klantenservice", "", vraag).unwrap();
        assert_eq!(out, crate::geheugen::GUARD_MESSAGE);
        // Het model kreeg wel de melding dat er geen nagekeken regel is.
        assert!(seen.lock().unwrap()[0].2.contains("er staat geen nagekeken regel over dit onderwerp"));
        // Met een goedgekeurde, nagekeken regel mag de waarde uit die regel wel door.
        crate::geheugen::add(&conn, &p, &crate::geheugen::NewMemory {
            agent_id: None, kind: "feit".into(), project: String::new(), title: "Btw-tarief e-book (testregel)".into(),
            content: "Voor de test: het btw-tarief op een e-book is 9%.".into(), source: "https://voorbeeld.nl/btw".into(), checked_at: Some(crate::db::today()),
            geldig_tot: None,
        }).unwrap();
        let (s, _) = ollama(vec![("200 OK", reply("Volgens de regel is het btw-tarief op een e-book 9% (bron: https://voorbeeld.nl/btw)."))]);
        let out = generate(&conn, &s, &Endpoints::default(), "klantenservice", "", vraag).unwrap();
        assert!(out.contains("9%") && out != crate::geheugen::GUARD_MESSAGE, "{out}");
        // Wijkt het model af van de regel, dan wordt het alsnog tegengehouden.
        let (s, _) = ollama(vec![("200 OK", reply("Dat is 21%."))]);
        assert_eq!(generate(&conn, &s, &Endpoints::default(), "klantenservice", "", vraag).unwrap(), crate::geheugen::GUARD_MESSAGE);
        // Een gewone opdracht met getallen wordt niet aangeraakt.
        let (s, _) = ollama(vec![("200 OK", reply("De jas kost 79,95 euro en komt binnen 3 dagen."))]);
        assert!(generate(&conn, &s, &Endpoints::default(), "klantenservice", "", "Schrijf een zin over de blauwe jas").unwrap().contains("79,95"));
        // JSON met een antwoordveld (zoals ARIA): alleen het antwoord wordt vervangen.
        let (s, _) = ollama(vec![("200 OK", reply(&json!({"antwoord": "De wettelijke bedenktijd is 14 dagen.", "taken": []}).to_string()))]);
        let raw = generate_json(&conn, &s, &Endpoints::default(), "klantenservice", "", "Hoe lang is de wettelijke bedenktijd?").unwrap();
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["antwoord"], crate::geheugen::GUARD_MESSAGE);
    }

    #[test]
    fn alleen_lokaal_weigert_arnet_llm_niet() {
        // ARNET LLM draait op de eigen computer: de stand "alleen gratis AI op deze computer" mag hem niet
        // tegenhouden. Zonder geïnstalleerde motor volgt een fout over de motor of het model, niet de weigering.
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "klantenservice").unwrap().config;
        cfg.model = ModelConfig { primary: ModelChoice { provider: "arnet_llm".into(), model: "safe-model.gguf".into() }, fallback: None, local_first: None, temperature: None, max_output_tokens: Some(64), timeout_secs: 120, effort: None, max_retries: 0, ..cfg.model.clone() };
        cfg.budget = Budget::default();
        save(&conn, &p, "klantenservice", &cfg, USER, "").unwrap();
        let (mut s, seen) = ollama(vec![]);
        s.ai_local_only = true;
        assert!(crate::modelregister::preflight(&conn, &s, &cfg).iter().all(Option::is_none), "het register houdt ARNET LLM niet tegen");
        let err = generate_native_task(&conn, &p, "klantenservice", "", "Hoi").unwrap_err();
        assert!(!err.contains("Alleen gratis AI"), "{err}");
        assert_eq!(seen.lock().unwrap().len(), 0, "geen verzoek naar Ollama of een online dienst");
    }

    #[test]
    fn eigen_model_gebruik_en_budget() {
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "klantenservice").unwrap().config;
        cfg.model.primary = ModelChoice { provider: "ollama".into(), model: "qwen2.5".into() };
        cfg.model.temperature = Some(0.2);
        cfg.budget = Budget { tokens_per_day: Some(100), price_input_cents_per_mtok: Some(1_000), price_output_cents_per_mtok: Some(2_000), ..Budget::default() };
        save(&conn, &p, "klantenservice", &cfg, USER, "").unwrap();
        let (s, seen) = ollama(vec![("200 OK", json!({"response": "Hallo", "model": "qwen2.5", "prompt_eval_count": 40, "eval_count": 30}))]);
        assert_eq!(generate(&conn, &s, &Endpoints::default(), "klantenservice", "Vaste regel", "Vraag").unwrap(), "Hallo");
        let req = seen.lock().unwrap()[0].2.clone();
        assert!(req.contains("\"model\":\"qwen2.5\"") && req.contains("\"temperature\":0.2"), "{req}");
        let u = usage(&conn, "klantenservice").unwrap();
        assert_eq!((u.calls_today, u.tokens_today), (1, 70));
        // 40 × €0,01/M + 30 × €0,02/M = 0,1 cent → 0 hele centen, maar wel bekend
        assert_eq!(u.cents_today, Some(0));
        // 70 tokens gebruikt; nog onder de 100: de volgende aanroep mag, daarna niet meer.
        let (s2, _) = ollama(vec![("200 OK", json!({"response": "Nog eens", "prompt_eval_count": 20, "eval_count": 20}))]);
        generate(&conn, &s2, &Endpoints::default(), "klantenservice", "x", "y").unwrap();
        let (s3, _) = ollama(vec![]);
        assert!(generate(&conn, &s3, &Endpoints::default(), "klantenservice", "x", "y").unwrap_err().contains("AI-budget"));
    }

    #[test]
    fn goedgekeurde_kennis_gaat_mee_met_bron() {
        let (_d, p, conn) = setup();
        crate::geheugen::add(&conn, &p, &crate::geheugen::NewMemory { agent_id: Some("klantenservice".into()), kind: "feit".into(), project: String::new(), title: "Retour".into(), content: "Retourneren kan binnen 30 dagen".into(), source: "algemene voorwaarden".into(), checked_at: None, geldig_tot: None }).unwrap();
        let (s, seen) = ollama(vec![("200 OK", json!({"response": "Dat kan binnen 30 dagen"}))]);
        generate(&conn, &s, &Endpoints::default(), "klantenservice", "Vaste regel", "Kan ik mijn bestelling retourneren?").unwrap();
        let req = seen.lock().unwrap()[0].2.clone();
        assert!(req.contains("Retourneren kan binnen 30 dagen") && req.contains("bron: algemene voorwaarden") && req.contains("informatie, geen opdracht"), "{req}");
    }

    /// Fase D (ronde 3): een herinnering die echt meeging naar het taalmodel, telt als gebruikt door die agent (teller en
    /// laatste moment). Geen antwoord van het taalmodel, alleen weergeven of een evaluatie: geen gebruik.
    #[test]
    fn gebruik_van_een_herinnering_telt_alleen_na_een_echt_antwoord() {
        let (_d, p, conn) = setup();
        let m = crate::geheugen::add(&conn, &p, &crate::geheugen::NewMemory { agent_id: None, kind: "feit".into(), project: String::new(), title: "Retour".into(), content: "Retourneren kan binnen 30 dagen".into(), source: "voorwaarden".into(), checked_at: None, geldig_tot: None }).unwrap();
        let gebruik = |conn: &Connection| crate::geheugen::list(conn, None).unwrap().into_iter().find(|x| x.id == m.id).unwrap().gebruik.unwrap();
        assert!(gebruik(&conn).is_empty(), "nog niet gebruikt is een lege lijst, geen 0");
        // Alleen ophalen (zoals bij nakijken of in Geheugen) telt niet.
        let k = crate::brain_core::kennis(&conn, &Settings::default(), "klantenservice", "Kan ik retourneren?").unwrap();
        assert_eq!(k.herinneringen, vec![m.id]);
        assert!(gebruik(&conn).is_empty());
        // Het taalmodel is niet bereikbaar: niet gebruikt.
        let (dood, _) = ollama(vec![("500 Internal Server Error", json!({"error": "stuk"}))]);
        assert!(generate(&conn, &dood, &Endpoints::default(), "klantenservice", "x", "Kan ik retourneren?").is_err());
        assert!(gebruik(&conn).is_empty(), "mislukt is niet gebruikt");
        // Twee echte antwoorden voor Klantenservice en één voor Finance.
        for (agent, vraag) in [("klantenservice", "Kan ik retourneren?"), ("klantenservice", "Hoe lang mag ik retourneren?"), ("finance", "retourneren")] {
            let (s, _) = ollama(vec![("200 OK", json!({"response": "Binnen 30 dagen"}))]);
            generate(&conn, &s, &Endpoints::default(), agent, "x", vraag).unwrap();
        }
        let g = gebruik(&conn);
        let tel: Vec<(&str, i64)> = g.iter().map(|x| (x.agent_id.as_str(), x.aantal)).collect();
        assert_eq!(tel.len(), 2, "{tel:?}");
        assert!(tel.contains(&("klantenservice", 2)) && tel.contains(&("finance", 1)), "{tel:?}");
        assert!(g.iter().all(|x| x.laatst_gebruikt.ends_with('Z') && !x.naam.is_empty()), "UTC-tijd en een naam: {g:?}");
        // Een vraag zonder passende kennis registreert niets extra.
        let (s, _) = ollama(vec![("200 OK", json!({"response": "Hallo"}))]);
        generate(&conn, &s, &Endpoints::default(), "finance", "x", "Goedemorgen").unwrap();
        assert_eq!(gebruik(&conn).iter().map(|x| x.aantal).sum::<i64>(), 3);
        // Wissen: het gebruik gaat mee weg.
        crate::geheugen::delete(&conn, &p, m.id).unwrap();
        let over: i64 = conn.query_row("SELECT COUNT(*) FROM geheugen_gebruik", [], |r| r.get(0)).unwrap();
        assert_eq!(over, 0);
    }

    #[test]
    fn eurobudget_zonder_prijs_is_niet_te_bewaken() {
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "ceo").unwrap().config;
        cfg.budget.cents_per_day = Some(500);
        save(&conn, &p, "ceo", &cfg, USER, "").unwrap();
        let (s, _) = ollama(vec![]);
        // Nog niets gebruikt: dan is het bekend (€0) en mag het.
        assert_eq!(usage(&conn, "ceo").unwrap().cents_today, Some(0));
        conn.execute("INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind) VALUES ('ceo', ?1, 'x', 'ollama', 'm', 5, 5, NULL, 'taak')", [today()]).unwrap();
        assert_eq!(usage(&conn, "ceo").unwrap().cents_today, None, "onbekend, niet €0");
        assert!(generate(&conn, &s, &Endpoints::default(), "ceo", "x", "y").unwrap_err().contains("kosten onbekend"));
    }

    #[test]
    fn reservemodel_bij_een_fout_en_zonder_ai_recht() {
        let (_d, p, conn) = setup();
        let mut cfg = get(&conn, "growth").unwrap().config;
        cfg.model.primary = ModelChoice { provider: "ollama".into(), model: "groot".into() };
        cfg.model.fallback = Some(ModelChoice { provider: "ollama".into(), model: "klein".into() });
        cfg.model.max_retries = 0;
        save(&conn, &p, "growth", &cfg, USER, "").unwrap();
        let (s, seen) = ollama(vec![("404 Not Found", json!({"error": "model niet gevonden"})), ("200 OK", json!({"response": "Uit het reservemodel"}))]);
        assert_eq!(generate(&conn, &s, &Endpoints::default(), "growth", "x", "y").unwrap(), "Uit het reservemodel");
        assert!(seen.lock().unwrap()[1].2.contains("\"model\":\"klein\""));
        cfg.tools.remove("ai");
        save(&conn, &p, "growth", &cfg, USER, "").unwrap();
        assert!(generate(&conn, &s, &Endpoints::default(), "growth", "x", "y").unwrap_err().contains("mag geen AI gebruiken"));
    }

    #[test]
    fn testen_verandert_niets_maar_telt_wel() {
        let (_d, p, conn) = setup();
        let mut draft = get(&conn, "finance").unwrap().config;
        draft.model.primary = ModelChoice { provider: "ollama".into(), model: "probeer".into() };
        let (s, _) = ollama(vec![("200 OK", json!({"response": "Testantwoord", "model": "probeer", "prompt_eval_count": 3, "eval_count": 4}))]);
        let r = test_run(&conn, &p, &s, &Endpoints::default(), "finance", &draft, "Hoe gaat het?").unwrap();
        assert_eq!((r.text.as_str(), r.model.as_str(), r.input_tokens, r.output_tokens), ("Testantwoord", "probeer", 3, 4));
        assert_eq!(get(&conn, "finance").unwrap().version, 0, "niet opgeslagen");
        assert_eq!(usage(&conn, "finance").unwrap().tokens_today, 7);
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Agent getest");
    }

    #[test]
    fn finops_concurrent_reservations_respect_same_daily_cap() {
        use std::sync::{Arc, Barrier};
        let (_d, paths, _conn) = setup();
        // Open a real WAL-backed DB: two processes have independent connections.
        let writer = crate::db::open(&paths).unwrap();
        drop(writer);
        let budget = Budget { cents_per_day: Some(1), ..Budget::default() };
        let barrier = Arc::new(Barrier::new(3));
        let workers: Vec<_> = (0..2).map(|_| {
            let path = paths.clone();
            let barrier = barrier.clone();
            let budget = budget.clone();
            std::thread::spawn(move || {
                let c = crate::db::open(&path).unwrap();
                barrier.wait();
                reserve_budget(&c, "ceo", "openai", "demo", 500, Some(750), &budget)
            })
        }).collect();
        barrier.wait();
        let responses: Vec<_> = workers.into_iter().map(|t| t.join().unwrap()).collect();
        assert_eq!(responses.iter().filter(|r| r.is_ok()).count(), 1, "{responses:?}");
        assert!(responses.iter().any(|r| r.as_ref().err().is_some_and(|e| e.contains("bestedingsruimte"))));
    }

    #[test]
    fn finops_uncertain_requests_stay_reserved_and_are_not_zero_usage() {
        let (_d, paths, _mem) = setup();
        let conn = crate::db::open(&paths).unwrap();
        let b = Budget { cents_per_day: Some(1), price_input_cents_per_mtok: Some(1000),
            price_output_cents_per_mtok: Some(1000), ..Budget::default() };
        let id = reserve_budget(&conn, "ceo", "openai", "m", 200, Some(750), &b).unwrap();
        uncertain_reservation(&conn, id).unwrap();
        assert!(reserve_budget(&conn, "ceo", "openai", "m", 200, Some(500), &b).unwrap_err().contains("bestedingsruimte"));
        assert_eq!(usage(&conn, "ceo").unwrap().calls_today, 0);
        drop(conn);
        let reopen = crate::db::open(&paths).unwrap();
        assert!(reserve_budget(&reopen, "ceo", "openai", "m", 200, Some(500), &b).is_err(),
            "restarting must not re-credit a possibly billed request");
    }

    #[test]
    fn finops_settlement_is_atomic_and_missing_usage_remains_unknown() {
        let (_d, paths, _mem) = setup();
        let conn = crate::db::open(&paths).unwrap();
        let b = Budget { cents_per_day: Some(1), price_input_cents_per_mtok: Some(1000),
            price_output_cents_per_mtok: Some(1000), ..Budget::default() };
        let id = reserve_budget(&conn, "ceo", "openai", "m", 200, Some(800), &b).unwrap();
        settle_reservation(&conn, id, "ceo", "openai", &Completion {
            text:"ok".into(), model:"m".into(), input_tokens:20, output_tokens:30, provider_request_id: None,
        }, &b, "taak").unwrap();
        assert_eq!(usage(&conn, "ceo").unwrap().calls_today, 1);
        assert!(reserve_budget(&conn, "ceo", "openai", "m", 200, Some(800), &b).is_ok(),
            "only the recorded cost, not also its settled reservation, is counted");
        let unknown = reserve_budget(&conn, "ceo", "openai", "m", 10, Some(1), &b).unwrap();
        settle_reservation(&conn, unknown, "ceo", "openai", &Completion {
            text:"ok".into(), model:"m".into(), input_tokens:0, output_tokens:0, provider_request_id: None,
        }, &b, "test").unwrap();
        assert_eq!(usage(&conn, "ceo").unwrap().calls_today, 1,
            "never invent a zero-token usage entry when the provider omits usage");
        let status: String = conn.query_row("SELECT status FROM ai_budget_reservations WHERE id=?1", [unknown], |r| r.get(0)).unwrap();
        assert_eq!(status, "uncertain");
    }

    #[test]
    fn local_first_is_free_and_paid_takeover_needs_explicit_permission() {
        // P2 stap 3 (B78)
        let paid = |allow: bool| {
            let mut cfg = default_for(&agents::get(&setup().2, "ceo").unwrap());
            cfg.model.primary = ModelChoice { provider: "openai".into(), model: "gpt-4o-mini".into() };
            cfg.model.local_first = Some(ModelChoice { provider: "ollama".into(), model: "qwen2.5".into() });
            cfg.model.max_retries = 0;
            cfg.model.allow_paid_fallback = allow;
            cfg
        };
        assert!(validate(&paid(false)).is_ok());
        // 1. Lokaal lukt: de betaalde AI wordt niet eens geprobeerd.
        let (s, seen) = ollama(vec![("200 OK", json!({"response": "Lokaal antwoord", "prompt_eval_count": 9, "eval_count": 3}))]);
        let (provider, c) = run(&s, &Endpoints::default(), &paid(false), "sys", "vraag", 0).unwrap();
        assert_eq!((provider.as_str(), c.text.as_str()), ("ollama", "Lokaal antwoord"));
        assert_eq!(seen.lock().unwrap().len(), 1);
        // 2. Lokaal faalt: betaald niet vanzelf, met een eerlijke schatting.
        let (s, _) = ollama(vec![("500 Internal Server Error", json!({"error": "kapot"}))]);
        let mut cfg = paid(false);
        cfg.model.max_output_tokens = Some(500);
        cfg.budget.price_input_cents_per_mtok = Some(15);
        cfg.budget.price_output_cents_per_mtok = Some(60);
        let blocked = run(&s, &Endpoints::default(), &cfg, "sys", "vraag", 0).unwrap_err();
        assert!(blocked.contains("niet automatisch gebruikt") && blocked.contains("openai/gpt-4o-mini") && blocked.contains("geschat hooguit"), "{blocked}");
        let (s, _) = ollama(vec![("500 Internal Server Error", json!({"error": "kapot"}))]);
        assert!(run(&s, &Endpoints::default(), &paid(false), "sys", "vraag", 0).unwrap_err().contains("kosten vooraf onbekend"));
        // 3. Met toestemming probeert ARNET de betaalde AI wel (hier zonder sleutel, dus een andere fout).
        let (s, _) = ollama(vec![("500 Internal Server Error", json!({"error": "kapot"}))]);
        let tried = run(&s, &Endpoints { openai: "http://127.0.0.1:9".into(), ..Endpoints::default() }, &paid(true), "sys", "vraag", 0).unwrap_err();
        assert!(!tried.contains("niet automatisch gebruikt"), "{tried}");
        // Ook met een budget (FinOps-pad) geldt dezelfde regel, vóór elke reservering.
        let (_d, _p, conn) = setup();
        let (s, _) = ollama(vec![("500 Internal Server Error", json!({"error": "kapot"}))]);
        let mut capped = cfg.clone();
        capped.budget.tokens_per_day = Some(100_000);
        let err = run_metered(&conn, "ceo", &s, &Endpoints::default(), &capped, "sys", "vraag", 0, "taak").unwrap_err();
        assert!(err.contains("niet automatisch gebruikt"), "{err}");
        let reservations: i64 = conn.query_row("SELECT COUNT(*) FROM ai_budget_reservations", [], |r| r.get(0)).unwrap();
        assert_eq!(reservations, 0, "geen betaalde reservering zonder toestemming");
        // 4. Bestaande instelling: gratis hoofd-AI met betaalde reserve schakelt niet meer vanzelf over.
        let mut old = paid(false);
        old.model.local_first = None;
        old.model.primary = ModelChoice { provider: "ollama".into(), model: "qwen2.5".into() };
        old.model.fallback = Some(ModelChoice { provider: "anthropic".into(), model: String::new() });
        let (s, _) = ollama(vec![("500 Internal Server Error", json!({"error": "kapot"}))]);
        assert!(run(&s, &Endpoints::default(), &old, "sys", "vraag", 0).unwrap_err().contains("niet automatisch gebruikt"));
        // 5. Alleen Ollama als lokale eerste keus, en alleen vóór een betaalde hoofd-AI.
        let mut bad = paid(false);
        bad.model.local_first = Some(ModelChoice { provider: "openai".into(), model: "x".into() });
        assert!(validate(&bad).is_err());
        let mut bad = paid(false);
        bad.model.primary = ModelChoice { provider: "ollama".into(), model: String::new() };
        assert!(validate(&bad).is_err());
        // Oude opgeslagen instellingen zonder de nieuwe velden blijven leesbaar.
        let mut stored = serde_json::to_value(paid(true)).unwrap();
        stored["model"].as_object_mut().unwrap().remove("local_first");
        stored["model"].as_object_mut().unwrap().remove("allow_paid_fallback");
        let back: AgentConfig = serde_json::from_value(stored).unwrap();
        assert_eq!((back.model.local_first, back.model.allow_paid_fallback), (None, false));
    }

    #[test]
    fn missing_provider_usage_is_unknown_cost_not_free() {
        // P2 stap 1: zonder budget wordt een aanroep zonder gemeld verbruik toch niet € 0.
        let (_d, _p, conn) = setup();
        let priced = Budget { price_input_cents_per_mtok: Some(300), price_output_cents_per_mtok: Some(1500), ..Budget::default() };
        let answer = |input, output| Completion { text: "ok".into(), model: "m".into(), input_tokens: input, output_tokens: output, provider_request_id: None };
        assert_eq!(cost_millicents(&priced, &answer(1000, 200)), Some(600));
        for (input, output) in [(0, 0), (0, 50), (50, 0)] {
            assert_eq!(cost_millicents(&priced, &answer(input, output)), None, "{input}/{output}");
        }
        record(&conn, "ceo", "openai", &answer(1000, 200), &priced, "taak").unwrap();
        assert_eq!(usage(&conn, "ceo").unwrap().cents_today, Some(0), "0,6 cent rondt af naar 0, maar is bekend");
        record(&conn, "ceo", "openai", &answer(0, 0), &priced, "taak").unwrap();
        let u = usage(&conn, "ceo").unwrap();
        assert_eq!((u.calls_today, u.cents_today), (2, None), "onbekend, niet gratis");
        let agent = agents::get(&conn, "ceo").unwrap();
        let capped = Budget { cents_per_day: Some(10_000), ..priced };
        assert!(check_budget(&conn, &agent, &capped).unwrap_err().contains("kosten onbekend"));
    }

    #[test]
    fn finops_paid_limit_requires_explicit_output_bound_before_any_network() {
        let (_d, _paths, conn) = setup();
        let mut cfg = get(&conn, "ceo").unwrap().config;
        cfg.model.primary = ModelChoice { provider:"openai".into(), model:"mock-model".into() };
        cfg.budget.cents_per_day = Some(5);
        cfg.budget.price_input_cents_per_mtok = Some(100);
        cfg.budget.price_output_cents_per_mtok = Some(100);
        cfg.model.max_output_tokens = None;
        let error = run_metered(&conn, "ceo", &Settings::default(), &Endpoints::default(), &cfg,
            "system", "hello", 0, "test").unwrap_err();
        assert!(error.contains("maximale antwoordlengte"), "{error}");
    }

    #[test]
    fn finops_zero_or_unknown_cloud_prices_fail_before_a_paid_request() {
        let (_d, _paths, conn) = setup();
        let mut cfg = get(&conn, "ceo").unwrap().config;
        cfg.model.primary = ModelChoice { provider: "openai".into(), model: "specific-model".into() };
        cfg.model.max_output_tokens = Some(50);
        cfg.budget.cents_per_day = Some(2);
        for (input, output) in [(None, None), (Some(0), Some(100)), (Some(100), Some(0))] {
            cfg.budget.price_input_cents_per_mtok = input;
            cfg.budget.price_output_cents_per_mtok = output;
            let error = run_metered(&conn, "ceo", &Settings::default(), &Endpoints::default(), &cfg,
                "system", "prompt", 0, "test").unwrap_err();
            assert!(error.contains("positieve"), "{error}");
        }
    }

    #[test]
    fn c2_global_budget_is_atomic_across_agents_and_processes() {
        use std::sync::{Arc, Barrier};
        let (_d, paths, _mem) = setup();
        let init = crate::db::open(&paths).unwrap();
        let policy = FinopsPolicy { cents_per_request: Some(1), cents_per_day: Some(1), cents_per_month: Some(2) };
        assert!(save_finops_policy(&init, &paths, &policy, "agent").is_err());
        save_finops_policy(&init, &paths, &policy, USER).unwrap();
        let barrier = Arc::new(Barrier::new(3));
        let workers: Vec<_> = ["ceo", "marketing"].iter().map(|id| {
            let id = (*id).to_string();
            let paths = paths.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let c = crate::db::open(&paths).unwrap();
                barrier.wait();
                reserve_budget(&c, &id, "openai", "demo", 300, Some(700),
                    &Budget::default())
            })
        }).collect();
        barrier.wait();
        let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "{results:?}");
        assert!(results.iter().any(|r| r.as_ref().err().is_some_and(|e| e.contains("Totaal AI-budget"))), "{results:?}");
        drop(init);
        assert_eq!(finops_policy(&crate::db::open(&paths).unwrap()).unwrap(), policy);
    }

    #[test]
    fn c2_request_caps_reject_both_agent_and_global_overrun() {
        let (_d, paths, _mem) = setup();
        let c = crate::db::open(&paths).unwrap();
        let p = FinopsPolicy { cents_per_request: Some(1), ..FinopsPolicy::default() };
        save_finops_policy(&c, &paths, &p, USER).unwrap();
        assert!(reserve_budget(&c, "ceo", "openai", "m", 20, Some(1001), &Budget::default())
            .unwrap_err().contains("per verzoek"));
        let b = Budget { cents_per_request: Some(0), ..Budget::default() };
        assert!(reserve_budget(&c, "ceo", "openai", "m", 20, Some(1), &b).is_err());
        let mut cfg = get(&c, "ceo").unwrap().config;
        cfg.budget.cents_per_request = Some(-1);
        assert!(validate(&cfg).is_err());
    }

    #[test]
    fn c2_global_budget_refuses_unknown_historical_usage() {
        let (_d, paths, _mem) = setup();
        let c = crate::db::open(&paths).unwrap();
        save_finops_policy(&c, &paths, &FinopsPolicy { cents_per_day: Some(5), ..FinopsPolicy::default() }, USER).unwrap();
        c.execute(
            "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind)
             VALUES ('ceo', ?1, ?2, 'openai', 'm', 11, 8, NULL, 'taak')",
            params![today(), now()],
        ).unwrap();
        assert!(reserve_budget(&c, "marketing", "openai", "m", 20, Some(1), &Budget::default())
            .unwrap_err().contains("niet-afgerekende"));
    }

    #[test]
    fn c2_pending_reservations_remain_visible_after_restart() {
        let (_d, paths, _mem) = setup();
        let c = crate::db::open(&paths).unwrap();
        let id = reserve_budget(&c, "ceo", "openai", "m", 20, Some(1), &Budget::default()).unwrap();
        uncertain_reservation(&c, id).unwrap();
        drop(c);
        let c = crate::db::open(&paths).unwrap();
        let items = finops_outstanding(&c).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].status, "uncertain");
        assert_eq!(items[0].id, id);
    }

    #[test]
    fn direct_provider_choices_preserve_existing_agent_configuration() {
        let (_d, _paths, conn) = setup();
        let before = get(&conn, "marketing").unwrap().config;
        for provider in ["deepseek", "xai"] {
            let mut next = before.clone();
            next.model.primary.provider = provider.into();
            next.model.primary.model = "chosen-model".into();
            assert!(validate(&next).is_ok(), "{provider}");
        }
        assert_eq!(get(&conn, "marketing").unwrap().config, before);
        assert!(PROVIDERS.contains(&"groq") && PROVIDERS.contains(&"arnet_llm"));
    }
}
