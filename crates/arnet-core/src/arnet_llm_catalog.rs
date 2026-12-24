//! ARNET LLM: a short, fixed catalogue of free models that can be downloaded with one click
//! (overdracht P1 stap 4, B76).
//!
//! Every entry is pinned to an exact Hugging Face revision, size and SHA-256, checked on
//! 04-11-2026 via the Hugging Face API. Only licences that allow business use are listed
//! (Apache-2.0, MIT); Qwen2.5 3B is deliberately absent (Qwen Research licence).
//! Nothing is downloaded without an explicit click plus licence confirmation. The download
//! reuses the tested Creative Studio downloader (resume, cancel, proxy, SHA-256) and then the
//! normal GGUF import, which verifies the file a second time while copying it.

use crate::arnet_llm_models::{self, NativeModel};
use crate::arnet_llm_planner::{self, LocalFit, LocalModelAdvice};
use crate::store::{append_log, Paths};
use crate::studio_engine::{self, Hardware};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

const HF: &str = "https://huggingface.co/";

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct CatalogModel {
    pub id: &'static str,
    pub name: &'static str,
    /// Plain Dutch: what the model is good for.
    pub summary: &'static str,
    /// File name in the ARNET LLM model folder (also the model name agents use).
    pub file: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub license: &'static str,
    pub license_url: &'static str,
}

pub const CATALOG: [CatalogModel; 3] = [
    CatalogModel {
        id: "qwen2.5-0.5b",
        name: "Qwen2.5 0,5B Instruct",
        summary: "Heel klein en snel. Goed voor korte teksten en eenvoudige vragen; maakt sneller fouten.",
        file: "qwen2.5-0.5b-instruct-q4_0.gguf",
        url: "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/9217f5db79a29953eb74d5343926648285ec7e67/qwen2.5-0.5b-instruct-q4_0.gguf",
        size: 428_730_208,
        sha256: "7671c0c304e6ce5a7fc577bcb12aba01e2c155cc2efd29b2213c95b18edaf6ed",
        license: "Apache-2.0",
        license_url: "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/blob/main/LICENSE",
    },
    CatalogModel {
        id: "qwen2.5-1.5b",
        name: "Qwen2.5 1,5B Instruct",
        summary: "Goede balans tussen snelheid en kwaliteit. Aanbevolen om mee te beginnen.",
        file: "qwen2.5-1.5b-instruct-q4_k_m.gguf",
        url: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/91cad51170dc346986eccefdc2dd33a9da36ead9/qwen2.5-1.5b-instruct-q4_k_m.gguf",
        size: 1_117_320_736,
        sha256: "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e",
        license: "Apache-2.0",
        license_url: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/blob/main/LICENSE",
    },
    CatalogModel {
        id: "phi-3-mini",
        name: "Phi-3 mini 4K Instruct",
        summary: "Slimmer bij redeneren en samenvatten, maar trager. Vooral Engelstalig; 8 GB werkgeheugen of meer.",
        file: "Phi-3-mini-4k-instruct-q4.gguf",
        url: "https://huggingface.co/microsoft/Phi-3-mini-4k-instruct-gguf/resolve/a64113399c2f6b8ad3e11c394733a2ddadaa7f33/Phi-3-mini-4k-instruct-q4.gguf",
        size: 2_393_231_072,
        sha256: "8a83c7fb9049a9b2e92266fa7ad04933bb53aa1e85136b7b30f1b8000ff2edef",
        license: "MIT",
        license_url: "https://huggingface.co/microsoft/Phi-3-mini-4k-instruct-gguf/blob/main/LICENSE",
    },
];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CatalogEntry {
    #[serde(flatten)]
    pub model: CatalogModel,
    /// Already in the ARNET LLM model folder with exactly this SHA-256.
    pub installed: bool,
    /// Same memory estimate and verdict as the planner uses for imported models.
    pub advice: LocalModelAdvice,
    /// May be downloaded on this computer (not installed, memory known and sufficient).
    pub can_download: bool,
}

pub fn find(id: &str) -> Option<&'static CatalogModel> {
    CATALOG.iter().find(|m| m.id == id)
}

fn as_native(m: &CatalogModel) -> NativeModel {
    NativeModel {
        name: m.file.into(),
        sha256: m.sha256.into(),
        size_bytes: m.size,
        registered_at: String::new(),
        verified_at_import: false,
        license_acknowledged: false,
    }
}

pub fn entries(hw: &Hardware, installed: &[NativeModel], runtime_ready: bool) -> Vec<CatalogEntry> {
    CATALOG
        .iter()
        .map(|m| {
            let advice = arnet_llm_planner::classify(&as_native(m), hw, runtime_ready);
            let installed = installed.iter().any(|x| x.name == m.file && x.sha256 == m.sha256);
            let can_download = !installed && matches!(advice.fit, LocalFit::Recommended | LocalFit::Fits | LocalFit::Heavy);
            CatalogEntry { model: *m, installed, advice, can_download }
        })
        .collect()
}

pub fn overview(paths: &Paths) -> Result<Vec<CatalogEntry>, String> {
    let hw = studio_engine::detect(&paths.data_dir);
    let runtime = crate::arnet_llm_install::status(paths);
    Ok(entries(&hw, &arnet_llm_models::list(paths)?, runtime.installed))
}

fn downloads_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("arnet-llm").join("downloads")
}

/// Only pinned Hugging Face downloads: https, an exact 40-character revision, our file name.
fn pinned_url(m: &CatalogModel) -> bool {
    let Some(rest) = m.url.strip_prefix(HF) else { return false };
    let parts: Vec<&str> = rest.split('/').collect();
    parts.len() == 5
        && parts[2] == "resolve"
        && parts[3].len() == 40
        && parts[3].chars().all(|c| c.is_ascii_hexdigit())
        && parts[4] == m.file
}

/// Downloads one catalogue model after an explicit click with licence confirmation, verifies it
/// and registers it like a manual import. Partial downloads resume; a wrong file is deleted.
pub fn download(
    paths: &Paths,
    id: &str,
    license_accepted: bool,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<NativeModel, String> {
    let m = find(id).ok_or("Onbekend model in de ARNET LLM-catalogus")?;
    if !license_accepted {
        return Err(format!("Bevestig eerst dat je de licentie ({}) van {} hebt gelezen", m.license, m.name));
    }
    if !pinned_url(m) {
        return Err("Deze modelbron is niet vastgelegd; download geweigerd".into());
    }
    let entry = overview(paths)?
        .into_iter()
        .find(|e| e.model.id == id)
        .ok_or("Onbekend model in de ARNET LLM-catalogus")?;
    if entry.installed {
        return Err(format!("{} staat al op deze computer", m.name));
    }
    if !entry.can_download {
        return Err(format!("{} past niet op deze computer: {}", m.name, entry.advice.reason));
    }
    fetch_and_register(paths, m, cancel, progress)
}

/// Download (resumable, SHA-256 checked), import (checked again), remove the download, log.
fn fetch_and_register(
    paths: &Paths,
    m: &CatalogModel,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<NativeModel, String> {
    let dir = downloads_dir(paths);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Downloadmap maken: {e}"))?;
    let dest = dir.join(m.file);
    studio_engine::download(m.url, &dest, m.sha256, m.size, cancel, progress)?;
    let imported = arnet_llm_models::import(paths, &dest, m.sha256, true);
    // The verified copy now lives in the model folder (or the import failed): never keep a second copy.
    let _ = std::fs::remove_file(&dest);
    let model = imported?;
    append_log(
        paths,
        crate::agentconfig::USER,
        "ARNET LLM-model gedownload",
        &format!("{} ({}, {}; SHA-256 gecontroleerd)", m.name, m.license, crate::studio::gb(m.size)),
    )?;
    Ok(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_pinned_and_business_friendly() {
        let mut ids = std::collections::HashSet::new();
        for m in CATALOG {
            assert!(ids.insert(m.id), "dubbel id {}", m.id);
            assert!(pinned_url(&m), "{} niet vastgezet", m.id);
            assert_eq!(m.sha256.len(), 64);
            assert!(m.sha256.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
            assert!(m.size > 100_000_000);
            assert!(["Apache-2.0", "MIT"].contains(&m.license), "{}", m.license);
            assert!(m.license_url.starts_with(HF));
            assert!(m.file.ends_with(".gguf"));
        }
    }

    #[test]
    fn demo_backend_has_the_same_catalogue() {
        // CLAUDE.md: mock.ts follows the core. Same files, sources and checksums.
        // Fase 3: mock.ts is opgesplitst; de demo-backend staat nu in lib/mock/ (gedeeld, catalogus, backend).
        let mock = concat!(
            include_str!("../../../apps/command-center/src/lib/mock.ts"),
            include_str!("../../../apps/command-center/src/lib/mock/gedeeld.ts"),
            include_str!("../../../apps/command-center/src/lib/mock/catalogus.ts"),
            include_str!("../../../apps/command-center/src/lib/mock/backend.ts"),
        );
        for m in CATALOG {
            for value in [m.id, m.file, m.url, m.sha256, m.license, m.license_url] {
                assert!(mock.contains(value), "mock.ts mist {value}");
            }
        }
    }

    #[test]
    fn fit_and_installed_state_decide_the_download_button() {
        let small = Hardware { ram_mb: Some(4_096), ..Hardware::default() };
        let big = Hardware { ram_mb: Some(32_768), ..Hardware::default() };
        let unknown = Hardware::default();
        let phi = |hw: &Hardware, have: &[NativeModel]| entries(hw, have, true).into_iter().find(|e| e.model.id == "phi-3-mini").unwrap();
        assert!(!phi(&small, &[]).can_download, "te weinig geheugen");
        assert!(phi(&big, &[]).can_download);
        assert!(!phi(&unknown, &[]).can_download, "onbekend geheugen: niet downloaden");
        let mut have = as_native(find("phi-3-mini").unwrap());
        let installed = phi(&big, std::slice::from_ref(&have));
        assert!(installed.installed && !installed.can_download);
        have.sha256 = "0".repeat(64);
        assert!(!phi(&big, &[have]).installed, "andere inhoud telt niet als geïnstalleerd");
    }

    #[test]
    fn download_needs_licence_known_model_and_pinned_source() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        let stop = AtomicBool::new(false);
        let mut progress = |_: u64, _: u64| {};
        assert!(download(&paths, "qwen2.5-0.5b", false, &stop, &mut progress).unwrap_err().contains("licentie"));
        assert!(download(&paths, "onbekend", true, &stop, &mut progress).unwrap_err().contains("Onbekend"));
        let mut wrong = CATALOG[0];
        wrong.url = "https://example.com/qwen2.5-0.5b-instruct-q4_0.gguf";
        assert!(!pinned_url(&wrong));
        wrong.url = "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/qwen2.5-0.5b-instruct-q4_0.gguf";
        assert!(!pinned_url(&wrong), "een tak (main) is niet vastgezet");
        assert!(!downloads_dir(&paths).exists(), "geen download gestart");
    }

    #[test]
    fn downloaded_model_is_verified_registered_logged_and_not_kept_twice() {
        use crate::youtube::tests::server;
        use sha2::{Digest, Sha256};
        let body = "GGUF-test-model-inhoud".to_string();
        let sha: &'static str = Box::leak(format!("{:x}", Sha256::digest(body.as_bytes())).into_boxed_str());
        let (url, seen) = server(vec![("200 OK", vec![("Content-Type", "application/octet-stream".to_string())], body.clone())]);
        let url: &'static str = Box::leak(format!("{url}/Qwen/x/resolve/abc/test-model.gguf").into_boxed_str());
        let m = CatalogModel { url, size: body.len() as u64, sha256: sha, file: "test-model.gguf", ..CATALOG[0] };
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        let mut last = (0, 0);
        let model = fetch_and_register(&paths, &m, &AtomicBool::new(false), &mut |d, t| last = (d, t)).unwrap();
        assert_eq!((model.name.as_str(), model.sha256.as_str()), ("test-model.gguf", sha));
        assert_eq!(last, (body.len() as u64, body.len() as u64));
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert_eq!(arnet_llm_models::list(&paths).unwrap(), vec![model]);
        assert!(!downloads_dir(&paths).join("test-model.gguf").exists(), "geen tweede kopie");
        let log = crate::store::read_log(&paths, 10).unwrap();
        assert!(log.iter().any(|x| x.action == "ARNET LLM-model gedownload"));

        // Wrong content: deleted, nothing registered.
        let (url2, _) = server(vec![("200 OK", vec![], "GGUF-iets-anders".to_string())]);
        let url2: &'static str = Box::leak(format!("{url2}/x/resolve/abc/fout.gguf").into_boxed_str());
        let bad = CatalogModel { url: url2, file: "fout.gguf", ..m };
        assert!(fetch_and_register(&paths, &bad, &AtomicBool::new(false), &mut |_, _| {}).unwrap_err().contains("Controlegetal"));
        assert_eq!(arnet_llm_models::list(&paths).unwrap().len(), 1);
        assert!(!downloads_dir(&paths).join("fout.gguf").exists());
    }
}
