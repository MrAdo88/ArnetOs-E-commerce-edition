//! ARNET LLM hardware-aware CPU planning and explicitly requested local preview.
//!
//! This phase DOES NOT alter agent routing, enable GPU offload, or activate
//! cloud providers. The pinned Windows x64 package is CPU-only.
//! "Fits" is a conservative estimate based on TOTAL detected RAM, not a
//! promise about live available memory; NativeEngine re-verifies the model.

use crate::arnet_llm_install::{self, RuntimeInfo};
use crate::arnet_llm_models::{self, NativeModel};
use crate::arnet_llm_native::{NativeConfig, NativeEngine};
use crate::efficient_runtime::{DeviceBudget, MemoryKind};
use crate::store::{self, Paths};
use crate::studio_engine::{self, Hardware};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const MAX_PROMPT_BYTES: usize = 4096;
const PREVIEW_TOKENS: u32 = 64;
const PREVIEW_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum LocalFit {
    Recommended,
    Fits,
    Heavy,
    TooLarge,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalModelAdvice {
    pub name: String,
    pub required_mb: u64,
    pub usable_mb: Option<u64>,
    pub fit: LocalFit,
    pub can_preview: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalPlan {
    pub hardware: Hardware,
    pub runtime: RuntimeInfo,
    pub engine_mode: String,
    pub notes: String,
    pub models: Vec<LocalModelAdvice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalPreview {
    pub model: String,
    pub text: String,
    pub elapsed_ms: u64,
    pub estimated_memory_mb: u64,
    pub engine_mode: String,
    /// Speed and memory of this run, measured on this computer (B75).
    #[serde(default)]
    pub metrics: crate::arnet_llm_native::NativeMetrics,
}

/// Exactly the same memory formula as NativeEngine's physical-process
/// admission estimate, including a safety margin and an extra 512 MiB.
pub fn estimated_mb(size_bytes: u64) -> u64 {
    let base = size_bytes / 1_048_576 + u64::from(size_bytes % 1_048_576 != 0);
    base.saturating_mul(5).saturating_div(4).saturating_add(512)
}

fn cpu_budget(hw: &Hardware) -> Option<u64> {
    // Do not use detected VRAM or Apple unified-memory GPU capability until
    // the actual installed runtime supports and validates GPU execution.
    let cpu = Hardware {
        gpus: Vec::new(),
        unified_memory: false,
        ..hw.clone()
    };
    let budget = DeviceBudget::from_hardware(&cpu);
    debug_assert_eq!(budget.kind, if hw.ram_mb.is_some() { MemoryKind::SystemRam } else { MemoryKind::Unknown });
    budget.usable_mb
}

pub fn classify(model: &NativeModel, hw: &Hardware, runtime_ready: bool) -> LocalModelAdvice {
    let required_mb = estimated_mb(model.size_bytes);
    let usable_mb = cpu_budget(hw);
    let (fit,reason) = match usable_mb {
        None => (LocalFit::Unknown,"Werkgeheugen onbekend; niet automatisch starten".into()),
        Some(usable) if required_mb>usable => (LocalFit::TooLarge,
            "Het geschatte benodigde geheugen overschrijdt het veilige CPU-budget".into()),
        Some(usable) if required_mb <= usable/2 => (LocalFit::Recommended,
            "Comfortabele CPU-geheugenmarge; werkelijke vrije RAM kan lager zijn".into()),
        Some(usable) if required_mb <= usable.saturating_mul(3)/4 => (LocalFit::Fits,
            "Past naar schatting binnen het CPU-geheugenbudget".into()),
        Some(_) => (LocalFit::Heavy,
            "Weinig geheugenruimte over; andere toepassingen kunnen de proef verstoren".into()),
    };
    let can_preview=runtime_ready && matches!(fit, LocalFit::Recommended|LocalFit::Fits);
    LocalModelAdvice {
        name:model.name.clone(),required_mb,usable_mb,fit,can_preview,reason
    }
}

pub fn build_plan(hw: &Hardware, runtime: RuntimeInfo, models: &[NativeModel]) -> LocalPlan {
    let mut choices=models.iter().map(|m|classify(m,hw,runtime.installed)).collect::<Vec<_>>();
    choices.sort_by(|a,b| {
        let rank=|x:LocalFit|match x {
            LocalFit::Recommended=>0, LocalFit::Fits=>1,
            LocalFit::Heavy=>2,LocalFit::TooLarge=>3,LocalFit::Unknown=>4
        };
        rank(a.fit).cmp(&rank(b.fit)).then(a.required_mb.cmp(&b.required_mb)).then(a.name.cmp(&b.name))
    });
    LocalPlan {
        hardware:hw.clone(),runtime,
        engine_mode:"cpu_only".into(),
        notes:"Voorlopig uitsluitend CPU-inferentie (Windows x64 en macOS Apple Silicon). Detectie van NVIDIA/AMD/Apple GPU betekent NIET dat de native GPU-backend actief is. Schattingen gebruiken totaal RAM, niet live vrij geheugen. Geen automatische agent- of API-routing.".into(),
        models:choices,
    }
}

pub fn detect_plan(paths: &Paths) -> Result<LocalPlan,String> {
    let models=arnet_llm_models::list(paths)?;
    let hardware=studio_engine::detect(&paths.data_dir);
    let runtime=arnet_llm_install::status(paths);
    let mut plan=build_plan(&hardware,runtime,&models);
    if store::emergency_active(paths) {
        for model in &mut plan.models {
            model.can_preview=false;
            model.reason="ARNET-noodstop actief; lokale tests zijn uitgeschakeld".into();
        }
        plan.notes.push_str(" Noodstop actief: preview niet beschikbaar.");
    }
    Ok(plan)
}

/// A one-shot USER-INITIATED local CPU test, never an automatic agent call.
/// Caller passes a model NAME only; checksum and executable path are loaded
/// from ARNET's local registry and validated again by NativeEngine.
/// The prompt/answer are never written to ARNET's activity log.
pub fn preview(paths:&Paths,model_name:&str,prompt:&str) -> Result<LocalPreview,String> {
    preview_with_system(paths, model_name, "You are a local AI assistant. Reply concisely.", prompt)
}

/// Explicit, one-shot native test using pre-authorized instructions supplied
/// by the Rust core. This never changes agent/provider configuration.
pub fn preview_with_system(paths:&Paths,model_name:&str,system:&str,prompt:&str) -> Result<LocalPreview,String> {
    preview_with_system_limit(paths,model_name,system,prompt,PREVIEW_TOKENS)
}

/// Phase 5C native agent routing: enforce an explicit bounded output cap.
/// This never enables a cloud, server or GPU backend.
pub fn preview_with_system_limit(paths:&Paths,model_name:&str,system:&str,prompt:&str,output_tokens:u32) -> Result<LocalPreview,String> {
    if !(1..=PREVIEW_TOKENS).contains(&output_tokens) {
        return Err("ARNET LLM ondersteunt voorlopig 1 tot 64 outputtokens".into());
    }
    if prompt.len()>MAX_PROMPT_BYTES {
        return Err("De lokale testprompt moet 1 tot 4096 bytes bevatten".into());
    }
    run_registered(paths,model_name,system,prompt,output_tokens,None)
}

pub(crate) fn analyze_with_schema(paths:&Paths, model:&str, system:&str, prompt:&str,
                                  tokens:u32, schema:&serde_json::Value) -> Result<LocalPreview,String> {
    if !(1..=512).contains(&tokens) { return Err("Bedrijfsanalyse ondersteunt 1 tot 512 uitvoertokens per stap".into()); }
    run_registered(paths,model,system,prompt,tokens,Some(schema))
}

fn run_registered(paths:&Paths, model_name:&str, system:&str, prompt:&str, output_tokens:u32,
                  schema:Option<&serde_json::Value>) -> Result<LocalPreview,String> {
    if system.len().saturating_add(prompt.len())>64*1024 || prompt.trim().is_empty() {
        return Err("De lokale modelinvoer is leeg of te groot".into());
    }
    if store::emergency_active(paths) {
        return Err("ARNET-noodstop staat aan; lokale AI-uitvoering geweigerd".into());
    }
    let plan=detect_plan(paths)?;
    let model=arnet_llm_models::list(paths)?
        .into_iter().find(|m|m.name==model_name)
        .ok_or("Dit GGUF-model is niet geregistreerd of is veranderd")?;
    let advice=classify(&model,&plan.hardware,plan.runtime.installed);
    if !advice.can_preview {
        return Err(format!(
            "Lokale proefrun geweigerd: {}. Controleer de runtime en het CPU-geheugenbudget.",
            advice.reason
        ));
    }
    let binary_sha256=plan.runtime.binary_sha256
        .ok_or("Niet-vertrouwde of ontbrekende native engine")?;
    let engine=NativeEngine::new(paths,NativeConfig {
        binary_sha256,
        model_name:model.name.clone(),
        model_sha256:model.sha256.clone(),
        timeout:PREVIEW_TIMEOUT,
    })?;
    // Explicitly CPU-only, even on NVIDIA GPUs or Apple Silicon, because
    // the currently validated downloadable binary is a CPU-only build.
    let mut hardware=plan.hardware;
    hardware.gpus.clear();
    hardware.unified_memory=false;
    let start=Instant::now();
    let result=engine.generate_with_schema(
        &hardware,system,prompt,
        output_tokens,&AtomicBool::new(false),schema
    )?;
    if result.text.trim().is_empty() {
        return Err("De native engine gaf geen antwoord terug".into());
    }
    Ok(LocalPreview {
        model:result.model,text:result.text,
        elapsed_ms:start.elapsed().as_millis().min(u64::MAX as u128) as u64,
        estimated_memory_mb:result.estimated_memory_mb,
        engine_mode:"cpu_only".into(),
        metrics:result.metrics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio_engine::Gpu;

    fn m(name:&str,mb:u64)->NativeModel {
        NativeModel {
            name:name.into(),sha256:"a".repeat(64),size_bytes:mb*1024*1024,
            registered_at:"2026-11-02T00:00:00Z".into(),
            verified_at_import:true,license_acknowledged:true
        }
    }
    fn hw(ram_mb:Option<u64>)->Hardware { Hardware{ram_mb,..Hardware::default()} }
    fn ready()->RuntimeInfo {
        RuntimeInfo {
            installed:true,supported:true,release:"b12038".into(),
            platform:"windows-x64".into(),
            archive_name:"pinned.zip".into(),archive_sha256:"f".repeat(64),
            binary_sha256:Some("a".repeat(64)),message:"Installed".into()
        }
    }
    #[test]
    fn selection_fits_cpu_memory_and_sorts_conservatively() {
        let p=build_plan(&hw(Some(8*1024)),ready(),&[m("large.gguf",6000),m("tiny.gguf",400),m("middle.gguf",2500)]);
        assert_eq!(p.models.iter().map(|x|x.name.as_str()).collect::<Vec<_>>(),vec!["tiny.gguf","middle.gguf","large.gguf"]);
        assert_eq!(p.models[0].fit,LocalFit::Recommended);
        assert!(p.models[0].can_preview);
        assert_eq!(p.models[2].fit,LocalFit::TooLarge);
        assert!(!p.models[2].can_preview);
    }
    #[test]
    fn unknown_ram_fails_closed_even_with_reported_gpu() {
        let mut pc=hw(None);
        pc.gpus.push(Gpu{name:"RTX 4090".into(),vendor:"nvidia".into(),vram_mb:Some(24576)});
        let p=build_plan(&pc,ready(),&[m("tiny.gguf",100)]);
        assert_eq!(p.models[0].fit,LocalFit::Unknown);
        assert!(!p.models[0].can_preview);
    }
    #[test]
    fn detected_gpu_cannot_override_cpu_only_budget() {
        let mut pc=hw(Some(4096));
        pc.gpus.push(Gpu{name:"GPU".into(),vendor:"nvidia".into(),vram_mb:Some(24576)});
        assert_eq!(classify(&m("model.gguf",3800),&pc,true).fit,LocalFit::TooLarge);
        pc.unified_memory=true;
        assert_eq!(classify(&m("model.gguf",3800),&pc,true).fit,LocalFit::TooLarge);
    }
    #[test]
    fn missing_runtime_disables_all_execution() {
        let mut r=ready();r.installed=false;
        let p=build_plan(&hw(Some(16384)),r,&[m("small.gguf",500)]);
        assert_eq!(p.models[0].fit,LocalFit::Recommended);
        assert!(!p.models[0].can_preview);
    }
    #[test]
    fn preview_validates_prompt_and_never_runs_unregistered_models() {
        let d=tempfile::tempdir().unwrap();
        let paths=Paths {
            config_dir:d.path().join("config"),
            data_dir:d.path().join("data")
        };
        assert!(preview(&paths,"none.gguf","").is_err());
        assert!(preview(&paths,"none.gguf",&"A".repeat(4097)).is_err());
        assert!(preview(&paths,"none.gguf","hello").is_err());
    }
}
