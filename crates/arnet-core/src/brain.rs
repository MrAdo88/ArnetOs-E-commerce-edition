//! Read-only general knowledge. Only the current question and matching public
//! catalogue entries can enter the model request.
use crate::{agentconfig, agents, ai::Endpoints, db::err, store::{emergency_active, Paths, Settings}};
use rusqlite::Connection;

const SYSTEM: &str = "Answer the user's general knowledge question in their language. Explain clearly. Distinguish established facts from uncertainty. You have no tools or live web access. The reference notes are from the ARNET starter catalog. Never imply you verified a current fact.";

pub fn question(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("/brain")?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then_some(rest.trim())
}

fn reference_notes(conn: &Connection, question: &str) -> Result<String, String> {
    let lowercase = question.to_lowercase();
    let words: Vec<_> = lowercase.split(|c: char| !c.is_alphanumeric()).collect();
    let mut stmt = conn.prepare("SELECT keywords, explanation FROM brain_catalog ORDER BY topic").map_err(err)?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).map_err(err)?;
    let mut notes = Vec::new();
    for row in rows {
        let (keywords, explanation) = row.map_err(err)?;
        if keywords.split_whitespace().any(|keyword| words.contains(&keyword)) {
            notes.push(explanation);
            if notes.len() == 3 { break; }
        }
    }
    Ok(notes.join("\n"))
}

pub fn answer(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints,
              agent_id: &str, input: &str) -> Result<String, String> {
    if emergency_active(paths) || settings.demo_mode {
        return Err("ARNET Brain is gepauzeerd of staat in demomodus".into());
    }
    let mut cfg = agentconfig::get(conn, agent_id)?.config;
    if !agentconfig::permits(conn, agent_id, "ai", "uitvoeren")? {
        return Err("Deze agent mag geen AI gebruiken.".into());
    }
    let (provider, model) = agentconfig::resolve(settings, &cfg.model.primary);
    let (consent, query) = if input.starts_with('@') {
        let (tag, query) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
        (Some(&tag[1..]), query.trim())
    } else { (None, input) };
    if query.is_empty() { return Err("Typ je vraag na /brain.".into()); }
    let local = provider == "arnet_llm" || (provider == "ollama" &&
        matches!(settings.ollama_url.trim_end_matches('/'), "http://localhost:11434" | "http://127.0.0.1:11434"));
    if (consent.is_some() || !local) && consent != Some(provider) {
        return Err(format!("Gekozen aanbieder: {provider}. Om je vraag en eventuele algemene kennisnotities eenmalig te delen, typ /brain @{provider} gevolgd door je vraag. Er kunnen kosten gelden."));
    }
    agentconfig::check_budget(conn, &agents::get(conn, agent_id)?, &cfg.budget)?;
    let notes = reference_notes(conn, query)?;
    let system = if notes.is_empty() { SYSTEM.to_owned() } else { format!("{SYSTEM}\n\nReference notes:\n{notes}") };
    if provider == "arnet_llm" {
        agentconfig::native_preview_policy(&cfg.tools, &cfg.budget)?;
        return crate::arnet_llm_planner::preview_with_system_limit(paths, model, &system, query,
            cfg.model.max_output_tokens.unwrap_or(64)).map(|result| result.text);
    }
    cfg.model.local_first = None;
    cfg.model.fallback = None;
    cfg.model.max_retries = 0;
    let (_, reply) = agentconfig::run_metered(conn, agent_id, settings, endpoints, &cfg,
        &system, query, 0, "brain")?;
    Ok(reply.text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_questions_use_brain() {
        assert_eq!(question("/brain  Hoe werkt fotosynthese?"), Some("Hoe werkt fotosynthese?"));
        assert_eq!(question("/brainstorm"), None);
    }

    #[test]
    fn external_providers_require_matching_one_time_consent() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        let conn = crate::db::open_in_memory().unwrap();
        for provider in agentconfig::PROVIDERS {
            if ["standaard", "ollama", "arnet_llm"].contains(&provider) { continue; }
            let settings = Settings { ai_provider: provider.into(), demo_mode: false, ..Settings::default() };
            for input in ["Wat is een percentage?", "@ollama Wat is een percentage?"] {
                let error = answer(&conn, &paths, &settings, &Endpoints::default(), "ceo", input).unwrap_err();
                assert!(error.contains(&format!("/brain @{provider}")), "{error}");
            }
        }
    }

    #[test]
    fn catalog_matches_whole_words_and_ignores_personal_data() {
        let conn = crate::db::open_in_memory().unwrap();
        assert!(reference_notes(&conn, "Wat is FOTOSYNTHESE?").unwrap().contains("Plants"));
        assert!(reference_notes(&conn, "binarytree").unwrap().is_empty());
    }
}
