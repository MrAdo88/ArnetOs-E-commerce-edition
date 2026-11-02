//! ARNET LLM pinned native runtime installer (Windows x64 and macOS ARM64 CPU).
//!
//! No automatic download: the user obtains the immutable GitHub release ZIP,
//! checks the publisher, and explicitly selects the archive in the desktop
//! file picker. The archive digest is pinned in this source, not supplied by
//! the UI. Linux and hardware-accelerated builds remain future release gates.
//! SHA-256 verifies bytes against the reviewed manifest, not code safety.

use crate::store::Paths;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const LLAMA_RELEASE: &str = "b12038";
pub const RELEASE_PAGE: &str = "https://github.com/ggml-org/llama.cpp/releases/tag/b12038";
const WIN_CPU_ZIP: &str = "llama-b12038-bin-win-cpu-x64.zip";
const WIN_CPU_ZIP_SIZE: u64 = 24_582_705;
const WIN_CPU_ZIP_SHA: &str = "e5446ab68d5c84daf0da925c815074d89766bafb28db520947e76878a8e06b72";
pub(crate) const MAC_ARM64_TAR: &str = "llama-b12038-bin-macos-arm64.tar.gz";
pub(crate) const MAC_ARM64_SIZE: u64 = 16_513_855;
pub(crate) const MAC_ARM64_SHA: &str = "29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322";
const MAX_FILES: usize = 256;
const MAX_TOTAL_UNPACKED: u64 = 1024 * 1024 * 1024;
const MAX_SINGLE_FILE: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeInfo {
    pub installed: bool,
    pub supported: bool,
    pub release: String,
    pub platform: String,
    pub archive_name: String,
    pub archive_sha256: String,
    pub binary_sha256: Option<String>,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Installed {
    pub(crate) release: String,
    pub(crate) archive_name: String,
    pub(crate) archive_sha256: String,
    pub(crate) binary_sha256: String,
    /// All executable and shared-library hashes; absent components fail closed.
    pub(crate) files_sha256: BTreeMap<String, String>,
}

fn supported() -> bool {
    cfg!(all(target_os = "windows", target_arch = "x86_64"))
        || cfg!(all(target_os = "macos", target_arch = "aarch64"))
}
fn archive_spec() -> (&'static str, u64, &'static str) {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        (MAC_ARM64_TAR,MAC_ARM64_SIZE,MAC_ARM64_SHA)
    } else {
        (WIN_CPU_ZIP,WIN_CPU_ZIP_SIZE,WIN_CPU_ZIP_SHA)
    }
}
fn cli_name() -> &'static str {
    if cfg!(windows) { "llama-cli.exe" } else { "llama-cli" }
}
fn platform() -> &'static str {
    if cfg!(target_os = "windows") {
        if cfg!(target_arch = "x86_64") { "windows-x64" } else { "windows-other" }
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") { "macos-arm64" } else { "macos-other" }
    }
    else if cfg!(target_os = "linux") { "linux" }
    else { "other" }
}
pub(crate) fn root(paths: &Paths) -> PathBuf { paths.data_dir.join("arnet-llm") }

pub(crate) fn hex_file(file: &Path) -> Result<String, String> {
    let mut f=File::open(file).map_err(|e| format!("Pakket openen: {e}"))?;
    let mut hasher=Sha256::new();
    let mut buf=[0u8;128 * 1024];
    loop {
        let n=f.read(&mut buf).map_err(|e| format!("Hash lezen: {e}"))?;
        if n==0 {break;}
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|v|format!("{v:02x}")).collect::<Vec<_>>().join(""))
}


/// Audit every installed runtime file, not only the entrypoint: Windows loads
/// DLLs from the executable directory. Refuse missing, extra, symlinked or
/// modified components even when llama-cli.exe itself is unchanged.
fn audit_installed_files(bin: &Path, expected: &BTreeMap<String,String>) -> Result<(),String> {
    if expected.is_empty() || !expected.contains_key(cli_name()) || expected.len()>MAX_FILES {
        return Err("Onvolledig runtime-manifest".into());
    }
    let mut found=0usize;
    for entry in fs::read_dir(bin).map_err(|e|format!("Runtime-bestanden lezen: {e}"))? {
        let entry=entry.map_err(|e|e.to_string())?;
        let name=entry.file_name().into_string().map_err(|_|"Onveilige runtimebestandsnaam")?;
        if simple_name(&name)!=Some(name.as_str()) {
            return Err("Onveilige runtimebestandsnaam".into());
        }
        let metadata=fs::symlink_metadata(entry.path()).map_err(|e|e.to_string())?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err("Niet-regulier runtimebestand".into());
        }
        let wanted=expected.get(&name).ok_or("Onbekend bestand in de runtime-map")?;
        if wanted.len()!=64 || !wanted.bytes().all(|c|c.is_ascii_hexdigit())
            || hex_file(&entry.path())?.as_str()!=wanted {
            return Err(format!("Runtime-onderdeel {name} is gewijzigd"));
        }
        found+=1;
    }
    if found!=expected.len() { return Err("Ontbrekend runtimebestand".into()); }
    Ok(())
}

pub(crate) fn hash_runtime_files(bin: &Path) -> Result<BTreeMap<String,String>,String> {
    let mut hashes=BTreeMap::new();
    for entry in fs::read_dir(bin).map_err(|e|e.to_string())? {
        let entry=entry.map_err(|e|e.to_string())?;
        let name=entry.file_name().into_string().map_err(|_|"Ongeldige runtimebestandsnaam")?;
        if simple_name(&name)!=Some(name.as_str()) {
            return Err("Ongeldige runtimebestandsnaam".into());
        }
        if !entry.file_type().map_err(|e|e.to_string())?.is_file() {
            return Err("Onverwacht bestand in runtime".into());
        }
        hashes.insert(name,hex_file(&entry.path())?);
    }
    audit_installed_files(bin,&hashes)?;
    Ok(hashes)
}

pub fn status(paths: &Paths) -> RuntimeInfo {
    let base=root(paths);
    let manifest=base.join("runtime.json");
    let executable=base.join("bin").join(cli_name());
    let (archive_name,_,archive_sha)=archive_spec();
    let mut state=RuntimeInfo {
        installed:false, supported:supported(), release:LLAMA_RELEASE.into(),
        platform:platform().into(), archive_name:archive_name.into(),
        archive_sha256:archive_sha.into(), binary_sha256:None,
        message:"Nog geen goedgekeurde ARNET LLM-runtime geïnstalleerd".into(),
    };
    if !supported() {
        state.message="Native runtimepakket-installatie voor dit platform wordt nog gevalideerd. De GGUF-bibliotheek blijft beschikbaar.".into();
        return state;
    }
    // Manifest files are untrusted input: enforce the limit *before* reading
    // all bytes to avoid a malicious multi-gigabyte JSON file.
    let bytes=match File::open(&manifest) {
        Ok(file) => {
            let mut b=Vec::new();
            match file.take(4097).read_to_end(&mut b) {
                Ok(_) if b.len()<=4096 => b,
                _ => return state,
            }
        }
        Err(_) => return state,
    };
    let info:Installed=match serde_json::from_slice(&bytes) {Ok(x)=>x,Err(_)=>return state};
    if info.release!=LLAMA_RELEASE||info.archive_name!=archive_name||info.archive_sha256!=archive_sha {return state;}
    let executable_path=match executable.canonicalize(){Ok(p)=>p,Err(_)=>return state};
    let bin_root=match base.join("bin").canonicalize(){Ok(p)=>p,Err(_)=>return state};
    if !executable_path.starts_with(&bin_root) {return state;}
    if !fs::symlink_metadata(&executable).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()){return state;}
    if info.files_sha256.get(cli_name()) != Some(&info.binary_sha256)
        || audit_installed_files(&bin_root,&info.files_sha256).is_err() {
        state.message="ARNET LLM-runtime is veranderd; installatie is niet meer vertrouwd".into();
        return state;
    }
    state.installed=true;
    state.binary_sha256=Some(info.binary_sha256);
    state.message="Geverifieerde lokale llama.cpp CPU-runtime geïnstalleerd. Handmatige GGUF-proefrun beschikbaar wanneer het model past.".into();
    state
}

fn simple_name(name: &str) -> Option<&str> {
    if name.contains('\\') || name.contains('\0') {return None;}
    let parts:Vec<&str>=name.split('/').filter(|s|!s.is_empty()).collect();
    if parts.is_empty()||parts.iter().any(|s|*s=="."||*s==".."||s.contains(':')){return None;}
    let basename=*parts.last()?;
    if basename.is_empty()||!basename.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.'||b==b'-'||b==b'_'){return None;}
    Some(basename)
}

/// Extract just llama-cli.exe and dependent *.dll files from a **verified**
/// upstream ZIP into an untrusted staging directory, with strict limits.
/// Reject symlinks, duplicate basenames, archive traversal and oversized
/// output; never execute code here.
fn extract_checked_zip(archive: &Path, staging: &Path) -> Result<String,String> {
    let source=File::open(archive).map_err(|e|format!("ZIP openen: {e}"))?;
    let mut zip=zip::ZipArchive::new(source).map_err(|e|format!("Ongeldig ZIP-pakket: {e}"))?;
    if zip.len()>MAX_FILES{return Err("Onverwacht veel ZIP-bestanden".into());}
    let mut sum=0u64;
    let mut found=false;
    for i in 0..zip.len() {
        let entry=zip.by_index(i).map_err(|e|format!("ZIP-bestand lezen: {e}"))?;
        // Check *all* names, including entries we do not install.
        let archive_name=entry.name().map_err(|e|format!("ZIP-bestandsnaam lezen: {e}"))?.into_owned();
        if simple_name(&archive_name).is_none(){return Err("Onveilig pad in ZIP-archief".into());}
        if entry.is_dir(){continue;}
        let mode=entry.unix_mode().unwrap_or(0o100644);
        if (mode&0o170000)==0o120000 {return Err("Symbolische koppeling in runtimearchief".into());}
        let name=simple_name(&archive_name).ok_or("Onveilig pakketbestand")?.to_string();
        if !(name=="llama-cli.exe"||name.to_ascii_lowercase().ends_with(".dll")) {continue;}
        let n=entry.size();
        sum=sum.saturating_add(n);
        if n==0 || n>MAX_SINGLE_FILE || sum>MAX_TOTAL_UNPACKED {
            return Err("Runtime-archief overschrijdt de veilige uitpaklimiet".into());
        }
        let dest=staging.join(&name);
        let mut output=OpenOptions::new().create_new(true).write(true).open(&dest)
            .map_err(|_|"Dubbele of ongeldige runtimebestandnaam in archief")?;
        let amount=std::io::copy(&mut entry.take(MAX_SINGLE_FILE+1),&mut output)
            .map_err(|e|format!("Uitpakken mislukt: {e}"))?;
        if amount!=n {return Err("Runtimearchief was onvolledig".into());}
        output.sync_all().map_err(|e|format!("Runtimebestand schrijven: {e}"))?;
        if name=="llama-cli.exe" {found=true;}
    }
    if !found{return Err("Officiële runtime bevat geen llama-cli.exe".into());}
    hex_file(&staging.join("llama-cli.exe"))
}

/// Install a user-selected archive only if its bytes match the pinned digest.
/// The caller must have used the native file picker and explicit confirmation.
/// No download, network call, paid provider or inference happens here.
pub fn install_windows_cpu(paths:&Paths,archive:&Path,acknowledged:bool)->Result<RuntimeInfo,String> {
    if !acknowledged{return Err("Bevestig eerst dat je het officiële pakket en de MIT-licentie hebt gecontroleerd".into());}
    if !supported(){return Err("Deze pakketversie ondersteunt voorlopig alleen Windows x64".into());}
    let meta=fs::symlink_metadata(archive).map_err(|e|format!("Pakket niet gevonden: {e}"))?;
    if !meta.is_file()||meta.file_type().is_symlink(){return Err("Selecteer een normaal ZIP-bestand (geen symlink)".into());}
    if archive.file_name().and_then(|n|n.to_str())!=Some(WIN_CPU_ZIP)||meta.len()!=WIN_CPU_ZIP_SIZE {
        return Err("Selecteer het exact goedgekeurde llama.cpp Windows x64 CPU-pakket".into());
    }
    // Hash the archive *after* copying it to private staging. This avoids
    // extracting a changed source file after a successful earlier check.
    let dir=root(paths);
    fs::create_dir_all(&dir).map_err(|e|format!("Runtime-map: {e}"))?;
    // Shared with both the native runner and the optional Ollama adapter.
    let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.data_dir.join("efficient-ollama.lock"))
        .map_err(|e|format!("Runtime lock: {e}"))?;
    lock.try_lock_exclusive().map_err(|_|"Een andere ARNET LLM-taak is actief; probeer opnieuw")?;
    let destination=dir.join("bin");
    let manifest_path=dir.join("runtime.json");
    if destination.exists()||manifest_path.exists(){
        return Err("De runtime-map bestaat al: ARNET LLM overschrijft geen eerdere installatie".into());
    }
    let scratch=tempfile::Builder::new().prefix("runtime-import-").tempdir_in(&dir)
        .map_err(|e|format!("Tijdelijke installatiemap: {e}"))?;
    let staging=scratch.path().join("bin");
    fs::create_dir_all(&staging).map_err(|e|format!("Stagingmap: {e}"))?;
    let snapshot=scratch.path().join(WIN_CPU_ZIP);
    let original=File::open(archive).map_err(|e|format!("ZIP openen: {e}"))?;
    let mut trusted=OpenOptions::new().write(true).create_new(true).open(&snapshot)
        .map_err(|e|format!("ZIP veilig kopiëren: {e}"))?;
    let copied=std::io::copy(&mut original.take(WIN_CPU_ZIP_SIZE+1),&mut trusted)
        .map_err(|e|format!("ZIP kopiëren: {e}"))?;
    if copied!=WIN_CPU_ZIP_SIZE {
        return Err("ZIP is veranderd of onvolledig tijdens import".into());
    }
    trusted.sync_all().map_err(|e|format!("ZIP synchroniseren: {e}"))?;
    if hex_file(&snapshot)?!=WIN_CPU_ZIP_SHA {
        return Err("Officiële SHA-256 klopt niet; installatie geweigerd".into());
    }
    let binary_sha256=extract_checked_zip(&snapshot,&staging)?;
    let files_sha256=hash_runtime_files(&staging)?;
    let installed=Installed{
        release:LLAMA_RELEASE.into(),archive_name:WIN_CPU_ZIP.into(),
        archive_sha256:WIN_CPU_ZIP_SHA.into(),binary_sha256,files_sha256,
    };
    let mut json=tempfile::NamedTempFile::new_in(&dir).map_err(|e|e.to_string())?;
    serde_json::to_writer(json.as_file_mut(),&installed).map_err(|e|e.to_string())?;
    json.as_file_mut().sync_all().map_err(|e|e.to_string())?;
    fs::rename(&staging,&destination).map_err(|e|format!("Runtime niet geïnstalleerd: {e}"))?;
    if let Err(e)=json.persist_noclobber(&manifest_path){
        let _=fs::remove_dir_all(&destination);
        return Err(format!("Installatieregister niet opgeslagen: {}",e.error));
    }
    drop(lock);
    let result=status(paths);
    if !result.installed {
        return Err("De geïnstalleerde runtime is niet volledig geverifieerd".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn paths() -> (tempfile::TempDir,Paths) {
        let dir=tempfile::tempdir().unwrap();
        let paths=Paths{config_dir:dir.path().join("config"),data_dir:dir.path().join("data")};
        (dir,paths)
    }
    fn package(archive:&Path,filename:&str,payload:&[u8]) {
        let f=File::create(archive).unwrap();
        let mut writer=zip::ZipWriter::new(f);
        writer.start_file(filename,zip::write::SimpleFileOptions::default()).unwrap();
        writer.write_all(payload).unwrap();
        writer.finish().unwrap();
    }
    #[test]
    fn rejects_untrusted_or_wrong_platform_archives() {
        let (d,paths)=paths();
        let archive=d.path().join(WIN_CPU_ZIP);
        package(&archive,"bin/llama-cli.exe",b"fake_binary");
        assert!(install_windows_cpu(&paths,&archive,false).is_err());
        assert!(install_windows_cpu(&paths,&archive,true).is_err());
        assert!(!status(&paths).installed);
    }
    #[test]
    fn extracts_approved_structure_to_private_staging_without_execution() {
        let (d,_)=paths();
        let archive=d.path().join("fixture.zip");
        package(&archive,"build/bin/llama-cli.exe",b"fake_binary");
        let stage=d.path().join("stage");
        fs::create_dir(&stage).unwrap();
        let hash=extract_checked_zip(&archive,&stage).unwrap();
        assert_eq!(hash,hex_file(&stage.join("llama-cli.exe")).unwrap());
    }
    #[test]
    fn rejects_path_traversal_and_missing_cli() {
        let (d,_)=paths();
        let archive=d.path().join("evil.zip");
        package(&archive,"../llama-cli.exe",b"payload");
        let stage=d.path().join("stage");
        fs::create_dir(&stage).unwrap();
        assert!(extract_checked_zip(&archive,&stage).is_err());
        let archive=d.path().join("empty.zip");
        package(&archive,"build/bin/llama-server.exe",b"payload");
        assert!(extract_checked_zip(&archive,&stage).is_err());
    }
    #[test]
    fn runtime_audit_refuses_changed_dll_or_missing_or_extra_file() {
        let (d,_)=paths();
        let bin=d.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("llama-cli.exe"),b"mock exe").unwrap();
        fs::write(bin.join("ggml.dll"),b"original dll").unwrap();
        let approved=hash_runtime_files(&bin).unwrap();
        assert!(audit_installed_files(&bin,&approved).is_ok());
        fs::write(bin.join("ggml.dll"),b"tampered dll").unwrap();
        assert!(audit_installed_files(&bin,&approved).is_err());
        fs::write(bin.join("ggml.dll"),b"original dll").unwrap();
        fs::write(bin.join("extra.dll"),b"unknown").unwrap();
        assert!(audit_installed_files(&bin,&approved).is_err());
        fs::remove_file(bin.join("extra.dll")).unwrap();
        fs::remove_file(bin.join("ggml.dll")).unwrap();
        assert!(audit_installed_files(&bin,&approved).is_err());
    }
    #[test]
    fn runtime_audit_refuses_incomplete_manifest() {
        let (d,_)=paths();
        let bin=d.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("llama-cli.exe"),b"mock exe").unwrap();
        assert!(audit_installed_files(&bin,&BTreeMap::new()).is_err());
    }
    #[test]
    fn status_rejects_modified_or_unregistered_binary() {
        let (_d,p)=paths();
        assert!(!status(&p).installed);
        let dir=root(&p);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join("bin").join("llama-cli.exe"),b"unsigned").unwrap();
        assert!(!status(&p).installed);
    }
}
