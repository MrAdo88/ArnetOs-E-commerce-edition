//! B506 (vervolg B441/B460): The Mule v0.4 echt aan een lokale Ollama toevoegen, met het gemeten bestand (geen nagebootste server).
//!
//! ```sh
//! ARNET_MULE_GGUF=/pad/naar/mule-v0.4-q4_k_m.gguf cargo test --test mule_toevoegen -- --ignored --nocapture
//! ```
//! Optioneel `ARNET_LIVE_OLLAMA_URL` (standaard http://127.0.0.1:11434). Schrijft alleen naar die Ollama.

use arnet_core::ollama_beheer::{eigen_model_toevoegen, status, MULE};
use arnet_core::store::Paths;

#[test]
#[ignore = "vraagt een lokale Ollama en het Mule v0.4-bestand (ARNET_MULE_GGUF)"]
fn mule_toevoegen_aan_echte_ollama() {
    let Ok(pad) = std::env::var("ARNET_MULE_GGUF") else {
        eprintln!("ARNET_MULE_GGUF niet gezet: overgeslagen");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let d = tempfile::tempdir().unwrap();
    let paths = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
    let mut stappen = Vec::new();
    let naam = eigen_model_toevoegen(&paths, &url, &MULE, std::path::Path::new(&pad), &mut |s| stappen.push(s.to_string())).unwrap();
    println!("toegevoegd: {naam}; stappen: {stappen:?}");
    assert!(status(&url).models.iter().any(|m| m.name == naam), "{naam} staat nu in Ollama");
}
