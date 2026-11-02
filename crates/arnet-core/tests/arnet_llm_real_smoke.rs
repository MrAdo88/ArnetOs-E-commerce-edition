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
    eprintln!(
        "REAL GGUF PASS platform={} model={} estimated_memory_mb={} elapsed_ms={} answer_len={}",
        std::env::consts::OS, result.model,result.estimated_memory_mb,start.elapsed().as_millis(),result.text.len()
    );
}
