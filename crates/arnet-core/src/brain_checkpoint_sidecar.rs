//! V56 checkpoint persistence: keyring holds a tiny authenticated digest/sequence
//! pointer, full signed public checkpoint lives in an immutable file OUTSIDE
//! SQLite and ARNET data backups. No network, production key or user data.
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::{Path, PathBuf}};
#[cfg(unix)]
use std::fs::OpenOptions;

pub(super) const MAX_ANCHOR_BYTES: usize = 512; // Below Windows' 2560-byte credential cap.
const PROTOCOL: &str = "arnet.brain.checkpoint.anchor.v1";
const SIDECAR_DIR: &str = "brain-checkpoint-proofs";
const MAX_STORED_PROOF: usize = 128 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Anchor {
    protocol: String,
    sequence: u64,
    key_id: String,
    proof_sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proof {
    key_id: String,
    raw_manifest_b64: String,
    signature_ed25519_b64: String,
}

fn valid_key_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 100
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn valid_digest(digest: &str) -> bool {
    digest.len() == 64
        && digest.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn directory(root: &Path, create: bool) -> Result<PathBuf, String> {
    let dir = root.join(SIDECAR_DIR);
    if create {
        fs::create_dir_all(&dir)
            .map_err(|_| "Kan checkpointbewijs-map niet aanmaken".to_string())?;
    }
    let meta = fs::symlink_metadata(&dir)
        .map_err(|_| "Checkpointbewijs-map niet beschikbaar".to_string())?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err("Ongeldige of omgeleide checkpointbewijs-map".into());
    }
    #[cfg(unix)]
    if create {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
            .map_err(|_| "Checkpointbewijs-map kan niet privé worden gemaakt".to_string())?;
    }
    Ok(dir)
}

fn proof_path(dir: &Path, digest: &str) -> Result<PathBuf, String> {
    if !valid_digest(digest) {
        return Err("Ongeldige digest in checkpoint-anker".into());
    }
    Ok(dir.join(format!("{digest}.signed")))
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|_| "Ondertekend checkpointbewijs ontbreekt".to_string())?;
    if !meta.is_file() || meta.file_type().is_symlink()
        || meta.len() > MAX_STORED_PROOF as u64 {
        return Err("Ongeldig, te groot of omgeleid checkpointbewijs".into());
    }
    let contents = fs::read(path)
        .map_err(|_| "Ondertekend checkpointbewijs is onleesbaar".to_string())?;
    if contents.len() > MAX_STORED_PROOF {
        return Err("Checkpointbewijs overschrijdt groottebeperking".into());
    }
    Ok(contents)
}

/// Prepare immutable proof bytes FIRST. Caller publishes the small returned
/// anchor in the OS keyring only after this function succeeds. If a process
/// stops before the keyring write, the old anchor still points to the old
/// proof. The new file is a harmless orphan, not an accepted checkpoint.
pub(super) fn prepare_proof(
    root: &Path, key_id: &str, raw: &[u8], signature: &[u8], sequence: u64,
) -> Result<String, String> {
    if !valid_key_id(key_id) || raw.is_empty() || raw.len() > 64 * 1024
        || signature.len() != 64 || sequence == 0 {
        return Err("Ongeldige gegevens voor checkpoint-opslag".into());
    }
    let proof = Proof {
        key_id: key_id.into(),
        raw_manifest_b64: base64::engine::general_purpose::STANDARD.encode(raw),
        signature_ed25519_b64: base64::engine::general_purpose::STANDARD.encode(signature),
    };
    let data = serde_json::to_vec(&proof).map_err(|e| e.to_string())?;
    if data.len() > MAX_STORED_PROOF {
        return Err("Ondertekend checkpoint is te groot".into());
    }
    let digest = hash(&data);
    let dir = directory(root, true)?;
    let target = proof_path(&dir, &digest)?;
    if target.exists() {
        if read_limited(&target)? != data {
            return Err("Bestaand checkpointbewijs komt niet overeen".into());
        }
    } else {
        // NamedTempFile creates a fresh random, non-symlink temporary file
        // within the SAME directory. fsync before no-clobber publication.
        let mut temp = tempfile::NamedTempFile::new_in(&dir)
            .map_err(|_| "Checkpoint tijdelijke opslag mislukt".to_string())?;
        temp.write_all(&data)
            .map_err(|_| "Checkpointbewijs schrijven mislukt".to_string())?;
        temp.as_file().sync_all()
            .map_err(|_| "Checkpointbewijs synchroniseren mislukt".to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            temp.as_file().set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|_| "Checkpointbewijs-permissies instellen mislukt".to_string())?;
        }
        match temp.persist_noclobber(&target) {
            Ok(_) => {},
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
                if read_limited(&target)? != data {
                    return Err("Conflicterend checkpointbewijs gevonden".into());
                }
            }
            Err(_) => return Err("Checkpointbewijs publiceren mislukt".into()),
        }
        // Ensure the directory entry is persistent where supported.
        #[cfg(unix)]
        OpenOptions::new().read(true).open(&dir)
            .and_then(|f| f.sync_all())
            .map_err(|_| "Checkpointbewijs-map synchroniseren mislukt".to_string())?;
    }
    let anchor = Anchor {
        protocol: PROTOCOL.into(), sequence, key_id: key_id.into(),
        proof_sha256: digest,
    };
    let compact = serde_json::to_string(&anchor).map_err(|e| e.to_string())?;
    if compact.len() > MAX_ANCHOR_BYTES {
        return Err("Compact checkpoint-anker overschrijdt OS-limiet".into());
    }
    Ok(compact)
}

/// The credential is the authenticated high-watermark; the sidecar itself is
/// never trusted. Hash, Ed25519 signature and signed sequence are independently
/// checked by the caller before anything is admitted to public-cache reads.
pub(super) fn load_proof(
    root: &Path, raw_anchor: &str,
) -> Result<(String, Vec<u8>, Vec<u8>, u64), String> {
    if raw_anchor.len() > MAX_ANCHOR_BYTES {
        return Err("OS checkpoint-anker is te groot".into());
    }
    let anchor: Anchor = serde_json::from_str(raw_anchor)
        .map_err(|_| "OS checkpoint-anker is ongeldig".to_string())?;
    if anchor.protocol != PROTOCOL || anchor.sequence == 0
        || !valid_key_id(&anchor.key_id) || !valid_digest(&anchor.proof_sha256) {
        return Err("OS checkpoint-anker heeft ongeldige velden".into());
    }
    let dir = directory(root, false)?;
    let path = proof_path(&dir, &anchor.proof_sha256)?;
    let data = read_limited(&path)?;
    if hash(&data) != anchor.proof_sha256 {
        return Err("Checkpointbewijs wijkt af van veilig OS-anker".into());
    }
    let proof: Proof = serde_json::from_slice(&data)
        .map_err(|_| "Ondertekend checkpointbewijs is beschadigd".to_string())?;
    if proof.key_id != anchor.key_id {
        return Err("Checkpoint-uitgever komt niet overeen met OS-anker".into());
    }
    let raw = base64::engine::general_purpose::STANDARD
        .decode(proof.raw_manifest_b64)
        .map_err(|_| "Checkpointmanifest is beschadigd".to_string())?;
    let signature = base64::engine::general_purpose::STANDARD
        .decode(proof.signature_ed25519_b64)
        .map_err(|_| "Checkpointhandtekening is beschadigd".to_string())?;
    if raw.len() > 64 * 1024 || signature.len() != 64 {
        return Err("Onjuiste grootte van ondertekend checkpoint".into());
    }
    Ok((anchor.key_id, raw, signature, anchor.sequence))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_four_kib_manifest_uses_credential_anchor_below_windows_limit() {
        let dir = tempfile::tempdir().unwrap();
        let raw = vec![b'a'; 64 * 1024];
        let sig = vec![7u8; 64];
        let anchor = prepare_proof(dir.path(), "test-key", &raw, &sig, 333).unwrap();
        assert!(anchor.len() < MAX_ANCHOR_BYTES);
        assert!(anchor.len() < 2560);
        let (key, loaded, loaded_sig, seq) = load_proof(dir.path(), &anchor).unwrap();
        assert_eq!(key, "test-key");
        assert_eq!(loaded, raw);
        assert_eq!(loaded_sig, sig);
        assert_eq!(seq, 333);
    }

    #[test]
    fn interrupted_before_keyring_update_keeps_original_anchor_valid() {
        let dir = tempfile::tempdir().unwrap();
        let old = prepare_proof(dir.path(), "test", b"old signed proof", &[1u8; 64], 1).unwrap();
        // Simulate a crash after a new sidecar is durable but BEFORE its
        // compact anchor is committed to the OS credential store.
        let _orphan = prepare_proof(dir.path(), "test", b"new signed proof", &[2u8; 64], 2).unwrap();
        let (_, raw, _, seq) = load_proof(dir.path(), &old).unwrap();
        assert_eq!(raw, b"old signed proof");
        assert_eq!(seq, 1);
    }

    #[test]
    fn tampered_or_missing_sidecar_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let anchor = prepare_proof(dir.path(), "test", b"truth", &[1u8; 64], 3).unwrap();
        let parsed: Anchor = serde_json::from_str(&anchor).unwrap();
        let path = proof_path(&dir.path().join(SIDECAR_DIR), &parsed.proof_sha256).unwrap();
        fs::write(&path, b"changed").unwrap();
        assert!(load_proof(dir.path(), &anchor).is_err());
        fs::remove_file(path).unwrap();
        assert!(load_proof(dir.path(), &anchor).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn redirecting_sidecar_through_a_symlink_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let anchor = prepare_proof(dir.path(), "test", b"original", &[1u8; 64], 5).unwrap();
        let parsed: Anchor = serde_json::from_str(&anchor).unwrap();
        let path = proof_path(&dir.path().join(SIDECAR_DIR), &parsed.proof_sha256).unwrap();
        let backup = dir.path().join("original-evidence");
        fs::rename(&path, &backup).unwrap();
        std::os::unix::fs::symlink(&backup, &path).unwrap();
        assert!(load_proof(dir.path(), &anchor).is_err());
    }

    #[test]
    fn malformed_or_path_traversal_anchor_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load_proof(dir.path(), "{\"protocol\":\"wrong\"}").is_err());
        assert!(prepare_proof(dir.path(), "../bad", b"a", &[2u8; 64], 1).is_err());
        assert!(load_proof(dir.path(), &"a".repeat(MAX_ANCHOR_BYTES + 1)).is_err());
    }
}
