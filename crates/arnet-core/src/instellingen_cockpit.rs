//! B557: ARIA als cockpit voor alle instellingen ("toon de rechten van de Shopify-agent", "zet de marketing-agent op
//! lezen op internet", "wat is gisteren gewijzigd?", "zet dat terug"). Zie `docs/ARIA-INSTELLINGEN-COCKPIT.md`.
//!
//! Eén laag voor agents (rechten, autonomie, model, budget, ARNET Brain), systeem, modellen, koppelingen/MCP,
//! workflows (automatiseringen) en weergave. Altijd in twee stappen:
//! 1. [`voorstellen`]: rekent nu → straks uit, zegt het gevolg en legt het voorstel vast. **Verandert niets.**
//! 2. [`bevestigen`]: alleen na de klik van de gebruiker (knop Bevestigen in de chat). Schrijft via de gewone route
//!    van elk scherm, leest de waarde opnieuw en zet pas dan "toegepast"; staat in de geschiedenis met oud en nieuw.
//!
//! Harde grenzen (hier in de kern, niet alleen in de app):
//! - ARIA verhoogt nooit haar eigen rechten (`aria_*`, computerbediening): aanzetten kan alleen in het ARNET-venster.
//! - Veiligheid wordt nooit zwakker vanuit de chat: noodstop, geheugenbescherming, alleen-lokaal, betalen, geldlimieten,
//!   meer zelfstandigheid (minder goedkeuringen) en meer toegang van buiten (MCP) blijven een keuze in het venster zelf.
//! - Geen geheimen: sleutels staan in de sleutelkluis; alleen velden uit een vaste lijst zijn te zien of te wijzigen.
//! - De noodstop houdt elke bevestiging tegen. Een voorstel verloopt na [`GELDIG_MINUTEN`] minuten.

use crate::agentconfig::{self, OPS, PROVIDERS, TOOLS};
use crate::agents;
use crate::db::err;
use crate::store::{self, append_log, emergency_active, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};

/// Zo lang blijft een voorstel geldig; daarna moet ARIA het opnieuw voorstellen.
pub const GELDIG_MINUTEN: i64 = 15;

/// Wat er met een uitbreiding of verzwakking mag vanuit de chat.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Regel {
    /// Gewoon wijzigen (na Bevestigen).
    Vrij,
    /// Aanzetten of ruimer maken kan niet vanuit de chat (ARIA's eigen rechten, toegang van buiten). Uitzetten mag.
    NietRuimer(&'static str),
    /// Uitzetten (zwakker maken) kan niet vanuit de chat (veiligheidspoorten). Aanzetten mag.
    NietZwakker(&'static str),
}

struct Veld {
    naam: &'static str,
    label: &'static str,
    groep: &'static str,
    regel: Regel,
}

const ARIA_EIGEN: &str = "ARIA verhoogt nooit haar eigen rechten. Zet dit zelf aan in het ARNET-venster bij Instellingen → ARIA";
const TOEGANG_BUITEN: &str = "Meer toegang van buiten (andere AI-apps) zet je zelf aan in het ARNET-venster bij Instellingen → Koppelingen";
const POORT: &str = "Een veiligheidsinstelling zwakker maken kan niet vanuit de chat. Dat doe je zelf in het ARNET-venster bij Instellingen";

/// Systeeminstellingen die je in de chat kunt zien en wijzigen. Bewust een vaste lijst: geen adressen, IBAN, client-ID's
/// of andere persoonlijke gegevens, en sleutels staan nooit in `Settings` (sleutelkluis).
const SYSTEEM: &[Veld] = &[
    Veld { naam: "ai_provider", label: "AI-dienst (standaard voor alles)", groep: "modellen", regel: Regel::Vrij },
    Veld { naam: "ai_model", label: "AI-model (standaard)", groep: "modellen", regel: Regel::Vrij },
    Veld { naam: "ai_rol_klein", label: "Model voor kleine taken", groep: "modellen", regel: Regel::Vrij },
    Veld { naam: "ai_rol_midden", label: "Model voor gewone taken", groep: "modellen", regel: Regel::Vrij },
    Veld { naam: "ai_rol_groot", label: "Model voor zware taken", groep: "modellen", regel: Regel::Vrij },
    Veld { naam: "ai_local_only", label: "Alleen lokale AI (niets naar de cloud)", groep: "modellen", regel: Regel::NietZwakker(POORT) },
    Veld { naam: "autonomous_reasoning_local", label: "Zelfstandig nadenken alleen lokaal", groep: "modellen", regel: Regel::NietZwakker(POORT) },
    Veld { naam: "fastpath_router", label: "Neural FastPath: snelle routering", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "fastpath_cache", label: "Neural FastPath: antwoordcache", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "demo_mode", label: "Demomodus", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "notify_desktop", label: "Meldingen op het bureaublad", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "notify_approvals", label: "Melding bij een goedkeuring", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "notify_budget", label: "Melding bij budget", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "notify_sales", label: "Melding bij verkoop", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "notify_stock", label: "Melding bij voorraad", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "notify_briefing", label: "Dagelijkse briefing", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "quiet_from", label: "Stil vanaf (uur)", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "quiet_until", label: "Stil tot (uur)", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "support_ai", label: "Klantenservice: concepten met AI", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "marketing_ai", label: "Marketing: concepten met AI", groep: "systeem", regel: Regel::Vrij },
    Veld { naam: "geheugen_bescherming", label: "Geheugenbescherming", groep: "brain", regel: Regel::NietZwakker(POORT) },
    Veld { naam: "gpu_beveiliging", label: "GPU-beveiliging", groep: "brain", regel: Regel::NietZwakker(POORT) },
    Veld { naam: "leerbank_delen", label: "Bijdragen aan de leerbank", groep: "brain", regel: Regel::NietRuimer(POORT) },
    Veld { naam: "training_toestemming", label: "Toestemming voor training", groep: "brain", regel: Regel::NietRuimer(POORT) },
    Veld { naam: "aria_nakijken", label: "ARIA kijkt concepten na", groep: "brain", regel: Regel::Vrij },
    Veld { naam: "aria_nakijken_daglimiet", label: "Nakijken: hooguit per dag", groep: "brain", regel: Regel::Vrij },
    Veld { naam: "mcp_enabled", label: "ARNET als MCP-server voor andere AI-apps", groep: "koppelingen", regel: Regel::NietRuimer(TOEGANG_BUITEN) },
    Veld { naam: "mcp_scopes", label: "MCP: wat andere AI-apps mogen", groep: "koppelingen", regel: Regel::NietRuimer(TOEGANG_BUITEN) },
    Veld { naam: "aria_navigeren", label: "ARIA: schermen, websites en mappen openen", groep: "aria", regel: Regel::NietRuimer(ARIA_EIGEN) },
    Veld { naam: "aria_lezen", label: "ARIA: gegevens via koppelingen lezen", groep: "aria", regel: Regel::NietRuimer(ARIA_EIGEN) },
    Veld { naam: "aria_opdrachten", label: "ARIA: opdrachten aan agents geven", groep: "aria", regel: Regel::NietRuimer(ARIA_EIGEN) },
    Veld { naam: "aria_beheren", label: "ARIA: bestanden beheren", groep: "aria", regel: Regel::NietRuimer(ARIA_EIGEN) },
    Veld { naam: "computer_control", label: "Muis en toetsenbord bedienen", groep: "aria", regel: Regel::NietRuimer(ARIA_EIGEN) },
];

const WEERGAVE: &[Veld] = &[
    Veld { naam: "theme", label: "Thema", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "density", label: "Dichtheid", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "text_size", label: "Tekstgrootte", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "font_family", label: "Lettertype", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "reading_space", label: "Leesruimte", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "chat_colors", label: "Chat-kleuren", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "motion", label: "Bewegingen", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "voice_reply", label: "ARIA antwoordt hardop", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "voice_speed", label: "Spreeksnelheid", groep: "weergave", regel: Regel::Vrij },
    Veld { naam: "assistant_name", label: "Naam van de assistent", groep: "weergave", regel: Regel::Vrij },
];

/// Budgetvelden per agent: (sleutel, label, gaat over geld).
const BUDGET: [(&str, &str, bool); 4] = [
    ("tokens_per_dag", "Tokens per dag", false),
    ("tokens_per_maand", "Tokens per maand", false),
    ("centen_per_dag", "Eurocent per dag", true),
    ("centen_per_maand", "Eurocent per maand", true),
];

/// De agent waarmee ARIA zelf praat en werkt (`assistent::send`: ARIA gebruikt "ceo" als model-agent).
pub const ARIA_AGENT: &str = "ceo";
pub(crate) const ARIA_AGENT_EIGEN: &str = "De CEO-agent is de agent waarmee ARIA zelf werkt. Meer rechten, budget of Brain-toegang daarvoor zou ARIA's eigen rechten verhogen; dat zet je zelf bij Agents in het ARNET-venster";

/// Hoogste budgetwaarde die je via de chat kunt zetten (tokens of eurocent); past ruim in een i64.
const MAX_BUDGET: u64 = 1_000_000_000_000;

/// Onderwerpen voor [`overzicht`].
pub const ONDERWERPEN: [&str; 8] = ["agents", "systeem", "modellen", "koppelingen", "workflows", "brain", "weergave", "aria"];

/// B559: de vaste velden per onderwerp voor ARIA's prompt, zodat ze "geheugenbescherming" herkent als
/// `systeem.geheugen_bescherming` (onderwerp brain) in plaats van te zeggen dat die instelling niet bestaat.
pub fn velden_voor_prompt() -> String {
    let mut delen = Vec::new();
    for groep in ["modellen", "systeem", "koppelingen", "brain", "aria"] {
        let v: Vec<String> = SYSTEEM.iter().filter(|v| v.groep == groep).map(|v| format!("systeem.{} ({})", v.naam, v.label)).collect();
        if !v.is_empty() {
            delen.push(format!("{groep}: {}", v.join(", ")));
        }
    }
    delen.push(format!("weergave: {}", WEERGAVE.iter().map(|v| format!("weergave.{} ({})", v.naam, v.label)).collect::<Vec<_>>().join(", ")));
    delen.join("; ")
}

/// Eén instelling, herkend uit haar sleutel.
#[derive(Clone, Debug, PartialEq)]
enum Sleutel {
    Recht { agent: String, gereedschap: &'static str, handeling: &'static str },
    Autonomie { agent: String },
    Model { agent: String },
    Budget { agent: String, veld: &'static str },
    KennisVan { agent: String },
    Systeem(&'static str),
    Weergave(&'static str),
    Koppeling(&'static str),
    Automatisering(i64),
}

fn veld_in(lijst: &'static [Veld], naam: &str) -> Option<&'static Veld> {
    lijst.iter().find(|v| v.naam == naam)
}

impl Sleutel {
    fn naam(&self) -> String {
        match self {
            Sleutel::Recht { agent, gereedschap, handeling } => format!("agent.{agent}.recht.{gereedschap}.{handeling}"),
            Sleutel::Autonomie { agent } => format!("agent.{agent}.autonomie"),
            Sleutel::Model { agent } => format!("agent.{agent}.model"),
            Sleutel::Budget { agent, veld } => format!("agent.{agent}.budget.{veld}"),
            Sleutel::KennisVan { agent } => format!("agent.{agent}.kennis_van"),
            Sleutel::Systeem(v) => format!("systeem.{v}"),
            Sleutel::Weergave(v) => format!("weergave.{v}"),
            Sleutel::Koppeling(k) => format!("koppeling.{k}"),
            Sleutel::Automatisering(id) => format!("automatisering.{id}.status"),
        }
    }

    fn agent(&self) -> Option<&str> {
        match self {
            Sleutel::Recht { agent, .. } | Sleutel::Autonomie { agent } | Sleutel::Model { agent } | Sleutel::Budget { agent, .. } | Sleutel::KennisVan { agent } => Some(agent),
            _ => None,
        }
    }

    fn regel(&self) -> Regel {
        // B559: ARIA praat en werkt als de CEO-agent (`assistent`: model_agent "ceo"). Meer rechten, budget of Brain-toegang
        // voor die agent is dus meer voor ARIA zelf: dat gaat nooit via de chat, ook niet na Bevestigen.
        if self.agent() == Some(ARIA_AGENT) && !matches!(self, Sleutel::Model { .. }) {
            return Regel::NietRuimer(ARIA_AGENT_EIGEN);
        }
        match self {
            Sleutel::Systeem(v) => veld_in(SYSTEEM, v).map(|v| v.regel).unwrap_or(Regel::Vrij),
            Sleutel::Weergave(_) | Sleutel::Koppeling(_) | Sleutel::Automatisering(_) | Sleutel::Model { .. } | Sleutel::KennisVan { .. } => Regel::Vrij,
            Sleutel::Recht { .. } => Regel::Vrij,
            Sleutel::Autonomie { .. } => Regel::NietRuimer("Meer zelfstandigheid betekent minder goedkeuringen. Dat zet je zelf hoger bij Agents → Zelfstandigheid in het ARNET-venster"),
            Sleutel::Budget { veld, .. } => {
                if BUDGET.iter().any(|(b, _, geld)| b == veld && *geld) {
                    Regel::NietRuimer("Een geldlimiet ruimer maken of weghalen kan niet vanuit de chat. Dat doe je zelf bij Agents → Budget")
                } else {
                    Regel::Vrij
                }
            }
        }
    }
}

/// "de Shopify-agent" → id via de bestaande zoekfunctie van B517 (niet gokken bij meer treffers).
fn agent_id(conn: &Connection, t: &str) -> Result<String, String> {
    if agents::get(conn, t).is_ok() {
        return Ok(t.to_string());
    }
    Ok(crate::aria_instellingen::vind_agent(conn, &t.replace('_', " "))?.id)
}

fn lees_sleutel(conn: &Connection, raw: &str) -> Result<Sleutel, String> {
    let raw = raw.trim().to_lowercase();
    let delen: Vec<&str> = raw.split('.').collect();
    let onbekend = || format!("Onbekende instelling \"{raw}\". Vraag eerst \"toon instellingen\" voor de echte namen");
    match delen.as_slice() {
        ["agent", a, rest @ ..] => {
            let agent = agent_id(conn, a)?;
            match rest {
                ["recht", g, h] => {
                    let g = TOOLS.iter().map(|(id, _)| *id).find(|id| id == g).ok_or_else(onbekend)?;
                    let h = OPS.iter().map(|(id, _)| *id).find(|id| id == h).ok_or_else(onbekend)?;
                    Ok(Sleutel::Recht { agent, gereedschap: g, handeling: h })
                }
                ["autonomie"] | ["zelfstandigheid"] => Ok(Sleutel::Autonomie { agent }),
                ["model"] => Ok(Sleutel::Model { agent }),
                ["budget", v] => Ok(Sleutel::Budget { agent, veld: BUDGET.iter().map(|(b, _, _)| *b).find(|b| b == v).ok_or_else(onbekend)? }),
                ["kennis_van"] | ["brain"] => Ok(Sleutel::KennisVan { agent }),
                _ => Err(onbekend()),
            }
        }
        ["systeem", v] => veld_in(SYSTEEM, v).map(|v| Sleutel::Systeem(v.naam)).ok_or_else(onbekend),
        ["weergave", v] => veld_in(WEERGAVE, v).map(|v| Sleutel::Weergave(v.naam)).ok_or_else(onbekend),
        ["koppeling", app, deel] => {
            let k = format!("{app}.{deel}");
            store::APP_FEATURES.iter().find(|f| **f == k).map(|f| Sleutel::Koppeling(f)).ok_or_else(onbekend)
        }
        ["automatisering", id, "status"] | ["automatisering", id] => id.trim_start_matches('#').parse().map(Sleutel::Automatisering).map_err(|_| onbekend()),
        _ => Err(onbekend()),
    }
}

fn settings_json(paths: &Paths) -> Result<Value, String> {
    serde_json::to_value(store::load_settings(paths)?).map_err(|e| e.to_string())
}

fn weergave_json(paths: &Paths) -> Result<Value, String> {
    serde_json::to_value(crate::weergave::load(paths)).map_err(|e| e.to_string())
}

/// De echte waarde nu, uit de database of het bestand (geen kopie, geen voorbeeld).
fn lees(conn: &Connection, paths: &Paths, s: &Sleutel) -> Result<Value, String> {
    let cfg = || s.agent().map(|a| agentconfig::get(conn, a).map(|c| c.config)).transpose();
    Ok(match s {
        Sleutel::Recht { gereedschap, handeling, .. } => {
            json!(cfg()?.unwrap().tools.get(*gereedschap).is_some_and(|o| o.iter().any(|x| x == handeling)))
        }
        Sleutel::Autonomie { .. } => json!(cfg()?.unwrap().autonomy),
        Sleutel::Model { .. } => {
            let m = cfg()?.unwrap().model.primary;
            if m.provider.is_empty() || m.provider == "standaard" { json!("standaard") } else { json!(format!("{} {}", m.provider, m.model).trim()) }
        }
        Sleutel::Budget { veld, .. } => {
            let b = cfg()?.unwrap().budget;
            match *veld {
                "tokens_per_dag" => json!(b.tokens_per_day),
                "tokens_per_maand" => json!(b.tokens_per_month),
                "centen_per_dag" => json!(b.cents_per_day),
                _ => json!(b.cents_per_month),
            }
        }
        Sleutel::KennisVan { .. } => json!(cfg()?.unwrap().kennis_van),
        Sleutel::Systeem(v) => settings_json(paths)?.get(*v).cloned().unwrap_or(Value::Null),
        // B559: getallen in weergave.json zijn f32 (1.2 wordt 1.2000000476837158); afgerond op 2 decimalen zodat het
        // overzicht 1.2 toont en de controle na het schrijven (1.1 → f32 → terug) niet onterecht "mislukt" zegt.
        Sleutel::Weergave(v) => match weergave_json(paths)?.get(*v).cloned().unwrap_or(Value::Null) {
            Value::Number(n) if !n.is_i64() && !n.is_u64() => n.as_f64().map(|f| json!((f * 100.0).round() / 100.0)).unwrap_or(Value::Number(n)),
            w => w,
        },
        Sleutel::Koppeling(k) => json!(!store::load_settings(paths)?.apps_off.iter().any(|x| x == k)),
        Sleutel::Automatisering(id) => json!(crate::planner::get(conn, *id)?.status),
    })
}

fn aan_uit(t: &str) -> Option<bool> {
    match t.trim().to_lowercase().as_str() {
        "aan" | "ja" | "true" | "on" | "1" => Some(true),
        "uit" | "nee" | "false" | "off" | "0" => Some(false),
        _ => None,
    }
}

/// Tekst uit de chat ("aan", "3", "anthropic claude-opus-5-5", "lezen, schrijven") naar de juiste soort waarde.
fn lees_waarde(s: &Sleutel, oud: &Value, t: &str) -> Result<Value, String> {
    let t = t.trim();
    if t.chars().count() > 120 || t.contains(['\n', ';', '<', '>']) {
        return Err("Die waarde kan ik niet gebruiken".into());
    }
    let leeg = matches!(t.to_lowercase().as_str(), "" | "geen" | "leeg" | "geen limiet" | "none");
    match s {
        Sleutel::Model { .. } => {
            let mut w = t.split_whitespace();
            let ab = w.next().unwrap_or("standaard").to_lowercase();
            let ab = if matches!(ab.as_str(), "standaard" | "instellingen" | "default") { "standaard".to_string() } else { ab };
            if !PROVIDERS.contains(&ab.as_str()) {
                return Err(format!("Onbekende AI-dienst \"{ab}\". Kies uit: {}", PROVIDERS.join(", ")));
            }
            let model = w.collect::<Vec<_>>().join(" ");
            if ab != "standaard" && model.is_empty() {
                return Err("Noem ook het model (bijvoorbeeld anthropic claude-opus-5-5)".into());
            }
            if !model.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '-')) {
                return Err("Ongeldige modelnaam".into());
            }
            Ok(json!(if ab == "standaard" { ab } else { format!("{ab} {model}") }))
        }
        Sleutel::Automatisering(_) => match t.to_lowercase().as_str() {
            "actief" | "aan" | "hervat" | "hervatten" => Ok(json!("actief")),
            "gepauzeerd" | "pauze" | "uit" | "pauzeer" | "pauzeren" => Ok(json!("gepauzeerd")),
            _ => Err("Kies actief of gepauzeerd".into()),
        },
        Sleutel::Budget { .. } if leeg => Ok(Value::Null),
        Sleutel::Budget { .. } => t
            .replace(['.', ' '], "")
            .parse::<u64>()
            .ok()
            .filter(|n| *n <= MAX_BUDGET)
            .map(|n| json!(n))
            .ok_or_else(|| format!("Noem een heel getal tot {MAX_BUDGET} of \"geen\"")),
        _ => match oud {
            Value::Bool(_) => aan_uit(t).map(Value::Bool).ok_or_else(|| "Kies aan of uit".into()),
            Value::Number(n) if n.is_f64() && !n.is_i64() && !n.is_u64() => t.replace(',', ".").parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| json!((n * 100.0).round() / 100.0)).ok_or_else(|| "Noem een getal".to_string()),
            Value::Number(_) => t.parse::<i64>().map(|n| json!(n)).map_err(|_| "Noem een heel getal".into()),
            Value::Array(_) if leeg => Ok(json!([])),
            Value::Array(_) => Ok(json!(t.split([',', ' ']).map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect::<Vec<_>>())),
            _ => Ok(json!(t)),
        },
    }
}

/// Leesbare waarde voor de chat.
fn tekst(v: &Value) -> String {
    match v {
        Value::Bool(true) => "aan".into(),
        Value::Bool(false) => "uit".into(),
        Value::Null => "geen".into(),
        Value::String(s) if s.is_empty() => "(leeg)".into(),
        Value::String(s) => s.clone(),
        Value::Array(a) if a.is_empty() => "geen".into(),
        Value::Array(a) => a.iter().map(tekst).collect::<Vec<_>>().join(", "),
        x => x.to_string(),
    }
}

fn label(conn: &Connection, s: &Sleutel) -> String {
    let naam = |a: &str| agents::get(conn, a).map(|x| x.name).unwrap_or_else(|_| a.to_string());
    match s {
        Sleutel::Recht { agent, gereedschap, handeling } => format!("{}: recht {gereedschap} {handeling}", naam(agent)),
        Sleutel::Autonomie { agent } => format!("{}: zelfstandigheid (0–4)", naam(agent)),
        Sleutel::Model { agent } => format!("{}: AI-model", naam(agent)),
        Sleutel::Budget { agent, veld } => format!("{}: {}", naam(agent), BUDGET.iter().find(|b| b.0 == *veld).map(|b| b.1).unwrap_or(veld)),
        Sleutel::KennisVan { agent } => format!("{}: mag het ARNET Brain-geheugen lezen van", naam(agent)),
        Sleutel::Systeem(v) => veld_in(SYSTEEM, v).map(|v| v.label.to_string()).unwrap_or_default(),
        Sleutel::Weergave(v) => veld_in(WEERGAVE, v).map(|v| v.label.to_string()).unwrap_or_default(),
        Sleutel::Koppeling(k) => format!("Koppeling {k}"),
        Sleutel::Automatisering(id) => format!("Automatisering \"{}\"", crate::planner::get(conn, *id).map(|a| a.title).unwrap_or_else(|_| format!("#{id}"))),
    }
}

/// Is `nieuw` ruimer dan `oud`? (aan i.p.v. uit, hoger getal, geen limiet i.p.v. een limiet, extra lijstitems).
fn ruimer(oud: &Value, nieuw: &Value) -> bool {
    match (oud, nieuw) {
        (Value::Bool(o), Value::Bool(n)) => !o && *n,
        (Value::Number(o), Value::Number(n)) => n.as_f64() > o.as_f64(),
        (Value::Number(_), Value::Null) => true,
        (Value::Array(o), Value::Array(n)) => n.iter().any(|x| !o.contains(x)),
        _ => false,
    }
}

/// Mag dit vanuit de chat, en wat is het gevolg?
fn beoordeel(s: &Sleutel, oud: &Value, nieuw: &Value) -> Result<(&'static str, String), String> {
    if let Sleutel::Recht { gereedschap, handeling, .. } = s {
        if (*gereedschap == "geld" || *handeling == "betalen") && nieuw == &json!(true) {
            return Err("Het recht om te betalen zet ik niet vanuit de chat. Dat doe je zelf bij Agents → Rechten, met een harde limiet".into());
        }
    }
    match s.regel() {
        Regel::NietRuimer(why) if ruimer(oud, nieuw) => return Err(why.into()),
        Regel::NietZwakker(why) if ruimer(nieuw, oud) => return Err(why.into()),
        _ => {}
    }
    let erbij = ruimer(oud, nieuw);
    Ok(match s {
        Sleutel::Recht { gereedschap, handeling, .. } => {
            let wat = TOOLS.iter().find(|t| t.0 == *gereedschap).map(|t| t.1).unwrap_or(gereedschap);
            if erbij {
                ("midden", format!("De agent mag daarna \"{handeling}\" bij {wat}. Wat hij doet blijft binnen zijn budget en goedkeuringen"))
            } else {
                ("laag", format!("De agent mag daarna geen \"{handeling}\" meer bij {wat}; taken die dat nodig hebben wachten op jou"))
            }
        }
        Sleutel::Autonomie { .. } => ("laag", "Minder zelfstandig: meer stappen wachten op jouw goedkeuring".into()),
        Sleutel::Model { .. } => ("midden", "Nieuwe taken van deze agent gebruiken dit model; een betaald model kost tegoed".into()),
        Sleutel::Budget { .. } => ("laag", "De nieuwe limiet geldt meteen voor nieuwe taken".into()),
        Sleutel::KennisVan { .. } if erbij => ("midden", "De agent kan daarna meer herinneringen uit ARNET Brain lezen".into()),
        Sleutel::KennisVan { .. } => ("laag", "De agent leest daarna minder herinneringen uit ARNET Brain".into()),
        Sleutel::Systeem(v) if veld_in(SYSTEEM, v).is_some_and(|f| f.groep == "modellen") => ("midden", "Geldt voor nieuwe vragen aan de AI; een betaalde dienst kost tegoed".into()),
        Sleutel::Systeem(v) if veld_in(SYSTEEM, v).is_some_and(|f| f.groep == "aria") => ("laag", "ARIA kan dit daarna niet meer; weer aanzetten doe je zelf in het ARNET-venster".into()),
        Sleutel::Systeem(_) => ("laag", "Geldt meteen in heel ARNET".into()),
        Sleutel::Weergave(_) => ("laag", "Je ziet het meteen in het venster".into()),
        Sleutel::Koppeling(_) if erbij => ("midden", "ARNET leest daarna weer uit dit onderdeel van de koppeling".into()),
        Sleutel::Koppeling(_) => ("laag", "ARNET leest daarna niets meer uit dit onderdeel van de koppeling".into()),
        Sleutel::Automatisering(_) if nieuw == &json!("actief") => ("midden", "De automatisering draait weer volgens haar schema, met de rechten en het budget van haar agent".into()),
        Sleutel::Automatisering(_) => ("laag", "De automatisering draait niet meer tot je haar hervat".into()),
    })
}

/// Schrijft via de gewone route van het scherm waar de instelling hoort.
fn schrijf(conn: &Connection, paths: &Paths, s: &Sleutel, nieuw: &Value, notitie: &str) -> Result<(), String> {
    let patch = |naam: &str, v: Value| {
        let mut m = serde_json::Map::new();
        m.insert(naam.to_string(), v);
        store::patch_settings(paths, &m).map(|_| ())
    };
    if let Some(a) = s.agent() {
        if matches!(s, Sleutel::Model { .. }) {
            let t = nieuw.as_str().unwrap_or("standaard");
            let (ab, model) = t.split_once(' ').unwrap_or((t, ""));
            return crate::agentbeheer::set_model(conn, paths, a, ab, model, agentconfig::USER).map(|_| ());
        }
        let mut cfg = agentconfig::get(conn, a)?.config;
        match s {
            Sleutel::Recht { gereedschap, handeling, .. } => {
                let ops = cfg.tools.entry(gereedschap.to_string()).or_default();
                ops.retain(|o| o != handeling);
                if nieuw == &json!(true) {
                    ops.push(handeling.to_string());
                }
                cfg.tools.retain(|_, o| !o.is_empty());
            }
            Sleutel::Autonomie { .. } => cfg.autonomy = nieuw.as_u64().filter(|n| *n <= 4).ok_or("Zelfstandigheid is 0 tot en met 4")? as u8,
            Sleutel::Budget { veld, .. } => {
                let n = nieuw.as_u64();
                match *veld {
                    "tokens_per_dag" => cfg.budget.tokens_per_day = n,
                    "tokens_per_maand" => cfg.budget.tokens_per_month = n,
                    "centen_per_dag" => cfg.budget.cents_per_day = n.map(|x| x as i64),
                    _ => cfg.budget.cents_per_month = n.map(|x| x as i64),
                }
            }
            Sleutel::KennisVan { .. } => {
                let lijst: Vec<String> = serde_json::from_value(nieuw.clone()).map_err(|_| "Noem agents, gescheiden door komma's")?;
                let mut ids = Vec::new();
                for x in lijst {
                    let id = agent_id(conn, &x)?;
                    if id != a && !ids.contains(&id) {
                        ids.push(id);
                    }
                }
                cfg.kennis_van = ids;
            }
            _ => unreachable!(),
        }
        return agentconfig::save(conn, paths, a, &cfg, agentconfig::USER, notitie).map(|_| ());
    }
    match s {
        Sleutel::Systeem(v) => patch(v, nieuw.clone()),
        Sleutel::Koppeling(k) => {
            let mut uit = store::load_settings(paths)?.apps_off;
            uit.retain(|x| x != k);
            if nieuw == &json!(false) {
                uit.push(k.to_string());
            }
            patch("apps_off", json!(uit))
        }
        Sleutel::Weergave(v) => {
            let mut w = weergave_json(paths)?;
            w[*v] = nieuw.clone();
            let w: crate::weergave::Weergave = serde_json::from_value(w).map_err(|e| format!("Ongeldige waarde: {e}"))?;
            crate::weergave::save(paths, &w).map(|_| ())
        }
        Sleutel::Automatisering(id) => crate::planner::set_status(conn, paths, *id, nieuw.as_str().unwrap_or(""), chrono::Utc::now()),
        _ => unreachable!(),
    }
}

/// Een voorstel (of een vastgelegde wijziging) zoals de chat het toont.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Wijziging {
    /// 0 als er niets verandert (dan wordt er ook niets vastgelegd).
    pub id: i64,
    pub sleutel: String,
    pub label: String,
    pub nu: String,
    pub straks: String,
    pub gevolg: String,
    /// "laag", "midden" of "hoog".
    pub risico: String,
    /// Altijd waar zolang er iets verandert: niets gaat door zonder jouw klik op Bevestigen.
    pub goedkeuring: bool,
    pub verandert: bool,
    /// "voorgesteld", "toegepast", "mislukt", "afgewezen", "verlopen" of "vervangen" (B561: een nieuwer voorstel voor dezelfde instelling).
    pub status: String,
    pub resultaat: String,
    pub voorgesteld_at: String,
    pub voorgesteld_door: String,
    pub besloten_at: Option<String>,
    /// Een terugzetvoorstel: het nummer van de wijziging die teruggedraaid wordt.
    pub terug_van: Option<i64>,
}

fn rij(r: &rusqlite::Row) -> rusqlite::Result<Wijziging> {
    let oud: String = r.get("oud")?;
    let nieuw: String = r.get("nieuw")?;
    let v = |s: &str| serde_json::from_str::<Value>(s).map(|v| tekst(&v)).unwrap_or_default();
    Ok(Wijziging {
        id: r.get("id")?,
        sleutel: r.get("sleutel")?,
        label: r.get("label")?,
        nu: v(&oud),
        straks: v(&nieuw),
        gevolg: r.get("gevolg")?,
        risico: r.get("risico")?,
        goedkeuring: true,
        verandert: true,
        status: r.get("status")?,
        resultaat: r.get("resultaat")?,
        voorgesteld_at: r.get("voorgesteld_at")?,
        voorgesteld_door: r.get("voorgesteld_door")?,
        besloten_at: r.get("besloten_at")?,
        terug_van: r.get("terug_van")?,
    })
}

pub fn get(conn: &Connection, id: i64) -> Result<Wijziging, String> {
    conn.query_row("SELECT * FROM instelling_wijzigingen WHERE id = ?1", [id], rij).optional().map_err(err)?.ok_or_else(|| format!("Wijziging {id} bestaat niet"))
}

fn door(d: &str) -> &'static str {
    if d == "gebruiker" { "gebruiker" } else { "ARIA" }
}

/// B561: open (nog geldige) voorstellen voor dezelfde instelling, met hun nieuwe waarde.
fn open_voorstellen(conn: &Connection, sleutel: &str) -> Result<Vec<(i64, Value)>, String> {
    let mut st = conn
        .prepare("SELECT id, nieuw FROM instelling_wijzigingen WHERE sleutel = ?1 AND status = 'voorgesteld' AND voorgesteld_at >= ?2 ORDER BY id")
        .map_err(err)?;
    let rijen = st
        .query_map(params![sleutel, store::minutes_ago(GELDIG_MINUTEN)], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    Ok(rijen.into_iter().map(|(id, n)| (id, serde_json::from_str(&n).unwrap_or(Value::Null))).collect())
}

fn voorstel_maken(conn: &Connection, paths: &Paths, s: &Sleutel, nieuw: Value, voorgesteld_door: &str, terug_van: Option<i64>) -> Result<Wijziging, String> {
    let oud = lees(conn, paths, s)?;
    let lab = label(conn, s);
    // B561: één open voorstel per instelling. Twee keer op dezelfde schakelaar klikken gaf twee voorstellen; het tweede
    // mislukte daarna als "intussen gewijzigd". Nu: dezelfde nieuwe waarde = hetzelfde voorstel terug; een andere waarde
    // (of weer de huidige) sluit het oude af, zodat er nooit twee tegenstrijdige Bevestigen-knoppen openstaan.
    let open = open_voorstellen(conn, &s.naam())?;
    if oud != nieuw {
        if let Some((id, _)) = open.iter().find(|(_, n)| n == &nieuw) {
            return get(conn, *id);
        }
    }
    let vervallen = |reden: &str| -> Result<(), String> {
        for (id, _) in &open {
            conn.execute("UPDATE instelling_wijzigingen SET status = 'vervangen', resultaat = ?2, besloten_at = ?3 WHERE id = ?1 AND status = 'voorgesteld'", params![id, reden, store::now()]).map_err(err)?;
        }
        Ok(())
    };
    if oud == nieuw {
        vervallen("Vervallen: de instelling blijft zoals ze is")?;
        return Ok(Wijziging {
            id: 0,
            sleutel: s.naam(),
            label: lab,
            nu: tekst(&oud),
            straks: tekst(&nieuw),
            gevolg: "Dat staat al zo; er verandert niets".into(),
            risico: "laag".into(),
            goedkeuring: false,
            verandert: false,
            status: "toegepast".into(),
            resultaat: String::new(),
            voorgesteld_at: store::now(),
            voorgesteld_door: door(voorgesteld_door).into(),
            besloten_at: None,
            terug_van,
        });
    }
    let (risico, gevolg) = beoordeel(s, &oud, &nieuw)?;
    conn.execute(
        "INSERT INTO instelling_wijzigingen (voorgesteld_at, voorgesteld_door, sleutel, label, oud, nieuw, gevolg, risico, status, resultaat, terug_van)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'voorgesteld', '', ?9)",
        params![store::now(), door(voorgesteld_door), s.naam(), lab, oud.to_string(), nieuw.to_string(), gevolg, risico, terug_van],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    vervallen(&format!("Vervangen door voorstel #{id}"))?;
    get(conn, id)
}

/// Stap 1: laat zien wat er verandert en leg het voorstel vast. Verandert zelf niets.
pub fn voorstellen(conn: &Connection, paths: &Paths, sleutel: &str, waarde: &str, voorgesteld_door: &str) -> Result<Wijziging, String> {
    let s = lees_sleutel(conn, sleutel)?;
    let oud = lees(conn, paths, &s)?;
    let mut nieuw = lees_waarde(&s, &oud, waarde)?;
    if let Sleutel::KennisVan { agent } = &s {
        // Namen worden id's (zelfde vorm als wat er na het opslaan staat), zonder de agent zelf en zonder dubbele.
        let mut ids: Vec<String> = Vec::new();
        for x in nieuw.as_array().cloned().unwrap_or_default() {
            let id = agent_id(conn, x.as_str().unwrap_or_default())?;
            if &id != agent && !ids.contains(&id) {
                ids.push(id);
            }
        }
        nieuw = json!(ids);
    }
    voorstel_maken(conn, paths, &s, nieuw, voorgesteld_door, None)
}

fn sluit(conn: &Connection, id: i64, status: &str, resultaat: &str) -> Result<Wijziging, String> {
    conn.execute("UPDATE instelling_wijzigingen SET status = ?2, resultaat = ?3, besloten_at = ?4 WHERE id = ?1", params![id, status, resultaat, store::now()]).map_err(err)?;
    get(conn, id)
}

fn verlopen(w: &Wijziging) -> bool {
    chrono::DateTime::parse_from_rfc3339(&w.voorgesteld_at).map(|t| chrono::Utc::now().signed_duration_since(t) > chrono::Duration::minutes(GELDIG_MINUTEN)).unwrap_or(true)
}

/// Stap 2: de gebruiker klikte op Bevestigen. Schrijft, controleert dat het echt veranderd is en legt de uitkomst vast.
/// Alleen het Tauri-commando achter de knop roept dit aan; ARIA kan alleen [`voorstellen`].
pub fn bevestigen(conn: &Connection, paths: &Paths, id: i64) -> Result<Wijziging, String> {
    let w = get(conn, id)?;
    if w.status == "vervangen" {
        // B567: "Vervallen" = de gebruiker koos weer de huidige waarde; dan is er geen nieuwer voorstel om naar te verwijzen.
        if w.resultaat.starts_with("Vervallen") {
            return Err(format!("Voorstel #{id} is vervallen: {} bleef zoals het was. Er is niets veranderd", w.label));
        }
        return Err(format!("Voorstel #{id} is vervangen door een nieuwer voorstel voor {}. Gebruik de Bevestigen-knop van dat voorstel", w.label));
    }
    if w.status != "voorgesteld" {
        return Err(format!("Wijziging {id} is al {}", w.status));
    }
    if verlopen(&w) {
        sluit(conn, id, "verlopen", "Niet op tijd bevestigd")?;
        return Err(format!("Dit voorstel is ouder dan {GELDIG_MINUTEN} minuten. Vraag ARIA het opnieuw voor te stellen"));
    }
    if emergency_active(paths) {
        return Err(crate::brain_core::ARIA_NOODSTOP.into());
    }
    // Eerst het voorstel claimen: een dubbele klik (of klik plus getypt "ja") voert het maar één keer uit.
    let geclaimd = conn.execute("UPDATE instelling_wijzigingen SET status = 'bezig' WHERE id = ?1 AND status = 'voorgesteld'", [id]).map_err(err)?;
    if geclaimd != 1 {
        return Err(format!("Wijziging {id} wordt al uitgevoerd of is al afgehandeld"));
    }
    match uitvoeren(conn, paths, &w) {
        Ok(()) => {
            let klaar = sluit(conn, id, "toegepast", "Gecontroleerd: de nieuwe waarde staat erin")?;
            let _ = append_log(paths, "gebruiker", "Instelling gewijzigd via ARIA", &format!("#{id} {}: {} → {} (gecontroleerd)", w.label, w.nu, w.straks));
            Ok(klaar)
        }
        Err(e) => {
            let _ = sluit(conn, id, "mislukt", &e);
            let _ = append_log(paths, "gebruiker", "Instelling niet gewijzigd (via ARIA)", &format!("#{id} {}: {e}", w.label));
            Err(e)
        }
    }
}

/// Het eigenlijke schrijven van een geclaimd voorstel, met de controles vooraf en het teruglezen achteraf.
fn uitvoeren(conn: &Connection, paths: &Paths, w: &Wijziging) -> Result<(), String> {
    let s = lees_sleutel(conn, &w.sleutel)?;
    let (oud, nieuw): (Value, Value) = conn
        .query_row("SELECT oud, nieuw FROM instelling_wijzigingen WHERE id = ?1", [w.id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(err)
        .and_then(|(o, n)| Ok((serde_json::from_str(&o).map_err(|e| e.to_string())?, serde_json::from_str(&n).map_err(|e| e.to_string())?)))?;
    // Opnieuw beoordelen: de grenzen gelden op het moment van schrijven, niet alleen bij het voorstel.
    beoordeel(&s, &oud, &nieuw)?;
    if lees(conn, paths, &s)? != oud {
        return Err("Deze instelling is intussen op een andere plek gewijzigd. Vraag ARIA het opnieuw voor te stellen".into());
    }
    let notitie = match w.terug_van {
        Some(t) => format!("wijziging {t} teruggezet (via de chat met ARIA, #{})", w.id),
        None => format!("{} → {} (via de chat met ARIA, #{})", w.nu, w.straks, w.id),
    };
    schrijf(conn, paths, &s, &nieuw, &notitie)?;
    let echt = lees(conn, paths, &s).map_err(|e| format!("Opgeslagen, maar teruglezen lukte niet ({e}); kijk zelf of de nieuwe waarde erin staat"))?;
    if echt != nieuw {
        return Err(format!("Opgeslagen, maar de instelling staat nu op \"{}\" in plaats van \"{}\"", tekst(&echt), w.straks));
    }
    Ok(())
}

/// De gebruiker koos "Niet doen".
pub fn afwijzen(conn: &Connection, id: i64) -> Result<Wijziging, String> {
    let w = get(conn, id)?;
    if w.status != "voorgesteld" {
        return Err(format!("Wijziging {id} is al {}", w.status));
    }
    sluit(conn, id, "afgewezen", "Niet bevestigd")
}

/// Een eerdere wijziging terugdraaien: een nieuw voorstel met de oude waarde (weer met Bevestigen).
pub fn terugzetten(conn: &Connection, paths: &Paths, id: i64, voorgesteld_door: &str) -> Result<Wijziging, String> {
    let w = get(conn, id)?;
    if w.status != "toegepast" {
        return Err(format!("Wijziging {id} is niet toegepast ({}), er valt niets terug te zetten", w.status));
    }
    let oud: String = conn.query_row("SELECT oud FROM instelling_wijzigingen WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
    let oud: Value = serde_json::from_str(&oud).map_err(|e| e.to_string())?;
    let s = lees_sleutel(conn, &w.sleutel)?;
    voorstel_maken(conn, paths, &s, oud, voorgesteld_door, Some(id))
}

/// B570: leg een al toegepaste wijziging uit de chat (zoals `aria_instellingen`: "stel agent … in") vast in
/// `instelling_wijzigingen`, zodat die zichtbaar is in de instellingen-geschiedenis en ook teruggezet kan worden.
pub(crate) fn noteer_toegepast(conn: &Connection, sleutel: &str, oud: Value, nieuw: Value, voorgesteld_door: &str, resultaat: &str) -> Result<i64, String> {
    let s = lees_sleutel(conn, sleutel)?;
    let lab = label(conn, &s);
    let (risico, gevolg) = beoordeel(&s, &oud, &nieuw).unwrap_or(("midden", String::new()));
    let nu = store::now();
    conn.execute(
        "INSERT INTO instelling_wijzigingen (voorgesteld_at, voorgesteld_door, besloten_at, sleutel, label, oud, nieuw, gevolg, risico, status, resultaat, terug_van)
         VALUES (?1, ?2, ?1, ?3, ?4, ?5, ?6, ?7, ?8, 'toegepast', ?9, NULL)",
        params![nu, door(voorgesteld_door), s.naam(), lab, oud.to_string(), nieuw.to_string(), gevolg, risico, resultaat],
    )
    .map_err(err)?;
    Ok(conn.last_insert_rowid())
}

/// Geschiedenis: "vandaag", "gisteren", "week", "maand" of "alles" (lokale dagen), eventueel alleen sleutels die met
/// `filter` beginnen of de naam bevatten. Nieuwste eerst. Verlopen voorstellen worden hier ook als verlopen getoond.
pub fn geschiedenis(conn: &Connection, periode: &str, filter: Option<&str>, limiet: usize) -> Result<Vec<Wijziging>, String> {
    conn.execute(
        "UPDATE instelling_wijzigingen SET status = 'verlopen', resultaat = 'Niet op tijd bevestigd', besloten_at = ?1 WHERE status = 'voorgesteld' AND voorgesteld_at < ?2",
        params![store::now(), store::minutes_ago(GELDIG_MINUTEN)],
    )
    .map_err(err)?;
    let vandaag = chrono::Local::now().date_naive();
    let (van, tot) = match periode.trim().to_lowercase().as_str() {
        "vandaag" => (vandaag, vandaag),
        "gisteren" => (vandaag - chrono::Duration::days(1), vandaag - chrono::Duration::days(1)),
        "week" | "deze week" => (vandaag - chrono::Duration::days(7), vandaag),
        "maand" => (vandaag - chrono::Duration::days(31), vandaag),
        _ => (chrono::NaiveDate::MIN, chrono::NaiveDate::MAX),
    };
    let mut stmt = conn.prepare("SELECT * FROM instelling_wijzigingen ORDER BY id DESC LIMIT 2000").map_err(err)?;
    let alle = stmt.query_map([], rij).map_err(err)?.collect::<Result<Vec<_>, _>>().map_err(err)?;
    let f = filter.map(|f| f.trim().to_lowercase()).filter(|f| !f.is_empty());
    Ok(alle
        .into_iter()
        .filter(|w| {
            let dag = chrono::DateTime::parse_from_rfc3339(&w.voorgesteld_at).map(|t| t.with_timezone(&chrono::Local).date_naive()).unwrap_or(vandaag);
            dag >= van && dag <= tot
        })
        .filter(|w| f.as_ref().is_none_or(|f| w.sleutel.contains(f.as_str()) || w.label.to_lowercase().contains(f.as_str())))
        .take(limiet.clamp(1, 200))
        .collect())
}

/// Eén schakelaar binnen een rij (bijvoorbeeld "lezen" bij het recht Web).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Optie {
    pub sleutel: String,
    pub label: String,
    pub aan: bool,
    /// Kun je dit vanuit de chat omzetten? Zo niet: `uitleg` zegt waar wel.
    pub wijzigbaar: bool,
    pub uitleg: Option<String>,
    /// B567: zie [`Wacht`].
    pub wacht: Option<Wacht>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Rij {
    pub sleutel: String,
    pub label: String,
    pub waarde: String,
    /// "aanuit", "getal", "tekst", "lijst", "keuze" of "rechten" (dan staan de schakelaars in `opties`).
    pub soort: String,
    pub aan: Option<bool>,
    pub keuzes: Vec<String>,
    pub opties: Vec<Optie>,
    pub wijzigbaar: bool,
    pub uitleg: Option<String>,
    /// B567: er staat al een voorstel open voor deze instelling (wacht op Bevestigen).
    pub wacht: Option<Wacht>,
}

/// B567: een open voorstel bij een rij of schakelaar, zodat de tabel "wacht op Bevestigen" toont in plaats van de
/// gebruiker nog eens te laten klikken (wat eerder een tweede voorstel gaf).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Wacht {
    pub id: i64,
    pub straks: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overzicht {
    pub onderwerp: String,
    pub titel: String,
    pub rijen: Vec<Rij>,
}

/// Mag deze sleutel in een richting veranderen? (Voor de schakelaars: wat de chat niet mag, staat er grijs bij.)
fn uitleg_voor(s: &Sleutel, oud: &Value) -> (bool, Option<String>) {
    let ander = match oud {
        Value::Bool(b) => json!(!b),
        _ => return (true, None),
    };
    match beoordeel(s, oud, &ander) {
        Ok(_) => (true, None),
        Err(e) => (false, Some(e)),
    }
}

fn rij_voor(conn: &Connection, paths: &Paths, s: Sleutel, keuzes: Vec<String>) -> Result<Rij, String> {
    let v = lees(conn, paths, &s)?;
    let (wijzigbaar, uitleg) = uitleg_voor(&s, &v);
    let soort = match (&v, keuzes.is_empty()) {
        (_, false) => "keuze",
        (Value::Bool(_), _) => "aanuit",
        (Value::Number(_), _) | (Value::Null, _) => "getal",
        (Value::Array(_), _) => "lijst",
        _ => "tekst",
    };
    Ok(Rij { sleutel: s.naam(), label: label(conn, &s), waarde: tekst(&v), soort: soort.into(), aan: v.as_bool(), keuzes, opties: Vec::new(), wijzigbaar, uitleg, wacht: None })
}

fn agent_rijen(conn: &Connection, paths: &Paths, agent: &str) -> Result<Vec<Rij>, String> {
    let cfg = agentconfig::get(conn, agent)?.config;
    let mut rijen = Vec::new();
    for (g, omschrijving) in TOOLS {
        let ops = cfg.tools.get(g).cloned().unwrap_or_default();
        let opties = OPS
            .iter()
            .map(|(h, hl)| {
                let s = Sleutel::Recht { agent: agent.into(), gereedschap: g, handeling: h };
                let aan = ops.iter().any(|o| o == h);
                let (wijzigbaar, uitleg) = uitleg_voor(&s, &json!(aan));
                Optie { sleutel: s.naam(), label: hl.to_string(), aan, wijzigbaar, uitleg, wacht: None }
            })
            .collect();
        rijen.push(Rij {
            sleutel: format!("agent.{agent}.recht.{g}"),
            label: format!("Rechten: {omschrijving}"),
            waarde: if ops.is_empty() { "geen".into() } else { ops.join(", ") },
            soort: "rechten".into(),
            aan: None,
            keuzes: Vec::new(),
            opties,
            wijzigbaar: true,
            uitleg: None,
            wacht: None,
        });
    }
    rijen.push(rij_voor(conn, paths, Sleutel::Autonomie { agent: agent.into() }, (0..=4).map(|n| n.to_string()).collect())?);
    rijen.push(rij_voor(conn, paths, Sleutel::Model { agent: agent.into() }, Vec::new())?);
    for (b, _, _) in BUDGET {
        rijen.push(rij_voor(conn, paths, Sleutel::Budget { agent: agent.into(), veld: b }, Vec::new())?);
    }
    rijen.push(rij_voor(conn, paths, Sleutel::KennisVan { agent: agent.into() }, Vec::new())?);
    Ok(rijen)
}

/// De echte instellingen van een onderwerp, of van één agent ("agent shopify", "shopify", "de Shopify-agent").
pub fn overzicht(conn: &Connection, paths: &Paths, onderwerp: &str) -> Result<Overzicht, String> {
    let o = onderwerp.trim().to_lowercase();
    let o = o.strip_prefix("instellingen").unwrap_or(&o).trim().to_string();
    let systeem = |groep: &str| -> Result<Vec<Rij>, String> { SYSTEEM.iter().filter(|v| v.groep == groep).map(|v| rij_voor(conn, paths, Sleutel::Systeem(v.naam), Vec::new())).collect() };
    let (onderwerp, titel, rijen) = match o.as_str() {
        "" | "agents" | "team" => {
            let mut rijen = Vec::new();
            for a in agents::list(conn)? {
                let cfg = agentconfig::get(conn, &a.id)?.config;
                rijen.push(Rij {
                    sleutel: format!("agent.{}", a.id),
                    label: a.name.clone(),
                    waarde: format!("{} · zelfstandigheid {} · {}", crate::aria_instellingen::rechten_tekst(&cfg.tools), cfg.autonomy, tekst(&lees(conn, paths, &Sleutel::Model { agent: a.id.clone() })?)),
                    soort: "agent".into(),
                    aan: None,
                    keuzes: Vec::new(),
                    opties: Vec::new(),
                    wijzigbaar: false,
                    uitleg: Some(format!("toon instellingen agent {}", a.id)),
                    wacht: None,
                });
            }
            ("agents".to_string(), "Je agents".to_string(), rijen)
        }
        "systeem" => ("systeem".into(), "Systeeminstellingen".into(), systeem("systeem")?),
        "modellen" | "model" | "ai" => {
            let mut rijen = systeem("modellen")?;
            for a in agents::list(conn)? {
                rijen.push(rij_voor(conn, paths, Sleutel::Model { agent: a.id }, Vec::new())?);
            }
            ("modellen".into(), "AI-modellen en diensten".into(), rijen)
        }
        "koppelingen" | "integraties" | "mcp" => {
            let mut rijen: Vec<Rij> = store::APP_FEATURES.iter().map(|k| rij_voor(conn, paths, Sleutel::Koppeling(k), Vec::new())).collect::<Result<_, _>>()?;
            rijen.extend(systeem("koppelingen")?);
            ("koppelingen".into(), "Koppelingen en MCP".into(), rijen)
        }
        "workflows" | "automatiseringen" => {
            let rijen = crate::planner::list(conn)?
                .into_iter()
                .map(|a| {
                    let mut r = rij_voor(conn, paths, Sleutel::Automatisering(a.id), vec!["actief".into(), "gepauzeerd".into()])?;
                    r.label = a.title.chars().take(80).collect();
                    Ok(r)
                })
                .collect::<Result<_, String>>()?;
            ("workflows".into(), "Workflows en automatiseringen".into(), rijen)
        }
        "brain" | "geheugen" => {
            let mut rijen = systeem("brain")?;
            for a in agents::list(conn)? {
                rijen.push(rij_voor(conn, paths, Sleutel::KennisVan { agent: a.id }, Vec::new())?);
            }
            ("brain".into(), "ARNET Brain en geheugen".into(), rijen)
        }
        "weergave" => ("weergave".into(), "Weergave".into(), WEERGAVE.iter().map(|v| rij_voor(conn, paths, Sleutel::Weergave(v.naam), Vec::new())).collect::<Result<_, _>>()?),
        "aria" => ("aria".into(), "Wat ARIA mag".into(), systeem("aria")?),
        x => {
            let naam = x.strip_prefix("agent").unwrap_or(x).trim();
            let id = agent_id(conn, naam)?;
            let a = agents::get(conn, &id)?;
            (format!("agent {id}"), format!("Instellingen van {}", a.name), agent_rijen(conn, paths, &id)?)
        }
    };
    let mut rijen = rijen;
    markeer_wachtend(conn, &mut rijen)?;
    Ok(Overzicht { onderwerp, titel, rijen })
}

/// B567: zet bij elke rij of schakelaar met een open (nog geldig) voorstel het nummer en de nieuwe waarde.
fn markeer_wachtend(conn: &Connection, rijen: &mut [Rij]) -> Result<(), String> {
    let mut st = conn
        .prepare("SELECT id, sleutel, nieuw FROM instelling_wijzigingen WHERE status = 'voorgesteld' AND voorgesteld_at >= ?1 ORDER BY id")
        .map_err(err)?;
    let open: std::collections::HashMap<String, Wacht> = st
        .query_map([store::minutes_ago(GELDIG_MINUTEN)], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?
        .into_iter()
        .map(|(id, sleutel, nieuw)| (sleutel, Wacht { id, straks: tekst(&serde_json::from_str(&nieuw).unwrap_or(Value::Null)) }))
        .collect();
    if open.is_empty() {
        return Ok(());
    }
    for rij in rijen.iter_mut() {
        rij.wacht = open.get(&rij.sleutel).cloned();
        for o in rij.opties.iter_mut() {
            o.wacht = open.get(&o.sleutel).cloned();
        }
    }
    Ok(())
}

/// Korte tekst van een overzicht voor ARIA's vervolgbeurt (zodat ze de echte sleutels kent).
pub fn als_tekst(o: &Overzicht) -> String {
    let mut out = format!("{}:\n", o.titel);
    for r in &o.rijen {
        if r.opties.is_empty() {
            out.push_str(&format!("- {} = {} [{}]\n", r.label, r.waarde, r.sleutel));
        } else {
            out.push_str(&format!("- {} = {} [{}.<handeling>]\n", r.label, r.waarde, r.sleutel));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open(&p).unwrap();
        (d, p, conn)
    }

    #[test]
    fn overzicht_agent_toont_echte_rechten() {
        let (_d, p, conn) = setup();
        let o = overzicht(&conn, &p, "de Shopify-agent").unwrap();
        assert_eq!(o.onderwerp, "agent shopify");
        let echt = agentconfig::get(&conn, "shopify").unwrap().config;
        for (g, _) in TOOLS {
            let r = o.rijen.iter().find(|r| r.sleutel == format!("agent.shopify.recht.{g}")).unwrap();
            for opt in &r.opties {
                let h = opt.sleutel.rsplit('.').next().unwrap();
                assert_eq!(opt.aan, echt.tools.get(g).is_some_and(|x| x.iter().any(|y| y == h)), "{}", opt.sleutel);
            }
        }
        // Betalen staat er wel, maar niet aan te zetten vanuit de chat.
        let geld = o.rijen.iter().find(|r| r.sleutel == "agent.shopify.recht.geld").unwrap();
        assert!(geld.opties.iter().filter(|x| !x.aan).all(|x| !x.wijzigbaar && x.uitleg.is_some()));
        // Na een wijziging via het scherm Agents laat het overzicht de nieuwe waarde zien (geen kopie).
        let mut cfg = echt.clone();
        cfg.tools.insert("web".into(), vec!["lezen".into()]);
        agentconfig::save(&conn, &p, "shopify", &cfg, agentconfig::USER, "test").unwrap();
        let o = overzicht(&conn, &p, "agent shopify").unwrap();
        assert!(o.rijen.iter().find(|r| r.sleutel == "agent.shopify.recht.web").unwrap().opties.iter().any(|x| x.label == "lezen" && x.aan));
        assert!(als_tekst(&o).contains("agent.shopify.recht.web"));
    }

    #[test]
    fn leesrecht_na_bevestigen_en_gecontroleerd() {
        let (_d, p, conn) = setup();
        let voor = agentconfig::get(&conn, "shopify").unwrap();
        assert!(!voor.config.tools.get("web").is_some_and(|x| x.contains(&"lezen".to_string())));
        let w = voorstellen(&conn, &p, "agent.shopify.recht.web.lezen", "aan", "ARIA").unwrap();
        assert!(w.verandert && w.goedkeuring && w.id > 0 && w.status == "voorgesteld");
        assert_eq!((w.nu.as_str(), w.straks.as_str()), ("uit", "aan"));
        assert!(!w.gevolg.is_empty());
        let w = bevestigen(&conn, &p, w.id).unwrap();
        assert_eq!(w.status, "toegepast");
        assert!(w.resultaat.contains("Gecontroleerd"));
        let na = agentconfig::get(&conn, "shopify").unwrap();
        assert_eq!(na.version, voor.version + 1);
        assert!(na.config.tools["web"].contains(&"lezen".to_string()));
        assert!(agentconfig::permits(&conn, "shopify", "web", "lezen").unwrap());
        // Twee keer bevestigen kan niet.
        assert!(bevestigen(&conn, &p, w.id).is_err());
        // In het actielogboek.
        assert!(store::read_log(&p, 20).unwrap().iter().any(|e| e.action == "Instelling gewijzigd via ARIA" && e.detail.contains("web lezen")));
    }

    #[test]
    fn voorstel_zonder_bevestigen_verandert_niets() {
        let (_d, p, conn) = setup();
        let voor = agentconfig::get(&conn, "shopify").unwrap();
        let w = voorstellen(&conn, &p, "agent.shopify.recht.web.lezen", "aan", "ARIA").unwrap();
        assert_eq!(agentconfig::get(&conn, "shopify").unwrap(), voor, "een voorstel verandert niets");
        let s = voorstellen(&conn, &p, "systeem.notify_sales", "uit", "ARIA").unwrap();
        assert!(store::load_settings(&p).unwrap().notify_sales);
        // Afgewezen: geen effect en niet meer te bevestigen.
        afwijzen(&conn, w.id).unwrap();
        assert!(bevestigen(&conn, &p, w.id).is_err());
        assert_eq!(agentconfig::get(&conn, "shopify").unwrap(), voor);
        // Verlopen: geen effect.
        conn.execute("UPDATE instelling_wijzigingen SET voorgesteld_at = ?2 WHERE id = ?1", params![s.id, store::minutes_ago(GELDIG_MINUTEN + 1)]).unwrap();
        assert!(bevestigen(&conn, &p, s.id).unwrap_err().contains("ouder"));
        assert!(store::load_settings(&p).unwrap().notify_sales);
        assert_eq!(get(&conn, s.id).unwrap().status, "verlopen");
        // Niets veranderd = geen voorstel.
        let z = voorstellen(&conn, &p, "systeem.notify_sales", "aan", "ARIA").unwrap();
        assert!(!z.verandert && z.id == 0);
    }

    #[test]
    fn terugzetten_maakt_nieuw_voorstel_en_zet_oude_waarde_terug() {
        let (_d, p, conn) = setup();
        let w = voorstellen(&conn, &p, "agent.shopify.recht.web.lezen", "aan", "ARIA").unwrap();
        bevestigen(&conn, &p, w.id).unwrap();
        let t = terugzetten(&conn, &p, w.id, "ARIA").unwrap();
        assert_eq!((t.terug_van, t.nu.as_str(), t.straks.as_str(), t.status.as_str()), (Some(w.id), "aan", "uit", "voorgesteld"));
        assert!(agentconfig::permits(&conn, "shopify", "web", "lezen").unwrap(), "terugzetten gaat ook pas na Bevestigen");
        bevestigen(&conn, &p, t.id).unwrap();
        assert!(!agentconfig::permits(&conn, "shopify", "web", "lezen").unwrap());
        // Een voorstel dat niet is toegepast valt niet terug te zetten.
        let x = voorstellen(&conn, &p, "weergave.motion", "uit", "ARIA").unwrap();
        assert!(terugzetten(&conn, &p, x.id, "ARIA").is_err());
    }

    #[test]
    fn systeem_model_koppeling_workflow_weergave() {
        let (_d, p, conn) = setup();
        let doe = |k: &str, v: &str| {
            let w = voorstellen(&conn, &p, k, v, "ARIA").unwrap();
            bevestigen(&conn, &p, w.id).unwrap()
        };
        doe("systeem.notify_sales", "uit");
        assert!(!store::load_settings(&p).unwrap().notify_sales);
        doe("systeem.quiet_from", "21");
        assert_eq!(store::load_settings(&p).unwrap().quiet_from, 21);
        // Model: systeembreed en per agent.
        doe("systeem.ai_rol_groot", "qwen2.5:7b");
        assert_eq!(store::load_settings(&p).unwrap().ai_rol_groot, "qwen2.5:7b");
        doe("agent.marketing.model", "anthropic claude-opus-5-5");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.model, "claude-opus-5-5");
        doe("agent.marketing.model", "standaard");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "standaard");
        assert!(voorstellen(&conn, &p, "agent.marketing.model", "nepdienst x", "ARIA").is_err());
        // Koppeling uit en weer aan.
        doe("koppeling.google.mail", "uit");
        assert!(store::load_settings(&p).unwrap().apps_off.contains(&"google.mail".to_string()));
        doe("koppeling.google.mail", "aan");
        assert!(store::load_settings(&p).unwrap().apps_off.is_empty());
        // MCP uitzetten (strenger) mag; zie `aria_verhoogt_nooit_eigen_rechten` voor aanzetten.
        // Workflow pauzeren en hervatten.
        let a = crate::planner::create(
            &conn,
            &p,
            &crate::planner::NewAutomation {
                title: "Briefing".into(),
                instruction: "Maak een korte briefing van gisteren".into(),
                agent_id: "ceo".into(),
                schedule: crate::planner::Schedule { kind: "dagelijks".into(), time: "08:00".into(), ..Default::default() },
                timezone: "Europe/Amsterdam".into(),
                catch_up: "een_keer".into(),
                max_cost_cents: None,
                concept: Default::default(),
            },
            None,
            chrono::Utc::now(),
        )
        .unwrap();
        let o = overzicht(&conn, &p, "workflows").unwrap();
        let rij = o.rijen.iter().find(|r| r.sleutel == format!("automatisering.{}.status", a.id)).unwrap();
        if rij.waarde == "actief" {
            doe(&rij.sleutel, "pauzeer");
            assert_eq!(crate::planner::get(&conn, a.id).unwrap().status, "gepauzeerd");
            doe(&rij.sleutel, "hervat");
            assert_eq!(crate::planner::get(&conn, a.id).unwrap().status, "actief");
        }
        // Weergave.
        doe("weergave.motion", "uit");
        assert!(!crate::weergave::load(&p).motion);
        // Budget (tokens) en Brain-toegang.
        doe("agent.marketing.budget.tokens_per_dag", "50000");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.budget.tokens_per_day, Some(50000));
        doe("agent.marketing.kennis_van", "finance");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.kennis_van, vec!["finance".to_string()]);
        // Alle onderwerpen zijn te tonen.
        for o in ONDERWERPEN {
            assert!(overzicht(&conn, &p, o).is_ok(), "{o}");
        }
    }

    #[test]
    fn geschiedenis_toont_alles_met_oud_en_nieuw() {
        let (_d, p, conn) = setup();
        let a = voorstellen(&conn, &p, "agent.shopify.recht.web.lezen", "aan", "ARIA").unwrap();
        bevestigen(&conn, &p, a.id).unwrap();
        let b = voorstellen(&conn, &p, "systeem.notify_stock", "uit", "gebruiker").unwrap();
        afwijzen(&conn, b.id).unwrap();
        let g = geschiedenis(&conn, "vandaag", None, 50).unwrap();
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].id, g[0].status.as_str(), g[0].voorgesteld_door.as_str()), (b.id, "afgewezen", "gebruiker"));
        assert_eq!((g[1].nu.as_str(), g[1].straks.as_str(), g[1].status.as_str()), ("uit", "aan", "toegepast"));
        assert!(g[1].besloten_at.is_some());
        assert!(geschiedenis(&conn, "gisteren", None, 50).unwrap().is_empty());
        assert_eq!(geschiedenis(&conn, "alles", Some("shopify"), 50).unwrap().len(), 1);
    }

    #[test]
    fn aria_verhoogt_nooit_eigen_rechten() {
        let (_d, p, conn) = setup();
        for k in ["systeem.aria_beheren", "systeem.computer_control", "systeem.mcp_enabled"] {
            assert!(!lees(&conn, &p, &lees_sleutel(&conn, k).unwrap()).unwrap().as_bool().unwrap(), "{k} staat standaard uit");
            assert!(voorstellen(&conn, &p, k, "aan", "ARIA").is_err(), "{k}");
        }
        assert!(voorstellen(&conn, &p, "systeem.mcp_scopes", "lezen, schrijven", "ARIA").is_err());
        // Uitzetten van iets dat aan staat mag wel (na Bevestigen).
        let mut s = store::load_settings(&p).unwrap();
        s.aria_navigeren = true;
        store::save_settings(&p, &s).unwrap();
        let w = voorstellen(&conn, &p, "systeem.aria_navigeren", "uit", "ARIA").unwrap();
        bevestigen(&conn, &p, w.id).unwrap();
        assert!(!store::load_settings(&p).unwrap().aria_navigeren);
        // Ook via een opgeslagen voorstel kan het niet: bevestigen beoordeelt opnieuw.
        conn.execute(
            "INSERT INTO instelling_wijzigingen (voorgesteld_at, voorgesteld_door, sleutel, label, oud, nieuw, gevolg, risico, status, resultaat) VALUES (?1, 'ARIA', 'systeem.aria_beheren', 'x', 'false', 'true', '', 'laag', 'voorgesteld', '')",
            [store::now()],
        )
        .unwrap();
        assert!(bevestigen(&conn, &p, conn.last_insert_rowid()).is_err());
        assert!(!store::load_settings(&p).unwrap().aria_beheren);
    }

    #[test]
    fn veiligheid_niet_zwakker_via_chat() {
        let (_d, p, conn) = setup();
        let mut s = store::load_settings(&p).unwrap();
        s.geheugen_bescherming = true;
        s.ai_local_only = true;
        store::save_settings(&p, &s).unwrap();
        assert!(voorstellen(&conn, &p, "systeem.geheugen_bescherming", "uit", "ARIA").is_err());
        assert!(voorstellen(&conn, &p, "systeem.ai_local_only", "uit", "ARIA").is_err());
        // Betalen, meer zelfstandigheid en ruimere geldlimieten niet; strenger wel.
        assert!(voorstellen(&conn, &p, "agent.shopify.recht.geld.betalen", "aan", "ARIA").unwrap_err().contains("betalen"));
        assert!(voorstellen(&conn, &p, "agent.shopify.recht.winkel.betalen", "aan", "ARIA").is_err());
        let auto = agentconfig::autonomy(&conn, "shopify").unwrap();
        if auto < 4 {
            assert!(voorstellen(&conn, &p, "agent.shopify.autonomie", &(auto + 1).to_string(), "ARIA").is_err());
        }
        if auto > 0 {
            let w = voorstellen(&conn, &p, "agent.shopify.autonomie", "0", "ARIA").unwrap();
            bevestigen(&conn, &p, w.id).unwrap();
            assert_eq!(agentconfig::autonomy(&conn, "shopify").unwrap(), 0);
        }
        let w = voorstellen(&conn, &p, "agent.shopify.budget.centen_per_dag", "500", "ARIA");
        let huidig = agentconfig::get(&conn, "shopify").unwrap().config.budget.cents_per_day;
        if huidig.is_none() {
            assert!(w.is_ok(), "een limiet zetten waar er geen was is strenger en mag");
            bevestigen(&conn, &p, w.unwrap().id).unwrap();
            assert!(voorstellen(&conn, &p, "agent.shopify.budget.centen_per_dag", "900", "ARIA").is_err(), "ruimer niet");
            assert!(voorstellen(&conn, &p, "agent.shopify.budget.centen_per_dag", "geen", "ARIA").is_err(), "weghalen niet");
        }
        // Noodstop is geen sleutel: niet te zien en niet te wijzigen.
        assert!(voorstellen(&conn, &p, "systeem.noodstop", "uit", "ARIA").is_err());
    }

    #[test]
    fn geen_geheimen_in_overzicht() {
        let (_d, p, conn) = setup();
        let mut s = store::load_settings(&p).unwrap();
        s.company_iban = "NL91ABNA0417164300".into();
        s.smtp_username = "geheim@voorbeeld.nl".into();
        store::save_settings(&p, &s).unwrap();
        for o in ONDERWERPEN {
            let t = serde_json::to_string(&overzicht(&conn, &p, o).unwrap()).unwrap();
            assert!(!t.contains("NL91ABNA") && !t.contains("geheim@"), "{o}");
        }
        for k in ["systeem.company_iban", "systeem.smtp_username", "systeem.revision", "systeem.shopify_client_id"] {
            assert!(voorstellen(&conn, &p, k, "x", "ARIA").is_err(), "{k}");
        }
    }

    #[test]
    fn noodstop_en_intussen_gewijzigd() {
        let (_d, p, conn) = setup();
        let w = voorstellen(&conn, &p, "systeem.notify_sales", "uit", "ARIA").unwrap();
        store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(bevestigen(&conn, &p, w.id).is_err());
        assert!(store::load_settings(&p).unwrap().notify_sales);
        store::set_emergency_stop(&p, false, "").unwrap();
        // Intussen in het scherm gewijzigd: niet blind overschrijven.
        let mut s = store::load_settings(&p).unwrap();
        s.notify_sales = false;
        store::save_settings(&p, &s).unwrap();
        assert!(bevestigen(&conn, &p, w.id).unwrap_err().contains("intussen"));
        assert_eq!(get(&conn, w.id).unwrap().status, "mislukt");
    }

    #[test]
    fn dubbel_bevestigen_en_brain_toegang() {
        let (_d, p, conn) = setup();
        // Al geclaimd (bijvoorbeeld een tweede klik terwijl de eerste nog loopt): niet nog eens uitvoeren.
        let w = voorstellen(&conn, &p, "systeem.notify_sales", "uit", "ARIA").unwrap();
        conn.execute("UPDATE instelling_wijzigingen SET status = 'bezig' WHERE id = ?1", [w.id]).unwrap();
        assert!(bevestigen(&conn, &p, w.id).is_err());
        assert!(store::load_settings(&p).unwrap().notify_sales);
        // Brain-toegang met namen, dubbel en de agent zelf: opgeslagen als id's en gecontroleerd als gelukt.
        let w = voorstellen(&conn, &p, "agent.marketing.kennis_van", "Finance, finance marketing", "ARIA").unwrap();
        assert_eq!(w.straks, "finance");
        assert_eq!(bevestigen(&conn, &p, w.id).unwrap().status, "toegepast");
        let w = voorstellen(&conn, &p, "agent.marketing.kennis_van", "geen", "ARIA").unwrap();
        bevestigen(&conn, &p, w.id).unwrap();
        assert!(agentconfig::get(&conn, "marketing").unwrap().config.kennis_van.is_empty());
        assert!(voorstellen(&conn, &p, "agent.marketing.kennis_van", "bestaat_niet", "ARIA").is_err());
        // Budget buiten bereik.
        assert!(voorstellen(&conn, &p, "agent.marketing.budget.tokens_per_dag", "99999999999999999999", "ARIA").is_err());
        // Agent intussen weg: het voorstel wordt afgesloten, niet open gelaten.
        let w = voorstellen(&conn, &p, "agent.marketing.autonomie", "0", "ARIA");
        if let Some(w) = w.ok().filter(|w| w.id > 0) {
            conn.execute("UPDATE instelling_wijzigingen SET sleutel = 'agent.weg.autonomie' WHERE id = ?1", [w.id]).unwrap();
            assert!(bevestigen(&conn, &p, w.id).is_err());
            assert_eq!(get(&conn, w.id).unwrap().status, "mislukt");
        }
    }

    #[test]
    fn b559_ceo_agent_is_aria_zelf() {
        let (_d, p, conn) = setup();
        let cfg = agentconfig::get(&conn, ARIA_AGENT).unwrap().config;
        assert!(!cfg.tools.get("bestanden").is_some_and(|o| o.iter().any(|x| x == "lezen")), "test gaat uit van: CEO leest geen bestanden");
        // Ruimer voor de CEO-agent = ruimer voor ARIA: geweigerd, met uitleg waar het wel kan.
        let fout = voorstellen(&conn, &p, "agent.ceo.recht.bestanden.lezen", "aan", "ARIA").unwrap_err();
        assert!(fout.contains("ARIA") && fout.contains("ARNET-venster"), "{fout}");
        assert!(voorstellen(&conn, &p, "agent.ceo.recht.bestanden.lezen", "aan", "gebruiker").is_err(), "ook niet als de gebruiker het in de chat typt");
        assert!(voorstellen(&conn, &p, "agent.ceo.kennis_van", "finance", "ARIA").is_err());
        let mut met_limiet = cfg.clone();
        met_limiet.budget.tokens_per_day = Some(1000);
        agentconfig::save(&conn, &p, ARIA_AGENT, &met_limiet, agentconfig::USER, "test").unwrap();
        assert!(voorstellen(&conn, &p, "agent.ceo.budget.tokens_per_dag", "5000", "ARIA").is_err());
        assert!(voorstellen(&conn, &p, "agent.ceo.budget.tokens_per_dag", "geen", "ARIA").is_err());
        // Strenger mag wel, en het model kiezen ook (dat is geen recht).
        assert!(voorstellen(&conn, &p, "agent.ceo.budget.tokens_per_dag", "500", "ARIA").is_ok());
        let (g, h) = cfg.tools.iter().next().map(|(g, o)| (g.clone(), o[0].clone())).unwrap();
        assert!(voorstellen(&conn, &p, &format!("agent.ceo.recht.{g}.{h}"), "uit", "ARIA").is_ok());
        assert!(voorstellen(&conn, &p, "agent.ceo.model", "anthropic claude-haiku-5-5", "ARIA").is_ok());
        // In de tabel staan de uit-schakelaars van de CEO-agent grijs, met uitleg.
        let o = overzicht(&conn, &p, "agent ceo").unwrap();
        let rij = o.rijen.iter().find(|r| r.sleutel == "agent.ceo.recht.bestanden").unwrap();
        assert!(rij.opties.iter().filter(|x| !x.aan).all(|x| !x.wijzigbaar && x.uitleg.is_some()));
        let lezen = rij.opties.iter().find(|x| x.sleutel.ends_with(".lezen")).unwrap();
        assert!(lezen.uitleg.as_deref().is_some_and(|u| u.contains("ARIA")), "{:?}", lezen.uitleg);
        // Een opgeslagen voorstel van vóór deze regel: bevestigen beoordeelt opnieuw en schrijft niets.
        conn.execute(
            "INSERT INTO instelling_wijzigingen (voorgesteld_at, voorgesteld_door, sleutel, label, oud, nieuw, gevolg, risico, status, resultaat) VALUES (?1, 'ARIA', 'agent.ceo.recht.bestanden.lezen', 'x', 'false', 'true', '', 'midden', 'voorgesteld', '')",
            [store::now()],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        assert!(bevestigen(&conn, &p, id).is_err());
        assert_ne!(get(&conn, id).unwrap().status, "toegepast");
        assert!(!agentconfig::get(&conn, ARIA_AGENT).unwrap().config.tools.get("bestanden").is_some_and(|o| o.iter().any(|x| x == "lezen")));
    }

    #[test]
    fn b559_kommagetal_afgerond_en_gecontroleerd() {
        let (_d, p, conn) = setup();
        // weergave.json bewaart f32: 1.1 komt terug als 1.100000023841858. Het overzicht toont 1.1 en de controle klopt.
        let w = voorstellen(&conn, &p, "weergave.voice_speed", "1,1", "gebruiker").unwrap();
        assert_eq!(w.straks, "1.1");
        assert_eq!(bevestigen(&conn, &p, w.id).unwrap().status, "toegepast");
        let rij = overzicht(&conn, &p, "weergave").unwrap().rijen.into_iter().find(|r| r.sleutel == "weergave.voice_speed").unwrap();
        assert_eq!(rij.waarde, "1.1");
        let w = voorstellen(&conn, &p, "weergave.voice_speed", "1.234", "gebruiker").unwrap();
        assert_eq!(w.straks, "1.23");
        assert_eq!(bevestigen(&conn, &p, w.id).unwrap().status, "toegepast");
        assert!(voorstellen(&conn, &p, "weergave.voice_speed", "NaN", "gebruiker").is_err());
    }

    #[test]
    fn b559_velden_voor_prompt() {
        let v = velden_voor_prompt();
        assert!(v.contains("brain: ") && v.contains("systeem.geheugen_bescherming (Geheugenbescherming)"), "{v}");
        assert!(v.contains("weergave.voice_speed") && v.contains("systeem.computer_control"), "{v}");
        assert!(SYSTEEM.iter().all(|f| v.contains(&format!("systeem.{} (", f.naam))), "elk veld staat erin");
    }

    #[test]
    fn b561_een_open_voorstel_per_instelling() {
        let (_d, p, conn) = setup();
        let k = "agent.boekhouding.recht.web.lezen";
        let telt = |status: &str| -> i64 { conn.query_row("SELECT COUNT(*) FROM instelling_wijzigingen WHERE status = ?1", [status], |r| r.get(0)).unwrap() };
        // Twee keer op dezelfde schakelaar: hetzelfde voorstel, geen tweede.
        let a = voorstellen(&conn, &p, k, "aan", "gebruiker").unwrap();
        let b = voorstellen(&conn, &p, k, "aan", "gebruiker").unwrap();
        assert_eq!(a.id, b.id);
        assert_eq!(telt("voorgesteld"), 1);
        // Weer uit (de huidige waarde) voordat er bevestigd is: het open voorstel vervalt; er verandert niets.
        let c = voorstellen(&conn, &p, k, "uit", "gebruiker").unwrap();
        assert_eq!(c.id, 0);
        assert_eq!(get(&conn, a.id).unwrap().status, "vervangen");
        let fout = bevestigen(&conn, &p, a.id).unwrap_err();
        assert!(fout.contains("vervallen"), "{fout}");
        assert!(!agentconfig::get(&conn, "boekhouding").unwrap().config.tools.get("web").is_some_and(|o| o.iter().any(|x| x == "lezen")));
        // Een andere nieuwe waarde vervangt het open voorstel; alleen het nieuwste is te bevestigen.
        let d1 = voorstellen(&conn, &p, "weergave.text_size", "normaal", "gebruiker").unwrap();
        let d2 = voorstellen(&conn, &p, "weergave.text_size", "extra", "ARIA").unwrap();
        assert_ne!(d1.id, d2.id);
        let oud = get(&conn, d1.id).unwrap();
        assert_eq!((oud.status.as_str(), oud.resultaat.clone()), ("vervangen", format!("Vervangen door voorstel #{}", d2.id)));
        assert!(bevestigen(&conn, &p, d1.id).is_err());
        assert_eq!(bevestigen(&conn, &p, d2.id).unwrap().status, "toegepast");
        // Een verlopen open voorstel telt niet mee: dan komt er een nieuw.
        let e1 = voorstellen(&conn, &p, k, "aan", "gebruiker").unwrap();
        conn.execute("UPDATE instelling_wijzigingen SET voorgesteld_at = ?2 WHERE id = ?1", params![e1.id, store::minutes_ago(GELDIG_MINUTEN + 1)]).unwrap();
        let e2 = voorstellen(&conn, &p, k, "aan", "gebruiker").unwrap();
        assert_ne!(e1.id, e2.id);
        // Een geweigerde wijziging (betalen) laat een open voorstel voor iets anders staan.
        assert!(voorstellen(&conn, &p, "agent.boekhouding.recht.geld.betalen", "aan", "ARIA").is_err());
        assert_eq!(get(&conn, e2.id).unwrap().status, "voorgesteld");
    }

    #[test]
    fn b567_tabel_toont_open_voorstel_en_vervallen_tekst() {
        let (_d, p, conn) = setup();
        let w = voorstellen(&conn, &p, "agent.boekhouding.recht.web.lezen", "aan", "gebruiker").unwrap();
        let o = overzicht(&conn, &p, "agent boekhouding").unwrap();
        let web = o.rijen.iter().find(|r| r.sleutel == "agent.boekhouding.recht.web").unwrap();
        let lezen = web.opties.iter().find(|x| x.sleutel.ends_with(".lezen")).unwrap();
        assert_eq!(lezen.wacht, Some(Wacht { id: w.id, straks: "aan".into() }));
        assert!(!lezen.aan, "de schakelaar blijft de echte waarde tonen");
        assert!(web.opties.iter().filter(|x| !x.sleutel.ends_with(".lezen")).all(|x| x.wacht.is_none()));
        let t = voorstellen(&conn, &p, "weergave.text_size", "extra", "ARIA").unwrap();
        let rij = overzicht(&conn, &p, "weergave").unwrap().rijen.into_iter().find(|r| r.sleutel == "weergave.text_size").unwrap();
        assert_eq!(rij.wacht.map(|x| x.id), Some(t.id));
        // Weer de huidige waarde: het voorstel vervalt, de tabel wacht niet meer, en de oude knop zegt eerlijk wat er is.
        voorstellen(&conn, &p, "agent.boekhouding.recht.web.lezen", "uit", "gebruiker").unwrap();
        let fout = bevestigen(&conn, &p, w.id).unwrap_err();
        assert!(fout.contains("vervallen") && fout.contains("niets veranderd") && !fout.contains("nieuwer voorstel"), "{fout}");
        let o = overzicht(&conn, &p, "agent boekhouding").unwrap();
        assert!(o.rijen.iter().flat_map(|r| r.opties.iter()).all(|x| x.wacht.is_none()));
        // Vervangen door een ander voorstel: dan wel naar het nieuwere voorstel verwijzen.
        let t2 = voorstellen(&conn, &p, "weergave.text_size", "normaal", "gebruiker").unwrap();
        assert!(bevestigen(&conn, &p, t.id).unwrap_err().contains("nieuwer voorstel"));
        let rij = overzicht(&conn, &p, "weergave").unwrap().rijen.into_iter().find(|r| r.sleutel == "weergave.text_size").unwrap();
        assert_eq!(rij.wacht.map(|x| x.id), Some(t2.id));
    }

    #[test]
    fn sleutels_en_waarden() {
        let (_d, p, conn) = setup();
        assert!(lees_sleutel(&conn, "agent.bestaat_niet.autonomie").is_err());
        assert!(lees_sleutel(&conn, "agent.shopify.recht.web.vliegen").is_err());
        assert!(lees_sleutel(&conn, "koppeling.google.raket").is_err());
        assert!(lees_sleutel(&conn, "iets").is_err());
        assert_eq!(lees_sleutel(&conn, "Agent.Shopify.Model").unwrap(), Sleutel::Model { agent: "shopify".into() });
        assert!(voorstellen(&conn, &p, "systeem.notify_sales", "misschien", "ARIA").is_err());
        assert!(voorstellen(&conn, &p, "weergave.assistant_name", "Aria; open nu.nl", "ARIA").is_err());
        // Persoonlijke velden staan niet in de lijst.
        assert!(voorstellen(&conn, &p, "weergave.display_name", "x", "ARIA").is_err());
        assert!(voorstellen(&conn, &p, "systeem.weer_plaats", "Utrecht", "ARIA").is_err());
    }
}
