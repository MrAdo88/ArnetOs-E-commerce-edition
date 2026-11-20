//! Agentbeheer in één scherm (B211): één AI-model voor alle agents, rechten als voorkeuze
//! (Aanbevolen, Beperkt, Aangepast) en een overzicht van het hele team in één keer.
//!
//! Alles gaat via `agentconfig::save`, dus elke wijziging is een nieuwe versie (terug te zetten),
//! staat in het actielogboek en wordt gecontroleerd zoals een wijziging met de hand.
//! Veiligheid:
//! - "Aanbevolen" zijn de standaardrechten van de rol (`agentconfig::default_for`): alleen wat de rol nodig
//!   heeft. Het recht om te betalen (`geld`) wordt door een voorkeuze nooit toegevoegd of weggehaald: dat
//!   blijft een aparte keuze van de gebruiker, met de harde limieten en goedkeuringen van `approvals.rs`.
//! - Een voorkeuze verandert alleen rechten; goedkeuringen, autonomie, budget en noodstop blijven gelden.
//! - Eén model voor alle agents zet agents op "de AI uit Instellingen"; een eigen keuze van een agent wordt
//!   alleen vervangen als de gebruiker daar uitdrukkelijk voor kiest (`replace_overrides`).

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde::Serialize;

use crate::agentconfig::{self, AgentConfig, ModelChoice};
use crate::agents::{self, Agent};
use crate::store::Paths;

pub const AANBEVOLEN: &str = "aanbevolen";
pub const BEPERKT: &str = "beperkt";
pub const AANGEPAST: &str = "aangepast";

/// Handelingen die "Beperkt" nooit toestaat: iets naar buiten sturen, publiceren, betalen, uitvoeren of wijzigen.
const RISKY_OPS: [&str; 5] = ["extern", "publiceren", "betalen", "uitvoeren", "schrijven"];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AgentLine {
    pub id: String,
    pub name: String,
    pub role: String,
    pub avatar: String,
    pub status: String,
    pub autonomy: u8,
    /// "standaard" of de aanbieder van de eigen keuze.
    pub provider: String,
    pub model: String,
    /// Volgt deze agent het model uit Instellingen?
    pub uses_default_model: bool,
    pub preset: String,
    pub tools: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Presets {
    pub current: String,
    pub recommended: BTreeMap<String, Vec<String>>,
    pub limited: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct BulkResult {
    /// Agents die zijn aangepast.
    pub changed: Vec<String>,
    /// Agents met een eigen keuze die is bewaard.
    pub kept: Vec<String>,
    /// Agents die al zo stonden.
    pub unchanged: Vec<String>,
}

fn sorted(mut tools: BTreeMap<String, Vec<String>>) -> BTreeMap<String, Vec<String>> {
    for list in tools.values_mut() {
        list.sort();
        list.dedup();
    }
    tools.retain(|_, l| !l.is_empty());
    tools
}

/// De aanbevolen rechten: de standaard van de rol, zonder het geldrecht (dat blijft zoals het was).
pub fn recommended(agent: &Agent, current: &BTreeMap<String, Vec<String>>) -> BTreeMap<String, Vec<String>> {
    let mut tools = agentconfig::default_for(agent).tools;
    tools.remove("geld");
    if let Some(money) = current.get("geld") {
        tools.insert("geld".into(), money.clone());
    }
    sorted(tools)
}

/// Beperkt: alleen lezen en de AI zelf gebruiken (concepten maken). Niets wijzigen, versturen of uitvoeren.
pub fn limited(agent: &Agent, current: &BTreeMap<String, Vec<String>>) -> BTreeMap<String, Vec<String>> {
    let mut tools = agentconfig::default_for(agent).tools;
    tools.remove("geld");
    for (tool, list) in tools.iter_mut() {
        list.retain(|op| !RISKY_OPS.contains(&op.as_str()) || (tool == "ai" && op == "uitvoeren"));
    }
    if let Some(money) = current.get("geld") {
        tools.insert("geld".into(), money.clone());
    }
    sorted(tools)
}

pub fn preset_of(agent: &Agent, tools: &BTreeMap<String, Vec<String>>) -> String {
    let now = sorted(tools.clone());
    if now == recommended(agent, tools) {
        AANBEVOLEN.into()
    } else if now == limited(agent, tools) {
        BEPERKT.into()
    } else {
        AANGEPAST.into()
    }
}

pub fn presets(conn: &Connection, agent_id: &str) -> Result<Presets, String> {
    let agent = agents::get(conn, agent_id)?;
    let cfg = agentconfig::get(conn, agent_id)?.config;
    Ok(Presets { current: preset_of(&agent, &cfg.tools), recommended: recommended(&agent, &cfg.tools), limited: limited(&agent, &cfg.tools) })
}

/// Het hele team in één overzicht (actief en gepauzeerd).
pub fn overview(conn: &Connection) -> Result<Vec<AgentLine>, String> {
    agents::list(conn)?
        .into_iter()
        .map(|a| {
            let cfg = agentconfig::get(conn, &a.id)?.config;
            let uses_default = cfg.model.primary.provider == "standaard";
            Ok(AgentLine {
                preset: preset_of(&a, &cfg.tools),
                id: a.id,
                name: a.name,
                role: a.role,
                avatar: a.avatar,
                status: a.status,
                autonomy: cfg.autonomy,
                provider: cfg.model.primary.provider.clone(),
                model: cfg.model.primary.model.clone(),
                uses_default_model: uses_default,
                tools: cfg.tools,
            })
        })
        .collect()
}

/// Rechten van één agent op een voorkeuze zetten (nieuwe versie, terug te zetten).
pub fn apply_preset(conn: &Connection, paths: &Paths, agent_id: &str, preset: &str, by: &str) -> Result<bool, String> {
    let agent = agents::get(conn, agent_id)?;
    let stored = agentconfig::get(conn, agent_id)?;
    let tools = match preset {
        AANBEVOLEN => recommended(&agent, &stored.config.tools),
        BEPERKT => limited(&agent, &stored.config.tools),
        _ => return Err("Kies Aanbevolen of Beperkt (Aangepast stel je zelf in)".into()),
    };
    if sorted(stored.config.tools.clone()) == tools {
        return Ok(false);
    }
    let cfg = AgentConfig { tools, ..stored.config };
    let label = if preset == AANBEVOLEN { "aanbevolen rechten" } else { "beperkte rechten" };
    agentconfig::save(conn, paths, agent_id, &cfg, by, label)?;
    Ok(true)
}

/// Aanbevolen rechten voor het hele team.
pub fn apply_preset_all(conn: &Connection, paths: &Paths, preset: &str, by: &str) -> Result<BulkResult, String> {
    let mut out = BulkResult::default();
    for a in agents::list(conn)? {
        if apply_preset(conn, paths, &a.id, preset, by)? {
            out.changed.push(a.name);
        } else {
            out.unchanged.push(a.name);
        }
    }
    Ok(out)
}

/// Eén model voor alle agents: iedereen volgt de AI uit Instellingen. Agents met een eigen keuze
/// worden alleen aangepast als `replace_overrides` waar is; anders blijven ze (en staan ze in `kept`).
pub fn use_default_model_for_all(conn: &Connection, paths: &Paths, replace_overrides: bool, by: &str) -> Result<BulkResult, String> {
    let mut out = BulkResult::default();
    for a in agents::list(conn)? {
        let stored = agentconfig::get(conn, &a.id)?;
        let primary = &stored.config.model.primary;
        if primary.provider == "standaard" && primary.model.is_empty() {
            out.unchanged.push(a.name);
            continue;
        }
        if !replace_overrides {
            out.kept.push(a.name);
            continue;
        }
        let mut cfg = stored.config;
        cfg.model.primary = ModelChoice { provider: "standaard".into(), model: String::new() };
        agentconfig::save(conn, paths, &a.id, &cfg, by, "model uit Instellingen (één model voor alle agents)")?;
        out.changed.push(a.name);
    }
    Ok(out)
}

/// Eigen model voor één agent (of terug naar het model uit Instellingen met provider "standaard").
pub fn set_model(conn: &Connection, paths: &Paths, agent_id: &str, provider: &str, model: &str, by: &str) -> Result<(), String> {
    let mut cfg = agentconfig::get(conn, agent_id)?.config;
    cfg.model.primary = if provider == "standaard" {
        ModelChoice { provider: "standaard".into(), model: String::new() }
    } else {
        ModelChoice { provider: provider.into(), model: model.trim().into() }
    };
    let note = if provider == "standaard" { "model uit Instellingen".to_string() } else { format!("eigen model: {provider} {}", model.trim()) };
    agentconfig::save(conn, paths, agent_id, &cfg, by, &note).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    #[test]
    fn een_model_voor_alle_agents_bewaart_eigen_keuzes_tenzij_gevraagd() {
        let (_d, p, conn) = setup();
        set_model(&conn, &p, "marketing", "gemini", "gemini-2.5-flash", "gebruiker").unwrap();
        let line = overview(&conn).unwrap().into_iter().find(|l| l.id == "marketing").unwrap();
        assert!(!line.uses_default_model && line.provider == "gemini");
        // Niet stilletjes overschrijven: zonder vinkje blijft Marketing op Gemini.
        let r = use_default_model_for_all(&conn, &p, false, "gebruiker").unwrap();
        assert_eq!(r.kept.len(), 1, "{r:?}");
        assert!(r.changed.is_empty());
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "gemini");
        // Met vinkje: iedereen op het model uit Instellingen, als nieuwe versie (terug te zetten).
        let r = use_default_model_for_all(&conn, &p, true, "gebruiker").unwrap();
        assert_eq!(r.changed.len(), 1);
        assert!(overview(&conn).unwrap().iter().all(|l| l.uses_default_model));
        assert!(agentconfig::versions(&conn, "marketing").unwrap().iter().any(|v| v.note.contains("één model")));
        // Daarna kan één agent weer een eigen model krijgen.
        set_model(&conn, &p, "finance", "openai", "gpt-6-luna", "gebruiker").unwrap();
        assert_eq!(agentconfig::get(&conn, "finance").unwrap().config.model.primary.model, "gpt-6-luna");
    }

    #[test]
    fn aanbevolen_en_beperkt_raken_nooit_het_geldrecht_en_beperkt_mag_niets_naar_buiten() {
        let (_d, p, conn) = setup();
        let all = overview(&conn).unwrap();
        assert!(all.iter().all(|l| l.preset == AANBEVOLEN || l.tools.contains_key("geld")), "standaard = aanbevolen (behalve geld)");
        for l in &all {
            let pre = presets(&conn, &l.id).unwrap();
            for (tool, ops) in &pre.limited {
                if tool == "geld" {
                    continue;
                }
                for op in ops {
                    assert!(!RISKY_OPS.contains(&op.as_str()) || (tool == "ai" && op == "uitvoeren"), "{} {tool} {op}", l.id);
                }
            }
            // Het geldrecht blijft precies zoals het was.
            assert_eq!(pre.recommended.get("geld"), l.tools.get("geld"));
            assert_eq!(pre.limited.get("geld"), l.tools.get("geld"));
        }
        assert!(apply_preset(&conn, &p, "klantenservice", BEPERKT, "gebruiker").unwrap());
        let cs = presets(&conn, "klantenservice").unwrap();
        assert_eq!(cs.current, BEPERKT);
        assert!(!agentconfig::permits(&conn, "klantenservice", "berichten", "extern").unwrap());
        // Aangepast (met de hand) wordt herkend; "Aanbevolen voor alle agents" zet het terug.
        let mut cfg = agentconfig::get(&conn, "klantenservice").unwrap().config;
        cfg.tools.insert("web".into(), vec!["lezen".into()]);
        agentconfig::save(&conn, &p, "klantenservice", &cfg, "gebruiker", "").unwrap();
        assert_eq!(presets(&conn, "klantenservice").unwrap().current, AANGEPAST);
        let r = apply_preset_all(&conn, &p, AANBEVOLEN, "gebruiker").unwrap();
        assert!(r.changed.iter().any(|n| n == "Klantenservice"), "{r:?}");
        assert!(agentconfig::permits(&conn, "klantenservice", "berichten", "extern").unwrap());
        assert!(apply_preset(&conn, &p, "klantenservice", AANGEPAST, "gebruiker").is_err());
        assert!(!apply_preset(&conn, &p, "klantenservice", AANBEVOLEN, "gebruiker").unwrap(), "al aanbevolen: geen nieuwe versie");
    }
}
