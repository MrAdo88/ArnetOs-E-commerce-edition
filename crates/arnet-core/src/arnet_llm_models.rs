//! ARNET LLM: verified, offline GGUF import and read-only model inventory.
//!
//! The user must choose a local file, supply a SHA-256 from a trusted source,
//! and confirm that they have checked the model's license. ARNET does not
//! download, execute, or implicitly route agent tasks to imported weights.
//! Integrity (checksum) does NOT prove provenance, safety or license terms.

use crate::store::Paths;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MAX_GGUF_BYTES: u64 = 256 * 1024 * 1024 * 1024;
const MIN_GGUF_BYTES: u64 = 8;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeModel {
    pub name: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub registered_at: String,
    /// The file was SHA-256 verified at import; actual inference rechecks it.
    pub verified_at_import: bool,
    /// A license acceptance is NOT a determination of commercial rights.
    pub license_acknowledged: bool,
}

fn model_name(name: &str) -> bool {
    name.len() > 5 && name.len() <= 128
        && name.ends_with(".gguf")
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
}

fn sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn models_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("arnet-llm").join("models")
}

fn manifest_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.json"))
}

/// Only read registered models that are regular files in our managed folder.
/// We do not rehash every multi-GB model on page refresh; generation rechecks
/// its content against the exact saved digest before starting the backend.
pub fn list(paths: &Paths) -> Result<Vec<NativeModel>, String> {
    let dir = models_dir(paths);
    if !dir.exists() { return Ok(Vec::new()); }
    let canonical_dir = dir.canonicalize().map_err(|e| format!("ARNET LLM map: {e}"))?;
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("ARNET LLM map lezen: {e}"))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") { continue; }
        if entry.file_type().map_err(|e| e.to_string())?.is_symlink() { continue; }
        if !entry.file_type().map_err(|e| e.to_string())?.is_file() { continue; }
        let record: NativeModel = match fs::read(&path).ok()
            .filter(|b| b.len() <= 4096)
            .and_then(|b| serde_json::from_slice(&b).ok()) {
                Some(r) => r,
                None => continue,
            };
        if !model_name(&record.name) || !sha256(&record.sha256)
            || !record.verified_at_import || !record.license_acknowledged
            || manifest_path(&dir, &record.name) != path { continue; }
        let model = dir.join(&record.name);
        let metadata = match fs::symlink_metadata(&model) { Ok(m) => m, Err(_) => continue };
        if !metadata.is_file() || metadata.file_type().is_symlink()
            || metadata.len() != record.size_bytes { continue; }
        if !model.canonicalize().ok().is_some_and(|p| p.starts_with(&canonical_dir)) { continue; }
        out.push(record);
    }
    out.sort_by(|a,b| a.name.cmp(&b.name));
    Ok(out)
}

/// Verify an explicitly selected file and copy into managed storage via a
/// same-filesystem temporary file. SHA-256 is calculated while copying.
/// Never overwrite an installed model or accept a symlink as source.
pub fn import(paths: &Paths, selected: &Path, expected_sha256: &str, license_accepted: bool) -> Result<NativeModel, String> {
    if !license_accepted {
        return Err("Controleer en accepteer eerst de modellicentie van de oorspronkelijke aanbieder".into());
    }
    if !sha256(expected_sha256) {
        return Err("Geef de SHA-256 van de officiële modelbron (64 hextekens)".into());
    }
    let name = selected.file_name().and_then(|x| x.to_str())
        .ok_or("Modelbestandsnaam ontbreekt")?;
    if !model_name(name) {
        return Err("Selecteer één GGUF-bestand met een veilige bestandsnaam".into());
    }
    let selected_meta = fs::symlink_metadata(selected)
        .map_err(|e| format!("Geselecteerd model niet bereikbaar: {e}"))?;
    if !selected_meta.is_file() || selected_meta.file_type().is_symlink() {
        return Err("ARNET LLM accepteert alleen normale GGUF-bestanden, geen symlinks".into());
    }
    if !(MIN_GGUF_BYTES..=MAX_GGUF_BYTES).contains(&selected_meta.len()) {
        return Err("GGUF-bestand is leeg of te groot (maximum 256 GiB)".into());
    }
    let dir = models_dir(paths);
    fs::create_dir_all(&dir).map_err(|e| format!("ARNET LLM modelmap maken: {e}"))?;
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.data_dir.join("arnet-llm").join("models.lock"))
        .map_err(|e| format!("ARNET LLM importlock: {e}"))?;
    lock.try_lock_exclusive().map_err(|_| "Een ander ARNET-proces importeert al een model".to_string())?;
    let target = dir.join(name);
    let metadata_target = manifest_path(&dir, name);
    if target.exists() || metadata_target.exists() {
        return Err("Dit model is al geïmporteerd; bestaande bestanden worden nooit overschreven".into());
    }
    let mut source = File::open(selected).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(&dir)
        .map_err(|e| format!("Tijdelijk modelbestand: {e}"))?;
    let mut hash = Sha256::new();
    let mut header = [0u8; 4];
    source.read_exact(&mut header).map_err(|_| "Ongeldig GGUF-bestand".to_string())?;
    if &header != b"GGUF" { return Err("Ongeldig GGUF-bestand: GGUF-header ontbreekt".into()); }
    hash.update(header);
    temp.write_all(&header).map_err(|e| e.to_string())?;
    let mut total = 4u64;
    let mut buf = [0u8; 128 * 1024];
    loop {
        let size = source.read(&mut buf).map_err(|e| e.to_string())?;
        if size == 0 { break; }
        total = total.saturating_add(size as u64);
        if total > MAX_GGUF_BYTES { return Err("GGUF-bestand overschrijdt 256 GiB".into()); }
        hash.update(&buf[..size]);
        temp.write_all(&buf[..size]).map_err(|e| e.to_string())?;
    }
    if total != selected_meta.len() { return Err("Het GGUF-bestand veranderde tijdens het kopiëren".into()); }
    let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join("");
    if actual != expected_sha256.to_ascii_lowercase() {
        return Err("SHA-256 komt niet overeen met de officiële bron; import geannuleerd".into());
    }
    temp.as_file_mut().sync_all().map_err(|e| format!("GGUF synchroniseren: {e}"))?;
    let entry = NativeModel {
        name: name.to_owned(), sha256: actual, size_bytes: total,
        registered_at: chrono::Utc::now().to_rfc3339(),
        verified_at_import: true, license_acknowledged: true,
    };
    let mut manifest = tempfile::NamedTempFile::new_in(&dir).map_err(|e| e.to_string())?;
    serde_json::to_writer(manifest.as_file_mut(), &entry).map_err(|e| e.to_string())?;
    manifest.as_file_mut().sync_all().map_err(|e| e.to_string())?;
    temp.persist_noclobber(&target)
        .map_err(|e| format!("Model niet opgeslagen (bestaat mogelijk al): {}",e.error))?;
    if let Err(e) = manifest.persist_noclobber(&metadata_target) {
        let _ = fs::remove_file(&target);
        return Err(format!("Modelregistratie mislukt (modelimport teruggedraaid): {}", e.error));
    }
    // The OS releases the lock on all exits. Never silently trigger inference.
    drop(lock);
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        (dir,paths)
    }
    fn digest(bytes: &[u8]) -> String {
        let mut h = Sha256::new();h.update(bytes);
        h.finalize().iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join("")
    }
    #[test]
    fn imports_and_lists_valid_verified_gguf_without_any_network() {
        let (dir,p) = fixture();
        let source = dir.path().join("model-q4.gguf");
        let bytes = b"GGUFtest_model_payload";
        fs::write(&source,bytes).unwrap();
        assert!(list(&p).unwrap().is_empty());
        let item = import(&p,&source,&digest(bytes),true).unwrap();
        assert_eq!(item.name,"model-q4.gguf");
        assert_eq!(item.size_bytes,bytes.len() as u64);
        assert_eq!(list(&p).unwrap(),vec![item]);
        assert!(import(&p,&source,&digest(bytes),true).unwrap_err().contains("al geïmporteerd"));
    }
    #[test]
    fn rejects_bad_hash_bad_magic_and_unapproved_license() {
        let (dir,p) = fixture();
        let source = dir.path().join("m.gguf");
        fs::write(&source,b"GGUFtestdata").unwrap();
        assert!(import(&p,&source,&"a".repeat(64),true).is_err());
        assert!(import(&p,&source,&digest(b"GGUFtestdata"),false).is_err());
        assert!(list(&p).unwrap().is_empty());
        fs::write(&source,b"WRNGtestdata").unwrap();
        assert!(import(&p,&source,&digest(b"WRNGtestdata"),true).is_err());
        assert!(list(&p).unwrap().is_empty());
    }
    #[test]
    fn rejects_bad_names_and_invalid_manifest() {
        let (dir,p) = fixture();
        let bad = dir.path().join("bad space.gguf");
        fs::write(&bad,b"GGUFsample").unwrap();
        assert!(import(&p,&bad,&digest(b"GGUFsample"),true).is_err());
        let models = models_dir(&p);
        fs::create_dir_all(&models).unwrap();
        fs::write(models.join("evil.gguf.json"),b"not json").unwrap();
        assert!(list(&p).unwrap().is_empty());
    }
    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_and_outside_registry_records() {
        use std::os::unix::fs::symlink;
        let (dir,p)=fixture();
        let model=dir.path().join("actual.gguf");
        fs::write(&model,b"GGUFtestdata").unwrap();
        let link=dir.path().join("link.gguf");
        symlink(&model,&link).unwrap();
        assert!(import(&p,&link,&digest(b"GGUFtestdata"),true).is_err());
        let item=import(&p,&model,&digest(b"GGUFtestdata"),true).unwrap();
        let target=models_dir(&p).join(&item.name);
        fs::remove_file(&target).unwrap();
        symlink(&model,&target).unwrap();
        assert!(list(&p).unwrap().is_empty());
    }
}
