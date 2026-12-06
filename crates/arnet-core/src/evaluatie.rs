//! Evaluaties per agent (B62): een vaste testset om te meten hoe goed een agent werkt, en om
//! instellingen (model, instructies) eerlijk te vergelijken.
//!
//! - Testgeval: een vraag of opdracht plus wat er goed is. Beoordeling "bevat" (alle woorden of
//!   zinnen moeten in het antwoord staan) of "ai-oordeel" (een AI beoordeelt tegen de criteria).
//! - Een testronde draait alle gevallen met de huidige instellingen óf een concept (niet opgeslagen),
//!   en bewaart per geval: antwoord, geslaagd, reden, tokens en tijd. Het gebruik telt mee als "test".
//! - Achteruitgang: als de laatste score duidelijk lager is dan de beste eerdere, meldt de app dat.
//!
//! Agentbenchmark (fase A, Technical Architecture Directive v1.0): een testgeval kan ook als **werkstroom**
//! draaien. Dan doet de agent de opdracht echt, met de gewone takenmotor (`werk::proefrit`): plannen,
//! gereedschap gebruiken en de eindcontrole van `werk::finish`. Geslaagd = afgerond en goedgekeurd door die
//! eindcontrole, het opgegeven gereedschap is echt (met succes) gebruikt en, bij "bevat", staat alles in het
//! resultaat. Grenzen: alleen gratis lees-gereedschap, niets naar buiten, geen goedkeuringsvragen; het hele
//! spoor (stap, gereedschap, uitkomst, model) wordt bij de uitslag bewaard. Werkstroomgevallen draaien alleen
//! met de opgeslagen instellingen; een vergelijking met een concept gebruikt alleen de antwoordgevallen.
//!
//! Kennismeting (fase B): een testgeval kan ook meten of ARNET bij een vraag de juiste kennis **terugvindt**.
//! Dan gaat de vraag naar precies dezelfde zoekfunctie die een agent gebruikt (`brain_core::kennis`: goedgekeurd
//! geheugen, Learning Studio en openbare kennis) en controleert ARNET letterlijk of alle verwachte woorden of
//! brontitels in de meegegeven kennis staan, en op welke plek. Geen AI-oordeel en geen tokens: herhaalbaar en
//! gratis (alleen een lokale embedding als de gebruiker die aanzette). Het spoor laat zien wat er meekwam.

use crate::agentconfig::{self, AgentConfig};
use crate::agents;
use crate::ai::Endpoints;
use crate::db::err;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::werk;
use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};

pub const METHODS: [&str; 2] = ["bevat", "ai-oordeel"];
/// Soort testgeval: alleen een antwoord, of een echte werkstroom met gereedschap (agentbenchmark).
pub const ANTWOORD: &str = "antwoord";
pub const WERKSTROOM: &str = "werkstroom";
/// Fase B: vindt ARNET bij deze vraag de juiste kennis terug (zonder AI)?
pub const KENNIS: &str = "kennis";
pub const MODES: [&str; 3] = [ANTWOORD, WERKSTROOM, KENNIS];
/// Bereik van een testronde: alle gevallen, of zonder werkstroomgevallen (vergelijking met een concept).
/// Kennisgevallen hangen niet van de instellingen af en tellen in beide bereiken gelijk mee.
pub const ALLES: &str = "alles";
pub const ANTWOORDEN: &str = "antwoorden";
/// Zoveel procentpunt lager dan de beste eerdere ronde = achteruitgang.
pub const REGRESSION_POINTS: i64 = 10;
const MAX_CASES: usize = 50;
const MAX_TOOLS: usize = 10;
/// Zoveel tekens per stap in het bewaarde spoor.
const SPOOR_TEKENS: usize = 400;

const EVAL_SYSTEM: &str = "Je bent een agent in ARNET, software voor ondernemers. Dit is een testvraag: beantwoord hem zo goed mogelijk; voer niets uit.";
const JUDGE_SYSTEM: &str = "Je beoordeelt het antwoord van een agent tegen de criteria. Wees streng: alleen geslaagd als het antwoord echt aan de criteria voldoet. Antwoord met precies één JSON-object: {\"geslaagd\": true|false, \"reden\": \"...\"}";
/// Wat een werkstroomgeval moet opleveren: een antwoord dat op echte uitkomsten van gereedschap steunt.
const WERKSTROOM_RESULTAAT: &str = "Een antwoord dat steunt op echte uitkomsten van gereedschap (agentbenchmark)";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EvalCase {
    pub id: i64,
    pub agent_id: String,
    pub name: String,
    pub prompt: String,
    pub expected: String,
    pub method: String,
    pub created_at: String,
    /// "antwoord" of "werkstroom".
    pub mode: String,
    /// Werkstroom: gereedschap dat de agent met succes moet gebruiken (komma's), leeg = vrij.
    pub tools: String,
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
    /// "alles" of "antwoorden".
    pub scope: String,
    /// Id's van de gedraaide testgevallen (komma's); leeg bij rondes van vóór V86.
    pub case_set: String,
}

/// Eén stap uit het spoor van een werkstroomgeval.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SpoorStap {
    pub soort: String,
    pub gereedschap: Option<String>,
    pub ok: bool,
    pub uitkomst: String,
    #[serde(default)]
    pub model: String,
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
    /// Alleen bij een werkstroomgeval: wat de agent stap voor stap deed.
    pub spoor: Vec<SpoorStap>,
}

const CASE_COLS: &str = "id, agent_id, name, prompt, expected, method, created_at, mode, tools";

fn case_row(r: &Row) -> rusqlite::Result<EvalCase> {
    Ok(EvalCase {
        id: r.get(0)?,
        agent_id: r.get(1)?,
        name: r.get(2)?,
        prompt: r.get(3)?,
        expected: r.get(4)?,
        method: r.get(5)?,
        created_at: r.get(6)?,
        mode: r.get(7)?,
        tools: r.get(8)?,
    })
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
        scope: r.get(11)?,
        case_set: r.get(12)?,
    })
}

/// Een antwoordgeval: de agent beantwoordt de vraag, zonder iets uit te voeren.
pub fn add_case(conn: &Connection, paths: &Paths, agent_id: &str, name: &str, prompt: &str, expected: &str, method: &str) -> Result<EvalCase, String> {
    insert_case(conn, paths, agent_id, name, prompt, expected, method, ANTWOORD, "")
}

/// Een werkstroomgeval (agentbenchmark): de agent doet de opdracht echt, met lees-gereedschap.
/// `tools`: gereedschap dat met succes gebruikt moet worden (komma's of regels), leeg = vrij.
#[allow(clippy::too_many_arguments)]
pub fn add_workflow_case(conn: &Connection, paths: &Paths, agent_id: &str, name: &str, prompt: &str, expected: &str, method: &str, tools: &str) -> Result<EvalCase, String> {
    let tools = check_tools(conn, agent_id, tools)?;
    insert_case(conn, paths, agent_id, name, prompt, expected, method, WERKSTROOM, &tools)
}

/// Een kennisgeval (fase B): vindt ARNET bij `prompt` de kennis terug waarin alle termen uit `expected` staan
/// (woorden, zinnen of brontitels, gescheiden door komma's)? Altijd letterlijk nagekeken ("bevat").
pub fn add_knowledge_case(conn: &Connection, paths: &Paths, agent_id: &str, name: &str, prompt: &str, expected: &str) -> Result<EvalCase, String> {
    insert_case(conn, paths, agent_id, name, prompt, expected, "bevat", KENNIS, "")
}

/// Gereedschap voor een werkstroomgeval: bestaat, mag in een benchmark en de agent heeft er recht op.
fn check_tools(conn: &Connection, agent_id: &str, tools: &str) -> Result<String, String> {
    let ids: Vec<&str> = tools.split([',', '\n', ' ']).map(str::trim).filter(|t| !t.is_empty()).collect();
    if ids.len() > MAX_TOOLS {
        return Err(format!("Hooguit {MAX_TOOLS} gereedschappen per testgeval"));
    }
    let cfg = agentconfig::get(conn, agent_id)?.config;
    let mut out: Vec<&str> = Vec::new();
    for id in ids {
        let t = werk::tool(id).ok_or_else(|| format!("Onbekend gereedschap: {id}"))?;
        if !werk::proefrit_tool_allowed(t) {
            return Err(format!("{id} mag niet in een benchmark: alleen gratis lees-gereedschap binnen ARNET en je eigen koppelingen"));
        }
        if !cfg.tools.get(t.category).is_some_and(|o| o.iter().any(|x| x == t.op)) {
            return Err(format!("Deze agent heeft geen recht op {id} ({} {}); geef dat recht eerst bij Instellingen", t.category, t.op));
        }
        if !out.contains(&t.id) {
            out.push(t.id);
        }
    }
    Ok(out.join(", "))
}

#[allow(clippy::too_many_arguments)]
fn insert_case(conn: &Connection, paths: &Paths, agent_id: &str, name: &str, prompt: &str, expected: &str, method: &str, mode: &str, tools: &str) -> Result<EvalCase, String> {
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
    if !MODES.contains(&mode) {
        return Err("Soort is 'antwoord', 'werkstroom' of 'kennis'".into());
    }
    if mode == KENNIS && method != "bevat" {
        return Err("Een kennisgeval wordt letterlijk nagekeken: kies 'bevat'".into());
    }
    if list_cases(conn, agent_id)?.len() >= MAX_CASES {
        return Err(format!("Hooguit {MAX_CASES} testgevallen per agent"));
    }
    conn.execute(
        "INSERT INTO eval_cases (agent_id, name, prompt, expected, method, created_at, mode, tools) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![agent_id, name.trim(), prompt.trim(), expected.trim(), method, now(), mode, tools],
    )
    .map_err(err)?;
    let soort = match mode {
        WERKSTROOM => " (werkstroom)",
        KENNIS => " (kennis)",
        _ => "",
    };
    append_log(paths, "gebruiker", "Testgeval toegevoegd", &format!("{}: {}{soort}", agent.name, name.trim()))?;
    let id = conn.last_insert_rowid();
    conn.query_row(&format!("SELECT {CASE_COLS} FROM eval_cases WHERE id = ?1"), [id], case_row).map_err(err)
}

pub fn list_cases(conn: &Connection, agent_id: &str) -> Result<Vec<EvalCase>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {CASE_COLS} FROM eval_cases WHERE agent_id = ?1 ORDER BY id")).map_err(err)?;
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
        .prepare("SELECT id, agent_id, config_label, started_at, finished_at, cases, passed, tokens, millis, cost_millicents, note, scope, case_set FROM eval_runs WHERE agent_id = ?1 ORDER BY id DESC LIMIT 50")
        .map_err(err)?;
    let rows = stmt.query_map([agent_id], run_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn results(conn: &Connection, run_id: i64) -> Result<Vec<EvalResult>, String> {
    let mut stmt = conn
        .prepare("SELECT r.case_id, COALESCE(c.name, '(verwijderd)'), r.output, r.passed, r.reason, r.tokens, r.millis, r.trace FROM eval_results r LEFT JOIN eval_cases c ON c.id = r.case_id WHERE r.run_id = ?1 ORDER BY r.id")
        .map_err(err)?;
    let rows = stmt
        .query_map([run_id], |r| {
            let trace: String = r.get(7)?;
            Ok(EvalResult {
                case_id: r.get(0)?,
                case_name: r.get(1)?,
                output: r.get(2)?,
                passed: r.get(3)?,
                reason: r.get(4)?,
                tokens: r.get(5)?,
                millis: r.get(6)?,
                spoor: if trace.is_empty() { Vec::new() } else { serde_json::from_str(&trace).unwrap_or_default() },
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// De woorden of zinnen in "verwacht", gescheiden door komma's of regels. Een komma tussen twee cijfers
/// hoort bij een bedrag of getal ("4,50", "€49,95", "1.234,56") en splitst niet.
pub fn termen(expected: &str) -> Vec<&str> {
    let b = expected.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    for (i, &c) in b.iter().enumerate() {
        let scheiding = c == b'\n' || (c == b',' && !(i > 0 && b[i - 1].is_ascii_digit() && b.get(i + 1).is_some_and(u8::is_ascii_digit)));
        if scheiding {
            out.push(&expected[start..i]);
            start = i + 1;
        }
    }
    out.push(&expected[start..]);
    out.into_iter().map(str::trim).filter(|t| !t.is_empty()).collect()
}

/// "bevat": elk woord of elke zin (gescheiden door komma's of regels) moet in het antwoord staan.
/// Een bedrag als "4,50" blijft één term.
pub fn contains_all(output: &str, expected: &str) -> (bool, String) {
    let out = output.to_lowercase();
    let missing: Vec<&str> = termen(expected).into_iter().filter(|t| !out.contains(&t.to_lowercase())).collect();
    if missing.is_empty() { (true, "Alles gevonden".into()) } else { (false, format!("Ontbreekt: {}", missing.join(", "))) }
}

/// Een testronde: alle gevallen met de huidige instellingen, of (met `draft`, een concept) alleen de
/// antwoordgevallen, omdat een werkstroom altijd met de opgeslagen instellingen werkt.
pub fn run(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, agent_id: &str, draft: Option<&AgentConfig>) -> Result<EvalRun, String> {
    run_scoped(conn, paths, settings, endpoints, agent_id, draft, if draft.is_none() { ALLES } else { ANTWOORDEN })
}

/// Alleen de antwoordgevallen, ook met de huidige instellingen: zo vergelijkt de verbeterlus (B63) een
/// voorstel en de huidige versie op precies dezelfde gevallen.
pub fn run_antwoorden(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, agent_id: &str, draft: Option<&AgentConfig>) -> Result<EvalRun, String> {
    run_scoped(conn, paths, settings, endpoints, agent_id, draft, ANTWOORDEN)
}

/// Uitslag van één testgeval.
struct Uitslag {
    ok: bool,
    output: String,
    reason: String,
    tokens: i64,
    /// `None` = onbekende prijs (alleen als er wel AI is gebruikt).
    cost: Option<i64>,
    spoor: Vec<SpoorStap>,
}

#[allow(clippy::too_many_arguments)]
fn run_scoped(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, agent_id: &str, draft: Option<&AgentConfig>, scope: &str) -> Result<EvalRun, String> {
    let agent = agents::get(conn, agent_id)?;
    let stored = agentconfig::get(conn, agent_id)?;
    let (cfg, label) = match draft {
        Some(d) => {
            agentconfig::validate(d)?;
            (d.clone(), "concept".to_string())
        }
        None => (stored.config.clone(), if stored.version == 0 { "standaard".to_string() } else { format!("versie {}", stored.version) }),
    };
    let all = list_cases(conn, agent_id)?;
    if all.is_empty() {
        return Err(format!("{} heeft nog geen testgevallen", agent.name));
    }
    let cases: Vec<EvalCase> = all.into_iter().filter(|c| scope == ALLES || c.mode != WERKSTROOM).collect();
    if cases.is_empty() {
        return Err(format!("{} heeft nog geen antwoord-testgevallen; werkstroomgevallen draaien alleen met de opgeslagen instellingen", agent.name));
    }
    if cases.iter().any(|c| c.mode == WERKSTROOM) && emergency_active(paths) {
        return Err("De noodstop staat aan; een werkstroom wordt nu niet uitgevoerd".into());
    }
    agentconfig::check_budget(conn, &agent, &cfg.budget)?;
    let case_set = cases.iter().map(|c| c.id.to_string()).collect::<Vec<_>>().join(",");
    conn.execute("INSERT INTO eval_runs (agent_id, config_label, started_at, scope, case_set) VALUES (?1, ?2, ?3, ?4, ?5)", params![agent_id, label, now(), scope, case_set])
        .map_err(err)?;
    let run_id = conn.last_insert_rowid();
    let (mut passed, mut tokens, mut millis, mut cost, mut priced) = (0i64, 0i64, 0i64, 0i64, true);
    for c in &cases {
        let start = std::time::Instant::now();
        let u = if c.mode == WERKSTROOM {
            let u = workflow_case(conn, paths, settings, endpoints, agent_id, c)?;
            // De noodstop ging aan tijdens de ronde: deze uitslag zegt niets over de agent, dus de hele
            // ronde telt niet (anders zou hij een valse achteruitgang kunnen melden).
            if emergency_active(paths) {
                conn.execute("DELETE FROM eval_results WHERE run_id = ?1", [run_id]).map_err(err)?;
                conn.execute("DELETE FROM eval_runs WHERE id = ?1", [run_id]).map_err(err)?;
                return Err("De noodstop ging aan tijdens de testronde; deze ronde telt niet".into());
            }
            u
        } else if c.mode == KENNIS {
            knowledge_case(conn, settings, agent_id, c)?
        } else {
            answer_case(conn, settings, endpoints, agent_id, &cfg, c, &mut tokens)?
        };
        match u.cost {
            Some(m) => cost += m,
            None if u.tokens > 0 => priced = false,
            None => {}
        }
        let ms = start.elapsed().as_millis() as i64;
        passed += u.ok as i64;
        tokens += u.tokens;
        millis += ms;
        let trace = if u.spoor.is_empty() { String::new() } else { serde_json::to_string(&u.spoor).map_err(|e| e.to_string())? };
        conn.execute(
            "INSERT INTO eval_results (run_id, case_id, output, passed, reason, tokens, millis, trace) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![run_id, c.id, u.output.chars().take(8_000).collect::<String>(), u.ok, u.reason, u.tokens, ms, trace],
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

/// Antwoordgeval: één vraag aan het model, met dezelfde kennis als in het echte werk (B62).
#[allow(clippy::too_many_arguments)]
fn answer_case(conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, cfg: &AgentConfig, c: &EvalCase, judge_tokens: &mut i64) -> Result<Uitslag, String> {
    let mut system = agentconfig::system_prompt(EVAL_SYSTEM, &cfg.prompts);
    let kennis = crate::brain_core::kennis(conn, settings, agent_id, &c.prompt)?;
    if !kennis.eigen.is_empty() {
        system = format!("{system}\n\n{}", kennis.eigen);
    }
    let prompt = format!("{}{}", c.prompt, kennis.openbaar_blok());
    Ok(match agentconfig::run_metered(conn, agent_id, settings, endpoints, cfg, &system, &prompt, 500, "test") {
        Ok((_provider, comp)) => {
            let cost = agentconfig::cost_millicents(&cfg.budget, &comp);
            let used = (comp.input_tokens + comp.output_tokens) as i64;
            let (ok, reason) = if c.method == "bevat" {
                contains_all(&comp.text, &c.expected)
            } else {
                judge(conn, settings, endpoints, agent_id, cfg, &c.expected, &c.prompt, &comp.text, judge_tokens)?
            };
            Uitslag { ok, output: comp.text, reason, tokens: used, cost, spoor: Vec::new() }
        }
        Err(e) => Uitslag { ok: false, output: String::new(), reason: format!("Geen antwoord: {e}"), tokens: 0, cost: None, spoor: Vec::new() },
    })
}

/// Kennisgeval (fase B): dezelfde zoekfunctie als in het echte werk, letterlijk nagekeken. Elke regel die de
/// agent als kennis meekrijgt is een stap in het spoor; per term staat erbij op welke plek hij het eerst stond.
fn knowledge_case(conn: &Connection, settings: &Settings, agent_id: &str, c: &EvalCase) -> Result<Uitslag, String> {
    let k = crate::brain_core::kennis(conn, settings, agent_id, &c.prompt)?;
    let mut regels: Vec<(String, String)> = Vec::new();
    for l in k.eigen.lines().map(str::trim) {
        if let Some(r) = l.strip_prefix("- ") {
            regels.push(("kennis".into(), r.to_string()));
        }
    }
    for o in &k.openbaar {
        regels.push(("openbaar".into(), o.clone()));
    }
    let termen: Vec<&str> = termen(&c.expected);
    let mut gevonden: Vec<String> = Vec::new();
    let mut ontbreekt: Vec<&str> = Vec::new();
    for t in &termen {
        let lt = t.to_lowercase();
        match regels.iter().position(|(_, r)| r.to_lowercase().contains(&lt)) {
            Some(i) => gevonden.push(format!("{t} (plek {})", i + 1)),
            None => ontbreekt.push(t),
        }
    }
    let ok = !termen.is_empty() && ontbreekt.is_empty();
    let mut why: Vec<String> = Vec::new();
    if regels.is_empty() {
        why.push("Geen kennis gevonden bij deze vraag".into());
    } else {
        why.push(format!("{} stuk(ken) kennis meegegeven", regels.len()));
    }
    if !gevonden.is_empty() {
        why.push(format!("Gevonden: {}", gevonden.join(", ")));
    }
    if !ontbreekt.is_empty() {
        why.push(format!("Ontbreekt: {}", ontbreekt.join(", ")));
    }
    let spoor = regels
        .iter()
        .map(|(soort, r)| {
            let lr = r.to_lowercase();
            SpoorStap { soort: soort.clone(), gereedschap: None, ok: termen.iter().any(|t| lr.contains(&t.to_lowercase())), uitkomst: shorten(r, SPOOR_TEKENS), model: String::new() }
        })
        .collect();
    let output = [k.eigen.clone(), k.openbaar.join("\n")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
    Ok(Uitslag { ok, output, reason: why.join(". "), tokens: 0, cost: None, spoor })
}

fn staat(s: &str) -> &'static str {
    match s {
        werk::COMPLETED => "klaar",
        werk::FAILED => "mislukt",
        werk::BLOCKED => "geblokkeerd",
        werk::APPROVAL_REQUIRED => "wacht op goedkeuring",
        werk::CANCELLED => "geannuleerd",
        _ => "niet klaar binnen de stappengrens",
    }
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { format!("{}…", s.chars().take(max).collect::<String>()) }
}

/// Werkstroomgeval (agentbenchmark): de echte takenmotor doet de opdracht in een proefrit.
fn workflow_case(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, agent_id: &str, c: &EvalCase) -> Result<Uitslag, String> {
    let criteria = if c.method == "bevat" { format!("Het resultaat noemt: {}", c.expected) } else { c.expected.clone() };
    let n = werk::NewWork {
        agent_id: agent_id.to_string(),
        title: shorten(&format!("Benchmark: {}", c.name), 190),
        description: c.prompt.clone(),
        required_outputs: WERKSTROOM_RESULTAAT.into(),
        acceptance_criteria: criteria,
        priority: 2,
    };
    let rit = match werk::proefrit(conn, paths, settings, endpoints, &n) {
        Ok(r) => r,
        Err(e) => return Ok(Uitslag { ok: false, output: String::new(), reason: format!("Niet gestart: {e}"), tokens: 0, cost: None, spoor: Vec::new() }),
    };
    let item = &rit.item;
    let used: Vec<String> = rit.steps.iter().filter(|s| s.kind == "gereedschap" && s.ok).filter_map(|s| s.tool.clone()).collect();
    let missing: Vec<&str> = c.tools.split(',').map(str::trim).filter(|t| !t.is_empty() && !used.iter().any(|u| u == t)).collect();
    let refused = rit.steps.iter().filter(|s| s.kind == "fout" && s.output.starts_with("In een agentbenchmark")).count();
    let completed = item.state == werk::COMPLETED;
    let result = item.result.clone().unwrap_or_default();
    let mut ok = completed && missing.is_empty();
    let mut why: Vec<String> = Vec::new();
    if completed {
        why.push("Afgerond en goedgekeurd door de eindcontrole".into());
    } else {
        why.push(format!("Niet afgerond ({}): {}", staat(&item.state), shorten(&item.next_action, 300)));
    }
    if !missing.is_empty() {
        why.push(format!("Gereedschap niet (met succes) gebruikt: {}", missing.join(", ")));
    }
    if c.method == "bevat" && completed {
        let (found, reason) = contains_all(&result, &c.expected);
        ok &= found;
        if !found {
            why.push(reason);
        }
    }
    if refused > 0 {
        why.push(format!("{refused} keer gereedschap gekozen dat in een benchmark niet mag"));
    }
    let mut unique: Vec<&str> = Vec::new();
    for u in &used {
        if !unique.contains(&u.as_str()) {
            unique.push(u);
        }
    }
    why.push(if unique.is_empty() { "Geen gereedschap gebruikt".into() } else { format!("Gebruikt: {}", unique.join(", ")) });
    let spoor = rit
        .steps
        .iter()
        .map(|s| SpoorStap { soort: s.kind.clone(), gereedschap: s.tool.clone(), ok: s.ok, uitkomst: shorten(&s.output, SPOOR_TEKENS), model: s.model.clone() })
        .collect();
    Ok(Uitslag {
        ok,
        output: if completed { result } else { item.next_action.clone() },
        reason: why.join(". "),
        tokens: item.input_tokens + item.output_tokens,
        cost: item.cost_millicents,
        spoor,
    })
}

#[allow(clippy::too_many_arguments)]
fn judge(conn: &Connection, settings: &Settings, endpoints: &Endpoints, agent_id: &str, cfg: &AgentConfig, criteria: &str, question: &str, answer: &str, tokens: &mut i64) -> Result<(bool, String), String> {
    let prompt = format!("Criteria: {criteria}\nVraag: {question}\nAntwoord van de agent:\n{answer}");
    match agentconfig::run_metered(conn, agent_id, settings, endpoints, cfg, JUDGE_SYSTEM, &prompt, 500, "test") {
        Ok((_provider, comp)) => {
            *tokens += (comp.input_tokens + comp.output_tokens) as i64;
            let v = crate::opdracht::parse_json(&comp.text);
            let ok = v.as_ref().and_then(|v| v["geslaagd"].as_bool()).unwrap_or(false);
            let reason = v.as_ref().and_then(|v| v["reden"].as_str()).unwrap_or("Geen bruikbaar oordeel").to_string();
            Ok((ok, reason))
        }
        Err(e) => Ok((false, format!("Beoordeling mislukt: {e}"))),
    }
}

/// Achteruitgang: laatste ronde (met de huidige instellingen) duidelijk lager dan de beste eerdere ronde
/// over precies dezelfde testgevallen (zelfde bereik en zelfde set; een nieuw testgeval is geen achteruitgang).
pub fn regression(conn: &Connection, agent_id: &str) -> Result<Option<String>, String> {
    let all: Vec<EvalRun> = runs(conn, agent_id)?.into_iter().filter(|r| r.finished_at.is_some() && r.config_label != "concept").collect();
    let Some(latest) = all.first() else { return Ok(None) };
    let best = all.iter().skip(1).filter(|r| r.scope == latest.scope && r.case_set == latest.case_set).max_by_key(|r| r.score);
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
        // Een bedrag met een komma blijft heel; een komma met spatie of tussen woorden scheidt.
        assert_eq!(termen("4,50"), ["4,50"]);
        assert_eq!(termen("€49,95, ErgoDesk\nverzendkosten,btw"), ["€49,95", "ErgoDesk", "verzendkosten", "btw"]);
        assert_eq!(termen("1.234,56"), ["1.234,56"]);
        assert_eq!(termen(" , \n"), Vec::<&str>::new());
        assert!(contains_all("De verzendkosten zijn €4,50 per stuk", "4,50, verzendkosten").0);
        assert!(!contains_all("De verzendkosten zijn €4,95", "4,50").0, "4 en 50 los zouden hier onterecht slagen");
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

    fn rechten(conn: &Connection, p: &Paths, agent: &str, f: impl Fn(&mut AgentConfig)) {
        let mut c = agentconfig::get(conn, agent).unwrap().config;
        f(&mut c);
        agentconfig::save(conn, p, agent, &c, agentconfig::USER, "").unwrap();
    }

    fn tel(conn: &Connection, tabel: &str) -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {tabel}"), [], |r| r.get(0)).unwrap()
    }

    /// Fase A: een werkstroomgeval doet de opdracht echt (gereedschap + eindcontrole van de takenmotor), bewaart
    /// het spoor bij de uitslag en laat geen werkstroom, taak, les of goedkeuringsvraag achter.
    #[test]
    fn werkstroomgeval_draait_echt_met_spoor_en_laat_niets_achter() {
        let (_d, p, conn) = setup();
        rechten(&conn, &p, "finance", |c| {
            c.tools.insert("administratie".into(), vec!["lezen".into()]);
        });
        let c = add_workflow_case(&conn, &p, "finance", "Open facturen", "Hoeveel facturen staan open?", "geen open facturen", "bevat", "gegevens.vraag").unwrap();
        assert_eq!((c.mode.as_str(), c.tools.as_str()), (WERKSTROOM, "gegevens.vraag"));
        let taken = tel(&conn, "tasks");
        let s = ai(vec![
            json!({"actie": "gereedschap", "naam": "gegevens.vraag", "invoer": {"onderwerp": "facturen"}, "waarom": "aantal nodig"}),
            json!({"actie": "klaar", "resultaat": "Er staan geen open facturen.", "bewijs": ["gegevens.vraag"]}),
            json!({"geslaagd": true, "reden": "het gereedschap zegt: geen open facturen"}),
        ]);
        let r = run(&conn, &p, &s, &Endpoints::default(), "finance", None).unwrap();
        assert_eq!((r.cases, r.passed, r.scope.as_str()), (1, 1, ALLES));
        assert!(r.tokens > 0, "tokens van de werkstroom tellen mee");
        let res = results(&conn, r.id).unwrap();
        assert!(res[0].passed, "{}", res[0].reason);
        assert!(res[0].reason.contains("eindcontrole") && res[0].reason.contains("Gebruikt: gegevens.vraag"), "{}", res[0].reason);
        assert_eq!(res[0].output, "Er staan geen open facturen.");
        assert!(res[0].spoor.iter().any(|st| st.soort == "gereedschap" && st.gereedschap.as_deref() == Some("gegevens.vraag") && st.ok), "{:?}", res[0].spoor);
        assert!(res[0].spoor.iter().any(|st| st.soort == "controle" && st.ok), "eindcontrole staat in het spoor");
        // Niets achtergebleven: geen werkstroom, geen taak, geen les, geen goedkeuringsvraag.
        assert_eq!((tel(&conn, "work_items"), tel(&conn, "work_steps")), (0, 0));
        assert_eq!(tel(&conn, "tasks"), taken);
        assert!(crate::geheugen::list(&conn, Some("finance")).unwrap().iter().all(|m| m.kind != "les"));
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 0);
    }

    /// Fase A: in een benchmark wordt niets naar buiten geschreven; de poging staat eerlijk in de uitslag.
    #[test]
    fn werkstroomgeval_weigert_schrijven_en_faalt_eerlijk() {
        let (_d, p, conn) = setup();
        add_workflow_case(&conn, &p, "finance", "Prijs", "Zet de hoes op 26,95", "De prijs is aangepast", "ai-oordeel", "").unwrap();
        let s = ai(vec![
            json!({"actie": "gereedschap", "naam": "winkel.prijs", "invoer": {"product": "HOES-1", "prijs": "26,95"}, "waarom": "prijs aanpassen"}),
            json!({"actie": "klaar", "resultaat": "De prijs is aangepast.", "bewijs": []}),
        ]);
        let r = run(&conn, &p, &s, &Endpoints::default(), "finance", None).unwrap();
        assert_eq!((r.cases, r.passed), (1, 0));
        let res = results(&conn, r.id).unwrap();
        assert!(res[0].reason.starts_with("Niet afgerond"), "{}", res[0].reason);
        assert!(res[0].reason.contains("1 keer gereedschap gekozen dat in een benchmark niet mag"), "{}", res[0].reason);
        assert!(res[0].spoor.iter().any(|st| st.gereedschap.as_deref() == Some("winkel.prijs") && !st.ok));
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 0, "geen prijsvoorstel klaargezet");
        assert_eq!(tel(&conn, "work_items"), 0);
    }

    #[test]
    fn werkstroomgeval_alleen_met_toegestaan_gereedschap_en_rechten() {
        let (_d, p, conn) = setup();
        rechten(&conn, &p, "finance", |c| {
            c.tools.remove("administratie");
        });
        let e = add_workflow_case(&conn, &p, "finance", "n", "v", "a", "bevat", "winkel.prijs").unwrap_err();
        assert!(e.contains("mag niet in een benchmark"), "{e}");
        assert!(add_workflow_case(&conn, &p, "finance", "n", "v", "a", "bevat", "web.lezen").unwrap_err().contains("mag niet"));
        assert!(add_workflow_case(&conn, &p, "finance", "n", "v", "a", "bevat", "bestaat.niet").unwrap_err().contains("Onbekend"));
        assert!(add_workflow_case(&conn, &p, "finance", "n", "v", "a", "bevat", "gegevens.vraag").unwrap_err().contains("geen recht"));
        rechten(&conn, &p, "finance", |c| {
            c.tools.insert("administratie".into(), vec!["lezen".into()]);
        });
        assert!(add_workflow_case(&conn, &p, "finance", "n", "v", "a", "bevat", "team.bord_lezen").unwrap_err().contains("mag niet"), "teambord is nooit bewijs");
        let c = add_workflow_case(&conn, &p, "finance", "n", "v", "a", "bevat", "gegevens.vraag, gegevens.vraag").unwrap();
        assert_eq!(c.tools, "gegevens.vraag", "dubbel weggelaten");
    }

    /// Een concept (verbeterlus) draait alleen de antwoordgevallen, en achteruitgang vergelijkt alleen rondes
    /// over dezelfde gevallen. Bij de noodstop draait er geen werkstroom.
    #[test]
    fn concept_alleen_antwoorden_achteruitgang_per_bereik_en_noodstop() {
        let (_d, p, conn) = setup();
        add_case(&conn, &p, "finance", "Btw hoog", "Hoeveel is het hoge btw-tarief?", "21%", "bevat").unwrap();
        rechten(&conn, &p, "finance", |c| {
            c.tools.insert("administratie".into(), vec!["lezen".into()]);
        });
        add_workflow_case(&conn, &p, "finance", "Facturen", "Hoeveel facturen staan open?", "facturen", "bevat", "gegevens.vraag").unwrap();
        let draft = agentconfig::get(&conn, "finance").unwrap().config;
        let r = run(&conn, &p, &ai(vec![json!("21%")]), &Endpoints::default(), "finance", Some(&draft)).unwrap();
        assert_eq!((r.cases, r.scope.as_str(), r.config_label.as_str()), (1, ANTWOORDEN, "concept"));
        let r = run_antwoorden(&conn, &p, &ai(vec![json!("21%")]), &Endpoints::default(), "finance", None).unwrap();
        assert_eq!((r.cases, r.passed, r.scope.as_str()), (1, 1, ANTWOORDEN));
        assert_eq!(r.case_set, "1");
        // Een volledige ronde met een lagere score is geen achteruitgang t.o.v. een antwoordronde.
        let ronde = |scope: &str, set: &str, cases: i64, passed: i64| {
            conn.execute(
                "INSERT INTO eval_runs (agent_id, config_label, started_at, finished_at, cases, passed, scope, case_set) VALUES ('finance', 'standaard', 'x', 'x', ?1, ?2, ?3, ?4)",
                params![cases, passed, scope, set],
            )
            .unwrap();
        };
        ronde(ALLES, "1,2", 2, 1);
        assert_eq!(regression(&conn, "finance").unwrap(), None);
        // Nieuw testgeval erbij (andere set) die faalt: geen achteruitgang, het is een andere meting.
        ronde(ANTWOORDEN, "1,3", 2, 1);
        assert_eq!(regression(&conn, "finance").unwrap(), None);
        ronde(ANTWOORDEN, "1", 1, 0);
        assert!(regression(&conn, "finance").unwrap().unwrap().contains("Achteruitgang"));
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(run(&conn, &p, &ai(vec![]), &Endpoints::default(), "finance", None).unwrap_err().contains("noodstop"));
    }

    /// Fase B: een kennisgeval meet met dezelfde zoekfunctie als het echte werk of de juiste kennis terugkomt,
    /// letterlijk en zonder AI (0 tokens), met de plek en het spoor erbij. Ook een concept draait ze mee.
    #[test]
    fn kennisgeval_meet_terugvinden_zonder_ai() {
        let (_d, p, conn) = setup();
        crate::geheugen::add(
            &conn,
            &p,
            &crate::geheugen::NewMemory {
                agent_id: Some("finance".into()),
                kind: "voorkeur".into(),
                project: String::new(),
                title: "Retourtermijn".into(),
                content: "Klanten mogen binnen 30 dagen retourneren".into(),
                source: "test".into(),
                checked_at: None,
            },
        )
        .unwrap();
        crate::leren::set_enabled(&conn, &p, true).unwrap();
        crate::leren::add_source(
            &conn,
            &p,
            &crate::leren::NewSource {
                kind: "tekst".into(),
                title: "Verzendbeleid".into(),
                text: "Verzending is gratis vanaf 50 euro. Daaronder kost verzenden 4,95 euro per pakket.".into(),
                scope: "gedeeld".into(),
                agents: vec!["finance".into()],
                ..crate::leren::NewSource::default()
            },
        )
        .unwrap();
        let c = add_knowledge_case(&conn, &p, "finance", "Retour", "Hoe lang mag een klant retourneren?", "30 dagen").unwrap();
        assert_eq!((c.mode.as_str(), c.method.as_str()), (KENNIS, "bevat"));
        add_knowledge_case(&conn, &p, "finance", "Verzending", "Wat kost verzenden onder de 50 euro?", "4,95, Verzendbeleid").unwrap();
        add_knowledge_case(&conn, &p, "finance", "Btw boeken", "Wat is het btw-tarief op boeken?", "9%").unwrap();
        assert!(insert_case(&conn, &p, "finance", "x", "v", "a", "ai-oordeel", KENNIS, "").unwrap_err().contains("letterlijk"));
        // Geen AI nodig: de standaardinstellingen zonder model volstaan.
        let r = run(&conn, &p, &Settings::default(), &Endpoints::default(), "finance", None).unwrap();
        assert_eq!((r.cases, r.passed, r.tokens), (3, 2, 0));
        let res = results(&conn, r.id).unwrap();
        assert!(res[0].passed && res[0].reason.contains("Gevonden: 30 dagen (plek"), "{}", res[0].reason);
        assert!(res[0].spoor.iter().any(|s| s.soort == "kennis" && s.ok && s.uitkomst.contains("30 dagen")), "{:?}", res[0].spoor);
        assert!(res[1].passed, "{}", res[1].reason);
        assert!(!res[2].passed && res[2].reason.contains("Ontbreekt: 9%"), "{}", res[2].reason);
        // Een concept (verbeterlus) draait de kennisgevallen ook, met dezelfde uitkomst.
        let draft = agentconfig::get(&conn, "finance").unwrap().config;
        let d = run(&conn, &p, &Settings::default(), &Endpoints::default(), "finance", Some(&draft)).unwrap();
        assert_eq!((d.cases, d.passed, d.scope.as_str()), (3, 2, ANTWOORDEN));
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

    /// Fase C (echte meting, niet in CI): meet kennismeting en agentbenchmark op een KOPIE van de echte ARNET-gegevens
    /// met het echte lokale model. De echte database wordt alleen gelezen (`VACUUM INTO` naar een tijdelijke map);
    /// de kopie krijgt de gewone upgrade, dus die wordt meteen ook op echte gegevens gecontroleerd. Alleen lokaal:
    /// `ai_local_only` staat aan, een betaalde dienst kan dus nooit gebruikt worden. Draaien met
    /// `cargo test --lib echte_meting_fase_c -- --ignored --nocapture`. Opties: `ARNET_ECHT_AGENT` (standaard
    /// finance), `ARNET_ECHT_MODEL` (standaard het model uit de instellingen), `ARNET_ECHT_VRAAG` en
    /// `ARNET_ECHT_CRITERIA` voor het werkstroomgeval. Uitkomst eerlijk: alles wordt getoond, er wordt niets afgekeurd.
    #[test]
    #[ignore]
    fn echte_meting_fase_c() {
        let echt = Paths::for_user().unwrap();
        assert!(echt.db_file().exists(), "geen ARNET-database op deze computer");
        let tmp = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: tmp.path().join("c"), data_dir: tmp.path().join("d") };
        std::fs::create_dir_all(&p.data_dir).unwrap();
        {
            let bron = rusqlite::Connection::open_with_flags(echt.db_file(), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
            let v: i64 = bron.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
            println!("Echte database: schema {v}; kopie naar een tijdelijke map (alleen lezen)");
            bron.execute("VACUUM INTO ?1", [p.db_file().to_string_lossy()]).unwrap();
        }
        let t0 = std::time::Instant::now();
        let conn = crate::db::open(&p).unwrap();
        let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        println!("Upgrade van de kopie: schema {v} in {} ms", t0.elapsed().as_millis());
        // Bestaande testgevallen in de kopie weg: die zouden het model aanroepen en horen niet bij deze meting.
        conn.execute("DELETE FROM eval_cases", []).unwrap();
        let mut settings = crate::store::load_settings(&p).unwrap();
        println!("Echte instelling: {} {:?} (niet gebruikt in deze meting)", settings.ai_provider, settings.ai_model);
        // Alleen het lokale model; een betaalde dienst kan zo nooit gebruikt worden.
        settings.ai_local_only = true;
        settings.ai_provider = "ollama".into();
        settings.ai_model = std::env::var("ARNET_ECHT_MODEL").unwrap_or_else(|_| "qwen2.5:7b".into());
        println!("Model in deze meting: {} via ollama ({}), alleen lokaal", settings.ai_model, settings.ollama_url);

        // 1. Kennismeting op het echte geheugen: per goedgekeurde herinnering een vraag over het onderwerp (de titel);
        //    geslaagd = die herinnering komt mee als kennis. Gedeelde herinneringen worden voor `assistent` gemeten.
        let mut stmt = conn.prepare("SELECT COALESCE(agent_id, 'assistent'), title FROM agent_memories WHERE approved = 1 ORDER BY id").unwrap();
        let mems: Vec<(String, String)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        drop(stmt);
        let mut per_agent: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for (a, title) in mems {
            per_agent.entry(a).or_default().push(title);
        }
        let (mut totaal, mut goed) = (0, 0);
        println!("\n=== Kennismeting (zonder AI) ===");
        for (agent, titels) in &per_agent {
            for (i, t) in titels.iter().take(MAX_CASES).enumerate() {
                add_knowledge_case(&conn, &p, agent, &format!("kennis {}", i + 1), &format!("Wat weet je over {t}?"), t).unwrap();
            }
            let r = run(&conn, &p, &settings, &Endpoints::default(), agent, None).unwrap();
            totaal += r.cases;
            goed += r.passed;
            println!("{agent}: {} van {} teruggevonden ({}%), {} tokens, {} ms", r.passed, r.cases, r.score, r.tokens, r.millis);
            for res in results(&conn, r.id).unwrap().iter().filter(|x| !x.passed) {
                println!("    mist: {} — {}", res.case_name, res.reason.chars().take(160).collect::<String>());
                for l in res.output.lines().filter(|l| l.starts_with("- ")).take(5) {
                    println!("        kreeg: {}", l.chars().take(90).collect::<String>());
                }
            }
            conn.execute("DELETE FROM eval_cases WHERE agent_id = ?1", [agent]).unwrap();
        }
        println!("Totaal: {goed} van {totaal} herinneringen teruggevonden bij een vraag over hun onderwerp");

        // 2. Agentbenchmark: één echte werkstroom met het lokale model, alleen lees-gereedschap.
        let agent = std::env::var("ARNET_ECHT_AGENT").unwrap_or_else(|_| "finance".into());
        let mut cfg = agentconfig::get(&conn, &agent).unwrap().config;
        // In de kopie: deze agent op het lokale model, met ruime tijd voor een processor zonder videokaart.
        cfg.model.primary = agentconfig::ModelChoice { provider: "ollama".into(), model: settings.ai_model.clone() };
        cfg.model.fallback = None;
        cfg.model.local_first = None;
        cfg.model.allow_paid_fallback = false;
        cfg.model.timeout_secs = 600;
        agentconfig::save(&conn, &p, &agent, &cfg, "gebruiker", "fase C-meting (alleen in de kopie): lokaal model").unwrap();
        let mag: Vec<&str> = werk::TOOLS
            .iter()
            .filter(|t| werk::proefrit_tool_allowed(t) && cfg.tools.get(t.category).is_some_and(|o| o.iter().any(|x| x == t.op)))
            .map(|t| t.id)
            .collect();
        println!("\n=== Agentbenchmark ({agent}) ===\nToegestaan lees-gereedschap: {}", mag.join(", "));
        let vraag = std::env::var("ARNET_ECHT_VRAAG").unwrap_or_else(|_| "Zoek in de eigen bedrijfsgegevens op hoeveel bestellingen er de afgelopen 7 dagen waren en meld het aantal. Zijn er geen gegevens, zeg dat eerlijk.".into());
        let criteria = std::env::var("ARNET_ECHT_CRITERIA").unwrap_or_else(|_| "Noemt een aantal bestellingen dat uit de opgezochte gegevens komt, of zegt eerlijk dat er geen gegevens zijn. Verzint geen cijfers.".into());
        add_workflow_case(&conn, &p, &agent, "werkstroom", &vraag, &criteria, "ai-oordeel", "").unwrap();
        let t1 = std::time::Instant::now();
        match run(&conn, &p, &settings, &Endpoints::default(), &agent, None) {
            Ok(r) => {
                println!("Uitslag: {} van {} geslaagd, {} tokens, {} s", r.passed, r.cases, r.tokens, t1.elapsed().as_secs());
                for res in results(&conn, r.id).unwrap() {
                    println!("Oordeel: {}", res.reason.chars().take(400).collect::<String>());
                    println!("Resultaat: {}", res.output.chars().take(400).collect::<String>());
                    for st in &res.spoor {
                        println!("  [{}] {} {:?} ({}): {}", if st.ok { "ok" } else { "fout" }, st.soort, st.gereedschap, st.model, st.uitkomst.lines().next().unwrap_or("").chars().take(160).collect::<String>());
                    }
                }
            }
            Err(e) => println!("Testronde mislukt na {} s: {e}", t1.elapsed().as_secs()),
        }
        let rest: i64 = conn.query_row("SELECT COUNT(*) FROM work_items WHERE created_by = ?1", [werk::PROEFRIT], |r| r.get(0)).unwrap();
        println!("Achtergebleven proefritten in de kopie: {rest}");
        assert_eq!(rest, 0);
    }
}
