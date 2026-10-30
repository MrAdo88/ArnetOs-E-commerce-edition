//! Evaluaties per agent (B62): een vaste testset om te meten hoe goed een agent werkt, en om
//! instellingen (model, instructies) eerlijk te vergelijken.
//!
//! - Testgeval: een vraag of opdracht plus wat er goed is. Beoordeling "bevat" (alle woorden of
//!   zinnen moeten in het antwoord staan) of "ai-oordeel" (een AI beoordeelt tegen de criteria).
//! - Een testronde draait alle gevallen met de huidige instellingen óf een concept (niet opgeslagen),
//!   en bewaart per geval: antwoord, geslaagd, reden, tokens en tijd. Het gebruik telt mee als "test".
//! - Achteruitgang: als de laatste score duidelijk lager is dan de beste eerdere, meldt de app dat.

use crate::agentconfig::{self, AgentConfig};
use crate::agents;
use crate::ai::Endpoints;
use crate::db::err;
use crate::store::{append_log, now, Paths, Settings};
use rusqlite::{params, Connection, Row};
use serde::Serialize;

pub const METHODS: [&str; 2] = ["bevat", "ai-oordeel"];
/// Zoveel procentpunt lager dan de beste eerdere ronde = achteruitgang.
pub const REGRESSION_POINTS: i64 = 10;
const MAX_CASES: usize = 50;

const EVAL_SYSTEM: &str = "Je bent een agent in ARNET, software voor ondernemers. Dit is een testvraag: beantwoord hem zo goed mogelijk; voer niets uit.";
const JUDGE_SYSTEM: &str = "Je beoordeelt het antwoord van een agent tegen de criteria. Wees streng: alleen geslaagd als het antwoord echt aan de criteria voldoet. Antwoord met precies één JSON-object: {\"geslaagd\": true|false, \"reden\": \"...\"}";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EvalCase {
    pub id: i64,
    pub agent_id: String,
    pub name: String,
    pub prompt: String,
    pub expected: String,
    pub method: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EvalRun {
    pub id: i64,
    pub agent_id: String,
    /// "versie 3" of "concept".
    pub config_label: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub cases: i64,
    pub passed: i64,
    /// 0–100
    pub score: i64,
    pub tokens: i64,
    pub millis: i64,
    /// Alleen als de prijs van het model is ingevuld.
    pub cost_cents: Option<f64>,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EvalResult {
    pub case_id: i64,
    pub case_name: String,
    pub output: String,
    pub passed: bool,
    pub reason: String,
    pub tokens: i64,
    pub millis: i64,
}

fn case_row(r: &Row) -> rusqlite::Result<EvalCase> {
    Ok(EvalCase { id: r.get(0)?, agent_id: r.get(1)?, name: r.get(2)?, prompt: r.get(3)?, expected: r.get(4)?, method: r.get(5)?, created_at: r.get(6)? })
}

fn run_row(r: &Row) -> rusqlite::Result<EvalRun> {
    let cases: i64 = r.get(5)?;
    let passed: i64 = r.get(6)?;
    Ok(EvalRun {
        id: r.get(0)?,
        agent_id: r.get(1)?,
        config_label: r.get(2)?,
        started_at: r.get(3)?,
        finished_at: r.get(4)?,
        cases,
        passed,
        score: if cases > 0 { passed * 100 / cases } else { 0 },
        tokens: r.get(7)?,
        millis: r.get(8)?,
        cost_cents: r.get::<_, Option<i64>>(9)?.map(|m| m as f64 / 1000.0),
        note: r.get(10)?,
    })
}

pub fn add_case(conn: &Connection, paths: &Paths, agent_id: &str, name: &str, prompt: &str, expected: &str, method: &str) -> Result<EvalCase, String> {
    let agent = agents::get(conn, agent_id)?;
    if name.trim().is_empty() || name.chars().count() > 120 {
        return Err("Geef het testgeval een korte naam".into());
    }
    if prompt.trim().is_empty() || prompt.chars().count() > 5_000 || expected.trim().is_empty() || expected.chars().count() > 2_000 {
        return Err("Vul de vraag (max. 5.000 tekens) en wat er goed is (max. 2.000) in".into());
    }
    if !METHODS.contains(&method) {
        return Err("Beoordeling is 'bevat' of 'ai-oordeel'".into());
    }
    if list_cases(conn, agent_id)?.len() >= MAX_CASES {
        return Err(format!("Hooguit {MAX_CASES} testgevallen per agent"));
    }
    conn.execute(
        "INSERT INTO eval_cases (agent_id, name, prompt, expected, method, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![agent_id, name.trim(), prompt.trim(), expected.trim(), method, now()],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "Testgeval toegevoegd", &format!("{}: {}", agent.name, name.trim()))?;
    let id = conn.last_insert_rowid();
    conn.query_row("SELECT id, agent_id, name, prompt, expected, method, created_at FROM eval_cases WHERE id = ?1", [id], case_row).map_err(err)
}

pub fn list_cases(conn: &Connection, agent_id: &str) -> Result<Vec<EvalCase>, String> {
    let mut stmt = conn.prepare("SELECT id, agent_id, name, prompt, expected, method, created_at FROM eval_cases WHERE agent_id = ?1 ORDER BY id").map_err(err)?;
    let rows = stmt.query_map([agent_id], case_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn delete_case(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let name: String = conn.query_row("SELECT name FROM eval_cases WHERE id = ?1", [id], |r| r.get(0)).map_err(|_| "Testgeval bestaat niet".to_string())?;
    conn.execute("DELETE FROM eval_cases WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Testgeval verwijderd", &name)?;
    Ok(())
}

pub fn runs(conn: &Connection, agent_id: &str) -> Result<Vec<EvalRun>, String> {
    let mut stmt = conn
        .prepare("SELECT id, agent_id, config_label, started_at, finished_at, cases, passed, tokens, millis, cost_millicents, note FROM eval_runs WHERE agent_id = ?1 ORDER BY id DESC LIMIT 50")
        .map_err(err)?;
    let rows = stmt.query_map([agent_id], run_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn results(conn: &Connection, run_id: i64) -> Result<Vec<EvalResult>, String> {
    let mut stmt = conn
        .prepare("SELECT r.case_id, COALESCE(c.name, '(verwijderd)'), r.output, r.passed, r.reason, r.tokens, r.millis FROM eval_results r LEFT JOIN eval_cases c ON c.id = r.case_id WHERE r.run_id = ?1 ORDER BY r.id")
        .map_err(err)?;
    let rows = stmt
        .query_map([run_id], |r| Ok(EvalResult { case_id: r.get(0)?, case_name: r.get(1)?, output: r.get(2)?, passed: r.get(3)?, reason: r.get(4)?, tokens: r.get(5)?, millis: r.get(6)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// "bevat": elk woord of elke zin (gescheiden door komma's of regels) moet in het antwoord staan.
pub fn contains_all(output: &str, expected: &str) -> (bool, String) {
    let out = output.to_lowercase();
    let missing: Vec<&str> = expected.split([',', '\n']).map(str::trim).filter(|t| !t.is_empty()).filter(|t| !out.contains(&t.to_lowercase())).collect();
    if missing.is_empty() { (true, "Alles gevonden".into()) } else { (false, format!("Ontbreekt: {}", missing.join(", "))) }
}

/// Een testronde: alle gevallen met `draft` (concept) of de huidige instellingen.
pub fn run(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, agent_id: &str, draft: Option<&AgentConfig>) -> Result<EvalRun, String> {
    let agent = agents::get(conn, agent_id)?;
    let stored = agentconfig::get(conn, agent_id)?;
    let (cfg, label) = match draft {
        Some(d) => {
            agentconfig::validate(d)?;
            (d.clone(), "concept".to_string())
        }
        None => (stored.config.clone(), if stored.version == 0 { "standaard".to_string() } else { format!("versie {}", stored.version) }),
    };
    let cases = list_cases(conn, agent_id)?;
    if cases.is_empty() {
        return Err(format!("{} heeft nog geen testgevallen", agent.name));
    }
    agentconfig::check_budget(conn, &agent, &cfg.budget)?;
    conn.execute("INSERT INTO eval_runs (agent_id, config_label, started_at) VALUES (?1, ?2, ?3)", params![agent_id, label, now()]).map_err(err)?;
    let run_id = conn.last_insert_rowid();
    let (mut passed, mut tokens, mut millis, mut cost, mut priced) = (0i64, 0i64, 0i64, 0i64, true);
    for c in &cases {
        let start = std::time::Instant::now();
        // Zelfde kennis als in het echte werk, zodat de score eerlijk is (B62).
        let mut system = agentconfig::system_prompt(EVAL_SYSTEM, &cfg.prompts);
        let knowledge = crate::leren::context(conn, settings, agent_id, &c.prompt)?;
        if !knowledge.is_empty() {
            system = format!("{system}\n\n{knowledge}");
        }
        let (ok, output, reason, used) = match agentconfig::run(settings, endpoints, &cfg, &system, &c.prompt, 500) {
            Ok((provider, comp)) => {
                agentconfig::record(conn, agent_id, &provider, &comp, &cfg.budget, "test")?;
                match agentconfig::cost_millicents(&cfg.budget, &comp) {
                    Some(m) => cost += m,
                    None => priced = false,
                }
                let used = (comp.input_tokens + comp.output_tokens) as i64;
                let (ok, reason) = if c.method == "bevat" {
                    contains_all(&comp.text, &c.expected)
                } else {
                    judge(conn, settings, endpoints, agent_id, &cfg, &c.expected, &c.prompt, &comp.text, &mut tokens)?
                };
                (ok, comp.text, reason, used)
            }
            Err(e) => (false, String::new(), format!("Geen antwoord: {e}"), 0),
        };
        let ms = start.elapsed().as_millis() as i64;
        passed += ok as i64;
        tokens += used;
        millis += ms;
        conn.execute(
            "INSERT INTO eval_results (run_id, case_id, output, passed, reason, tokens, millis) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![run_id, c.id, output.chars().take(8_000).collect::<String>(), ok, reason, used, ms],
        )
        .map_err(err)?;
    }
    conn.execute(
        "UPDATE eval_runs SET finished_at = ?1, cases = ?2, passed = ?3, tokens = ?4, millis = ?5, cost_millicents = ?6 WHERE id = ?7",
        params![now(), cases.len() as i64, passed, tokens, millis, priced.then_some(cost), run_id],
    )
    .map_err(err)?;
    let r = runs(conn, agent_id)?.into_iter().find(|r| r.id == run_id).ok_or("Testronde niet gevonden")?;
    append_log(paths, "gebruiker", "Evaluatie gedaan", &format!("{} ({label}): {}/{} geslaagd ({}%)", agent.name, r.passed, r.cases, r.score))?;
    Ok(r)
}

#[allow(clippy::too_many_arguments)]
fn judge(conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, cfg: &AgentConfig, criteria: &str, question: &str, answer: &str, tokens: &mut i64) -> Result<(bool, String), String> {
    let prompt = format!("Criteria: {criteria}\nVraag: {question}\nAntwoord van de agent:\n{answer}");
    match agentconfig::run(settings, endpoints, cfg, JUDGE_SYSTEM, &prompt, 500) {
        Ok((provider, comp)) => {
            agentconfig::record(conn, agent_id, &provider, &comp, &cfg.budget, "test")?;
            *tokens += (comp.input_tokens + comp.output_tokens) as i64;
            let v = crate::opdracht::parse_json(&comp.text);
            let ok = v.as_ref().and_then(|v| v["geslaagd"].as_bool()).unwrap_or(false);
            let reason = v.as_ref().and_then(|v| v["reden"].as_str()).unwrap_or("Geen bruikbaar oordeel").to_string();
            Ok((ok, reason))
        }
        Err(e) => Ok((false, format!("Beoordeling mislukt: {e}"))),
    }
}

/// Achteruitgang: laatste ronde (met de huidige instellingen) duidelijk lager dan de beste eerdere.
pub fn regression(conn: &Connection, agent_id: &str) -> Result<Option<String>, String> {
    let all: Vec<EvalRun> = runs(conn, agent_id)?.into_iter().filter(|r| r.finished_at.is_some() && r.config_label != "concept").collect();
    let Some(latest) = all.first() else { return Ok(None) };
    let best = all.iter().skip(1).max_by_key(|r| r.score);
    Ok(best
        .filter(|b| latest.score + REGRESSION_POINTS <= b.score)
        .map(|b| format!("Achteruitgang: de laatste testronde ({}) scoort {}%, eerder {}% ({}). Zet zo nodig een eerdere versie terug.", latest.config_label, latest.score, b.score, b.config_label)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::youtube::tests::server;
    use serde_json::json;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn ai(answers: Vec<serde_json::Value>) -> Settings {
        let responses = answers
            .into_iter()
            .map(|a| ("200 OK", vec![("Content-Type", "application/json".to_string())], json!({ "response": a.as_str().map(str::to_string).unwrap_or_else(|| a.to_string()), "prompt_eval_count": 10, "eval_count": 5 }).to_string()))
            .collect();
        let (url, _) = server(responses);
        Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..Settings::default() }
    }

    #[test]
    fn bevat_controleert_alle_termen() {
        assert!(contains_all("De btw is 21% in Nederland", "21%, nederland").0);
        let (ok, why) = contains_all("De btw is 21%", "21%, 9%");
        assert!(!ok && why.contains("9%"));
    }

    #[test]
    fn testronde_scores_tokens_en_achteruitgang() {
        let (_d, p, conn) = setup();
        assert!(run(&conn, &p, &ai(vec![]), &Endpoints::default(), "finance", None).unwrap_err().contains("geen testgevallen"));
        add_case(&conn, &p, "finance", "Btw hoog", "Hoeveel is het hoge btw-tarief?", "21%", "bevat").unwrap();
        add_case(&conn, &p, "finance", "Vriendelijk", "Groet de klant", "Een vriendelijke groet", "ai-oordeel").unwrap();
        // Ronde 1: beide goed (het tweede via een AI-oordeel).
        let s = ai(vec![json!("Het hoge tarief is 21%."), json!("Goedendag!"), json!({"geslaagd": true, "reden": "vriendelijk"})]);
        let r1 = run(&conn, &p, &s, &Endpoints::default(), "finance", None).unwrap();
        assert_eq!((r1.cases, r1.passed, r1.score, r1.config_label.as_str()), (2, 2, 100, "standaard"));
        assert_eq!(r1.tokens, 45, "3 aanroepen × 15 tokens");
        assert_eq!(r1.cost_cents, None, "prijs niet ingevuld = onbekend");
        let res = results(&conn, r1.id).unwrap();
        assert!(res.iter().all(|r| r.passed));
        assert_eq!(regression(&conn, "finance").unwrap(), None);
        // Ronde 2 met een slechter concept: telt niet als achteruitgang (het is maar een concept).
        let mut draft = agentconfig::get(&conn, "finance").unwrap().config;
        draft.prompts.style = "Antwoord met één woord".into();
        let s2 = ai(vec![json!("Hoog."), json!("Hoi"), json!({"geslaagd": false, "reden": "te kort"})]);
        let r2 = run(&conn, &p, &s2, &Endpoints::default(), "finance", Some(&draft)).unwrap();
        assert_eq!((r2.score, r2.config_label.as_str()), (0, "concept"));
        assert_eq!(regression(&conn, "finance").unwrap(), None);
        // Ronde 3 met de opgeslagen (slechtere) instellingen: wél achteruitgang.
        agentconfig::save(&conn, &p, "finance", &draft, agentconfig::USER, "").unwrap();
        let s3 = ai(vec![json!("Hoog."), json!("Hoi"), json!({"geslaagd": false, "reden": "te kort"})]);
        run(&conn, &p, &s3, &Endpoints::default(), "finance", None).unwrap();
        assert!(regression(&conn, "finance").unwrap().unwrap().contains("Achteruitgang"));
        assert!(crate::store::read_log(&p, 5).unwrap().iter().any(|e| e.action == "Evaluatie gedaan"));
    }

    #[test]
    fn ongeldige_testgevallen_geweigerd_en_verwijderen() {
        let (_d, p, conn) = setup();
        assert!(add_case(&conn, &p, "finance", "", "v", "a", "bevat").is_err());
        assert!(add_case(&conn, &p, "finance", "n", "v", "a", "gok").is_err());
        assert!(add_case(&conn, &p, "bestaat-niet", "n", "v", "a", "bevat").is_err());
        let c = add_case(&conn, &p, "finance", "n", "v", "a", "bevat").unwrap();
        delete_case(&conn, &p, c.id).unwrap();
        assert!(list_cases(&conn, "finance").unwrap().is_empty());
    }
}
