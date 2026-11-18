//! Tijdelijke hulpagents (B114): ARIA of een coördinerende agent kan voor één deeltaak een
//! tijdelijke hulp maken als er geen passende specialist is. Na afloop ruimt ARNET hem zelf op.
//!
//! Grenzen (bewust streng):
//! - **Alleen lezen.** Rechten: AI gebruiken en interne gegevens lezen (administratie, winkel).
//!   Geen schrijven, versturen, publiceren, web of bestanden.
//! - **Geen geld.** Automatische en harde limiet 0.
//! - **Geen eigen helpers.** Autonomie 1: een hulpagent kan zelf niet delegeren (geen recursie).
//! - **Zelfde AI als de opdrachtgever.** Het model wordt overgenomen van de agent die hem maakt;
//!   er komt nooit stilletjes een (betaalde) andere AI bij. Een betaald reservemodel gaat niet mee.
//! - **Aantal.** Hooguit 2 tegelijk in heel ARNET en 1 per hoofdopdracht.
//! - **Opruimen.** Zodra een hulpagent geen open werk meer heeft, wordt hij gearchiveerd.
//! - Alles staat in het logboek; de hulpagent is zichtbaar in het team zolang hij bestaat.

use crate::agentconfig::{self, AgentConfig};
use crate::agents;
use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection};
use std::collections::BTreeMap;

pub const PREFIX: &str = "hulp-";
pub const MAX_ACTIVE: i64 = 2;
/// Basis voor rol en fase (de algemene assistent); de rechten komen NIET van deze template.
const BASE_TEMPLATE: &str = "assistent";

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn is_helper(agent_id: &str) -> bool {
    agent_id.starts_with(PREFIX)
}

fn active_helpers(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COUNT(*) FROM agents WHERE id LIKE 'hulp-%' AND status = 'actief'", [], |r| r.get(0)).map_err(err)
}

fn active_helpers_in_root(conn: &Connection, root_id: i64) -> Result<i64, String> {
    conn.query_row(
        "SELECT COUNT(DISTINCT w.agent_id) FROM work_items w JOIN agents a ON a.id = w.agent_id
         WHERE w.root_id = ?1 AND a.id LIKE 'hulp-%' AND a.status = 'actief'",
        [root_id],
        |r| r.get(0),
    )
    .map_err(err)
}

/// De rechten van een hulpagent: alleen AI en intern lezen; het model van de opdrachtgever.
pub fn helper_config(parent: &AgentConfig) -> AgentConfig {
    let mut cfg = parent.clone();
    cfg.autonomy = 1;
    let mut tools = BTreeMap::new();
    tools.insert("ai".to_string(), vec!["uitvoeren".to_string()]);
    tools.insert("administratie".to_string(), vec!["lezen".to_string()]);
    tools.insert("winkel".to_string(), vec!["lezen".to_string()]);
    cfg.tools = tools;
    // Geen ander (mogelijk betaald) model erbij dan de opdrachtgever zelf als hoofdmodel gebruikt.
    cfg.model.fallback = None;
    // Een tijdelijke hulpagent leest geen kennis van andere agents mee (B153): alleen wat de taak geeft.
    cfg.kennis_van.clear();
    cfg
}

/// Een tijdelijke hulpagent maken voor één deeltaak van hoofdopdracht `root_id`.
/// Geeft het agent-ID terug; de aanroeper maakt daarna de deeltaak voor deze agent.
pub fn create(conn: &Connection, paths: &Paths, by_agent: &str, parent_cfg: &AgentConfig, root_id: i64, title: &str) -> Result<String, String> {
    if is_helper(by_agent) {
        return Err("Een hulpagent kan zelf geen hulpagent maken".into());
    }
    if active_helpers(conn)? >= MAX_ACTIVE {
        return Err(format!("Er zijn al {MAX_ACTIVE} tijdelijke hulpagents aan het werk; wacht tot er een klaar is"));
    }
    if active_helpers_in_root(conn, root_id)? >= 1 {
        return Err("Deze opdracht heeft al een tijdelijke hulpagent".into());
    }
    let base = agents::get(conn, BASE_TEMPLATE)?;
    let mut n = 1;
    let id = loop {
        let id = format!("{PREFIX}{root_id}-{n}");
        if agents::get(conn, &id).is_err() {
            break id;
        }
        n += 1;
        if n > 50 {
            return Err("Te veel hulpagents voor deze opdracht".into());
        }
    };
    let short: String = title.trim().chars().take(60).collect();
    conn.execute(
        "INSERT INTO agents (id, name, role, phase, auto_limit_cents, hard_limit_cents, template_id, template_version, personal, status, created_at)
         VALUES (?1, ?2, ?3, ?4, 0, 0, ?5, ?6, 1, 'actief', ?7)",
        params![id, format!("Hulpagent #{root_id}"), format!("Tijdelijke hulpagent (alleen lezen): {short}"), base.phase, BASE_TEMPLATE, base.template_version, now()],
    )
    .map_err(err)?;
    agentconfig::save_helper_initial(conn, paths, &id, &helper_config(parent_cfg), by_agent)?;
    append_log(paths, by_agent, "Tijdelijke hulpagent gemaakt", &format!("{id} voor opdracht #{root_id}: {short}"))?;
    Ok(id)
}

/// Hulpagents zonder open werk archiveren. Geeft het aantal opgeruimde hulpagents terug.
pub fn cleanup(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let ids: Vec<String> = {
        let mut st = conn.prepare("SELECT id FROM agents WHERE id LIKE 'hulp-%' AND status = 'actief'").map_err(err)?;
        let rows = st.query_map([], |r| r.get(0)).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)?
    };
    let mut done = 0;
    for id in ids {
        let (tasks, work) = crate::team::open_work(conn, &id)?;
        if tasks + work > 0 {
            continue;
        }
        conn.execute("UPDATE agents SET status = 'gearchiveerd' WHERE id = ?1 AND status = 'actief'", [&id]).map_err(err)?;
        append_log(paths, "ARIA", "Tijdelijke hulpagent opgeruimd", &format!("{id}: werk afgerond, gearchiveerd"))?;
        done += 1;
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instellingen_alleen_voor_een_nieuwe_hulpagent_en_nooit_ruimer_dan_lezen() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        let parent = agentconfig::get(&conn, "ceo").unwrap().config;
        // Een gewone agent kan via deze weg nooit nieuwe rechten krijgen.
        assert!(agentconfig::save_helper_initial(&conn, &p, "marketing", &helper_config(&parent), "ceo").unwrap_err().contains("Alleen voor"));
        let id = create(&conn, &p, "ceo", &parent, 1, "Klusje").unwrap();
        // Een tweede keer instellen kan niet (ook niet met dezelfde, beperkte rechten).
        assert!(agentconfig::save_helper_initial(&conn, &p, &id, &helper_config(&parent), "ceo").unwrap_err().contains("al instellingen"));
        // Te ruime instellingen worden geweigerd.
        let mut wide = helper_config(&parent);
        wide.tools.insert("berichten".into(), vec!["extern".into()]);
        conn.execute("DELETE FROM agent_configs WHERE agent_id = ?1", [&id]).unwrap();
        assert!(agentconfig::save_helper_initial(&conn, &p, &id, &wide, "ceo").unwrap_err().contains("alleen lezen"));
        let mut auto = helper_config(&parent);
        auto.autonomy = 4;
        assert!(agentconfig::save_helper_initial(&conn, &p, &id, &auto, "ceo").is_err());
    }
}
