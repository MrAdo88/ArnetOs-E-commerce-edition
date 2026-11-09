//! Opt-in REAL inference smoke test: official llama.cpp release + actual GGUF.
//!
//! Only the dedicated native acceptance workflow provides the environment.
//! Standard unit tests compile this file but do not download or execute a
//! third-party binary. No Ollama, public ports or paid API calls are involved.

use arnet_core::arnet_llm_native::{NativeConfig, NativeEngine};
#[cfg(any(windows, all(target_os="macos",target_arch="aarch64")))]
use arnet_core::arnet_llm_install;
use arnet_core::store::Paths;
use arnet_core::studio_engine::Hardware;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const MODEL_SHA256: &str = "6151b1929d7f5aa3385d9ddef3393e55587c0a55de661562322bc51dfda93a04";
const MODEL_FILE: &str = "stories15M-q4_0.gguf";

/// No llama-cli banner, command list or echoed question may reach the user.
fn assert_clean(text:&str) {
    assert!(!text.trim().is_empty(),"empty answer");
    for marker in ["available commands:","Loading model","build      :","Exiting...","Error:"] {
        assert!(!text.contains(marker),"llama-cli output leaked into the answer ({marker}): {text}");
    }
}

fn file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e|e.to_string())?;
    let mut digest = Sha256::new();
    let mut buffer=[0u8;64*1024];
    loop {
        let n=file.read(&mut buffer).map_err(|e|e.to_string())?;
        if n==0 {break;}
        digest.update(&buffer[..n]);
    }
    Ok(digest.finalize().iter().map(|x|format!("{x:02x}")).collect::<Vec<_>>().join(""))
}

#[cfg(not(any(windows, all(target_os="macos",target_arch="aarch64"))))]
fn copy_official_runtime(runtime_dir:&Path, bin:&Path)->Result<(),String> {
    fs::create_dir_all(bin).map_err(|e|e.to_string())?;
    let mut found=false;
    for item in fs::read_dir(runtime_dir).map_err(|e|e.to_string())? {
        let item=item.map_err(|e|e.to_string())?;
        let source=item.path();
        // Shared libraries are commonly symlinks. Copy their real bytes into
        // the isolated destination rather than preserving the source symlink.
        if !source.is_file(){continue;}
        let name=item.file_name();
        if name.to_str()==Some("llama-cli"){found=true;}
        fs::copy(&source,bin.join(name)).map_err(|e|format!("Kopie runtime: {e}"))?;
    }
    if !found {return Err("Officiële Linux-runtime bevat geen llama-cli".into());}
    Ok(())
}

#[test]
#[ignore = "Only run on pinned real-model acceptance runners (needs official release and GGUF)"]
fn real_llama_cpp_generates_without_ollama() {
    let model_src=PathBuf::from(std::env::var("ARNET_LLM_REAL_MODEL").expect("model file env"));
    assert_eq!(file_sha256(&model_src).unwrap(),MODEL_SHA256,"Model checksum mismatch");
    let temp=tempfile::tempdir().expect("tempdir");
    let paths=Paths {
        config_dir:temp.path().join("config"),
        data_dir:temp.path().join("data"),
    };
    let bin_dir=paths.data_dir.join("arnet-llm").join("bin");
    let models_dir=paths.data_dir.join("arnet-llm").join("models");
    fs::create_dir_all(&models_dir).expect("models_dir");

    #[cfg(windows)]
    let binary={
        let zip=PathBuf::from(std::env::var("ARNET_LLM_REAL_ZIP").expect("official ZIP env"));
        let result=arnet_llm_install::install_windows_cpu(&paths,&zip,true)
            .expect("official verified Windows runtime must install");
        assert!(result.installed,"Windows installer status must be trusted");
        bin_dir.join("llama-cli.exe")
    };

    #[cfg(all(target_os="macos",target_arch="aarch64"))]
    let binary={
        let archive=PathBuf::from(
            std::env::var("ARNET_LLM_REAL_TAR").expect("official macOS ARM64 tar.gz env")
        );
        let installed=arnet_llm_install::install_official(&paths,&archive,true)
            .expect("verified official macOS ARM64 runtime must install");
        assert!(installed.installed,"macOS installer integrity audit failed");
        assert_eq!(installed.platform,"macos-arm64");
        let status=arnet_llm_install::status(&paths);
        assert!(status.installed,"macOS runtime status failed");
        bin_dir.join("llama-cli")
    };

    #[cfg(not(any(windows, all(target_os="macos",target_arch="aarch64"))))]
    let binary={
        let runtime_src=PathBuf::from(
            std::env::var("ARNET_LLM_REAL_RUNTIME_DIR").expect("official bin env")
        );
        copy_official_runtime(&runtime_src,&bin_dir).expect("copy official native runtime");
        bin_dir.join("llama-cli")
    };

    fs::copy(&model_src,models_dir.join(MODEL_FILE)).expect("copy GGUF");
    assert!(binary.exists(),"missing pinned real llama-cli");
    // On Unix it is important that copying the binary retains its executable
    // bit. CI launches it through the same ARNET NativeEngine production path.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions=fs::metadata(&binary).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&binary,permissions).unwrap();
    }
    let config=NativeConfig {
        binary_sha256:file_sha256(&binary).unwrap(),
        model_name:MODEL_FILE.into(),
        model_sha256:MODEL_SHA256.into(),
        timeout:Duration::from_secs(120),
    };
    let engine=NativeEngine::new(&paths,config).unwrap();
    let hw=Hardware {
        os:std::env::consts::OS.into(),
        arch:std::env::consts::ARCH.into(),
        ram_mb:Some(16_384),
        ..Hardware::default()
    };
    let start=Instant::now();
    let result=engine.generate(
        &hw,
        "You are a short text generation test.",
        "The word for the sun is",
        16,
        &AtomicBool::new(false)
    ).expect("real llama.cpp GGUF inference failed");
    assert!(!result.text.trim().is_empty(),"real inference produced empty text");
    assert_clean(&result.text);
    // P1 stap 2: real figures from the real llama-cli, never invented zeros.
    let m=&result.metrics;
    assert!(m.total_ms>0,"{m:?}");
    assert!(m.generation_tokens_per_s.is_some_and(|v|v>0.0),"llama.cpp timings not read: {m:?}");
    assert!(m.first_output_ms.is_some_and(|ms|ms>0 && ms<=m.total_ms),"first output not measured: {m:?}");
    #[cfg(any(target_os="linux",windows))]
    assert!(m.peak_memory_mb.is_some_and(|mb|mb>=10),"peak memory not measured: {m:?}");
    eprintln!("REAL METRICS platform={} {m:?}",std::env::consts::OS);
    assert!(!result.token_counts_available);
    assert!(result.estimated_memory_mb>=512);
    // Release gate: repeat independent real CLI subprocess starts. A prior
    // Windows runner failed with native exit 0xc0000374, so abort on ANY crash.
    let repeat: usize = std::env::var("ARNET_LLM_RELEASE_REPEAT")
        .ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(1).clamp(1, 4);
    for iteration in 1..repeat {
        let again=engine.generate(
            &hw, "You are a repeated local runtime stability test.",
            "The word for the sun is", 16, &AtomicBool::new(false)
        ).unwrap_or_else(|e|panic!("Native repeat {iteration} failed: {e}"));
        assert!(!again.text.trim().is_empty());
        assert!(!again.token_counts_available);
    }
    eprintln!("NATIVE REPEAT PASS platform={} iterations={}",std::env::consts::OS,repeat);
    eprintln!(
        "REAL GGUF PASS platform={} model={} estimated_memory_mb={} elapsed_ms={} answer_len={}",
        std::env::consts::OS, result.model,result.estimated_memory_mb,start.elapsed().as_millis(),result.text.len()
    );

    // End-to-end opt-in agent acceptance: uses the verified runtime and
    // exact GGUF fixture already exercised above. Linux remains engine-only.
    #[cfg(any(windows, all(target_os="macos", target_arch="aarch64")))]
    {
        use arnet_core::{agentconfig, arnet_llm_models, db, store};
        use std::io::{Seek, SeekFrom, Write};
        fs::remove_file(models_dir.join(MODEL_FILE)).unwrap();
        let model=arnet_llm_models::import(&paths,&model_src,MODEL_SHA256,true)
            .expect("registered GGUF import");
        assert_eq!(model.name, MODEL_FILE);
        let conn=db::open(&paths).expect("private acceptance database");
        let agent="marketing";
        let prompt="ARNET_PRIVATE_SENTINEL_5B sun";
        let mut config=agentconfig::get(&conn,agent).unwrap().config;
        config.tools.remove("ai");
        agentconfig::save(&conn,&paths,agent,&config,agentconfig::USER,"deny AI").unwrap();
        let err=agentconfig::native_preview(&conn,&paths,agent,MODEL_FILE,prompt).unwrap_err();
        assert!(err.contains("geen AI"),"saved permission bypass: {err}");
        config.tools.insert("ai".into(),vec!["uitvoeren".into()]);
        config.budget.tokens_per_day=Some(1);
        agentconfig::save(&conn,&paths,agent,&config,agentconfig::USER,"enforce quota").unwrap();
        let err=agentconfig::native_preview(&conn,&paths,agent,MODEL_FILE,prompt).unwrap_err();
        assert!(err.contains("tokenlimiet"),"unmetered quota bypass: {err}");
        config.budget.tokens_per_day=None;
        agentconfig::save(&conn,&paths,agent,&config,agentconfig::USER,"enable preview").unwrap();
        store::set_emergency_stop(&paths,true,"test").unwrap();
        let err=agentconfig::native_preview(&conn,&paths,agent,MODEL_FILE,prompt).unwrap_err();
        assert!(err.contains("noodstop"),"emergency stop bypass: {err}");
        store::set_emergency_stop(&paths,false,"test reset").unwrap();
        assert!(agentconfig::native_preview(&conn,&paths,agent,"unknown.gguf",prompt).is_err());
        let before=agentconfig::usage(&conn,agent).unwrap();
        // The 128-token test model cannot hold the full agent instructions. A
        // llama.cpp context error must come back as a clear failure, never as an
        // "answer" (b12038 prints it on stdout and exits with status 0).
        let answer_len=match agentconfig::native_preview(&conn,&paths,agent,MODEL_FILE,prompt) {
            Ok(answer)=>{
                assert_clean(&answer.text);
                assert_eq!(answer.model,MODEL_FILE);
                assert_eq!(answer.engine_mode,"cpu_only");
                answer.text.len()
            }
            Err(e)=>{
                assert!(e.contains("te lang"),"unexpected native preview failure: {e}");
                eprintln!("REAL AGENT PREVIEW honest context failure: {e}");
                0
            }
        };
        let after=agentconfig::usage(&conn,agent).unwrap();
        assert_eq!((before.calls_today,before.tokens_today),(after.calls_today,after.tokens_today),
            "do not claim fabricated token metering");
        let log=store::read_log(&paths,100).unwrap();
        // Only a real answer is logged as a completed preview.
        assert_eq!(log.iter().any(|x|x.action=="ARNET LLM-agentproef"),answer_len>0);
        assert!(log.iter().all(|x|!x.detail.contains(prompt)),"prompt was logged");
        // Phase 5C real routing: saved local provider must run a task,
        // never consult a cloud fallback or fabricate usage counters.
        let mut local=agentconfig::get(&conn,agent).unwrap().config;
        local.model.primary.provider="arnet_llm".into();
        local.model.primary.model=MODEL_FILE.into();
        local.model.fallback=None;
        local.model.temperature=None;
        local.model.effort=None;
        local.model.max_retries=0;
        local.model.max_output_tokens=Some(64);
        agentconfig::save(&conn,&paths,agent,&local,agentconfig::USER,"offline task provider").unwrap();
        let mut task_answered=false;
        for iteration in 0..repeat {
            match agentconfig::generate_native_task(&conn,&paths,agent,
                "Answer briefly without performing any action.",prompt) {
                Ok(text)=>{ assert_clean(&text); task_answered=true; }
                Err(e)=>assert!(e.contains("te lang"),"offline agent task {iteration} failed: {e}"),
            }
        }
        eprintln!("NATIVE AGENT REPEAT PASS iterations={}",repeat);
        assert_eq!(store::read_log(&paths,100).unwrap().iter().any(|x|x.action=="ARNET LLM-agenttaak"),task_answered);
        local.model.fallback=Some(agentconfig::ModelChoice {
            provider:"openai".into(),model:"gpt-example".into()
        });
        assert!(agentconfig::save(&conn,&paths,agent,&local,agentconfig::USER,"unsafe fallback").is_err());
        local.model.fallback=None;
        local.budget.tokens_per_day=Some(500);
        assert!(agentconfig::save(&conn,&paths,agent,&local,agentconfig::USER,"unsafe unmetered budget").is_err());
        let log=store::read_log(&paths,100).unwrap();
        assert!(log.iter().all(|x|!x.detail.contains(prompt)));
        // The 15M fixture above can fail on full agent instructions. Validate
        // an ACTUAL generated answer with the pinned 0.5B catalogue model on
        // platforms whose native runtime installer is supported and audited.
        let qwen=arnet_core::arnet_llm_catalog::download(
            &paths,"qwen2.5-0.5b",true,&AtomicBool::new(false),&mut |_,_|{}
        ).expect("pinned Qwen download and explicit licence acknowledgement");
        let mut qwen_cfg=agentconfig::get(&conn,agent).unwrap().config;
        qwen_cfg.model.primary.model=qwen.name.clone();
        qwen_cfg.model.max_output_tokens=Some(32);
        agentconfig::save(&conn,&paths,agent,&qwen_cfg,agentconfig::USER,
            "real native Qwen agent acceptance").expect("save Qwen local-only provider");
        let qwen_before=agentconfig::usage(&conn,agent).unwrap();
        let logs_before=store::read_log(&paths,100).unwrap().iter()
            .filter(|x|x.action=="ARNET LLM-agenttaak").count();
        let answer=agentconfig::generate_native_task(
            &conn,&paths,agent,"Answer briefly in plain text.",
            "What is the capital of France?",
        ).expect("supported native agent must generate a real Qwen answer");
        assert_clean(&answer);
        assert!(answer.to_lowercase().contains("paris"),
            "real native Qwen agent gave incorrect answer: {answer}");
        let qwen_after=agentconfig::usage(&conn,agent).unwrap();
        assert_eq!((qwen_before.calls_today,qwen_before.tokens_today),
            (qwen_after.calls_today,qwen_after.tokens_today),
            "native agent must not invent token metering");
        assert_eq!(store::read_log(&paths,100).unwrap().iter()
            .filter(|x|x.action=="ARNET LLM-agenttaak").count(),logs_before+1,
            "only a completed native Qwen task may be logged");
        eprintln!("REAL NATIVE QWEN AGENT ANSWER PASS platform={} answer_len={}",
            std::env::consts::OS,answer.len());

        let target=models_dir.join(MODEL_FILE);
        let mut f=std::fs::OpenOptions::new().read(true).write(true).open(target).unwrap();
        f.seek(SeekFrom::End(-1)).unwrap();
        let mut last=[0u8;1];
        f.read_exact(&mut last).unwrap();
        f.seek(SeekFrom::End(-1)).unwrap();
        f.write_all(&[last[0]^0xFF]).unwrap();
        f.flush().unwrap();
        drop(f);
        assert!(agentconfig::native_preview(&conn,&paths,agent,MODEL_FILE,prompt).is_err(),
            "modified registered GGUF must be rejected");
        eprintln!("REAL AGENT GGUF PASS platform={} answer_len={}",
            std::env::consts::OS,answer_len);
    }
}

/// P1 stap 4 (B76): the real one-click catalogue download from Hugging Face (pinned revision and
/// SHA-256), registration, and a real answer from the downloaded model. Linux runner only.
#[cfg(not(any(windows, all(target_os="macos",target_arch="aarch64"))))]
#[test]
#[ignore = "Only run on pinned real-model acceptance runners (downloads ±430 MB from Hugging Face)"]
fn real_catalog_download_registers_a_working_model() {
    use arnet_core::{arnet_llm_catalog, arnet_llm_models, store};
    let temp=tempfile::tempdir().expect("tempdir");
    let paths=Paths { config_dir:temp.path().join("config"), data_dir:temp.path().join("data") };
    let entry=arnet_llm_catalog::overview(&paths).unwrap().into_iter()
        .find(|e|e.model.id=="qwen2.5-0.5b").expect("catalogue entry");
    assert!(entry.can_download && !entry.installed,"{entry:?}");
    assert!(arnet_llm_catalog::download(&paths,"qwen2.5-0.5b",false,&AtomicBool::new(false),&mut |_,_|{}).is_err(),
        "no download without licence confirmation");
    let start=Instant::now();
    let mut last=(0u64,0u64);
    let model=arnet_llm_catalog::download(&paths,"qwen2.5-0.5b",true,&AtomicBool::new(false),&mut |d,t|last=(d,t))
        .expect("real catalogue download");
    eprintln!("REAL CATALOG DOWNLOAD {} bytes in {} ms",entry.model.size,start.elapsed().as_millis());
    assert_eq!((model.name.as_str(),model.sha256.as_str()),(entry.model.file,entry.model.sha256));
    assert_eq!(last,(entry.model.size,entry.model.size));
    assert_eq!(arnet_llm_models::list(&paths).unwrap(),vec![model.clone()]);
    assert!(store::read_log(&paths,10).unwrap().iter().any(|x|x.action=="ARNET LLM-model gedownload"));
    assert!(arnet_llm_catalog::overview(&paths).unwrap().iter().any(|e|e.model.id=="qwen2.5-0.5b" && e.installed && !e.can_download));
    assert!(arnet_llm_catalog::download(&paths,"qwen2.5-0.5b",true,&AtomicBool::new(false),&mut |_,_|{})
        .unwrap_err().contains("staat al"),"never twice");

    // The downloaded model really answers through the same NativeEngine.
    let runtime_src=PathBuf::from(std::env::var("ARNET_LLM_REAL_RUNTIME_DIR").expect("official bin env"));
    let bin_dir=paths.data_dir.join("arnet-llm").join("bin");
    copy_official_runtime(&runtime_src,&bin_dir).unwrap();
    let binary=bin_dir.join("llama-cli");
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p=fs::metadata(&binary).unwrap().permissions();
        p.set_mode(0o755);
        fs::set_permissions(&binary,p).unwrap();
    }
    let engine=NativeEngine::new(&paths,NativeConfig {
        binary_sha256:file_sha256(&binary).unwrap(),
        model_name:model.name.clone(),
        model_sha256:model.sha256.clone(),
        timeout:Duration::from_secs(120),
    }).unwrap();
    let hw=Hardware { os:"linux".into(), arch:std::env::consts::ARCH.into(), ram_mb:Some(16_384), ..Hardware::default() };
    let result=engine.generate(&hw,"You are a helpful assistant. Answer in one word.",
        "What is the capital of France?",16,&AtomicBool::new(false)).expect("downloaded model answers");
    assert_clean(&result.text);
    eprintln!("REAL CATALOG ANSWER {:?} {:?}",result.text,result.metrics);
    assert!(result.text.to_lowercase().contains("paris"),"unexpected answer: {}",result.text);

    // Native agent acceptance with the *same* downloaded 0.5B model. The tiny
    // 15M fixture cannot hold a real agent's saved instructions; do not treat
    // its expected context failure as evidence of a generated agent answer.
    use arnet_core::{agentconfig, db};
    let conn=db::open(&paths).expect("private native agent acceptance database");
    let agent="marketing";
    let mut cfg=agentconfig::get(&conn,agent).unwrap().config;
    cfg.tools.insert("ai".into(),vec!["uitvoeren".into()]);
    cfg.model.primary=agentconfig::ModelChoice {
        provider:"arnet_llm".into(),model:model.name.clone(),
    };
    cfg.model.fallback=None;
    cfg.model.local_first=None;
    cfg.model.allow_paid_fallback=false;
    cfg.model.temperature=None;
    cfg.model.effort=None;
    cfg.model.max_retries=0;
    cfg.model.timeout_secs=120;
    cfg.model.max_output_tokens=Some(32);
    cfg.budget.tokens_per_day=None;
    cfg.budget.tokens_per_month=None;
    cfg.budget.cents_per_day=None;
    cfg.budget.cents_per_month=None;
    agentconfig::save(&conn,&paths,agent,&cfg,agentconfig::USER,"offline Qwen agent acceptance")
        .expect("save explicit local-only agent provider");
    // Linux currently supports the verified NativeEngine path above, but NOT
    // the user-facing installer/status gate used by generate_native_task.
    // Never bypass that fail-closed gate merely to make acceptance green.
    assert!(!arnet_core::arnet_llm_install::status(&paths).supported);
    let before=agentconfig::usage(&conn,agent).unwrap();
    let error=agentconfig::generate_native_task(
        &conn,&paths,agent,"Answer briefly in plain text.",
        "What is the capital of France?",
    ).expect_err("unsupported Linux agent runtime must fail closed");
    assert!(error.contains("Lokale proefrun geweigerd"),
        "unexpected Linux runtime rejection: {error}");
    let after=agentconfig::usage(&conn,agent).unwrap();
    assert_eq!((before.calls_today,before.tokens_today),(after.calls_today,after.tokens_today),
        "rejected local inference must not fabricate metered token usage");
    assert!(!store::read_log(&paths,100).unwrap().iter().any(|x|x.action=="ARNET LLM-agenttaak"),
        "rejected agent task must never be logged as completed");
    eprintln!("REAL LINUX QWEN ENGINE PASS; native agent remains UNSUPPORTED (fail-closed)");
}
