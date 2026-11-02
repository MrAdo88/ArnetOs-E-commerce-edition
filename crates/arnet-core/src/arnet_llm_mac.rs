//! Explicit offline installation of SHA-256-pinned llama.cpp b12038 on macOS ARM64.
//! A real Mac acceptance test must pass before user rollout. No auto-download,
//! GPU acceleration, API access, model selection or agent routing is enabled.
//!
//! This module does NOT extract an archive into the host filesystem directly:
//! a verified private archive snapshot is read with macOS system tar -xO,
//! and only an allowlisted CLI + dependent dylibs are copied to private staging.

use crate::arnet_llm_install::{RuntimeInfo, LLAMA_RELEASE};
use crate::store::Paths;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const MAC_ARCHIVE_NAME: &str = "llama-b12038-bin-macos-arm64.tar.gz";
pub const MAC_ARCHIVE_SIZE: u64 = 16_513_855;
pub const MAC_ARCHIVE_SHA256: &str = "29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322";
const MAX_ENTRIES: usize = 256;
const MAX_LISTING_BYTES: usize = 256 * 1024;
const MAX_SINGLE_FILE: u64 = 128 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Deserialize, Serialize)]
struct Manifest {
    release: String,
    archive_name: String,
    archive_sha256: String,
    binary_sha256: String,
    files_sha256: BTreeMap<String, String>,
}

fn supported() -> bool {
    cfg!(all(target_os = "macos", target_arch = "aarch64"))
}
fn root(paths: &Paths) -> PathBuf { paths.data_dir.join("arnet-llm") }
fn sha256_file(path: &Path) -> Result<String, String> {
    let mut input=File::open(path).map_err(|e|format!("Bestand niet leesbaar: {e}"))?;
    let mut digest=Sha256::new();
    let mut buf=[0u8;128 * 1024];
    loop {
        let n=input.read(&mut buf).map_err(|e|format!("Hash lezen: {e}"))?;
        if n==0 {break;}
        digest.update(&buf[..n]);
    }
    Ok(format!("{:x}",digest.finalize()))
}
fn safe_component(value: &str) -> bool {
    !value.is_empty() && value.len()<=128
        && value.bytes().all(|x|x.is_ascii_alphanumeric()||matches!(x,b'.'|b'_'|b'-'))
        && value!="." && value!=".." && !value.contains("..")
}
/// Return a safe, flat output name or None for a non-runtime archive entry.
fn selected_name(name: &str) -> Result<Option<String>,String> {
    if name=="./" || name=="." {return Ok(None);}
    let stripped=name.strip_prefix("./").unwrap_or(name);
    if stripped.starts_with('/') || stripped.contains('\\') || stripped.contains('\0') {
        return Err("Onveilig absoluut archiefpad".into());
    }
    let components:Vec<&str>=stripped.trim_end_matches('/').split('/').collect();
    if components.is_empty()||components.iter().any(|c|!safe_component(c)) {
        return Err("Onveilig pad in het officiële archief".into());
    }
    if stripped.ends_with('/') {return Ok(None);}
    let flat=components.last().ok_or("Ongeldige pakketnaam")?;
    if *flat=="llama-cli" || flat.ends_with(".dylib") {
        return Ok(Some((*flat).into()));
    }
    Ok(None)
}
fn sha_matches(value: &str) -> bool {
    value.len()==64 && value.bytes().all(|b|b.is_ascii_hexdigit())
}
fn inspect_files(bin: &Path, manifest: &BTreeMap<String,String>) -> Result<(), String> {
    if manifest.is_empty() || manifest.len()>MAX_ENTRIES || !manifest.contains_key("llama-cli") {
        return Err("Onvolledig macOS-runtime-register".into());
    }
    let mut count=0usize;
    for entry in fs::read_dir(bin).map_err(|e|e.to_string())? {
        let entry=entry.map_err(|e|e.to_string())?;
        let name=entry.file_name().into_string().map_err(|_|"Onveilige macOS-runtimebestandsnaam")?;
        if !safe_component(&name) {return Err("Onveilig runtimebestand".into());}
        let meta=fs::symlink_metadata(entry.path()).map_err(|e|e.to_string())?;
        if !meta.is_file() || meta.file_type().is_symlink(){return Err("Runtime bevat link of map".into());}
        let expected=manifest.get(&name).ok_or("Onbekend bestand in runtime-map")?;
        if !sha_matches(expected) || sha256_file(&entry.path())? != *expected {
            return Err(format!("macOS-runtimebestand {name} is gewijzigd"));
        }
        count+=1;
    }
    if count!=manifest.len(){return Err("macOS-runtimebestanden ontbreken".into());}
    Ok(())
}
fn hashes(dir: &Path) -> Result<BTreeMap<String,String>,String> {
    let mut map=BTreeMap::new();
    for file in fs::read_dir(dir).map_err(|e|e.to_string())? {
        let file=file.map_err(|e|e.to_string())?;
        let name=file.file_name().into_string().map_err(|_|"Onveilige bestandsnaam")?;
        if !safe_component(&name) || !file.file_type().map_err(|e|e.to_string())?.is_file() {
            return Err("Runtimebestand is geen regulier bestand".into());
        }
        if map.insert(name,sha256_file(&file.path())?).is_some(){return Err("Dubbel runtimebestand".into());}
    }
    inspect_files(dir,&map)?;
    Ok(map)
}

/// Never checks the network. Re-hash every loaded .dylib and CLI on status.
pub fn status_mac(paths:&Paths) -> RuntimeInfo {
    let mut state=RuntimeInfo {
        installed:false,supported:supported(),release:LLAMA_RELEASE.into(),
        platform:"macos-arm64".into(),archive_name:MAC_ARCHIVE_NAME.into(),
        archive_sha256:MAC_ARCHIVE_SHA256.into(),binary_sha256:None,
        message:"Geen gecontroleerde macOS ARM64-runtime geïnstalleerd".into(),
    };
    if !supported() {
        state.message="macOS ARM64-installer niet ondersteund op dit apparaat".into();
        return state;
    }
    let base=root(paths);
    let bin=base.join("bin");
    let file=match File::open(base.join("runtime.json")) {Ok(x)=>x,Err(_)=>return state};
    // Cap untrusted manifest bytes before parsing.
    let mut bytes=Vec::new();
    if file.take(4097).read_to_end(&mut bytes).is_err()||bytes.len()>4096 {return state;}
    let m:Manifest=match serde_json::from_slice(&bytes){Ok(x)=>x,Err(_)=>return state};
    if m.release!=LLAMA_RELEASE || m.archive_name!=MAC_ARCHIVE_NAME
        || m.archive_sha256!=MAC_ARCHIVE_SHA256 || m.files_sha256.get("llama-cli")!=Some(&m.binary_sha256) {
        return state;
    }
    let canonical=match bin.canonicalize(){Ok(x)=>x,Err(_)=>return state};
    let cli=bin.join("llama-cli");
    let actual=match cli.canonicalize(){Ok(x)=>x,Err(_)=>return state};
    if !actual.starts_with(&canonical) {return state;}
    if inspect_files(&bin,&m.files_sha256).is_err() {
        state.message="Een macOS-runtimebibliotheek is gewijzigd; installatie niet vertrouwd".into();
        return state;
    }
    state.installed=true;
    state.binary_sha256=Some(m.binary_sha256);
    state.message="Geverifieerde macOS ARM64-runtime aanwezig (CPU-proefrun beschikbaar)".into();
    state
}
/// macOS llama.cpp packages include *symlink aliases* for dylib versions.
/// Resolve only aliases to other explicitly selected, safe archive names;
/// never ask tar to create or dereference a filesystem symlink.
fn archive_symlinks(archive:&Path, selected:&[(String,String)]) -> Result<BTreeMap<String,String>,String> {
    let output=Command::new("tar").arg("-tvzf").arg(archive)
        .output().map_err(|e|format!("tar metadata: {e}"))?;
    if !output.status.success() || output.stdout.len()>MAX_LISTING_BYTES*4 {
        return Err("Tar-bestandsmetadata ongeldig of te groot".into());
    }
    let text=std::str::from_utf8(&output.stdout).map_err(|_|"Ongeldige tar-bestandsmetadata")?;
    let mut out=BTreeMap::new();
    for (entry,flat) in selected {
        for line in text.lines() {
            if !line.starts_with('l') {continue;}
            let Some((prefix,target))=line.rsplit_once(" -> ") else {continue;};
            if !prefix.ends_with(entry) {continue;}
            let target=target.strip_prefix("./").unwrap_or(target);
            if !safe_component(target) {
                return Err("Een dylib-link wijst buiten de veilige runtime-bestanden".into());
            }
            if out.insert(flat.clone(),target.to_string()).is_some() {
                return Err("Dubbele dylib-link in het archief".into());
            }
        }
    }
    Ok(out)
}
fn resolve_selected<'a>(
    requested: &'a str, chosen: &'a [(String,String)],
    links:&BTreeMap<String,String>
) -> Result<&'a str,String> {
    let mut flat=requested;
    for _ in 0..MAX_ENTRIES {
        let Some(to)=links.get(flat) else {
            return chosen.iter().find(|(_,name)|name==flat)
                .map(|(path,_)|path.as_str())
                .ok_or_else(||"Ontbrekend dylib-bestand".into());
        };
        if !safe_component(to) {return Err("Onveilige dylib-link".into());}
        if !chosen.iter().any(|(_,name)|name==to) {
            return Err("Dylib-link verwijst naar een niet-goedgekeurd archiefbestand".into());
        }
        flat=to.as_str();
    }
    Err("Cyclische dylib-link in macOS-pakket".into())
}

/// Use system tar only as a decompressor/streamer. Never allow it to write
/// filesystem paths: copy -xO stdout into our own create_new() flat files.
fn extract_allowlisted(archive:&Path, staging:&Path) -> Result<String,String> {
    let list=Command::new("tar").arg("-tzf").arg(archive)
        .stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
        .map_err(|e|format!("macOS tar niet beschikbaar: {e}"))?;
    let mut listing=Vec::new();
    let mut child=list;
    let stdout=child.stdout.take().ok_or("tar listing zonder uitvoer")?;
    let n=stdout.take(MAX_LISTING_BYTES as u64+1)
        .read_to_end(&mut listing).map_err(|e|e.to_string())?;
    if n>MAX_LISTING_BYTES {let _=child.kill();let _=child.wait();return Err("Te veel tar-bestanden".into());}
    if !child.wait().map_err(|e|e.to_string())?.success(){return Err("Onleesbaar tar.gz-pakket".into());}
    let listing=std::str::from_utf8(&listing).map_err(|_|"Niet-UTF8 pad in pakket")?;
    let entries:Vec<&str>=listing.lines().collect();
    if entries.is_empty()||entries.len()>MAX_ENTRIES{return Err("Ongeldig aantal macOS-pakketbestanden".into());}
    let mut chosen=Vec::new();
    let mut unique=BTreeMap::new();
    for name in entries {
        if let Some(flat)=selected_name(name)? {
            if unique.insert(flat.clone(),()).is_some() {
                return Err("Dubbele dynamische bibliotheek in macOS-pakket".into());
            }
            chosen.push((name.to_owned(),flat));
        }
    }
    if !unique.contains_key("llama-cli") || chosen.len()>MAX_ENTRIES {
        return Err("Het officiële macOS-pakket bevat geen unieke llama-cli".into());
    }
    let links=archive_symlinks(archive,&chosen)?;
    let mut sum=0u64;
    for (_,flat) in &chosen {
        let source=resolve_selected(flat,&chosen,&links)?;
        let mut tar=Command::new("tar").args(["-xzOf"])
            .arg(archive).arg(source)
            .stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
            .map_err(|e|format!("macOS archiefbestand uitpakken: {e}"))?;
        let stdout=tar.stdout.take().ok_or("Geen tar uitvoer")?;
        let dst=staging.join(flat);
        let mut out=OpenOptions::new().write(true).create_new(true).open(&dst)
            .map_err(|e|format!("Runtimebestand niet veilig te openen: {e}"))?;
        let count=std::io::copy(&mut stdout.take(MAX_SINGLE_FILE+1),&mut out)
            .map_err(|e|format!("Runtimebestand streamen: {e}"))?;
        if count==0 || count>MAX_SINGLE_FILE || sum.saturating_add(count)>MAX_TOTAL_BYTES {
            let _=tar.kill();let _=tar.wait();
            return Err(format!("Runtime-bestand {flat} is leeg of te groot".to_string()));
        }
        if !tar.wait().map_err(|e|e.to_string())?.success() {
            return Err("Runtime-archiefbestand is niet correct uitgepakt".into());
        }
        sum+=count;
        out.sync_all().map_err(|e|e.to_string())?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bin=staging.join("llama-cli");
        let mut perms=fs::metadata(&bin).map_err(|e|e.to_string())?.permissions();
        perms.set_mode(0o700);
        fs::set_permissions(bin,perms).map_err(|e|e.to_string())?;
    }
    sha256_file(&staging.join("llama-cli"))
}

/// User-picked official tar.gz only. No overwrite or network use.
pub fn install_mac(paths:&Paths,archive:&Path,acknowledged:bool)->Result<RuntimeInfo,String>{
    if !acknowledged {return Err("Bevestig eerst de bron en MIT-licentie van het pakket".into());}
    if !supported() {return Err("Deze macOS-installatie vereist Apple Silicon ARM64".into());}
    let meta=fs::symlink_metadata(archive).map_err(|e|format!("Pakket niet gevonden: {e}"))?;
    if !meta.is_file()||meta.file_type().is_symlink() {
        return Err("Een normaal tar.gz-bestand is vereist".into());
    }
    if archive.file_name().and_then(|x|x.to_str())!=Some(MAC_ARCHIVE_NAME)
        || meta.len()!=MAC_ARCHIVE_SIZE {
        return Err("Onjuist officieel macOS ARM64-pakket".into());
    }
    let base=root(paths);
    fs::create_dir_all(&base).map_err(|e|e.to_string())?;
    let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.data_dir.join("efficient-ollama.lock")).map_err(|e|e.to_string())?;
    lock.try_lock_exclusive().map_err(|_|"Een andere ARNET LLM-taak is actief")?;
    let bin=base.join("bin");
    let manifest=base.join("runtime.json");
    if bin.exists()||manifest.exists(){return Err("Bestaande installatie wordt niet overschreven".into());}
    let tmp=tempfile::Builder::new().prefix("arnet-mac-installer-").tempdir_in(&base)
        .map_err(|e|e.to_string())?;
    let snapshot=tmp.path().join(MAC_ARCHIVE_NAME);
    let src=File::open(archive).map_err(|e|e.to_string())?;
    let mut target=OpenOptions::new().write(true).create_new(true).open(&snapshot)
        .map_err(|e|e.to_string())?;
    let count=std::io::copy(&mut src.take(MAC_ARCHIVE_SIZE+1),&mut target)
        .map_err(|e|e.to_string())?;
    if count!=MAC_ARCHIVE_SIZE {return Err("Pakket is tijdens de import veranderd".into());}
    target.sync_all().map_err(|e|e.to_string())?;
    if sha256_file(&snapshot)?!=MAC_ARCHIVE_SHA256 {
        return Err("Officiële macOS-release SHA-256 klopt niet; import gestopt".into());
    }
    let staging=tmp.path().join("bin");
    fs::create_dir(&staging).map_err(|e|e.to_string())?;
    let binary_sha256=extract_allowlisted(&snapshot,&staging)?;
    let files_sha256=hashes(&staging)?;
    let saved=Manifest{
        release:LLAMA_RELEASE.into(),archive_name:MAC_ARCHIVE_NAME.into(),
        archive_sha256:MAC_ARCHIVE_SHA256.into(),binary_sha256,files_sha256,
    };
    let mut json=tempfile::NamedTempFile::new_in(&base).map_err(|e|e.to_string())?;
    serde_json::to_writer(json.as_file_mut(),&saved).map_err(|e|e.to_string())?;
    json.as_file_mut().sync_all().map_err(|e|e.to_string())?;
    fs::rename(&staging,&bin).map_err(|e|format!("Runtime installeren: {e}"))?;
    if let Err(e)=json.persist_noclobber(&manifest) {
        let _=fs::remove_dir_all(&bin);
        return Err(format!("Installatieregister niet opslaan: {}",e.error));
    }
    drop(lock);
    let state=status_mac(paths);
    if !state.installed{return Err("macOS-runtime-installatie heeft de nacontrole niet doorstaan".into());}
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_unsafe_tar_paths_and_executables() {
        assert!(selected_name("../llama-cli").is_err());
        assert!(selected_name("/bin/llama-cli").is_err());
        assert!(selected_name("a/../../bin/libggml.dylib").is_err());
        assert!(selected_name("a\\b/llama-cli").is_err());
        assert_eq!(selected_name("./bin/llama-cli").unwrap(),Some("llama-cli".into()));
        assert_eq!(selected_name("lib/libggml.dylib").unwrap(),Some("libggml.dylib".into()));
        assert_eq!(selected_name("scripts/setup.sh").unwrap(),None);
    }
    #[test]
    fn inventory_detects_tampering_of_runtime_dylibs() {
        let dir=tempfile::tempdir().unwrap();
        let bin=dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("llama-cli"),b"mock cli").unwrap();
        fs::write(bin.join("libggml.dylib"),b"original").unwrap();
        let m=hashes(&bin).unwrap();
        assert!(inspect_files(&bin,&m).is_ok());
        fs::write(bin.join("libggml.dylib"),b"tamper").unwrap();
        assert!(inspect_files(&bin,&m).is_err());
        fs::write(bin.join("libggml.dylib"),b"original").unwrap();
        fs::write(bin.join("unknown"),b"unknown").unwrap();
        assert!(inspect_files(&bin,&m).is_err());
        fs::remove_file(bin.join("unknown")).unwrap();
        fs::remove_file(bin.join("llama-cli")).unwrap();
        assert!(inspect_files(&bin,&m).is_err());
    }
    #[test]
    fn cannot_install_wrong_archive_or_platform() {
        let dir=tempfile::tempdir().unwrap();
        let p=Paths{data_dir:dir.path().join("data"),config_dir:dir.path().join("config")};
        let f=dir.path().join(MAC_ARCHIVE_NAME);
        fs::write(&f,b"not a signed official archive").unwrap();
        assert!(install_mac(&p,&f,false).is_err());
        assert!(install_mac(&p,&f,true).is_err());
        assert!(!status_mac(&p).installed);
    }
}
