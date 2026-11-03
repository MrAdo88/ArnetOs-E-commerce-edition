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
        let answer=agentconfig::native_preview(&conn,&paths,agent,MODEL_FILE,prompt)
            .expect("real native agent GGUF preview");
        assert!(!answer.text.trim().is_empty());
        assert_eq!(answer.model,MODEL_FILE);
        assert_eq!(answer.engine_mode,"cpu_only");
        let after=agentconfig::usage(&conn,agent).unwrap();
        assert_eq!((before.calls_today,before.tokens_today),(after.calls_today,after.tokens_today),
            "do not claim fabricated token metering");
        let log=store::read_log(&paths,100).unwrap();
        assert!(log.iter().any(|x|x.action=="ARNET LLM-agentproef"));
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
        let text=agentconfig::generate_native_task(&conn,&paths,agent,
            "Answer briefly without performing any action.",prompt)
            .expect("real saved ARNET LLM provider task");
        assert!(!text.trim().is_empty());
        for iteration in 1..repeat {
            let generated=agentconfig::generate_native_task(&conn,&paths,agent,
                "Answer briefly without performing any action.",prompt)
                .unwrap_or_else(|e|panic!("Offline agent task repeat {iteration} failed: {e}"));
            assert!(!generated.trim().is_empty());
        }
        eprintln!("NATIVE AGENT REPEAT PASS iterations={}",repeat);
        assert!(store::read_log(&paths,100).unwrap().iter().any(|x|x.action=="ARNET LLM-agenttaak"));
        local.model.fallback=Some(agentconfig::ModelChoice {
            provider:"openai".into(),model:"gpt-example".into()
        });
        assert!(agentconfig::save(&conn,&paths,agent,&local,agentconfig::USER,"unsafe fallback").is_err());
        local.model.fallback=None;
        local.budget.tokens_per_day=Some(500);
        assert!(agentconfig::save(&conn,&paths,agent,&local,agentconfig::USER,"unsafe unmetered budget").is_err());
        let log=store::read_log(&paths,100).unwrap();
        assert!(log.iter().all(|x|!x.detail.contains(prompt)));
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
            std::env::consts::OS,answer.text.len());
    }
}
