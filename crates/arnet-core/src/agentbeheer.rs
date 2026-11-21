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
//! - Foute toewijzingen omzetten (B208 fase 2, `repair_assignments`): een agent die een AI heeft die niet
//!   gekoppeld is, gaat naar de AI uit Instellingen of naar gratis Ollama. Nooit naar een andere betaalde
//!   dienst, en een agent met een geldbudget (prijs per model) gaat nooit vanzelf naar een betaald model.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde::Serialize;

use crate::agentconfig::{self, AgentConfig, ModelChoice};
use crate::agents::{self, Agent};
use crate::modelregister::{self, Replacement};
use crate::store::{Paths, Settings};

pub const AANBEVOLEN: &str = "aanbevolen";
pub const BEPERKT: &str = "beperkt";
pub const AANGEPAST: &str = "aangepast";
/// B234 (Harness 2.0, profiel "Developer"): code en systeem, met extra controles.
pub const ONTWIKKELAAR: &str = "ontwikkelaar";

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
    /// Nam een andere AI de laatste taak over? (B226) `None` = de agent werkt met zijn eigen keuze.
    pub takeover: Option<modelregister::Takeover>,
    /// B230: welk model de laatste taak deed en waarom (bewaard, ook na een herstart).
    pub last_choice: Option<modelregister::ModelChoiceNote>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Presets {
    pub current: String,
    pub recommended: BTreeMap<String, Vec<String>>,
    pub limited: BTreeMap<String, Vec<String>>,
    /// B234: aanbevolen plus code-rechten (bestanden lezen/schrijven/uitvoeren, internet lezen).
    pub developer: BTreeMap<String, Vec<String>>,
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

/// Ontwikkelaar (B234): de aanbevolen rechten plus werken aan code: bestanden lezen, schrijven en
/// uitvoeren en internet lezen. Extra controles blijven altijd: alles met "uitvoeren" (tests draaien,
/// toepassen, pushen, pull request) vraagt elke keer jouw goedkeuring (`werk::without_approval`), code
/// van buiten draait afgeschermd zonder sleutels, en het geldrecht verandert niet.
pub fn developer(agent: &Agent, current: &BTreeMap<String, Vec<String>>) -> BTreeMap<String, Vec<String>> {
    let mut tools = recommended(agent, current);
    for (tool, ops) in [("bestanden", &["lezen", "schrijven", "uitvoeren"][..]), ("web", &["lezen"][..])] {
        tools.entry(tool.to_string()).or_default().extend(ops.iter().map(|o| o.to_string()));
    }
    sorted(tools)
}

pub fn preset_of(agent: &Agent, tools: &BTreeMap<String, Vec<String>>) -> String {
    let now = sorted(tools.clone());
    if now == recommended(agent, tools) {
        AANBEVOLEN.into()
    } else if now == limited(agent, tools) {
        BEPERKT.into()
    } else if now == developer(agent, tools) {
        ONTWIKKELAAR.into()
    } else {
        AANGEPAST.into()
    }
}

pub fn presets(conn: &Connection, agent_id: &str) -> Result<Presets, String> {
    let agent = agents::get(conn, agent_id)?;
    let cfg = agentconfig::get(conn, agent_id)?.config;
    Ok(Presets { current: preset_of(&agent, &cfg.tools), recommended: recommended(&agent, &cfg.tools), limited: limited(&agent, &cfg.tools), developer: developer(&agent, &cfg.tools) })
}

/// Het hele team in één overzicht (actief en gepauzeerd).
pub fn overview(conn: &Connection) -> Result<Vec<AgentLine>, String> {
    agents::list(conn)?
        .into_iter()
        .map(|a| {
            let cfg = agentconfig::get(conn, &a.id)?.config;
            let uses_default = cfg.model.primary.provider == "standaard";
            Ok(AgentLine {
                takeover: modelregister::last_takeover(conn, &a.id)?,
                last_choice: modelregister::last_choice(conn, &a.id)?,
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
        ONTWIKKELAAR => developer(&agent, &stored.config.tools),
        _ => return Err("Kies Aanbevolen, Beperkt of Ontwikkelaar (Aangepast stel je zelf in)".into()),
    };
    if sorted(stored.config.tools.clone()) == tools {
        return Ok(false);
    }
    let cfg = AgentConfig { tools, ..stored.config };
    let label = match preset {
        AANBEVOLEN => "aanbevolen rechten",
        ONTWIKKELAAR => "ontwikkelaarsrechten",
        _ => "beperkte rechten",
    };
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
/// Is de AI uit Instellingen zelf niet bruikbaar (niet gekoppeld), dan wordt niemand erop gezet.
pub fn use_default_model_for_all(conn: &Connection, paths: &Paths, settings: &Settings, replace_overrides: bool, by: &str) -> Result<BulkResult, String> {
    if replace_overrides {
        if let Some(problem) = modelregister::durable_problem(conn, settings, &settings.ai_provider, &settings.ai_model) {
            return Err(format!("De AI uit Instellingen kan nu niet voor iedereen gelden: {problem}. Koppel die AI of kies een andere bij Instellingen → AI."));
        }
    }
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

/// Een agent met een AI die niet (meer) kan werken, en waar hij naartoe kan.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Reassignment {
    pub agent_id: String,
    pub name: String,
    pub from_provider: String,
    pub from_model: String,
    /// Wat er mis is met de huidige keuze.
    pub reason: String,
    /// De nieuwe keuze; `None` = wordt niet omgezet (zie `skipped`).
    pub to: Option<ModelChoice>,
    pub to_label: String,
    /// Kost de nieuwe keuze geld?
    pub paid: bool,
    /// Waarom er niet wordt omgezet, en wat de gebruiker dan kan doen.
    pub skipped: String,
}

/// Welke agents hebben een AI die blijvend niet kan werken (niet gekoppeld, uitgezet, onbekend model),
/// en wat is de beste vervanger? Verandert niets: dit is het voorstel dat de gebruiker eerst ziet.
///
/// Geldregel: de vervanger is de AI die de gebruiker zelf bij Instellingen koos, of gratis Ollama.
/// Nooit een andere betaalde dienst. Heeft de agent een geldbudget of een prijs per model, dan alleen
/// gratis: de ingevulde prijs hoort bij het oude model.
pub fn invalid_assignments(conn: &Connection, settings: &Settings) -> Result<Vec<Reassignment>, String> {
    let mut out = Vec::new();
    // Pas zoeken als er echt een foute toewijzing is (kijken of Ollama draait is een verzoek).
    let mut found: Option<(Option<Replacement>, Option<Replacement>)> = None;
    for a in agents::list(conn)? {
        let cfg = agentconfig::get(conn, &a.id)?.config;
        let primary = &cfg.model.primary;
        let (provider, model) = agentconfig::resolve(settings, primary);
        let Some(reason) = modelregister::durable_problem(conn, settings, provider, model) else { continue };
        let mut line = Reassignment {
            agent_id: a.id,
            name: a.name,
            from_provider: provider.to_string(),
            from_model: model.to_string(),
            reason,
            to: None,
            to_label: String::new(),
            paid: false,
            skipped: String::new(),
        };
        if primary.provider == "standaard" {
            line.skipped = "Deze agent volgt de AI uit Instellingen. Koppel die AI of kies een andere bij Instellingen → AI.".into();
            out.push(line);
            continue;
        }
        let (any, free) = found.get_or_insert_with(|| {
            let any = modelregister::replacement(conn, settings, |c| !c.paid || c.is_default);
            let free = if any.as_ref().is_some_and(|r| r.paid) { modelregister::replacement(conn, settings, |c| !c.paid) } else { any.clone() };
            (any, free)
        });
        let b = &cfg.budget;
        let priced = [b.cents_per_request, b.cents_per_day, b.cents_per_month, b.price_input_cents_per_mtok, b.price_output_cents_per_mtok].iter().any(Option::is_some);
        match if priced { free.as_ref() } else { any.as_ref() } {
            Some(r) => {
                line.to = Some(r.choice.clone());
                line.to_label = if r.is_default { format!("{} (de AI uit Instellingen)", r.label) } else { r.label.clone() };
                line.paid = r.paid;
            }
            None if priced && any.is_some() => line.skipped = "Deze agent heeft een geldbudget of een prijs per model. Kies zelf een model bij Agents → Instellingen → Intelligentie en controleer de prijs.".into(),
            None => line.skipped = "Er is geen andere AI gekoppeld. Koppel er een bij Instellingen → AI (Ollama op je eigen computer is gratis).".into(),
        }
        out.push(line);
    }
    Ok(out)
}

/// Foute toewijzingen omzetten naar het voorstel van `invalid_assignments`. Elke wijziging is een
/// nieuwe versie (terug te zetten) en staat in het actielogboek. Geeft terug wat er is gedaan en
/// wat is overgeslagen.
pub fn repair_assignments(conn: &Connection, paths: &Paths, settings: &Settings, by: &str) -> Result<Vec<Reassignment>, String> {
    if by != agentconfig::USER {
        return Err("Alleen de gebruiker kan de AI van agents laten omzetten".into());
    }
    let lines = invalid_assignments(conn, settings)?;
    for line in &lines {
        let Some(to) = &line.to else { continue };
        let mut cfg = agentconfig::get(conn, &line.agent_id)?.config;
        cfg.model.primary = to.clone();
        agentconfig::save(conn, paths, &line.agent_id, &cfg, by, &format!("omgezet naar {}: {}", line.to_label, line.reason))?;
    }
    Ok(lines)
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
        let r = use_default_model_for_all(&conn, &p, &Settings::default(), false, "gebruiker").unwrap();
        assert_eq!(r.kept.len(), 1, "{r:?}");
        assert!(r.changed.is_empty());
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "gemini");
        // Met vinkje: iedereen op het model uit Instellingen, als nieuwe versie (terug te zetten).
        let r = use_default_model_for_all(&conn, &p, &Settings::default(), true, "gebruiker").unwrap();
        assert_eq!(r.changed.len(), 1);
        assert!(overview(&conn).unwrap().iter().all(|l| l.uses_default_model));
        assert!(agentconfig::versions(&conn, "marketing").unwrap().iter().any(|v| v.note.contains("één model")));
        // Daarna kan één agent weer een eigen model krijgen.
        set_model(&conn, &p, "finance", "openai", "gpt-6-luna", "gebruiker").unwrap();
        assert_eq!(agentconfig::get(&conn, "finance").unwrap().config.model.primary.model, "gpt-6-luna");
    }

    #[test]
    fn t09_foute_toewijzingen_worden_omgezet_binnen_de_geldregels() {
        use crate::modelregister::tests::Keys;
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        // Marketing en Finance hebben een AI die niet gekoppeld is; Finance heeft ook een geldbudget.
        set_model(&conn, &p, "marketing", "gemini", "gemini-2.5-flash", "gebruiker").unwrap();
        set_model(&conn, &p, "finance", "openai", "gpt-6-luna", "gebruiker").unwrap();
        let mut cfg = agentconfig::get(&conn, "finance").unwrap().config;
        cfg.budget.cents_per_day = Some(100);
        agentconfig::save(&conn, &p, "finance", &cfg, "gebruiker", "").unwrap();
        // Niets gekoppeld en Ollama uit: het voorstel zegt eerlijk dat er niets is, en er verandert niets.
        let none = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let lines = repair_assignments(&conn, &p, &none, "gebruiker").unwrap();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines.iter().all(|l| l.to.is_none() && l.skipped.contains("geen andere AI")), "{lines:?}");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "gemini");
        // Bij Instellingen staat een gekoppelde betaalde AI: Marketing gaat daarheen, Finance (geldbudget) niet.
        let s = Settings { ai_provider: "compatibel".into(), ai_model: "gpt-4o-mini".into(), ai_compat_url: "http://127.0.0.1:9/v1".into(), ..none };
        let preview = invalid_assignments(&conn, &s).unwrap();
        let m = preview.iter().find(|l| l.agent_id == "marketing").unwrap();
        assert!(m.paid && m.to.as_ref().unwrap().provider == "standaard" && m.reason.contains("niet gekoppeld"), "{m:?}");
        let f = preview.iter().find(|l| l.agent_id == "finance").unwrap();
        assert!(f.to.is_none() && f.skipped.contains("geldbudget"), "{f:?}");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "gemini", "het voorstel verandert niets");
        repair_assignments(&conn, &p, &s, "gebruiker").unwrap();
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "standaard");
        assert_eq!(agentconfig::get(&conn, "finance").unwrap().config.model.primary.provider, "openai");
        assert!(agentconfig::versions(&conn, "marketing").unwrap().iter().any(|v| v.note.contains("omgezet naar")));
        // Een agent kan zichzelf niets toewijzen, en wie al goed staat wordt niet nog eens genoemd.
        assert!(repair_assignments(&conn, &p, &s, "marketing").is_err());
        assert_eq!(invalid_assignments(&conn, &s).unwrap().len(), 1);
    }

    #[test]
    fn t10_een_model_voor_iedereen_alleen_als_dat_model_gekoppeld_is() {
        use crate::modelregister::tests::Keys;
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        set_model(&conn, &p, "marketing", "ollama", "llama3.2", "gebruiker").unwrap();
        // De AI uit Instellingen is Gemini zonder sleutel: niemand wordt daarop gezet.
        let s = Settings { ai_provider: "gemini".into(), ai_model: "gemini-2.5-flash".into(), ..Settings::default() };
        let e = use_default_model_for_all(&conn, &p, &s, true, "gebruiker").unwrap_err();
        assert!(e.contains("niet gekoppeld"), "{e}");
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.model.primary.provider, "ollama");
        // Agents die Instellingen al volgen, staan in het voorstel met de raad om Instellingen aan te passen.
        let lines = invalid_assignments(&conn, &s).unwrap();
        assert!(!lines.is_empty() && lines.iter().all(|l| l.to.is_none() && l.skipped.contains("Instellingen")), "{lines:?}");
        // Met de sleutel erbij mag het wel.
        let _keys = Keys::set(&["gemini_api_key"]);
        assert_eq!(use_default_model_for_all(&conn, &p, &s, true, "gebruiker").unwrap().changed.len(), 1);
        assert!(invalid_assignments(&conn, &s).unwrap().is_empty());
    }

    #[test]
    fn b234_ontwikkelaar_geeft_coderechten_maar_uitvoeren_blijft_met_goedkeuring() {
        let (_d, p, conn) = setup();
        let before = agentconfig::get(&conn, "marketing").unwrap().config.tools;
        assert!(apply_preset(&conn, &p, "marketing", ONTWIKKELAAR, "gebruiker").unwrap());
        let pre = presets(&conn, "marketing").unwrap();
        assert_eq!(pre.current, ONTWIKKELAAR);
        for op in ["lezen", "schrijven", "uitvoeren"] {
            assert!(agentconfig::permits(&conn, "marketing", "bestanden", op).unwrap(), "bestanden {op}");
        }
        assert!(agentconfig::permits(&conn, "marketing", "web", "lezen").unwrap());
        // Het geldrecht blijft precies zoals het was
        assert_eq!(agentconfig::get(&conn, "marketing").unwrap().config.tools.get("geld"), before.get("geld"));
        // Extra controle: uitvoeren (tests draaien, toepassen, pushen) vraagt altijd goedkeuring, ook op het hoogste niveau
        assert!(!crate::werk::without_approval(5, "uitvoeren"));
        // Terug naar aanbevolen kan altijd
        assert!(apply_preset(&conn, &p, "marketing", AANBEVOLEN, "gebruiker").unwrap());
        assert_eq!(presets(&conn, "marketing").unwrap().current, AANBEVOLEN);
        assert!(apply_preset(&conn, &p, "marketing", "alles", "gebruiker").unwrap_err().contains("Ontwikkelaar"));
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
