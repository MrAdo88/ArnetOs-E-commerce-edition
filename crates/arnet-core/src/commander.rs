//! Task Commander, Skill Engine en Workflow Library (B164).
//!
//! - **Task Commander**: de gebruiker beschrijft in gewone taal wat er moet gebeuren; de AI stelt een
//!   plan voor (stappen, welke agent, wat eerst). De gebruiker past het plan aan en start het zelf.
//!   Pas dan wordt het werk: één hoofdopdracht met deelstappen (`werk::create_plan`). Zonder AI stelt
//!   de gebruiker het plan zelf samen; er wordt nooit een plan verzonnen.
//! - **Skill Engine**: eigen skills = een herbruikbare opdracht voor één agent met [velden] die je bij
//!   het starten invult. Een skill wordt gewoon werk in de takenmotor, met de rechten van die agent.
//! - **Workflow Library**: plannen bewaren en opnieuw starten, plus een paar ingebouwde werkstromen.
//!   Een ingebouwde werkstroom kan alleen als alle agents ervan in jouw editie of team zitten.
//!
//! Veiligheid: niets hiervan geeft een agent extra rechten. Geld, publiceren en versturen blijven via
//! de bestaande goedkeuringen lopen; de noodstop stopt het werk zoals elk ander werk.

use crate::ai::Endpoints;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::werk::{NewWork, WorkItem};
use crate::{agents, edition};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_STEPS: usize = 8;
const MAX_TEXT: usize = 2_000;
const NOODSTOP: &str = "Noodstop actief: Task Commander is gepauzeerd";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlanStep {
    /// Korte sleutel binnen het plan, bijv. "1".
    pub key: String,
    pub agent: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub criteria: String,
    /// Stappen die eerst klaar moeten zijn; hun resultaten gaan naar deze stap.
    #[serde(default)]
    pub after: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Plan {
    pub goal: String,
    /// De agent die aan het eind de resultaten samenvoegt.
    pub coordinator: String,
    pub steps: Vec<PlanStep>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Started {
    pub root: WorkItem,
    pub steps: Vec<WorkItem>,
}

/// Uitkomst van `propose` (B245): óf een plan om te bekijken en starten (`plan`), óf een direct
/// antwoord uit de eigen gegevens (`answer`, zonder AI, via de gedeelde wegwijzer `intentie::route`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Proposal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Plan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

/// Agents die werk kunnen krijgen: actief of gepauzeerd, en zichtbaar in deze editie (zelfde regel als
/// delegatie in de takenmotor).
pub fn available_agents(conn: &Connection) -> Result<Vec<agents::Agent>, String> {
    let ed = edition::current();
    Ok(agents::list(conn)?.into_iter().filter(|a| ed.shows(a)).collect())
}

fn too_long(s: &str, max: usize) -> bool {
    s.chars().count() > max
}

/// Controleert het plan en geeft een opgeschoonde versie terug (spaties weg, lege `after` weg).
/// Regels: 1–8 stappen; unieke sleutels; bestaande, beschikbare agents; een stap wacht alleen op
/// andere stappen van dit plan; elke stap is hooguit voor één andere stap een voorwaarde (dan vormt het
/// plan een boom, zoals de takenmotor die afwerkt); geen kringen.
pub fn validate(conn: &Connection, plan: &Plan) -> Result<Plan, String> {
    let avail: Vec<String> = available_agents(conn)?.into_iter().map(|a| a.id).collect();
    validate_with(plan, &avail)
}

fn validate_with(plan: &Plan, avail: &[String]) -> Result<Plan, String> {
    let goal = plan.goal.trim().to_string();
    if goal.is_empty() || too_long(&goal, MAX_TEXT) {
        return Err("Beschrijf het doel (max. 2.000 tekens)".into());
    }
    if !avail.contains(&plan.coordinator) {
        return Err(format!("De samenvoegende agent '{}' is niet beschikbaar in jouw editie of team", plan.coordinator));
    }
    if plan.steps.is_empty() || plan.steps.len() > MAX_STEPS {
        return Err(format!("Een plan heeft 1 tot {MAX_STEPS} stappen"));
    }
    let mut steps: Vec<PlanStep> = Vec::new();
    for s in &plan.steps {
        let key = s.key.trim().to_string();
        if key.is_empty() || steps.iter().any(|x| x.key == key) {
            return Err("Elke stap heeft een eigen nummer".into());
        }
        if !avail.contains(&s.agent) {
            return Err(format!("Stap {key}: agent '{}' is niet beschikbaar in jouw editie of team", s.agent));
        }
        let (title, description) = (s.title.trim().to_string(), s.description.trim().to_string());
        if title.is_empty() || too_long(&title, 200) {
            return Err(format!("Stap {key}: geef een korte titel (max. 200 tekens)"));
        }
        if description.is_empty() || too_long(&description, MAX_TEXT) || too_long(&s.criteria, MAX_TEXT) {
            return Err(format!("Stap {key}: beschrijf wat de agent moet doen (max. 2.000 tekens)"));
        }
        let mut after: Vec<String> = s.after.iter().map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
        after.dedup();
        steps.push(PlanStep { key, agent: s.agent.clone(), title, description, criteria: s.criteria.trim().to_string(), after });
    }
    for s in &steps {
        for a in &s.after {
            if !steps.iter().any(|x| &x.key == a) {
                return Err(format!("Stap {}: wacht op stap {a}, maar die bestaat niet", s.key));
            }
            if a == &s.key {
                return Err(format!("Stap {} kan niet op zichzelf wachten", s.key));
            }
        }
    }
    for s in &steps {
        let users = steps.iter().filter(|x| x.after.contains(&s.key)).count();
        if users > 1 {
            return Err(format!("Stap {} is voorwaarde voor meer dan één stap; laat hem bij één stap horen (de rest gebeurt tegelijk)", s.key));
        }
    }
    // Geen kringen: vanaf de hoofdopdracht moet elke stap bereikbaar zijn.
    if order(&steps).len() != steps.len() {
        return Err("De stappen wachten in een kring op elkaar".into());
    }
    Ok(Plan { goal, coordinator: plan.coordinator.clone(), steps })
}

/// Volgorde voor het aanmaken: (index in `steps`, index van de bovenliggende stap in deze volgorde).
fn order(steps: &[PlanStep]) -> Vec<(usize, Option<usize>)> {
    let parent_of = |i: usize| steps.iter().position(|x| x.after.contains(&steps[i].key));
    let mut out: Vec<(usize, Option<usize>)> = Vec::new();
    let mut queue: Vec<(usize, Option<usize>)> = (0..steps.len()).filter(|i| parent_of(*i).is_none()).map(|i| (i, None)).collect();
    while let Some((i, p)) = queue.first().cloned() {
        queue.remove(0);
        if out.iter().any(|(x, _)| *x == i) || out.len() > steps.len() {
            continue;
        }
        out.push((i, p));
        let pos = out.len() - 1;
        for (j, _) in steps.iter().enumerate().filter(|(_, x)| steps[i].after.contains(&x.key)) {
            queue.push((j, Some(pos)));
        }
    }
    out
}

/// Start een (door de gebruiker goedgekeurd) plan als werk.
pub fn start(conn: &Connection, paths: &Paths, plan: &Plan) -> Result<Started, String> {
    if emergency_active(paths) {
        return Err(NOODSTOP.into());
    }
    let plan = validate(conn, plan)?;
    let names: BTreeMap<String, String> = available_agents(conn)?.into_iter().map(|a| (a.id, a.name)).collect();
    let overview = plan
        .steps
        .iter()
        .map(|s| {
            let wait = if s.after.is_empty() { String::new() } else { format!(" (na stap {})", s.after.join(", ")) };
            format!("{}. {}: {}{wait}", s.key, names.get(&s.agent).cloned().unwrap_or_else(|| s.agent.clone()), s.title)
        })
        .collect::<Vec<_>>()
        .join("\n");
    let root = NewWork {
        agent_id: plan.coordinator.clone(),
        title: format!("Plan: {}", plan.goal.chars().take(180).collect::<String>()),
        description: format!(
            "Doel: {}\n\nPlan (goedgekeurd door de gebruiker):\n{overview}\n\nVoeg de resultaten van de stappen samen tot één eindresultaat voor de gebruiker. Verzin niets wat niet in de resultaten staat. Een wijziging die nog op goedkeuring wacht, noem je klaargezet, niet gedaan.",
            plan.goal
        ),
        required_outputs: String::new(),
        acceptance_criteria: String::new(),
        priority: 2,
    };
    let ord = order(&plan.steps);
    let nodes: Vec<(NewWork, Option<usize>)> = ord
        .iter()
        .map(|(i, p)| {
            let s = &plan.steps[*i];
            let extra = if s.after.is_empty() { "" } else { "\n\nGebruik de resultaten van de stap(pen) waar je op wachtte." };
            (
                NewWork {
                    agent_id: s.agent.clone(),
                    title: s.title.clone(),
                    description: format!("{}{extra}\n\nDit is stap {} van het plan: {}", s.description, s.key, plan.goal),
                    required_outputs: String::new(),
                    acceptance_criteria: s.criteria.clone(),
                    priority: 2,
                },
                *p,
            )
        })
        .collect();
    // Fase 2 Brain Core: de regisseur start het plan, tenzij hetzelfde plan al loopt.
    match crate::brain_core::plan(conn, paths, &root, &nodes, crate::agentconfig::USER)? {
        crate::brain_core::Start::Nieuw((root, steps)) => Ok(Started { root, steps }),
        crate::brain_core::Start::LooptAl(w) => Err(crate::brain_core::loopt_al_melding(&w)),
    }
}

// --- Plan voorstellen met AI ---

const SYSTEM: &str = "Je bent de Task Commander van ARNET. Je maakt een PLAN, je voert niets uit. \
Verdeel de opdracht van de gebruiker over de beschikbare agents (gebruik alleen hun id's). \
Antwoord met één JSON-object en niets anders: \
{\"goal\": \"...\", \"coordinator\": \"<agent-id>\", \"steps\": [{\"key\": \"1\", \"agent\": \"<agent-id>\", \"title\": \"...\", \"description\": \"...\", \"criteria\": \"...\", \"after\": []}]}. \
Hooguit 8 stappen. 'after' noemt stappen die eerst klaar moeten zijn; een stap mag maar bij één andere stap in 'after' staan. \
Stappen zonder 'after' gebeuren tegelijk. Verzin geen feiten, cijfers of namen; woorden die de gebruiker zelf moet invullen zet je tussen [haken]. \
Schrijf in het Nederlands.";

/// Vraagt de AI om een plan — of beantwoordt via de gedeelde wegwijzer (`intentie::route`, B298)
/// rechtstreeks een vraag over het team, winkelstatus, koppelhulp of de eigen gegevens zonder AI-aanroep.
/// Elke AI-aanroep loopt via het ene brein (`agentconfig::generate_json_schema`: modelregister, budget, geheugen en verbruik).
pub fn propose(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, text: &str) -> Result<Proposal, String> {
    if emergency_active(paths) {
        return Err(NOODSTOP.into());
    }
    let text = text.trim();
    if text.is_empty() || too_long(text, MAX_TEXT) {
        return Err("Beschrijf wat er moet gebeuren (max. 2.000 tekens)".into());
    }
    let short: String = text.chars().take(200).collect();
    match crate::intentie::route(text) {
        crate::intentie::Route::WieDoetWat => {
            let answer = crate::assistent::who_does_what_nl(conn)?;
            append_log(paths, "commander", "Vraag beantwoord", &format!("\"{short}\" → wie doet wat (alleen gelezen, zonder AI)"))?;
            return Ok(Proposal { plan: None, answer: Some(answer) });
        }
        crate::intentie::Route::DataVraag { onderwerp, periode } => {
            let answer = crate::opdracht::answer_question(conn, paths, settings, onderwerp, periode)?;
            append_log(paths, "commander", "Vraag beantwoord", &format!("\"{short}\" → {onderwerp} (alleen gelezen, zonder AI)"))?;
            return Ok(Proposal { plan: None, answer: Some(answer) });
        }
        crate::intentie::Route::WinkelStatus => {
            let answer = crate::assistent::shop_status(conn, settings);
            append_log(paths, "commander", "Vraag beantwoord", &format!("\"{short}\" → winkelstatus (alleen gelezen, zonder AI)"))?;
            return Ok(Proposal { plan: None, answer: Some(answer) });
        }
        crate::intentie::Route::KoppelHulp { kanaal } => {
            let answer = crate::assistent::connect_help(kanaal);
            append_log(paths, "commander", "Vraag beantwoord", &format!("\"{short}\" → koppelhulp (alleen gelezen, zonder AI)"))?;
            return Ok(Proposal { plan: None, answer: Some(answer) });
        }
        crate::intentie::Route::Overig => {}
    }
    let avail = available_agents(conn)?;
    let ids: Vec<String> = avail.iter().map(|a| a.id.clone()).collect();
    let list = avail.iter().map(|a| format!("- {} ({}): {}", a.id, a.name, a.role)).collect::<Vec<_>>().join("\n");
    let prompt = format!("Beschikbare agents:\n{list}\n\nOpdracht van de gebruiker:\n{text}");
    let schema = plan_schema(&ids);
    let answer = crate::agentconfig::generate_json_schema(conn, settings, endpoints, "ceo", SYSTEM, &prompt, &schema)
        .map_err(|e| format!("De AI kon geen plan maken ({e}). Stel het plan zelf samen."))?;
    Ok(Proposal { plan: Some(plan_from_answer(&answer, text, &ids)?), answer: None })
}

/// JSON-schema voor `Plan` (B252): zorgt bij lokale Ollama-modellen voor gegarandeerde veldtypes,
/// geldige stapnummers ("1".."8") en bestaande agent-id's.
fn plan_schema(ids: &[String]) -> serde_json::Value {
    let keys = ["1", "2", "3", "4", "5", "6", "7", "8"];
    serde_json::json!({
        "type": "object",
        "required": ["goal", "coordinator", "steps"],
        "properties": {
            "goal": { "type": "string" },
            "coordinator": { "type": "string", "enum": ids },
            "steps": {
                "type": "array",
                "minItems": 1,
                "maxItems": MAX_STEPS,
                "items": {
                    "type": "object",
                    "required": ["key", "agent", "title", "description", "criteria", "after"],
                    "properties": {
                        "key": { "type": "string", "enum": keys },
                        "agent": { "type": "string", "enum": ids },
                        "title": { "type": "string" },
                        "description": { "type": "string" },
                        "criteria": { "type": "string" },
                        "after": { "type": "array", "items": { "type": "string", "enum": keys } }
                    }
                }
            }
        }
    })
}

/// B246: begin van de melding als de opdracht eigenlijk een vraag is (het antwoord volgt erachter).
pub const QUESTION_NOT_PLAN: &str = "Dit is een vraag, geen plan. Het antwoord (uit ARNET zelf, zonder AI): ";

/// Leest het AI-antwoord (robuust, B154) en controleert het. Geen reparaties die iets verzinnen.
fn plan_from_answer(answer: &str, text: &str, avail: &[String]) -> Result<Plan, String> {
    let v = crate::opdracht::parse_json(answer).ok_or("De AI gaf geen leesbaar plan. Stel het plan zelf samen of probeer het opnieuw.")?;
    let mut plan: Plan = serde_json::from_value(v).map_err(|_| "Het plan van de AI was onvolledig. Stel het plan zelf samen of probeer het opnieuw.".to_string())?;
    if plan.goal.trim().is_empty() {
        plan.goal = text.to_string();
    }
    validate_with(&plan, avail).map_err(|e| format!("Het voorstel van de AI klopt niet: {e}. Pas het plan aan."))
}

// --- [velden] invullen ---

/// De [velden] in een tekst, in volgorde, zonder dubbele.
pub fn fields(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(a) = rest.find('[') {
        let Some(b) = rest[a + 1..].find(']') else { break };
        let name = rest[a + 1..a + 1 + b].trim();
        if !name.is_empty() && name.chars().count() <= 40 && !name.contains('[') && !out.iter().any(|x| x == name) {
            out.push(name.to_string());
        }
        rest = &rest[a + 1 + b + 1..];
    }
    out
}

fn fill(text: &str, values: &BTreeMap<String, String>) -> String {
    let mut out = text.to_string();
    for (k, v) in values {
        out = out.replace(&format!("[{k}]"), v.trim());
    }
    out
}

/// Alle velden moeten ingevuld zijn: ARNET vult zelf niets in.
fn check_values(names: &[String], values: &BTreeMap<String, String>) -> Result<(), String> {
    if let Some(missing) = names.iter().find(|n| values.get(*n).is_none_or(|v| v.trim().is_empty())) {
        return Err(format!("Vul eerst [{missing}] in"));
    }
    if values.values().any(|v| too_long(v, 500)) {
        return Err("Een ingevuld veld is hooguit 500 tekens".into());
    }
    Ok(())
}

// --- Skill Engine ---

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Skill {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub agent_id: String,
    /// De opdracht, met [velden] die je bij het starten invult.
    pub instruction: String,
    #[serde(default)]
    pub criteria: String,
    #[serde(default)]
    pub uses: i64,
    #[serde(default)]
    pub last_used_at: Option<String>,
    #[serde(default)]
    pub fields: Vec<String>,
}

fn skill_row(r: &rusqlite::Row) -> rusqlite::Result<Skill> {
    let instruction: String = r.get(3)?;
    Ok(Skill { id: r.get(0)?, name: r.get(1)?, agent_id: r.get(2)?, fields: fields(&instruction), instruction, criteria: r.get(4)?, uses: r.get(5)?, last_used_at: r.get(6)? })
}

pub fn skills(conn: &Connection) -> Result<Vec<Skill>, String> {
    let mut stmt = conn.prepare("SELECT id, name, agent_id, instruction, criteria, uses, last_used_at FROM skills ORDER BY name COLLATE NOCASE, id").map_err(err)?;
    let rows = stmt.query_map([], skill_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn skill(conn: &Connection, id: i64) -> Result<Skill, String> {
    conn.query_row("SELECT id, name, agent_id, instruction, criteria, uses, last_used_at FROM skills WHERE id = ?1", [id], skill_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Deze skill bestaat niet (meer)".to_string())
}

/// Nieuw (id 0) of bijwerken.
pub fn save_skill(conn: &Connection, paths: &Paths, s: &Skill) -> Result<Skill, String> {
    let (name, instruction) = (s.name.trim(), s.instruction.trim());
    if name.is_empty() || too_long(name, 100) {
        return Err("Geef de skill een korte naam (max. 100 tekens)".into());
    }
    if instruction.is_empty() || too_long(instruction, MAX_TEXT) || too_long(&s.criteria, MAX_TEXT) {
        return Err("Beschrijf wat de agent moet doen (max. 2.000 tekens)".into());
    }
    if !available_agents(conn)?.iter().any(|a| a.id == s.agent_id) {
        return Err("Deze agent is niet beschikbaar in jouw editie of team".into());
    }
    let t = now();
    let id = if s.id == 0 {
        conn.execute(
            "INSERT INTO skills (name, agent_id, instruction, criteria, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![name, s.agent_id, instruction, s.criteria.trim(), t],
        )
        .map_err(err)?;
        conn.last_insert_rowid()
    } else {
        skill(conn, s.id)?;
        conn.execute("UPDATE skills SET name = ?1, agent_id = ?2, instruction = ?3, criteria = ?4, updated_at = ?5 WHERE id = ?6", params![name, s.agent_id, instruction, s.criteria.trim(), t, s.id])
            .map_err(err)?;
        s.id
    };
    append_log(paths, crate::agentconfig::USER, "Skill opgeslagen", &format!("#{id} {name}"))?;
    skill(conn, id)
}

pub fn delete_skill(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let s = skill(conn, id)?;
    conn.execute("DELETE FROM skills WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, crate::agentconfig::USER, "Skill verwijderd", &format!("#{id} {}", s.name))
}

/// Start een skill: wordt werk voor die agent, met de ingevulde velden.
pub fn run_skill(conn: &Connection, paths: &Paths, id: i64, values: &BTreeMap<String, String>) -> Result<WorkItem, String> {
    let s = skill(conn, id)?;
    check_values(&s.fields, values)?;
    let first = s.fields.first().and_then(|f| values.get(f)).map(|v| format!(": {}", v.trim())).unwrap_or_default();
    // Fase 2 Brain Core: via de regisseur, zodat dezelfde opdracht uit chat of Commander niet dubbel start.
    let item = match crate::brain_core::opdracht(
        conn,
        paths,
        &NewWork {
            agent_id: s.agent_id.clone(),
            title: format!("{}{first}", s.name).chars().take(200).collect(),
            description: fill(&s.instruction, values),
            required_outputs: String::new(),
            acceptance_criteria: s.criteria.clone(),
            priority: 2,
        },
        crate::agentconfig::USER,
    )? {
        crate::brain_core::Start::Nieuw(item) => item,
        crate::brain_core::Start::LooptAl(w) => return Err(crate::brain_core::loopt_al_melding(&w)),
    };
    conn.execute("UPDATE skills SET uses = uses + 1, last_used_at = ?1 WHERE id = ?2", params![now(), id]).map_err(err)?;
    Ok(item)
}

// --- Workflow Library ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Workflow {
    /// "ingebouwd:<naam>" of het nummer van een eigen werkstroom.
    pub id: String,
    pub name: String,
    pub description: String,
    pub plan: Plan,
    pub builtin: bool,
    pub uses: i64,
    pub fields: Vec<String>,
    /// Kan hij hier starten? Zo niet: welke agents ontbreken.
    pub available: bool,
    pub missing: Vec<String>,
}

#[cfg(test)]
fn st(key: &str, agent: &str, title: &str, description: &str, after: &[&str]) -> PlanStep {
    PlanStep { key: key.into(), agent: agent.into(), title: title.into(), description: description.into(), criteria: String::new(), after: after.iter().map(|a| a.to_string()).collect() }
}

/// Ingebouwde werkstromen (`data/werkstromen.json`, gedeeld met de demo-backend). Teksten zonder
/// verzonnen cijfers; [velden] vult de gebruiker in.
#[derive(Deserialize)]
struct BuiltinFile {
    workflows: Vec<BuiltinFlow>,
}

#[derive(Deserialize)]
struct BuiltinFlow {
    id: String,
    name: String,
    description: String,
    plan: Plan,
}

pub fn builtin() -> Vec<(String, String, String, Plan)> {
    serde_json::from_str::<BuiltinFile>(include_str!("../data/werkstromen.json"))
        .expect("data/werkstromen.json is geldig (test controleert dit)")
        .workflows
        .into_iter()
        .map(|f| (f.id, f.name, f.description, f.plan))
        .collect()
}

fn plan_fields(p: &Plan) -> Vec<String> {
    let mut text = p.goal.clone();
    for s in &p.steps {
        text.push_str(&format!(" {} {} {}", s.title, s.description, s.criteria));
    }
    fields(&text)
}

fn short_title(t: &str) -> String {
    if t.chars().count() <= 200 {
        t.to_string()
    } else {
        format!("{}…", t.chars().take(199).collect::<String>().trim_end())
    }
}

fn plan_fill(p: &Plan, values: &BTreeMap<String, String>) -> Plan {
    Plan {
        goal: fill(&p.goal, values),
        coordinator: p.coordinator.clone(),
        steps: p
            .steps
            .iter()
            // Een lang ingevuld veld maakt de titel niet ongeldig: de titel wordt ingekort, de omschrijving blijft volledig.
            .map(|s| PlanStep { title: short_title(&fill(&s.title, values)), description: fill(&s.description, values), criteria: fill(&s.criteria, values), ..s.clone() })
            .collect(),
    }
}

fn describe(id: String, name: &str, description: &str, plan: Plan, builtin: bool, uses: i64, avail: &[String]) -> Workflow {
    let mut missing: Vec<String> = std::iter::once(&plan.coordinator).chain(plan.steps.iter().map(|s| &s.agent)).filter(|a| !avail.contains(a)).cloned().collect();
    missing.sort();
    missing.dedup();
    Workflow { id, name: name.into(), description: description.into(), fields: plan_fields(&plan), available: missing.is_empty(), missing, plan, builtin, uses }
}

pub fn workflows(conn: &Connection) -> Result<Vec<Workflow>, String> {
    let avail: Vec<String> = available_agents(conn)?.into_iter().map(|a| a.id).collect();
    let mut out: Vec<Workflow> = builtin().into_iter().map(|(id, name, d, p)| describe(format!("ingebouwd:{id}"), &name, &d, p, true, 0, &avail)).collect();
    let mut stmt = conn.prepare("SELECT id, name, description, plan, uses FROM workflows ORDER BY name COLLATE NOCASE, id").map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, i64>(4)?)))
        .map_err(err)?;
    for row in rows {
        let (id, name, d, plan, uses) = row.map_err(err)?;
        // Een beschadigd plan tonen we niet als werkstroom (en verzinnen er niets bij).
        if let Ok(p) = serde_json::from_str::<Plan>(&plan) {
            out.push(describe(id.to_string(), &name, &d, p, false, uses, &avail));
        }
    }
    Ok(out)
}

/// Bewaart een plan als eigen werkstroom. Het plan moet nu geldig zijn ([velden] mogen blijven staan).
pub fn save_workflow(conn: &Connection, paths: &Paths, name: &str, description: &str, plan: &Plan) -> Result<Workflow, String> {
    let name = name.trim();
    if name.is_empty() || too_long(name, 100) || too_long(description, 500) {
        return Err("Geef de werkstroom een korte naam (max. 100 tekens) en een korte uitleg (max. 500)".into());
    }
    let plan = validate(conn, plan)?;
    let t = now();
    conn.execute(
        "INSERT INTO workflows (name, description, plan, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
        params![name, description.trim(), serde_json::to_string(&plan).map_err(|e| e.to_string())?, t],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, crate::agentconfig::USER, "Werkstroom opgeslagen", &format!("#{id} {name}"))?;
    workflows(conn)?.into_iter().find(|w| w.id == id.to_string()).ok_or_else(|| "Werkstroom niet gevonden na opslaan".to_string())
}

pub fn delete_workflow(conn: &Connection, paths: &Paths, id: &str) -> Result<(), String> {
    let n: i64 = id.parse().map_err(|_| "Een ingebouwde werkstroom kun je niet verwijderen".to_string())?;
    let changed = conn.execute("DELETE FROM workflows WHERE id = ?1", [n]).map_err(err)?;
    if changed == 0 {
        return Err("Deze werkstroom bestaat niet (meer)".into());
    }
    append_log(paths, crate::agentconfig::USER, "Werkstroom verwijderd", &format!("#{n}"))
}

/// Start een werkstroom met ingevulde velden.
pub fn start_workflow(conn: &Connection, paths: &Paths, id: &str, values: &BTreeMap<String, String>) -> Result<Started, String> {
    let w = workflows(conn)?.into_iter().find(|w| w.id == id).ok_or("Deze werkstroom bestaat niet (meer)")?;
    if !w.available {
        return Err(format!("Deze werkstroom heeft agents nodig die niet in jouw editie of team zitten: {}", w.missing.join(", ")));
    }
    check_values(&w.fields, values)?;
    let started = start(conn, paths, &plan_fill(&w.plan, values))?;
    if let Ok(n) = id.parse::<i64>() {
        conn.execute("UPDATE workflows SET uses = uses + 1, last_used_at = ?1 WHERE id = ?2", params![now(), n]).map_err(err)?;
    }
    Ok(started)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::werk;

    #[test]
    fn b246_task_commander_beantwoordt_een_vraag_in_plaats_van_een_plan() {
        let (_d, p, conn) = setup();
        let dead = Settings { ai_provider: "ollama".into(), ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let res = propose(&conn, &p, &dead, &crate::ai::Endpoints::default(), "Hoeveel goedkeuringen wachten er?").unwrap();
        assert!(res.plan.is_none() && res.answer.as_deref().unwrap_or("").contains("goedkeuring"), "{res:?}");
        let res = propose(&conn, &p, &dead, &crate::ai::Endpoints::default(), "Wie doet wat?").unwrap();
        assert!(res.plan.is_none() && res.answer.as_deref().unwrap_or("").contains("Zo is het werk verdeeld"), "{res:?}");
        // Een echte opdracht gaat nog steeds naar de AI (die er hier niet is: eerlijke fout, geen vraag-antwoord)
        let e = propose(&conn, &p, &dead, &crate::ai::Endpoints::default(), "Maak een marketingcampagne voor de zomer").unwrap_err();
        assert!(!e.starts_with(QUESTION_NOT_PLAN) && e.contains("De AI kon geen plan maken"), "{e}");
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        (dir, paths, db::open_in_memory().unwrap())
    }

    fn plan(steps: Vec<PlanStep>) -> Plan {
        Plan { goal: "Product lanceren".into(), coordinator: "ceo".into(), steps }
    }

    fn avail() -> Vec<String> {
        ["ceo", "shopify", "marketing", "creative"].iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn plan_regels() {
        let ok = plan(vec![st("1", "shopify", "Info", "Zet info klaar", &[]), st("2", "marketing", "Plan", "Maak een plan", &["1"])]);
        assert!(validate_with(&ok, &avail()).is_ok());
        let e = |p: Plan| validate_with(&p, &avail()).unwrap_err();
        assert!(e(plan(vec![])).contains("1 tot 8"));
        assert!(e(plan(vec![st("1", "onbekend", "x", "y", &[])])).contains("niet beschikbaar"));
        assert!(e(plan(vec![st("1", "shopify", "x", "y", &["9"])])).contains("bestaat niet"));
        assert!(e(plan(vec![st("1", "shopify", "x", "y", &["1"])])).contains("zichzelf"));
        assert!(e(plan(vec![st("1", "shopify", "x", "y", &[]), st("1", "shopify", "x", "y", &[])])).contains("eigen nummer"));
        // Kring.
        assert!(e(plan(vec![st("1", "shopify", "x", "y", &["2"]), st("2", "marketing", "x", "y", &["1"])])).contains("kring"));
        // Eén stap als voorwaarde voor twee stappen: geen boom.
        assert!(e(plan(vec![st("1", "shopify", "x", "y", &[]), st("2", "marketing", "x", "y", &["1"]), st("3", "creative", "x", "y", &["1"])])).contains("meer dan één"));
        assert!(e(plan((0..9).map(|i| st(&i.to_string(), "shopify", "x", "y", &[])).collect())).contains("1 tot 8"));
        let mut p = ok.clone();
        p.coordinator = "onbekend".into();
        assert!(e(p).contains("samenvoegende"));
    }

    #[test]
    fn plan_wordt_een_boom_van_werk_die_op_deelstappen_wacht() {
        let (_d, paths, conn) = setup();
        let p = plan(vec![
            st("1", "shopify", "Productinfo", "Zet de productinfo klaar", &[]),
            st("2", "creative", "Beeldidee", "Maak twee beeldideeën", &[]),
            st("3", "marketing", "Lanceerplan", "Maak een lanceerplan", &["1"]),
        ]);
        let s = start(&conn, &paths, &p).unwrap();
        assert_eq!(s.steps.len(), 3);
        assert_eq!(s.root.agent_id, "ceo");
        // Hoofdopdracht wacht op de stappen zonder voorganger-gebruiker: 2 en 3 (1 hangt onder 3).
        let by_title = |t: &str| s.steps.iter().find(|w| w.title == t).unwrap().clone();
        let (info, beeld, lancering) = (by_title("Productinfo"), by_title("Beeldidee"), by_title("Lanceerplan"));
        let mut root_deps = s.root.depends_on.clone();
        root_deps.sort();
        let mut expect = vec![beeld.id, lancering.id];
        expect.sort();
        assert_eq!(root_deps, expect);
        assert_eq!(s.root.state, werk::BLOCKED);
        assert_eq!(lancering.depends_on, vec![info.id]);
        assert_eq!(lancering.state, werk::BLOCKED);
        assert_eq!(info.parent_id, Some(lancering.id));
        assert_eq!(info.state, werk::QUEUED);
        assert_eq!(beeld.state, werk::QUEUED);
        assert!(s.root.description.contains("goedgekeurd door de gebruiker"));
        assert!(lancering.description.contains("Gebruik de resultaten"));
    }

    #[test]
    fn ai_antwoord_robuust_gelezen_en_gecontroleerd() {
        let a = "Hier is het plan:\n```json\n{\"goal\":\"Lanceren\",\"coordinator\":\"ceo\",\"steps\":[{\"key\":\"1\",\"agent\":\"shopify\",\"title\":\"Info\",\"description\":\"Zet info klaar\",\"after\":[],}]}\n```";
        let p = plan_from_answer(a, "lanceer", &avail()).unwrap();
        assert_eq!(p.steps[0].agent, "shopify");
        // Verzonnen agent: geen stille reparatie, een eerlijke fout.
        let bad = "{\"goal\":\"x\",\"coordinator\":\"ceo\",\"steps\":[{\"key\":\"1\",\"agent\":\"robot\",\"title\":\"a\",\"description\":\"b\"}]}";
        assert!(plan_from_answer(bad, "x", &avail()).unwrap_err().contains("klopt niet"));
        assert!(plan_from_answer("geen json", "x", &avail()).unwrap_err().contains("geen leesbaar plan"));
    }

    #[test]
    fn velden_vinden_en_verplicht_invullen() {
        assert_eq!(fields("Lanceer [product] voor [doelgroep], [product] opnieuw, [] en [a[b]"), vec!["product", "doelgroep"]);
        let mut v = BTreeMap::new();
        v.insert("product".to_string(), "Theepot".to_string());
        assert!(check_values(&["product".into(), "doelgroep".into()], &v).unwrap_err().contains("[doelgroep]"));
        v.insert("doelgroep".to_string(), "  ".to_string());
        assert!(check_values(&["product".into(), "doelgroep".into()], &v).is_err());
        assert_eq!(fill("Lanceer [product]", &v), "Lanceer Theepot");
    }

    #[test]
    fn skill_opslaan_starten_en_verwijderen() {
        let (_d, paths, conn) = setup();
        let s = save_skill(&conn, &paths, &Skill { id: 0, name: "Productbeschrijving".into(), agent_id: "marketing".into(), instruction: "Schrijf een beschrijving voor [product] in [toon].".into(), criteria: String::new(), uses: 0, last_used_at: None, fields: vec![] }).unwrap();
        assert_eq!(s.fields, vec!["product", "toon"]);
        let mut v = BTreeMap::new();
        v.insert("product".to_string(), "Theepot".to_string());
        assert!(run_skill(&conn, &paths, s.id, &v).is_err(), "toon ontbreekt");
        v.insert("toon".to_string(), "vrolijk".to_string());
        let w = run_skill(&conn, &paths, s.id, &v).unwrap();
        assert_eq!(w.agent_id, "marketing");
        assert_eq!(w.title, "Productbeschrijving: Theepot");
        assert_eq!(w.description, "Schrijf een beschrijving voor Theepot in vrolijk.");
        assert_eq!(skills(&conn).unwrap()[0].uses, 1);
        let bad = Skill { agent_id: "robot".into(), ..s.clone() };
        assert!(save_skill(&conn, &paths, &bad).is_err());
        delete_skill(&conn, &paths, s.id).unwrap();
        assert!(skills(&conn).unwrap().is_empty());
    }

    #[test]
    fn werkstroombibliotheek_ingebouwd_en_eigen() {
        let (_d, paths, conn) = setup();
        let all = workflows(&conn).unwrap();
        assert_eq!(all.iter().filter(|w| w.builtin).count(), builtin().len());
        // Elke ingebouwde werkstroom is een geldig plan met bestaande agents.
        for (id, _, _, p) in builtin() {
            let ids: Vec<String> = crate::edition::ALL_AGENTS.iter().map(|s| s.to_string()).collect();
            validate_with(&p, &ids).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
        // ARNET-modellen fase 2: de productketen. Elke stap gaat naar een agent die het gereedschap
        // van die stap met zijn standaardrechten mag gebruiken; de keten geeft niemand extra rechten.
        let keten = all.iter().find(|w| w.id == "ingebouwd:product-naar-concept").unwrap();
        assert!(keten.available);
        assert_eq!(keten.fields, vec!["product", "foto", "kenmerken", "prijs"]);
        for (agent, tool) in [("creative", "studio.foto_bewerken"), ("creative", "studio.opdracht"), ("shopify", "shopify.product_concept")] {
            let t = werk::TOOLS.iter().find(|t| t.id == tool).unwrap();
            assert!(crate::agentconfig::permits(&conn, agent, t.category, t.op).unwrap(), "{agent} mag {tool} niet");
            assert!(keten.plan.steps.iter().any(|s| s.agent == agent && s.description.contains(tool)), "{tool} staat niet bij {agent}");
        }
        let mut kv = BTreeMap::new();
        for (k, v) in [("product", "Winterjas"), ("foto", "/home/ik/Fotos/jas.jpg"), ("kenmerken", "blauw, capuchon"), ("prijs", "79,95")] {
            kv.insert(k.to_string(), v.to_string());
        }
        let gestart = start_workflow(&conn, &paths, &keten.id, &kv).unwrap();
        assert_eq!(gestart.steps.len(), 3);
        let stap = |agent: &str| gestart.steps.iter().find(|w| w.agent_id == agent).unwrap_or_else(|| panic!("geen stap voor {agent}: {:?}", gestart.steps.iter().map(|w| (&w.agent_id, &w.title)).collect::<Vec<_>>()));
        assert!(stap("creative").description.contains("/home/ik/Fotos/jas.jpg") && stap("shopify").description.contains("79,95"));
        // Het concept wacht tot de foto en de beschrijving klaar zijn; die twee kunnen meteen beginnen.
        assert_eq!(werk::get(&conn, stap("shopify").id).unwrap().state, werk::BLOCKED);
        assert_eq!(werk::get(&conn, stap("creative").id).unwrap().state, werk::QUEUED);
        assert_eq!(werk::get(&conn, stap("marketing").id).unwrap().state, werk::QUEUED);
        let launch = all.iter().find(|w| w.id == "ingebouwd:product-lanceren").unwrap();
        assert!(launch.available);
        assert_eq!(launch.fields, vec!["product"]);
        assert!(start_workflow(&conn, &paths, &launch.id, &BTreeMap::new()).unwrap_err().contains("[product]"));
        let mut v = BTreeMap::new();
        v.insert("product".to_string(), "Theepot".to_string());
        let s = start_workflow(&conn, &paths, &launch.id, &v).unwrap();
        assert!(s.root.title.contains("Theepot"));
        assert!(s.steps.iter().all(|w| !w.title.contains('[')));
        // Eigen werkstroom bewaren, terugvinden, starten en verwijderen.
        let own = save_workflow(&conn, &paths, "Mijn lancering", "", &launch.plan).unwrap();
        assert!(!own.builtin);
        // Brain Core fase 2: hetzelfde plan (Theepot) loopt al, dus dat start niet dubbel.
        assert!(start_workflow(&conn, &paths, &own.id, &v).unwrap_err().contains("loopt al"));
        v.insert("product".to_string(), "Koffiekan".to_string());
        assert!(start_workflow(&conn, &paths, &own.id, &v).is_ok());
        assert_eq!(workflows(&conn).unwrap().iter().find(|w| w.id == own.id).unwrap().uses, 1);
        assert!(delete_workflow(&conn, &paths, "ingebouwd:weekrapport").is_err());
        delete_workflow(&conn, &paths, &own.id).unwrap();
    }

    #[test]
    fn b245_propose_gebruikt_gedeelde_wegwijzer_en_noodstop() {
        let (_d, paths, conn) = setup();
        // Geen werkende AI (lokaal verplicht + OpenAI gekozen, onbereikbare Ollama): vragen worden toch direct beantwoord zonder AI.
        let s = Settings { ai_provider: "openai".into(), ai_local_only: true, ollama_url: "http://127.0.0.1:1".into(), ..Settings::default() };
        let wie = propose(&conn, &paths, &s, &Endpoints::default(), "Wie doet wat in mijn team?").unwrap();
        assert!(wie.plan.is_none());
        assert!(wie.answer.as_deref().unwrap_or("").contains("Marketing"), "{:?}", wie.answer);
        let fact = propose(&conn, &paths, &s, &Endpoints::default(), "Welke facturen zijn te laat?").unwrap();
        assert!(fact.plan.is_none());
        assert!(fact.answer.as_deref().unwrap_or("").contains("facturen"), "{:?}", fact.answer);
        assert!(crate::store::read_log(&paths, 10).unwrap().iter().any(|e| e.actor == "commander" && e.action == "Vraag beantwoord"));
        // Een echte opdracht gaat wel naar het ene brein en wordt geblokkeerd door "alleen gratis AI op deze computer".
        let err = propose(&conn, &paths, &s, &Endpoints::default(), "Lanceer onze nieuwe theepot").unwrap_err();
        assert!(err.contains("Alleen gratis AI op deze computer"), "{err}");
        // Noodstop blokkeert zowel propose als start.
        crate::store::set_emergency_stop(&paths, true, "test").unwrap();
        assert!(propose(&conn, &paths, &s, &Endpoints::default(), "Wie doet wat in mijn team?").unwrap_err().contains("Noodstop"));
        let p = plan(vec![st("1", "shopify", "Info", "Zet info klaar", &[])]);
        assert!(start(&conn, &paths, &p).unwrap_err().contains("Noodstop"));
    }

    #[test]
    fn b245_propose_gaat_via_een_brein_modelregister_en_verbruik() {
        let (_d, paths, conn) = setup();
        let reply = serde_json::json!({
            "goal": "Theepot lanceren",
            "coordinator": "ceo",
            "steps": [{"key": "1", "agent": "shopify", "title": "Productinfo", "description": "Zet info klaar", "criteria": "", "after": []}]
        });
        let (url, seen) = crate::youtube::tests::server(vec![(
            "200 OK",
            vec![("Content-Type", "application/json".to_string())],
            serde_json::json!({ "response": reply.to_string(), "prompt_eval_count": 40, "eval_count": 25 }).to_string(),
        )]);
        let s = Settings { ai_provider: "ollama".into(), ollama_url: url, ai_model: "llama3.2".into(), ..Settings::default() };
        let res = propose(&conn, &paths, &s, &Endpoints::default(), "Lanceer onze nieuwe theepot").unwrap();
        assert!(res.answer.is_none());
        assert_eq!(res.plan.as_ref().unwrap().steps[0].agent, "shopify");
        let sent = seen.lock().unwrap()[0].2.clone();
        assert!(sent.contains("\"num_predict\":1024") && sent.contains("\"minItems\":1") && sent.contains("\"coordinator\"") && sent.contains("\"shopify\""), "B252 JSON-schema en num_predict worden naar Ollama gestuurd: {sent}");
        let usage: i64 = conn.query_row("SELECT COUNT(*) FROM ai_usage WHERE agent_id = 'ceo'", [], |r| r.get(0)).unwrap();
        assert!(usage >= 1, "Task Commander-aanroep wordt nu gemeten in ai_usage");
        let choice = crate::modelregister::last_choice(&conn, "ceo").unwrap();
        assert!(choice.is_some(), "Task Commander-aanroep legt de modelkeuze vast");
    }
}
