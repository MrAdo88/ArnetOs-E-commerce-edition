//! Handmatig advies over gecontroleerde bedrijfsbronnen. De gebruiker bevestigt per taak
//! het model, de bestemming en de brongegevens voordat de twee modelstappen beginnen.

use crate::agentconfig;
use crate::ai::{self, Completion, Endpoints, Request};
use crate::db::err;
use crate::efficient_ollama::OllamaAdapter;
use crate::store::{emergency_active, Paths, Settings};
use crate::tasks;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

const MAX_CONTEXT_CHARS: usize = 6_000;
const MAX_REPLY_BYTES: usize = 6_000;
const LEGACY_MARKER: &str = "\n\nARNET LOCAL AI ADVIES (niet uitgevoerd):\n";
const ADVICE_MARKER: &str = "\n\nARNET AI ADVIES (niet uitgevoerd):\n";

// The two model calls are strictly bounded (no automatic retries). A native
// cold-start or a CPU-only device may need more than the old 60s HTTP timeout.
// The provider still enforces a hard per-request deadline.
fn stage_deadline_seconds(max_tokens: u32) -> u64 {
    if max_tokens <= 384 { 150 } else { 180 }
}
// System prompts for both bounded stages live in reasoning_loop.rs.


#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LocalAdvice {
    pub hypothese: String,
    pub zekerheid: String,
    pub bewijs: Vec<String>,
    pub alternatieven: Vec<String>,
    pub aanbevelingen: Vec<String>,
}

fn is_bounded(v: &str, max: usize) -> bool {
    !v.trim().is_empty() && v.chars().count() <= max && !v.contains('\0')
}

/// Valideert AI-output als onzeker advies, zonder hallucinaties als 'bewijs'
/// te accepteren. Geclaimde bewijsfragmenten moeten letterlijk in het
/// gecontroleerde bronrapport voorkomen.
pub fn parse_advice(text: &str, source: &str) -> Result<LocalAdvice, String> {
    if text.len() > MAX_REPLY_BYTES {
        return Err("Lokaal modelantwoord is te lang".into());
    }
    let advice: LocalAdvice = serde_json::from_str(text)
        .map_err(|_| "Lokaal model moet een exact JSON-advies retourneren")?;
    if !is_bounded(&advice.hypothese, 500)
        || !["laag","middel","hoog"].contains(&advice.zekerheid.as_str())
        || advice.bewijs.is_empty() || advice.bewijs.len() > 2
        || advice.alternatieven.len() > 3 || advice.aanbevelingen.is_empty()
        || advice.aanbevelingen.len() > 3 {
        return Err("Onveilig of onvolledig lokaal AI-advies".into());
    }
    if !advice.bewijs.iter().all(|line| is_bounded(line, 140) && source.contains(line))
        || !advice.alternatieven.iter().all(|line| is_bounded(line, 300))
        || !advice.aanbevelingen.iter().all(|line| is_bounded(line, 300)) {
        return Err("AI heeft onbewezen feiten opgegeven of is buiten de antwoordlimiet".into());
    }
    Ok(advice)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnalysisPreview {
    pub task_id: i64,
    pub provider: String,
    pub model: String,
    pub endpoint: String,
    pub title: String,
    pub evidence: String,
}

fn selected_route(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints)
    -> Result<(String, String, String), String>
{
    if !settings.autonomous_reasoning_local || settings.demo_mode || emergency_active(paths) {
        return Err("Bedrijfsanalyse is uitgeschakeld of gepauzeerd".into());
    }
    let cfg = agentconfig::get(conn, "ceo")?.config;
    if cfg.autonomy < 3 || !cfg.tools.get("ai").is_some_and(|ops| ops.iter().any(|op| op == "uitvoeren")) {
        return Err("CEO-autonomie of recht om AI te gebruiken ontbreekt".into());
    }
    let (provider, model) = agentconfig::resolve(settings, &cfg.model.primary);
    if model.trim().is_empty() {
        return Err("Kies een specifiek model voor de CEO of bij de algemene AI-instellingen".into());
    }
    let endpoint = match provider {
        "arnet_llm" => {
            agentconfig::native_preview_policy(&cfg.tools, &cfg.budget)?;
            "Op dit apparaat".to_owned()
        }
        "ollama" => {
            OllamaAdapter::new(paths, &settings.ollama_url)?;
            crate::ollama_beheer::check_name(model)?;
            settings.ollama_url.clone()
        }
        "openai" => endpoints.openai.clone(),
        "anthropic" => endpoints.anthropic.clone(),
        other => ai::compatible_base(settings, endpoints, other)?,
    };
    Ok((provider.to_owned(), model.to_owned(), endpoint))
}

pub fn preview(conn: &Connection, paths: &Paths, endpoints: &Endpoints, id: i64) -> Result<AnalysisPreview, String> {
    let settings = crate::store::load_settings(paths)?;
    let (provider, model, endpoint) = selected_route(conn, paths, &settings, endpoints)?;
    let (title, source) = source_task(conn, id)?;
    let snapshot = crate::research_tools::collect_for_task(conn, paths, id)?;
    let evidence = format!("{source}\n\n{}", snapshot.render());
    if evidence.chars().count() > MAX_CONTEXT_CHARS {
        return Err("Onderzoeksrapport met bronnen is te groot voor de analyse".into());
    }
    Ok(AnalysisPreview { task_id: id, provider, model, endpoint, title, evidence })
}

// Validate the evidence enum even on providers with prompt-only JSON support.
fn verify_stage_citations(raw: &str, synthesis: bool, allowed: &[String]) -> Result<(), String> {
    if raw.len() > MAX_REPLY_BYTES { return Err("Modelantwoord is te lang".into()); }
    let doc: serde_json::Value = serde_json::from_str(raw).map_err(|_| "Ongeldig JSON-modelantwoord")?;
    let field = if synthesis { "antwoorden" } else { "vragen" };
    let rows = doc[field].as_array().filter(|rows| rows.len() == 1).ok_or("Precies één onderzoeksvraag vereist")?;
    let verified = |value: &serde_json::Value| value.as_str().is_some_and(|s| allowed.iter().any(|a| a == s));
    if !verified(&rows[0]["bewijs"]) { return Err("Ongeldige bronverwijzing van het model".into()); }
    if synthesis && !doc["advies"]["bewijs"].as_array().is_some_and(|refs| refs.len() == 1 && verified(&refs[0])) {
        return Err("Advies bevat een ongecontroleerde bronverwijzing".into());
    }
    Ok(())
}

fn source_task(conn: &Connection, id: i64) -> Result<(String, String), String> {
    let task = tasks::get(conn, id)?;
    if task.demo || task.agent_id != "ceo" || task.status != tasks::KLAAR
        || !task.title.starts_with("[ARNET] Onderzoek ")
        || !task.result.as_deref().is_some_and(|s| s.starts_with("ARNET INTERNE GEDELEGEERDE BEVINDINGEN"))
        || task.result.as_deref().is_some_and(|s| s.contains(ADVICE_MARKER) || s.contains(LEGACY_MARKER)) {
        return Err("Alleen een nieuw, afgerond intern onderzoeksrapport kan worden beoordeeld".into());
    }
    let result = task.result.unwrap_or_default();
    if result.chars().count() > MAX_CONTEXT_CHARS {
        return Err("Onderzoeksrapport is te groot voor een veilige lokale analyse".into());
    }
    Ok((task.title, result))
}

/// Run the reviewed task once and store only verified draft advice.
pub fn analyze_task(
    conn: &Connection, paths: &Paths, endpoints: &Endpoints, id: i64, consent: &AnalysisPreview,
) -> Result<LocalAdvice, String> {
    // Prevent two desktop windows/processes from charging for the same report.
    let lock_path = paths.data_dir.join(format!(".brain-analysis-{id}.lock"));
    let lock = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(lock_path).map_err(|e| e.to_string())?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|_| "Voor deze taak loopt al een analyse")?;
    let verify_consent = || -> Result<(), String> {
        if &preview(conn, paths, endpoints, id)? != consent {
            return Err("Taak, bronnen of modelbestemming gewijzigd. Bekijk en bevestig de analyse opnieuw.".into());
        }
        Ok(())
    };
    verify_consent()?;
    let (title, source) = source_task(conn, id)?;
    // Fase 2E: read-only evidence only through a fixed, permission-checked
    // local tool registry. It may not execute LLM-provided queries or URLs.
    let snapshot = crate::research_tools::collect_for_task(conn, paths, id)?;
    let additional = snapshot.render();
    let grounded = format!("{source}\n\n{additional}");
    let approved_evidence = crate::reasoning_loop::safe_evidence_candidates(&grounded, &snapshot)?;
    let evidence_list = serde_json::to_string(&approved_evidence)
        .map_err(|_| "Bronkeuze kan niet veilig worden verwerkt")?;
    if grounded.chars().count() > MAX_CONTEXT_CHARS {
        return Err("Onderzoeksrapport plus aanvullende gecontroleerde bronnen is te groot".into());
    }
    if grounded != consent.evidence || title != consent.title {
        return Err("De bronnen zijn veranderd; bekijk het onderzoek opnieuw".into());
    }
    let started = Instant::now();
    let mut input_tokens = 0_u64;
    let mut output_tokens = 0_u64;
    let mut usage_complete = true;
    let run = crate::reasoning_loop::run_two_pass_with_verified_questions(&title, &grounded, |system, prompt, tokens, questions| {
        if emergency_active(paths) {
            return Err("Noodstop tijdens bedrijfsanalyse".into());
        }
        // The model may only cite these exact excerpts from independently
        // permission-checked local tools. Schema-constrained output plus
        // the original post-generation literal evidence validation.
        let bounded_prompt = format!(
            "{prompt}\n\nSchrijf elke vraag en elk antwoord in één korte zin op één regel, zonder enters of tabs. Gebruik voor elk bewijs UITSLUITEND één exacte waarde uit deze JSON-lijst (niet wijzigen): {evidence_list}"
        );
        verify_consent()?;
        let settings = crate::store::load_settings(paths)?;
        let mut cfg = agentconfig::get(conn, "ceo")?.config;
        // Pin the confirmed route instead of resolving a changing default provider.
        cfg.model.primary.provider.clone_from(&consent.provider);
        cfg.model.primary.model.clone_from(&consent.model);
        cfg.model.fallback = None;
        cfg.model.local_first = None;
        cfg.model.max_retries = 0;
        let tokens = tokens.min(cfg.model.max_output_tokens.unwrap_or(tokens));
        cfg.model.max_output_tokens = Some(tokens);
        cfg.model.temperature = Some(0.0);
        agentconfig::check_budget(conn, &crate::agents::get(conn, "ceo")?, &cfg.budget)?;
        let mut schema = crate::reasoning_loop::output_schema_for_stage(system, &approved_evidence, questions)?;
        // The validator rejects control characters and whitespace-only fields.
        // Encode the same constraints before sampling on grammar-aware routes.
        for (path, max) in [
            ("/properties/vragen/items/properties/vraag", 240),
            ("/properties/antwoorden/items/properties/antwoord", 180),
            ("/properties/advies/properties/hypothese", 180),
            ("/properties/advies/properties/aanbevelingen/items", 140),
            ("/properties/advies/properties/alternatieven/items", 140),
        ] {
            if let Some(field) = schema.pointer_mut(path) {
                field["pattern"] = serde_json::json!(format!(r"^[^\x00-\x20\x22\x5c\x7f][^\x00-\x1f\x22\x5c\x7f]{{0,{}}}$", max - 1));
            }
        }
        let reply = match consent.provider.as_str() {
            "ollama" => {
                let _beurt = crate::fastpath_lokaal::beurt();
                let adapter = OllamaAdapter::new(paths, &consent.endpoint)?;
                let hw = crate::studio_engine::detect(&paths.data_dir);
                let req = Request {
                    provider: "ollama", model: &consent.model, system, prompt: &bounded_prompt,
                    max_output_tokens: Some(tokens), temperature: Some(0.0),
                    timeout_secs: stage_deadline_seconds(tokens), ..Request::default()
                };
                let reply = adapter.generate_structured(&hw, &req, &schema, false, &AtomicBool::new(false))?.completion;
                agentconfig::record(conn, "ceo", "ollama", &reply, &cfg.budget, "taak")?;
                reply
            }
            provider => {
                let instructions = if matches!(provider, "compatibel" | "arnet_llm") {
                    system.to_owned()
                } else {
                    format!("{system}\nReturn only JSON matching this schema:\n{schema}")
                };
                if provider == "arnet_llm" {
                    agentconfig::native_preview_policy(&cfg.tools, &cfg.budget)?;
                    let grammar = crate::reasoning_grammar::compile(&schema)?;
                    let result = crate::arnet_llm_planner::analyze_with_grammar(
                        paths, &consent.model, &instructions, &bounded_prompt, tokens, &grammar)?;
                    Completion { text: result.text, model: result.model, input_tokens: 0,
                        output_tokens: 0, provider_request_id: None }
                } else {
                    // Custom endpoints are user-configurable: bind dispatch to the reviewed endpoint.
                    let mut pinned = settings;
                    pinned.ai_compat_url.clone_from(&consent.endpoint);
                    agentconfig::run_metered_format(conn, "ceo", &pinned, endpoints, &cfg,
                        &instructions, &bounded_prompt, 0, "taak", true, Some(&schema))?.1
                }
            }
        };
        if emergency_active(paths) { return Err("Noodstop tijdens de analyse".into()); }
        input_tokens = input_tokens.saturating_add(reply.input_tokens);
        output_tokens = output_tokens.saturating_add(reply.output_tokens);
        usage_complete &= reply.input_tokens > 0 && reply.output_tokens > 0;
        verify_stage_citations(&reply.text, questions.is_some(), &approved_evidence)?;
        Ok(reply.text)
    })?;
    let quality = crate::reasoning_quality::assess(&run, &grounded, &snapshot)?;
    let metrics = crate::reasoning_quality::ModelMetrics {
        elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        input_tokens: usage_complete.then_some(input_tokens),
        output_tokens: usage_complete.then_some(output_tokens),
    };
    // Serialize the final source/permission checks and update with other DB writers.
    let transaction = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)
        .map_err(err)?;
    // Reauthorize against the LATEST stored user settings and agent permissions;
    // The user can revoke access while either model call is running.
    verify_consent()?;
    // A stock sync, cost, permission or failure record can change while the
    // two model calls are running; stale tool evidence must never be persisted.
    if crate::research_tools::collect_for_task(conn, paths, id)? != snapshot {
        return Err("Onderzoeksbronnen of rechten zijn gewijzigd; advies opnieuw uitvoeren".into());
    }
    if emergency_active(paths) { return Err("Noodstop: geen advies opgeslagen".into()); }
    let advice = run.advies.clone();
    let mut report = serde_json::to_value(crate::reasoning_quality::AuditedAdvice { analysis: run, quality, metrics })
        .map_err(|e| e.to_string())?;
    report["provider"] = serde_json::json!(consent.provider);
    report["model"] = serde_json::json!(consent.model);
    let text = serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?;
    // Optimistic compare-and-swap: never silently overwrite a user-edited
    // report or a concurrent reasoning result.
    let updated = conn.execute(
        "UPDATE tasks SET result=?1,updated_at=?2 WHERE id=?3
         AND result=?4 AND status=?5 AND title=?6 AND demo=0 AND agent_id='ceo'",
        rusqlite::params![format!("{source}\n\n{additional}{ADVICE_MARKER}{text}"),
            crate::store::now(),id,source,tasks::KLAAR,title],
    ).map_err(err)?;
    if updated == 0 { return Err("Onderzoek is intussen gewijzigd; advies niet opgeslagen".into()); }
    transaction.commit().map_err(err)?;
    Ok(advice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasoning_timeouts_are_bounded_and_allow_slow_native_startup() {
        assert_eq!(stage_deadline_seconds(384), 150);
        assert_eq!(stage_deadline_seconds(1024), 180);
        assert!(stage_deadline_seconds(u32::MAX) <= 180);
    }
    use crate::db::open_in_memory;

    fn setup()->(tempfile::TempDir,Paths,Connection) {
        let d=tempfile::tempdir().unwrap();
        let p=Paths{config_dir:d.path().join("c"),data_dir:d.path().join("d")};
        (d,p,open_in_memory().unwrap())
    }
    fn source()->&'static str {
        "ARNET INTERNE GEDELEGEERDE BEVINDINGEN\n[shopify/DONE] voorraad 2 stuks\n[finance/DONE] inkoop 1500 cent"
    }
    #[test]
    fn valid_json_requires_literal_evidence_from_source() {
        let raw=r#"{"hypothese":"Voorraad kan uitgeput raken","zekerheid":"laag","bewijs":["voorraad 2 stuks"],"alternatieven":["Niets doen"],"aanbevelingen":["Controleer de leverancier"]}"#;
        assert_eq!(parse_advice(raw,source()).unwrap().bewijs[0],"voorraad 2 stuks");
        assert!(parse_advice(&raw.replace("voorraad 2 stuks","50 verkopen"),source()).is_err());
    }
    #[test]
    fn rejects_markdown_or_unverified_extra_fields_or_huge_reply() {
        let raw=r#"{"hypothese":"Misschien","zekerheid":"hoog","bewijs":["voorraad 2 stuks"],"alternatieven":[],"aanbevelingen":["Analyseer"]}"#;
        assert!(parse_advice(&format!("***{raw}***"),source()).is_err());
        assert!(parse_advice(&raw.replace("}",",\"tool\":\"email\"}"),source()).is_err());
        assert!(parse_advice(&"x".repeat(6001),source()).is_err());
    }
    #[test]
    fn disabled_analysis_blocks_all_routes_and_enabled_analysis_uses_saved_ceo_model() {
        let (_d,p,conn)=setup();
        let mut settings=Settings { demo_mode:false,..Settings::default() };
        let endpoints = Endpoints::default();
        assert!(selected_route(&conn,&p,&settings,&endpoints).is_err());
        settings.autonomous_reasoning_local=true;
        let mut cfg=agentconfig::get(&conn,"ceo").unwrap().config;
        cfg.autonomy=3;
        cfg.model.primary.provider="standaard".into();
        cfg.model.primary.model=String::new();
        agentconfig::save(&conn,&p,"ceo",&cfg,agentconfig::USER,"test").unwrap();
        settings.ai_provider="openai".into();
        settings.ai_model="example-model".into();
        let (provider, model, _) = selected_route(&conn,&p,&settings,&endpoints).unwrap();
        assert_eq!((provider.as_str(),model.as_str()),("openai","example-model"));
    }
    #[test]
    fn rejects_unfinished_demo_or_already_reviewed_task() {
        let (_d,_p,conn)=setup();
        let t=tasks::create(&conn,"ceo","[ARNET] Onderzoek voorraad: p1","",false).unwrap();
        assert!(source_task(&conn,t.id).is_err());
        tasks::set_status(&conn,t.id,tasks::KLAAR,Some(source())).unwrap();
        assert!(source_task(&conn,t.id).is_ok());
        tasks::set_status(&conn,t.id,tasks::KLAAR,Some(&format!("{}{}done",source(),ADVICE_MARKER))).unwrap();
        assert!(source_task(&conn,t.id).is_err());
    }
}
