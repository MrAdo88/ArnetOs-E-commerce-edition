//! Opt-in macOS Apple Silicon runtime importer for an exactly pinned upstream
//! llama.cpp b12038 archive. No networking, shell, extraction to user-selected
//! directories, runtime invocation, or GPU enablement.
//!
//! A streaming gzip+TAR parser writes ONLY llama-cli and .dylib components to
//! private staging. Symbolic links in upstream archives become regular file
//! copies of targets in that same staging directory, never filesystem symlinks.

use crate::arnet_llm_install::{self as common, Installed, MAC_ARM64_SHA, MAC_ARM64_SIZE, MAC_ARM64_TAR};
use crate::store::Paths;
use flate2::read::GzDecoder;
use fs2::FileExt;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

const BLOCK: usize = 512;
const MAX_ENTRIES: usize = 512;
const MAX_SINGLE_FILE: u64 = 256 * 1024 * 1024;
const MAX_TOTAL_SIZE: u64 = 1024 * 1024 * 1024;
const MAX_COMPONENTS: usize = 256;

fn field(bytes: &[u8]) -> Result<String, String> {
    let end=bytes.iter().position(|c| *c==0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..end]).map(|s|s.to_string())
        .map_err(|_|"TAR bevat ongeldige bestandsnamen".into())
}
fn octal(bytes: &[u8]) -> Result<u64,String> {
    let end=bytes.iter().position(|b| *b==0).unwrap_or(bytes.len());
    let trimmed=std::str::from_utf8(&bytes[..end]).map_err(|_|"Ongeldige TAR-getallen")?.trim();
    if trimmed.is_empty() {return Ok(0);}
    if !trimmed.bytes().all(|x| (b'0'..=b'7').contains(&x)) {
        return Err("Ongeldige TAR-octale grootte".into());
    }
    u64::from_str_radix(trimmed,8).map_err(|_|"TAR-grootte is te groot".into())
}
fn valid_path(name:&str) -> Option<&str> {
    let normalized=name.strip_prefix("./").unwrap_or(name);
    if normalized.starts_with('/') || normalized.contains('\\') || normalized.contains('\0')
        || normalized.contains(':') {return None;}
    let trimmed=normalized.trim_end_matches('/');
    let parts:Vec<&str>=trimmed.split('/').collect();
    if parts.len()>16 || parts.iter().any(|p|p.is_empty()||*p=="."||*p=="..") {return None;}
    let last=*parts.last()?;
    if !last.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.'||b==b'_'||b==b'-') {
        return None;
    }
    Some(last)
}
fn selected(name:&str)->bool { name=="llama-cli" || name.ends_with(".dylib") }
fn record_regular(
    stream:&mut impl Read,
    bytes:u64,
    output:&Path,
)->Result<(),String> {
    let mut file=OpenOptions::new().write(true).create_new(true).open(output)
        .map_err(|_|"Dubbel of ongeldig runtimebestand")?;
    let count=io::copy(&mut stream.take(bytes),&mut file)
        .map_err(|e|format!("TAR-component schrijven: {e}"))?;
    if count!=bytes {return Err("Onvolledig TAR-component".into());}
    file.sync_all().map_err(|e|e.to_string())
}
/// Process all entries; only selected *regular* CLI/dylib files are written.
/// Header checksums, names, size limits, and no unsafe filesystem extraction.
pub(crate) fn extract_verified_tar(archive:&Path,staging:&Path)->Result<String,String> {
    let gz=GzDecoder::new(File::open(archive).map_err(|e|e.to_string())?);
    let mut stream=io::BufReader::new(gz);
    let mut aliases=BTreeMap::<String,String>::new();
    let mut total=0u64;
    let mut count=0usize;
    loop {
        let mut header=[0u8;BLOCK];
        stream.read_exact(&mut header).map_err(|e|format!("TAR-header ontbreekt: {e}"))?;
        if header.iter().all(|x|*x==0) {break;}
        count+=1;
        if count>MAX_ENTRIES {return Err("Onverwacht veel TAR-bestanden".into());}
        let checksum=octal(&header[148..156])?;
        let mut actual=0u64;
        for (i,b) in header.iter().enumerate() {
            actual+=if (148..156).contains(&i) {32} else {*b as u64};
        }
        if checksum!=actual {return Err("TAR-header checksum klopt niet".into());}
        let name=field(&header[0..100])?;
        let prefix=field(&header[345..500])?;
        let full=if prefix.is_empty(){name}else{format!("{prefix}/{name}")};
        // PAX metadata records are skipped: they are never installed.
        // Only the physical validated USTAR member name is ever trusted.
        let kind=header[156];
        let filename=if full=="."||full=="./" {None} else {valid_path(&full)};
        if filename.is_none() && full!="." && full!="./" {
            return Err("TAR-bestand heeft onveilig pad".into());
        }
        let size=octal(&header[124..136])?;
        if size>MAX_SINGLE_FILE {return Err("TAR-onderdeel overschrijdt limiet".into());}
        total=total.checked_add(size).ok_or("TAR-grootte is ongeldig")?;
        if total>MAX_TOTAL_SIZE {return Err("TAR-archief is te groot".into());}
        if let Some(base)=filename {
            if selected(base) {
                if kind==b'0' || kind==0 {
                    if size==0 {return Err("Lege runtimecomponent".into());}
                    if aliases.contains_key(base) {return Err("Dubbele TAR-component".into());}
                    record_regular(&mut stream,size,&staging.join(base))?;
                } else if kind==b'2' || kind==b'1' {
                    // Upstream .dylib version aliases are materialized as
                    // regular copies. Only plain same-directory basenames.
                    let target=field(&header[157..257])?;
                    if valid_path(&target)!=Some(target.as_str()) || !selected(&target)
                        || base==target || staging.join(base).exists()
                        || aliases.insert(base.to_string(),target).is_some() {
                        return Err("Onveilige of dubbele TAR-bibliotheekkoppeling".into());
                    }
                } else {
                    return Err("Onverwacht runtimecomponenttype in TAR".into());
                }
            } else if !matches!(kind,0|b'0'|b'5'|b'2'|b'1'|b'x'|b'g') {
                return Err("Onverwacht TAR-bestandstype".into());
            }
        }
        // Regular selected entry above already consumed its payload.
        if filename.is_none() || !filename.is_some_and(selected)
            || !matches!(kind,0|b'0') {
            let drained=io::copy(&mut stream.by_ref().take(size),&mut io::sink())
                .map_err(|e|format!("TAR lezen: {e}"))?;
            if drained!=size {return Err("Onvolledig TAR-archief".into());}
        }
        let pad=(BLOCK as u64-size%BLOCK as u64)%BLOCK as u64;
        let drained=io::copy(&mut stream.by_ref().take(pad),&mut io::sink())
            .map_err(|e|e.to_string())?;
        if drained!=pad {return Err("TAR-padding is onvolledig".into());}
    }
    // Resolve only same-directory library aliases, no symlink on disk.
    for _ in 0..MAX_COMPONENTS {
        if aliases.is_empty(){break;}
        let mut progress=false;
        let pending=aliases.clone();
        for (alias,target) in pending {
            let from=staging.join(&target);
            if !from.is_file(){continue;}
            let to=staging.join(&alias);
            fs::copy(from,&to).map_err(|e|format!("Bibliotheekalias: {e}"))?;
            aliases.remove(&alias);
            progress=true;
        }
        if !progress {return Err("TAR-bibliotheekkoppeling mist doelbestand".into());}
    }
    if !aliases.is_empty() {return Err("TAR-bibliotheekaliassen zijn cyclisch".into());}
    let cli=staging.join("llama-cli");
    if !cli.is_file() {return Err("Geen llama-cli in goedgekeurd TAR-archief".into());}
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms=fs::metadata(&cli).map_err(|e|e.to_string())?.permissions();
        perms.set_mode(0o700);
        fs::set_permissions(&cli,perms).map_err(|e|e.to_string())?;
    }
    common::hex_file(&cli)
}

/// Explicit user-selected immutable artifact. Can run ONLY on Apple Silicon.
/// The existing native-engine cross-process lock is held through installation.
pub fn install_macos_arm64(paths:&Paths,archive:&Path,acknowledged:bool)
    ->Result<common::RuntimeInfo,String>
{
    if !acknowledged {return Err("Bevestig de officiële bron en MIT-licentie".into());}
    if !cfg!(all(target_os="macos",target_arch="aarch64")) {
        return Err("Dit pakket is alleen toegestaan op macOS Apple Silicon".into());
    }
    let meta=fs::symlink_metadata(archive).map_err(|e|format!("TAR-pakket: {e}"))?;
    if !meta.is_file()||meta.file_type().is_symlink()
        || archive.file_name().and_then(|n|n.to_str())!=Some(MAC_ARM64_TAR)
        || meta.len()!=MAC_ARM64_SIZE {
        return Err("Selecteer uitsluitend het officiële macOS ARM64 TAR.GZ-pakket".into());
    }
    let dir=common::root(paths);
    fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(paths.data_dir.join("efficient-ollama.lock"))
        .map_err(|e|format!("ARNET LLM lock: {e}"))?;
    lock.try_lock_exclusive().map_err(|_|"Een andere AI-taak is actief; installatie geweigerd")?;
    let destination=dir.join("bin");
    let manifest=dir.join("runtime.json");
    if destination.exists()||manifest.exists() {
        return Err("De bestaande runtime wordt nooit stilzwijgend overschreven".into());
    }
    let temp=tempfile::Builder::new().prefix("mac-runtime-").tempdir_in(&dir)
        .map_err(|e|e.to_string())?;
    let snapshot=temp.path().join(MAC_ARM64_TAR);
    let mut dest=OpenOptions::new().create_new(true).write(true).open(&snapshot)
        .map_err(|e|e.to_string())?;
    let input=File::open(archive).map_err(|e|e.to_string())?;
    let length=io::copy(&mut input.take(MAC_ARM64_SIZE+1),&mut dest)
        .map_err(|e|e.to_string())?;
    if length!=MAC_ARM64_SIZE {return Err("Het pakket veranderde tijdens het kopiëren".into());}
    dest.sync_all().map_err(|e|e.to_string())?;
    if common::hex_file(&snapshot)?!=MAC_ARM64_SHA {
        return Err("Ongeldige SHA-256: officiële macOS-binary niet vertrouwd".into());
    }
    let stage=temp.path().join("bin");
    fs::create_dir(&stage).map_err(|e|e.to_string())?;
    let cli_digest=extract_verified_tar(&snapshot,&stage)?;
    let files_sha256=common::hash_runtime_files(&stage)?;
    let installed=Installed {
        release:common::LLAMA_RELEASE.into(),archive_name:MAC_ARM64_TAR.into(),
        archive_sha256:MAC_ARM64_SHA.into(),binary_sha256:cli_digest,
        files_sha256
    };
    let mut json=tempfile::NamedTempFile::new_in(&dir).map_err(|e|e.to_string())?;
    serde_json::to_writer(json.as_file_mut(),&installed).map_err(|e|e.to_string())?;
    json.as_file_mut().sync_all().map_err(|e|e.to_string())?;
    fs::rename(&stage,&destination).map_err(|e|format!("Runtime-installatie: {e}"))?;
    if let Err(e)=json.persist_noclobber(&manifest) {
        let _=fs::remove_dir_all(&destination);
        return Err(format!("Manifest opslaan: {}",e.error));
    }
    drop(lock);
    let info=common::status(paths);
    if !info.installed {return Err("Runtimeintegriteit werd niet bevestigd".into());}
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn tar_head(name:&str,kind:u8,size:u64,link:&str)->[u8;BLOCK] {
        let mut h=[0u8;BLOCK];
        h[..name.len()].copy_from_slice(name.as_bytes());
        let sizes=format!("{size:011o}\0");
        h[124..136].copy_from_slice(sizes.as_bytes());
        h[156]=kind;
        h[157..157+link.len()].copy_from_slice(link.as_bytes());
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        h[148..156].fill(b' ');
        let sum:u64=h.iter().map(|b|*b as u64).sum();
        let field=format!("{sum:06o}\0 ");
        h[148..156].copy_from_slice(field.as_bytes());
        h
    }
    fn archive(path:&Path, entries:&[(&str,u8,&[u8],&str)]) {
        use flate2::{write::GzEncoder,Compression};
        let mut g=GzEncoder::new(File::create(path).unwrap(),Compression::fast());
        for &(name,kind,data,link) in entries {
            g.write_all(&tar_head(name,kind,data.len() as u64,link)).unwrap();
            g.write_all(data).unwrap();
            let pad=(BLOCK-data.len()%BLOCK)%BLOCK;
            g.write_all(&vec![0u8;pad]).unwrap();
        }
        g.write_all(&[0u8;BLOCK*2]).unwrap();
        g.finish().unwrap();
    }
    #[test]
    fn extracts_regular_cli_and_flattens_safe_dylib_alias() {
        let d=tempfile::tempdir().unwrap();
        let archive_file=d.path().join("ok.tar.gz");
        archive(&archive_file,&[
            ("build/bin/llama-cli",b'0',b"test executable",""),
            ("build/bin/libggml.0.dylib",b'0',b"test dynamic library",""),
            ("build/bin/libggml.dylib",b'2',b"","libggml.0.dylib"),
        ]);
        let stage=d.path().join("bin");
        fs::create_dir(&stage).unwrap();
        assert_eq!(extract_verified_tar(&archive_file,&stage).unwrap(),common::hex_file(&stage.join("llama-cli")).unwrap());
        assert_eq!(fs::read(stage.join("libggml.dylib")).unwrap(),b"test dynamic library");
        assert!(common::hash_runtime_files(&stage).is_ok());
        #[cfg(unix)]
        assert!(!fs::symlink_metadata(stage.join("libggml.dylib")).unwrap().file_type().is_symlink());
    }
    #[test]
    fn rejects_traversal_dangling_alias_and_corrupt_checksum() {
        let d=tempfile::tempdir().unwrap();
        let archive_file=d.path().join("test.tar.gz");
        let stage=d.path().join("stage");
        fs::create_dir(&stage).unwrap();
        archive(&archive_file,&[("../llama-cli",b'0',b"bad","")]);
        assert!(extract_verified_tar(&archive_file,&stage).is_err());
        archive(&archive_file,&[
            ("bin/llama-cli",b'0',b"legitimate",""),
            ("bin/libmissing.dylib",b'2',b"","libnope.dylib")
        ]);
        assert!(extract_verified_tar(&archive_file,&stage).is_err());
        archive(&archive_file,&[("bin/llama-cli",b'0',b"legitimate","")]);
        let mut bytes=fs::read(&archive_file).unwrap();
        // Corrupt the gzip footer, forcing a fail-closed read.
        *bytes.last_mut().unwrap()^=0xff;
        fs::write(&archive_file,bytes).unwrap();
        assert!(extract_verified_tar(&archive_file,&stage).is_err());
    }
}
