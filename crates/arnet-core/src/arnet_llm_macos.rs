//! Offline, SHA-256 pinned Apple Silicon llama.cpp CPU archive installer.
//! No network access, no shell, no automatic AI/agent calls.
use crate::{arnet_llm_install as win, store::Paths};
use fs2::FileExt;
use serde::Serialize;
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::Path;

#[cfg(target_os="macos")]
const MAX_ENTRIES: usize = 256;
#[cfg(target_os="macos")]
const MAX_FILE: u64 = 256 * 1024 * 1024;
#[cfg(target_os="macos")]
const MAX_ALL: u64 = 1024 * 1024 * 1024;

#[derive(Serialize)]
struct Manifest {
    release: String,
    archive_name: String,
    archive_sha256: String,
    binary_sha256: String,
    files_sha256: BTreeMap<String,String>,
}

fn sha256(path:&Path)->Result<String,String> {
    let mut f=File::open(path).map_err(|e|e.to_string())?;
    let mut h=Sha256::new();
    let mut buf=[0u8;128*1024];
    loop { let n=f.read(&mut buf).map_err(|e|e.to_string())?; if n==0 {break;} h.update(&buf[..n]); }
    Ok(h.finalize().iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join(""))
}

fn name_allowed(name:&str)->bool {
    !name.is_empty() && name.len()<128 &&
        name.bytes().all(|b|b.is_ascii_alphanumeric() || b==b'.' || b==b'-' || b==b'_')
}
#[cfg(any(test,target_os="macos"))]
fn safe_tar_entry(entry:&str)->bool {
    let trimmed=entry.trim_end_matches('/');
    if trimmed=="." || trimmed=="./" {return true;}
    let path=trimmed.strip_prefix("./").unwrap_or(trimmed);
    !path.starts_with('/') && !path.contains('\\') && !path.contains('\0')
        && path.len()<=256 && !path.split('/').any(|part|part=="." || part==".." || part.is_empty() || !name_allowed(part))
}

#[cfg(target_os="macos")]
fn extract_pinned_tar(snapshot:&Path, staging:&Path, temp_root:&Path)->Result<(),String> {
    use std::os::unix::fs::PermissionsExt;
    let listed=std::process::Command::new("/usr/bin/tar")
        .arg("-tzf").arg(snapshot).output().map_err(|e|format!("tar-bestanden lezen: {e}"))?;
    if !listed.status.success() || listed.stdout.len()>64*1024 {
        return Err("Mac-archief bevat een ongeldige of te lange bestandslijst".into());
    }
    let listing=String::from_utf8(listed.stdout).map_err(|_|"Ongeldige tar-bestandsnamen")?;
    if listing.lines().count()>MAX_ENTRIES || !listing.lines().all(safe_tar_entry) {
        return Err("Mac-archief bevat een onveilig pad".into());
    }
    let expanded=temp_root.join("expanded");
    fs::create_dir(&expanded).map_err(|e|e.to_string())?;
    let extracted=std::process::Command::new("/usr/bin/tar")
        .arg("-xzf").arg(snapshot).arg("-C").arg(&expanded).output()
        .map_err(|e|format!("Mac-tar uitpakken: {e}"))?;
    if !extracted.status.success(){return Err("Mac-archief kon niet worden uitgepakt".into());}
    let canonical=expanded.canonicalize().map_err(|e|e.to_string())?;
    let mut stack=vec![canonical.clone()];
    let mut count=0usize; let mut total=0u64; let mut found=false;
    while let Some(dir)=stack.pop() {
        for entry in fs::read_dir(dir).map_err(|e|e.to_string())? {
            let entry=entry.map_err(|e|e.to_string())?;
            count+=1;
            if count>MAX_ENTRIES {return Err("Mac-archief bevat te veel entries".into());}
            let source=entry.path();
            let metadata=fs::symlink_metadata(&source).map_err(|e|e.to_string())?;
            if metadata.file_type().is_dir() {stack.push(source);continue;}
            if !metadata.file_type().is_symlink() && !metadata.file_type().is_file() {
                return Err("Mac-archief bevat een speciaal bestand".into());
            }
            let resolved=source.canonicalize().map_err(|e|e.to_string())?;
            if !resolved.starts_with(&canonical) || !resolved.is_file() {
                return Err("Mac-symlink verwijst buiten vertrouwd archief".into());
            }
            let name=entry.file_name().into_string().map_err(|_|"Onveilige bestandsnaam")?;
            if !name_allowed(&name) {return Err("Ongeldige Mac-runtimebestandsnaam".into());}
            let used=name=="llama-cli" || name.ends_with(".dylib")
                || name.ends_with(".metallib") || name.ends_with(".metal") || name.ends_with(".so");
            if !used {continue;}
            let len=fs::metadata(&resolved).map_err(|e|e.to_string())?.len();
            total=total.saturating_add(len);
            if len==0 || len>MAX_FILE || total>MAX_ALL {
                return Err("Mac-runtime overschrijdt limiet".into());
            }
            let target=staging.join(&name);
            let input=File::open(&resolved).map_err(|e|e.to_string())?;
            let mut output=OpenOptions::new().create_new(true).write(true).open(&target)
                .map_err(|_|"Dubbel runtimebestand; installatie geweigerd")?;
            let copied=std::io::copy(&mut input.take(MAX_FILE+1),&mut output)
                .map_err(|e|e.to_string())?;
            if copied!=len {return Err("Onvolledig runtimebestand".into());}
            output.sync_all().map_err(|e|e.to_string())?;
            if name=="llama-cli" {
                fs::set_permissions(&target,fs::Permissions::from_mode(0o700))
                    .map_err(|e|e.to_string())?;
                found=true;
            }
        }
    }
    if !found {return Err("De officiële Mac-runtime heeft geen llama-cli".into());}
    Ok(())
}

/// Called only from the explicit Tauri native file chooser. The package is
/// copied and verified BEFORE invoking the OS archive utility.
pub fn install(paths:&Paths,selected:&Path,acknowledged:bool)->Result<win::RuntimeInfo,String> {
    if !acknowledged {return Err("Bevestig eerst de officiële bron en MIT-licentie".into());}
    if !cfg!(all(target_os="macos",target_arch="aarch64")) {
        return Err("Deze runtime vereist macOS Apple Silicon ARM64".into());
    }
    let metadata=fs::symlink_metadata(selected).map_err(|e|format!("Mac-pakket ontbreekt: {e}"))?;
    if !metadata.is_file() || metadata.file_type().is_symlink()
        || selected.file_name().and_then(|s|s.to_str())!=Some(win::MAC_ARM_TGZ)
        || metadata.len()!=win::MAC_ARM_TGZ_SIZE {
        return Err("Selecteer het exacte officiële llama.cpp macOS ARM64 tar.gz-bestand".into());
    }
    let root=paths.data_dir.join("arnet-llm");
    fs::create_dir_all(&root).map_err(|e|e.to_string())?;
    let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.data_dir.join("efficient-ollama.lock")).map_err(|e|e.to_string())?;
    lock.try_lock_exclusive().map_err(|_|"ARNET LLM is bezet; probeer opnieuw")?;
    let bin=root.join("bin"); let manifest=root.join("runtime.json");
    if bin.exists() || manifest.exists() {return Err("Bestaande runtime wordt nooit overschreven".into());}
    let tmp=tempfile::Builder::new().prefix("mac-runtime-").tempdir_in(&root)
        .map_err(|e|e.to_string())?;
    let snapshot=tmp.path().join(win::MAC_ARM_TGZ);
    let input=File::open(selected).map_err(|e|e.to_string())?;
    let mut copy=OpenOptions::new().create_new(true).write(true).open(&snapshot).map_err(|e|e.to_string())?;
    let count=std::io::copy(&mut input.take(win::MAC_ARM_TGZ_SIZE+1),&mut copy)
        .map_err(|e|e.to_string())?;
    if count!=win::MAC_ARM_TGZ_SIZE {return Err("Mac-tar veranderde tijdens kopiëren".into());}
    copy.sync_all().map_err(|e|e.to_string())?;
    if sha256(&snapshot)?!=win::MAC_ARM_TGZ_SHA {return Err("SHA-256 Mac-runtime komt niet overeen".into());}
    let staging=tmp.path().join("bin");
    fs::create_dir(&staging).map_err(|e|e.to_string())?;
    #[cfg(target_os="macos")]
    extract_pinned_tar(&snapshot,&staging,tmp.path())?;
    #[cfg(not(target_os="macos"))]
    return Err("Niet ondersteund besturingssysteem".into());
    #[allow(unreachable_code)]
    {
        let mut hashes=BTreeMap::new();
        for file in fs::read_dir(&staging).map_err(|e|e.to_string())? {
            let file=file.map_err(|e|e.to_string())?;
            let name=file.file_name().into_string().map_err(|_|"Ongeldige bestandsnaam")?;
            if !name_allowed(&name) || !file.file_type().map_err(|e|e.to_string())?.is_file() {
                return Err("Geen regulier Mac-runtimebestand".into());
            }
            hashes.insert(name,sha256(&file.path())?);
        }
        let binary=hashes.get("llama-cli").ok_or("Geen llama-cli na extractie")?.clone();
        let value=Manifest{
            release:win::LLAMA_RELEASE.into(),
            archive_name:win::MAC_ARM_TGZ.into(),
            archive_sha256:win::MAC_ARM_TGZ_SHA.into(),
            binary_sha256:binary,
            files_sha256:hashes,
        };
        let mut temp_manifest=tempfile::NamedTempFile::new_in(&root).map_err(|e|e.to_string())?;
        serde_json::to_writer(temp_manifest.as_file_mut(),&value).map_err(|e|e.to_string())?;
        temp_manifest.as_file_mut().sync_all().map_err(|e|e.to_string())?;
        fs::rename(&staging,&bin).map_err(|e|e.to_string())?;
        if let Err(e)=temp_manifest.persist_noclobber(&manifest) {
            let _=fs::remove_dir_all(&bin);
            return Err(format!("Mac-installatieregister: {}",e.error));
        }
        drop(lock);
        let status=win::status(paths);
        if !status.installed {return Err("Mac-runtime is niet volledig vertrouwd".into());}
        Ok(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tar_paths_fail_closed() {
        for bad in ["../evil","/tmp/cli","./../bad","bin//lib.dylib","../../bad","folder/./bad"] {
            assert!(!safe_tar_entry(bad),"{bad}");
        }
        for good in ["./","bin/llama-cli","./bin/libllama.dylib","ggml-metal.metal"] {
            assert!(safe_tar_entry(good),"{good}");
        }
    }
    #[test]
    fn refuses_invalid_archives_without_touching_runtime() {
        let d=tempfile::tempdir().unwrap();
        let paths=Paths { config_dir:d.path().join("c"),data_dir:d.path().join("d") };
        assert!(install(&paths,&d.path().join("missing.tar.gz"),false).is_err());
        assert!(!win::status(&paths).installed);
    }
}
