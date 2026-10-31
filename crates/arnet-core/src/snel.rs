//! Kant-en-klare taken per agent (B69, Sintra-benchmark fase 2): één knop met een paar velden in
//! plaats van een eigen opdracht schrijven. Alles via `agentconfig::generate`, dus met de rechten,
//! het budget, het geheugen en de Learning Studio van de agent.
//!
//! Een kant-en-klare taak maakt alleen een **concept**: er wordt nooit iets verstuurd, geplaatst of
//! betaald. Taken die cijfers nodig hebben krijgen de echte cijfers uit ARNET mee; zonder cijfers
//! zegt de agent dat, in plaats van iets te verzinnen.
//!
//! Elke taak heeft een testvraag voor de benchmark-testset (Evaluaties, B62), zodat de kwaliteit per
//! agent te meten is (docs/BENCHMARK-SINTRA.md).

use crate::ai::Endpoints;
use crate::store::{append_log, Paths, Settings};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Field {
    pub id: String,
    pub label: String,
    pub placeholder: String,
    /// Meerdere regels (bijv. een geplakte klantmail).
    pub long: bool,
    pub required: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct QuickTask {
    pub id: String,
    pub agent_id: String,
    pub title: String,
    pub description: String,
    pub fields: Vec<Field>,
    /// Hoort bij de 20 Sintra-benchmarktaken.
    pub benchmark: bool,
    /// Gebruikt echte cijfers uit ARNET (Financiën).
    pub uses_data: bool,
    #[serde(skip_serializing)]
    pub template: String,
    #[serde(skip_serializing)]
    pub test_prompt: String,
    #[serde(skip_serializing)]
    pub test_expected: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct QuickResult {
    pub task_id: String,
    pub agent_id: String,
    pub title: String,
    pub text: String,
    pub task_ref: i64,
}

const SYSTEM: &str = "Je maakt een concept voor een ondernemer. Schrijf in het Nederlands, concreet en klaar om te gebruiken. Verzin geen feiten, prijzen, cijfers, kortingen, beloften of klantgegevens: gebruik alleen wat in de opdracht en de gegeven cijfers staat, en zet [tussen haken] wat de ondernemer zelf moet invullen. Een succesverhaal is geen bewijs. Het concept wordt niet verstuurd of geplaatst; de ondernemer kijkt het eerst na.";

/// De takenlijst staat in `data/snelle-taken.json`, gedeeld met de demo-backend van de interface
/// (mock.ts), zodat beide precies dezelfde taken en teksten hebben.
const CATALOG_JSON: &str = include_str!("../data/snelle-taken.json");

/// Alle kant-en-klare taken (de 20 benchmarktaken uit docs/BENCHMARK-SINTRA.md en extra's).
pub fn catalog() -> Vec<QuickTask> {
    static CATALOG: std::sync::OnceLock<Vec<QuickTask>> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(CATALOG_JSON).expect("data/snelle-taken.json is ongeldig")).clone()
}

pub fn get(id: &str) -> Result<QuickTask, String> {
    catalog().into_iter().find(|t| t.id == id).ok_or_else(|| format!("Onbekende taak: {id}"))
}

/// Taken voor één agent (of alle).
pub fn for_agent(agent_id: Option<&str>) -> Vec<QuickTask> {
    catalog().into_iter().filter(|t| agent_id.map(|a| t.agent_id == a).unwrap_or(true)).collect()
}

/// De opdracht invullen; verplichte velden moeten gevuld zijn, lege optionele velden worden "(niet opgegeven)".
pub fn fill(task: &QuickTask, values: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = task.template.to_string();
    for fld in &task.fields {
        let v = values.get(&fld.id).map(|s| s.trim()).unwrap_or("");
        if v.is_empty() && fld.required {
            return Err(format!("Vul \"{}\" in", fld.label));
        }
        if v.chars().count() > 8_000 {
            return Err(format!("\"{}\" is te lang (max. 8.000 tekens)", fld.label));
        }
        out = out.replace(&format!("{{{}}}", fld.id), if v.is_empty() { "(niet opgegeven)" } else { v });
    }
    Ok(out)
}

/// Echte cijfers voor taken die ze nodig hebben (alleen wat ARNET heeft; anders eerlijk "geen").
fn data(conn: &Connection) -> String {
    match crate::finance::overview(conn) {
        Ok(o) if o.orders > 0 || o.revenue_cents > 0 => format!("Cijfers uit ARNET (Financiën, echte gegevens):\n{}", crate::finance::report_text(&o)),
        _ => "Cijfers uit ARNET: nog geen gegevens (geen webshop gekoppeld of geen bestellingen). Verzin geen cijfers.".into(),
    }
}

/// Een kant-en-klare taak uitvoeren: concept van de juiste agent, als taak vastgelegd (niets verstuurd).
pub fn run(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, task_id: &str, values: &BTreeMap<String, String>) -> Result<QuickResult, String> {
    let task = get(task_id)?;
    let agent = crate::agents::get(conn, &task.agent_id)?;
    let mut prompt = fill(&task, values)?;
    if task.uses_data {
        prompt = format!("{prompt}\n\n{}", data(conn));
    }
    // Dagbriefing: ook de echte agenda van vandaag, als Google of Microsoft gekoppeld is (B71).
    if task.id == "dagbriefing" {
        if let Some(agenda) = crate::apps_gebruik::agenda_today_text(conn, settings, endpoints) {
            prompt = format!("{prompt}\n\n{agenda}");
        }
    }
    let text = crate::agentconfig::generate(conn, settings, endpoints, &task.agent_id, SYSTEM, &prompt)?;
    let rec = crate::tasks::create(conn, &task.agent_id, &format!("Concept: {}", task.title), "Kant-en-klare taak — concept gemaakt, er is niets verstuurd of geplaatst", false)?;
    crate::tasks::set_status(conn, rec.id, crate::tasks::KLAAR, Some(&text.chars().take(2_000).collect::<String>()))?;
    append_log(paths, &agent.name, "Kant-en-klare taak", &format!("{} (concept, niets verstuurd)", task.title))?;
    Ok(QuickResult { task_id: task.id, agent_id: task.agent_id, title: task.title, text, task_ref: rec.id })
}

/// De benchmark-testvragen van de kant-en-klare taken van deze agent toevoegen aan Evaluaties
/// (alleen wat er nog niet staat). Geeft het aantal nieuwe testvragen terug.
pub fn add_benchmark(conn: &Connection, paths: &Paths, agent_id: &str) -> Result<usize, String> {
    crate::agents::get(conn, agent_id)?;
    let existing: Vec<String> = crate::evaluatie::list_cases(conn, agent_id)?.into_iter().map(|c| c.name).collect();
    let mut n = 0;
    for t in for_agent(Some(agent_id)) {
        let name = format!("Benchmark: {}", t.title);
        if existing.contains(&name) {
            continue;
        }
        crate::evaluatie::add_case(conn, paths, agent_id, &name, &t.test_prompt, &t.test_expected, "bevat")?;
        n += 1;
    }
    Ok(n)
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

    #[test]
    fn catalogus_dekt_de_benchmark_en_bestaande_agents() {
        let (_d, _p, conn) = setup();
        let all = catalog();
        assert!(all.len() >= 30, "{} taken", all.len());
        assert_eq!(all.iter().filter(|t| t.benchmark).count(), 20, "de 20 Sintra-benchmarktaken");
        let mut ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len(), "unieke ids");
        for t in &all {
            crate::agents::get(&conn, &t.agent_id).unwrap_or_else(|e| panic!("{}: {e}", t.id));
            assert!(!t.test_prompt.is_empty() && !t.test_expected.is_empty(), "{} heeft een testvraag", t.id);
            // Elk veld komt in de opdracht terecht, en de opdracht heeft geen open plekken.
            let values: BTreeMap<String, String> = t.fields.iter().map(|f| (f.id.clone(), "x".to_string())).collect();
            let filled = fill(t, &values).unwrap();
            assert!(!filled.contains('{'), "{}: {filled}", t.id);
        }
    }

    #[test]
    fn invullen_controleert_verplichte_velden() {
        let t = get("week_posts").unwrap();
        let mut v = BTreeMap::new();
        assert!(fill(&t, &v).unwrap_err().contains("Product of dienst"));
        v.insert("product".into(), "bamboe tandenborstel".into());
        v.insert("kanaal".into(), "Instagram".into());
        let p = fill(&t, &v).unwrap();
        assert!(p.contains("Instagram over bamboe tandenborstel voor (niet opgegeven)"));
        assert!(get("bestaat-niet").is_err());
        assert_eq!(for_agent(Some("finance")).iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), vec!["winst_maand", "prijsvoorstel", "kosten_besparen"]);
    }

    #[test]
    fn uitvoeren_maakt_een_concept_met_echte_cijfers_en_verstuurt_niets() {
        let (_d, p, conn) = setup();
        let (url, seen) = server(vec![("200 OK", vec![("Content-Type", "application/json".to_string())], json!({ "response": "Briefing: nog geen gegevens.", "prompt_eval_count": 10, "eval_count": 5 }).to_string())]);
        let s = Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..Settings::default() };
        let r = run(&conn, &p, &s, &Endpoints::default(), "dagbriefing", &BTreeMap::new()).unwrap();
        assert_eq!((r.agent_id.as_str(), r.title.as_str(), r.text.as_str()), ("assistent", "Dagbriefing", "Briefing: nog geen gegevens."));
        // Zonder webshopgegevens krijgt de AI te horen dat er geen cijfers zijn (niets verzinnen).
        let req = &seen.lock().unwrap()[0].2;
        assert!(req.contains("nog geen gegevens") && req.contains("Verzin geen"), "{req}");
        let task = crate::tasks::get(&conn, r.task_ref).unwrap();
        assert_eq!(task.status, crate::tasks::KLAAR);
        assert!(task.detail.contains("niets verstuurd"));
        assert!(read_log(&p, 5).unwrap().iter().any(|e| e.action == "Kant-en-klare taak"));
    }

    #[test]
    fn benchmark_testset_toevoegen_zonder_dubbelen() {
        let (_d, p, conn) = setup();
        assert_eq!(add_benchmark(&conn, &p, "marketing").unwrap(), 7);
        assert_eq!(add_benchmark(&conn, &p, "marketing").unwrap(), 0, "geen dubbelen");
        let cases = crate::evaluatie::list_cases(&conn, "marketing").unwrap();
        assert!(cases.iter().all(|c| c.name.starts_with("Benchmark: ") && c.method == "bevat"));
        assert!(add_benchmark(&conn, &p, "bestaat-niet").is_err());
    }
}
