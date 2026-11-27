//! B346: Dunky echt aan een lokale Ollama toevoegen, met het gemeten bestand (geen nagebootste server).
//!
//! ```sh
//! ARNET_DUNKY_GGUF=/pad/naar/dunky-v0.7-q8_0.gguf cargo test --test dunky_toevoegen -- --ignored --nocapture
//! ```
//! Optioneel `ARNET_LIVE_OLLAMA_URL` (standaard http://127.0.0.1:11434). Schrijft alleen naar die Ollama.

use arnet_core::ollama_beheer::{eigen_model_toevoegen, status, DUNKY};
use arnet_core::store::Paths;

#[test]
#[ignore = "vraagt een lokale Ollama en het Dunky-bestand (ARNET_DUNKY_GGUF)"]
fn dunky_toevoegen_aan_echte_ollama() {
    let Ok(pad) = std::env::var("ARNET_DUNKY_GGUF") else {
        eprintln!("ARNET_DUNKY_GGUF niet gezet: overgeslagen");
        return;
    };
    let url = std::env::var("ARNET_LIVE_OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let d = tempfile::tempdir().unwrap();
    let paths = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
    let mut stappen = Vec::new();
    let naam = eigen_model_toevoegen(&paths, &url, &DUNKY, std::path::Path::new(&pad), &mut |s| stappen.push(s.to_string())).unwrap();
    println!("toegevoegd: {naam}; stappen: {stappen:?}");
    assert!(status(&url).models.iter().any(|m| m.name == naam), "{naam} staat nu in Ollama");
}
