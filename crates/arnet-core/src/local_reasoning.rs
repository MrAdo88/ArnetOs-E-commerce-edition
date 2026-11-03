//! Fase 2C/2D (opt-in): begrensde evidence-gegronde lokale AI-redenering.
//!
//! Deze interface is expliciet en nog NIET in de automatische runtime-tick
//! aangesloten. Gebruikers moeten in Settings autonomous_reasoning_local
//! inschakelen en het CEO-agentmodel op een expliciet OLLAMA-model vastzetten.
//! Alleen een voltooide, interne en gecontroleerde onderzoeksrapportage mag
//! worden beoordeeld. Maximaal twee modelaanroepen na expliciete gebruikersactie. Geen provider-fallback, geen API-sleutels, geen extern
//! web, geen agent-tools, geen uitgaven en geen bedrijfsmutaties.

use crate::agentconfig;
use crate::ai::Request;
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
const ADVICE_MARKER: &str = "\n\nARNET LOCAL AI ADVIES (niet uitgevoerd):\n";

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

/// Fail-closed policy: NO AI if no explicit user opt-in, if the CEO model
/// resolves indirectly to a paid provider or if fallback is configured.
/// This checks permissions before loading hardware or sending local HTTP.
pub fn authorized_model(
    conn: &Connection, settings: &Settings, paths: &Paths
) -> Result<String, String> {
    if !settings.autonomous_reasoning_local || settings.demo_mode || emergency_active(paths) {
        return Err("Autonoom lokaal AI-advies is uitgeschakeld of gepauzeerd".into());
    }
    let cfg = agentconfig::get(conn, "ceo")?.config;
    if cfg.autonomy < 3
        || !cfg.tools.get("ai").is_some_and(|ops| ops.iter().any(|op| op == "uitvoeren")) {
        return Err("CEO-autonomie of recht om AI te gebruiken ontbreekt".into());
    }
    if cfg.model.primary.provider != "ollama"
        || cfg.model.primary.model.trim().is_empty()
        || cfg.model.fallback.is_some()
        || cfg.model.max_retries != 0 {
        return Err("Kies voor autonome analyse expliciet één Ollama-model zonder fallback of herhalingen".into());
    }
    // Refuse SSRF / localhost lookalikes. The adapter also pins DNS to
    // 127.0.0.1, disables proxies and redirects, and checks memory budget.
    OllamaAdapter::new(paths, &settings.ollama_url)?;
    crate::ollama_beheer::check_name(&cfg.model.primary.model)?;
    Ok(cfg.model.primary.model)
}

fn source_task(conn: &Connection, id: i64) -> Result<(String, String), String> {
    let task = tasks::get(conn, id)?;
    if task.demo || task.agent_id != "ceo" || task.status != tasks::KLAAR
        || !task.title.starts_with("[ARNET] Onderzoek ")
        || !task.result.as_deref().is_some_and(|s| s.starts_with("ARNET INTERNE GEDELEGEERDE BEVINDINGEN"))
        || task.result.as_deref().is_some_and(|s| s.contains(ADVICE_MARKER)) {
        return Err("Alleen een nieuw, afgerond intern onderzoeksrapport kan lokaal worden beoordeeld".into());
    }
    let result = task.result.unwrap_or_default();
    if result.chars().count() > MAX_CONTEXT_CHARS {
        return Err("Onderzoeksrapport is te groot voor een veilige lokale analyse".into());
    }
    Ok((task.title, result))
}

/// Handmatig expliciete opt-in analyse; nog geen auto-run.
/// Het lokale model mag alleen een concept schrijven. Een succesvolle
/// completion wordt samen met het originele rapport opgeslagen. Bij conflict,
/// uitgeschakelde instelling of noodstop wordt NIETS overschreven.
pub fn analyze_task(
    conn: &Connection, paths: &Paths, settings: &Settings, id: i64
) -> Result<LocalAdvice, String> {
    let model = authorized_model(conn, settings, paths)?;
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
    let adapter = OllamaAdapter::new(paths, &settings.ollama_url)?;
    let hw = crate::studio_engine::detect(&paths.data_dir);
    let cancel = AtomicBool::new(false);
    let started = Instant::now();
    let mut input_tokens = 0_u64;
    let mut output_tokens = 0_u64;
    let mut usage_complete = true;
    // TEMPORARY diagnostic branch only: synthetic fixtures and metadata only.
    // No prompts, source text, model outputs, credentials, names or URLs logged.
    let trace = std::env::var_os("ARNET_BRAIN_STAGE_TRACE").is_some();
    let mut trace_stage = 0_u8;
    let run = crate::reasoning_loop::run_two_pass_with_verified_questions(&title, &grounded, |system, prompt, tokens, questions| {
        if emergency_active(paths) {
            return Err("Noodstop tijdens lokale redeneerlus".into());
        }
        // The model may only cite these exact excerpts from independently
        // permission-checked local tools. Schema-constrained output plus
        // the original post-generation literal evidence validation.
        let bounded_prompt = format!(
            "{prompt}\n\nGebruik voor elk bewijs UITSLUITEND één exacte waarde uit deze JSON-lijst (niet wijzigen): {evidence_list}"
        );
        let req = Request {
            provider: "ollama",
            model: &model,
            system,
            prompt: &bounded_prompt,
            max_output_tokens: Some(tokens),
            temperature: Some(0.1),
            timeout_secs: stage_deadline_seconds(tokens),
            ..Request::default()
        };
        let schema = crate::reasoning_loop::output_schema_for_stage(system, &approved_evidence, questions)?;
        trace_stage += 1;
        let stage_started = Instant::now();
        if trace {
            eprintln!(
                "ARNET_STAGE_TRACE stage={} event=begin prompt_chars={} schema_bytes={} proof_choices={} max_output_tokens={} timeout_s={}",
                trace_stage, bounded_prompt.chars().count(), schema.to_string().len(),
                approved_evidence.len(), tokens, req.timeout_secs
            );
        }
        let stage_result = adapter.generate_structured(&hw, &req, &schema, false, &cancel);
        if trace {
            eprintln!(
                "ARNET_STAGE_TRACE stage={} event=end outcome={} elapsed_ms={} output_tokens={}",
                trace_stage, if stage_result.is_ok() { "ok" } else { "error" },
                stage_started.elapsed().as_millis(),
                stage_result.as_ref().map(|r| r.completion.output_tokens).unwrap_or(0)
            );
        }
        let reply = stage_result?;
        if emergency_active(paths) {
            return Err("Noodstop tijdens lokaal modelantwoord".into());
        }
        input_tokens = input_tokens.saturating_add(reply.completion.input_tokens);
        output_tokens = output_tokens.saturating_add(reply.completion.output_tokens);
        if reply.completion.input_tokens == 0 || reply.completion.output_tokens == 0 {
            usage_complete = false;
        }
        Ok(reply.completion.text)
    })?;
    let quality = crate::reasoning_quality::assess(&run, &grounded, &snapshot)?;
    let metrics = crate::reasoning_quality::ModelMetrics {
        elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        input_tokens: usage_complete.then_some(input_tokens),
        output_tokens: usage_complete.then_some(output_tokens),
    };
    // Reauthorize against the LATEST stored user settings and agent permissions;
    // user can revoke access while one of the two local calls is running.
    let latest_settings = crate::store::load_settings(paths)?;
    let latest_model = authorized_model(conn, &latest_settings, paths)?;
    if latest_model != model || latest_settings.ollama_url != settings.ollama_url {
        return Err("Het lokale AI-model of verbindingsadres is tussentijds gewijzigd".into());
    }
    // A stock sync, cost, permission or failure record can change while the
    // two model calls are running; stale tool evidence must never be persisted.
    if crate::research_tools::collect_for_task(conn, paths, id)? != snapshot {
        return Err("Onderzoeksbronnen of rechten zijn gewijzigd; advies opnieuw uitvoeren".into());
    }
    if emergency_active(paths) { return Err("Noodstop: geen advies opgeslagen".into()); }
    let advice = run.advies.clone();
    let text = serde_json::to_string_pretty(
        &crate::reasoning_quality::AuditedAdvice { analysis: run, quality, metrics }
    ).map_err(|e|e.to_string())?;
    // Optimistic compare-and-swap: never silently overwrite a user-edited
    // report or a concurrent reasoning result.
    let updated = conn.execute(
        "UPDATE tasks SET result=?1,updated_at=?2 WHERE id=?3
         AND result=?4 AND status=?5 AND demo=0 AND agent_id='ceo'",
        rusqlite::params![format!("{source}\n\n{additional}{ADVICE_MARKER}{text}"),
            crate::store::now(),id,source,tasks::KLAAR],
    ).map_err(err)?;
    if updated == 0 { return Err("Onderzoek is intussen gewijzigd; lokaal advies niet opgeslagen".into()); }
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
    fn default_is_off_and_paid_or_indirect_model_is_rejected() {
        let (_d,p,conn)=setup();
        let mut settings=Settings { demo_mode:false,..Settings::default() };
        assert!(authorized_model(&conn,&settings,&p).is_err());
        settings.autonomous_reasoning_local=true;
        assert!(authorized_model(&conn,&settings,&p).is_err(),"standaard model mag geen stil fallback zijn");
        let mut cfg=agentconfig::get(&conn,"ceo").unwrap().config;
        cfg.autonomy=3;
        cfg.model.primary.provider="openai".into();
        cfg.model.primary.model="gpt-6".into();
        cfg.model.fallback=None;
        cfg.model.max_retries=0;
        agentconfig::save(&conn,&p,"ceo",&cfg,agentconfig::USER,"test").unwrap();
        assert!(authorized_model(&conn,&settings,&p).is_err(),"betaald provider geweigerd");
        cfg.model.primary.provider="ollama".into();
        cfg.model.primary.model="local:q4".into();
        agentconfig::save(&conn,&p,"ceo",&cfg,agentconfig::USER,"test").unwrap();
        assert_eq!(authorized_model(&conn,&settings,&p).unwrap(),"local:q4");
        settings.ollama_url="http://localhost.evil:11434".into();
        assert!(authorized_model(&conn,&settings,&p).is_err(),"remote localhost-lookalike geweigerd");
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
