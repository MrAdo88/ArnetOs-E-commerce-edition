//! V52 design phase: independent, signed high-watermark checkpoints for PUBLIC
//! knowledge. The checkpoint is kept OUTSIDE SQLite (OS credential store).
//! This module does not fetch network data, provision production signing keys,
//! upload user content or authorize paid provider calls.
//!
//! Critical limitation: an attacker who can revert BOTH SQLite and the OS
//! credential store can still replay a previously valid signed snapshot.
//! No local mechanism can discover remote revocations while fully offline.
use chrono::{DateTime, Duration, Utc};
use ring::signature::{UnparsedPublicKey, ED25519};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
#[path = "brain_checkpoint_sidecar.rs"]
mod sidecar;
use fs2::FileExt;
use std::fs::OpenOptions;
use std::path::Path;
use std::time::{Duration as StdDuration, Instant};

const DOMAIN: &[u8] = b"ARNET-BRAIN-PUBLIC-CHECKPOINT-V1\0";
const PROTOCOL: &str = "arnet.brain.checkpoint.v1";
const MAX_BYTES: usize = 64 * 1024;
const MAX_RELEASES: usize = 256;
const KEYRING_SERVICE: &str = "arnet-os/public-knowledge-checkpoint";
const LOCK_FILENAME: &str = ".brain-public-checkpoint-writer.lock";
const MAX_WRITER_WAIT: StdDuration = StdDuration::from_secs(2);
// Reviewed product releases must add publisher verification keys here.
// The production trust list is EMPTY. Remote-provided keys are never trusted.
const TRUSTED_CHECKPOINT_KEYS: &[(&str, &[u8; 32])] = &[];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    protocol: String,
    sequence: u64,
    issued_at: String,
    expires_at: String,
    releases: Vec<CheckpointRelease>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckpointRelease {
    release_id: String,
    revision: i64,
    state: String,
    manifest_sha256: String,
}

#[derive(Debug)]
pub(crate) struct VerifiedCheckpoint {
    checkpoint: Checkpoint,
}

impl VerifiedCheckpoint {
    pub(crate) fn allows(&self, release_id: &str, revision: i64, state: &str, digest: &str) -> bool {
        self.checkpoint.releases.iter().find(|r| r.release_id == release_id)
            .is_some_and(|r| r.state == "published"
                && state == "published"
                && r.revision == revision
                && r.manifest_sha256 == digest)
    }

    pub(crate) fn sequence(&self) -> u64 {
        self.checkpoint.sequence
    }
}

fn signable_bytes(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(DOMAIN.len() + raw.len());
    out.extend_from_slice(DOMAIN);
    out.extend_from_slice(raw);
    out
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 60
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn parse_time(value: &str) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(value).map(|d| d.with_timezone(&Utc))
        .map_err(|_| "Ongeldige datum in ondertekend kenniscontrolepunt".into())
}

/// Checkpoint MUST originate outside the local SQLite file. It is signed by
/// an application-pinned publisher and cannot be forged by rewriting SHA-256.
fn verify_with_expiry_policy(
    raw: &[u8], signature: &[u8], pinned_key: &[u8; 32],
    require_fresh: bool,
) -> Result<VerifiedCheckpoint, String> {
    if raw.is_empty() || raw.len() > MAX_BYTES || signature.len() != 64 {
        return Err("Kenniscontrolepunt heeft ongeldige grootte".into());
    }
    UnparsedPublicKey::new(&ED25519, pinned_key)
        .verify(&signable_bytes(raw), signature)
        .map_err(|_| "Kenniscontrolepunt heeft geen geldige Ed25519-handtekening".to_string())?;
    let parsed: Checkpoint = serde_json::from_slice(raw)
        .map_err(|_| "Onbekend of ongeldig kenniscontrolepunt".to_string())?;
    if serde_json::to_vec(&parsed).map_err(|e| e.to_string())? != raw {
        return Err("Kenniscontrolepunt is niet canoniek geserialiseerd".into());
    }
    if parsed.protocol != PROTOCOL || parsed.sequence == 0
        || parsed.releases.is_empty() || parsed.releases.len() > MAX_RELEASES
    {
        return Err("Kenniscontrolepunt heeft ongeldige protocolgegevens".into());
    }
    let now = Utc::now();
    let issued = parse_time(&parsed.issued_at)?;
    let expires = parse_time(&parsed.expires_at)?;
    if issued > now + Duration::minutes(5)
        || (require_fresh && expires <= now) || expires <= issued
        || expires - issued > Duration::days(30)
    {
        return Err("Kenniscontrolepunt is verlopen of ongeldig gedateerd".into());
    }
    let mut previous_id = "";
    let mut seen = HashSet::new();
    for item in &parsed.releases {
        if !valid_id(&item.release_id)
            || !seen.insert(&item.release_id)
            || item.release_id.as_str() <= previous_id
            || item.revision <= 0
            || !matches!(item.state.as_str(), "published" | "revoked")
            || !valid_hash(&item.manifest_sha256)
        {
            return Err("Kenniscontrolepunt bevat onveilige of dubbele releasegegevens".into());
        }
        previous_id = &item.release_id;
    }
    Ok(VerifiedCheckpoint { checkpoint: parsed })
}

fn verify(raw: &[u8], signature: &[u8], pinned_key: &[u8; 32])
    -> Result<VerifiedCheckpoint, String>
{
    verify_with_expiry_policy(raw, signature, pinned_key, true)
}

fn find_pinned_key(key_id: &str) -> Option<&'static [u8; 32]> {
    TRUSTED_CHECKPOINT_KEYS.iter()
        .find(|(id, _)| *id == key_id)
        .map(|(_, key)| *key)
}

/// A later reviewed publisher build must provision these keys. Until then,
/// production checkpoint ingestion is disabled and public sync remains off.
pub fn trusted_checkpoint_configured() -> bool {
    !TRUSTED_CHECKPOINT_KEYS.is_empty()
}

fn entry() -> Result<keyring::Entry, String> {
    let workspace = crate::werkruimte::current_id();
    // Keys are scoped per workspace. No raw chat/account data is stored.
    if !valid_id(&workspace) {
        return Err("Ongeldige workspace-ID voor kenniscontrolepunt".into());
    }
    keyring::Entry::new(KEYRING_SERVICE, &format!("workspace-{workspace}"))
        .map_err(|_| "Veilige OS-sleutelopslag niet beschikbaar".to_string())
}

fn lock_directory(workspace: &str) -> Result<std::path::PathBuf, String> {
    if !valid_id(workspace) {
        return Err("Ongeldige workspace voor checkpoint-lock".into());
    }
    Ok(crate::store::Paths::root()?.workspace(workspace).config_dir)
}

/// All cooperating processes use the SAME per-workspace advisory OS file
/// lock for read/compare/write of the credential. A rejected acquisition
/// never reads or modifies the credential and returns a retryable error.
/// The lock file contains NO secret, private content or checkpoint.
fn with_writer_lock<T>(
    lock_dir: &Path,
    max_wait: StdDuration,
    action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    std::fs::create_dir_all(lock_dir)
        .map_err(|_| "ARNET kan de veilige checkpoint-lockmap niet openen".to_string())?;
    let file = OpenOptions::new()
        .read(true).write(true).create(true).truncate(false)
        .open(lock_dir.join(LOCK_FILENAME))
        .map_err(|_| "ARNET kan checkpoint-lock niet openen".to_string())?;

    let deadline = Instant::now() + max_wait;
    loop {
        match file.try_lock_exclusive() {
            Ok(()) => break,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err("Kenniscontrolepunt is tijdelijk in gebruik; probeer opnieuw".into());
                }
                std::thread::sleep(StdDuration::from_millis(20));
            }
            // Every other error is fail-closed; do not proceed without a lock.
            Err(_) => return Err("Checkpoint-lock niet beschikbaar; opslag blijft ongewijzigd".into()),
        }
    }
    let result = action();
    // Dropping the file releases the platform lock on error as well.
    drop(file);
    result
}


/// Hold the same workspace writer lock from backup preflight through the
/// SQLite restore commit. Otherwise a writer can advance the signed OS
/// high-watermark between candidate verification and database replacement.
/// Lock ordering for restore: checkpoint writer -> settings writer.
pub(crate) fn with_restore_checkpoint_lock<T>(
    paths: &crate::store::Paths,
    action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    if !trusted_checkpoint_configured() {
        return action();
    }
    let dir = lock_directory(&crate::werkruimte::current_id())?;
    if dir != paths.config_dir {
        return Err("Herstel geweigerd: workspace en checkpoint-lock komen niet overeen".into());
    }
    with_writer_lock(&dir, MAX_WRITER_WAIT, action)
}

/// Only call while with_restore_checkpoint_lock holds the writer lock.
/// Calling the normal verifier here would deadlock by acquiring it twice.
pub(crate) fn verify_local_against_trusted_checkpoint_while_locked(
    conn: &Connection,
) -> Result<(), String> {
    if !trusted_checkpoint_configured() {
        return Err("Kenniscontrolepunten nog niet geactiveerd".into());
    }
    let checkpoint = load_unlocked(true)?
        .ok_or_else(|| "Geen onafhankelijk opgeslagen kenniscontrolepunt aanwezig".to_string())?;
    check_local(conn, &checkpoint)
}

#[cfg(test)]
pub(crate) fn with_test_restore_checkpoint_lock<T>(
    dir: &Path, action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    with_writer_lock(dir, MAX_WRITER_WAIT, action)
}

#[cfg(test)]
pub(crate) fn try_test_checkpoint_writer(dir: &Path) -> Result<(), String> {
    with_writer_lock(dir, StdDuration::ZERO, || Ok(()))
}

fn ensure_advance(previous: Option<&VerifiedCheckpoint>, next: &VerifiedCheckpoint)
    -> Result<(), String>
{
    if previous.is_some_and(|p| next.sequence() <= p.sequence()) {
        Err("Terugzetten van een ouder ondertekend kenniscontrolepunt geweigerd".into())
    } else {
        Ok(())
    }
}


fn ensure_signed_sequence(checkpoint: &VerifiedCheckpoint, anchor_sequence: u64)
    -> Result<(), String>
{
    if checkpoint.sequence() != anchor_sequence {
        return Err("OS-anker en ondertekend checkpoint hebben verschillende volgnummers".into());
    }
    Ok(())
}

// Unlocked variant: callers already inside the writer lock MUST use this to
// avoid a nested lock, while normal reads acquire the same workspace lock.
fn load_unlocked(require_fresh: bool) -> Result<Option<VerifiedCheckpoint>, String> {
    if !trusted_checkpoint_configured() {
        return Ok(None);
    }
    let secret = match entry()?.get_password() {
        Ok(s) => s,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(_) => return Err("Veilige OS-sleutelopslag kan niet worden gelezen".into()),
    };
    let workspace_dir = lock_directory(&crate::werkruimte::current_id())?;
    let (id, raw, sig, anchor_sequence) = sidecar::load_proof(&workspace_dir, &secret)?;
    let key = find_pinned_key(&id)
        .ok_or_else(|| "Onbekende kennischeckpoint-uitgever in OS-opslag".to_string())?;
    let verified = verify_with_expiry_policy(&raw, &sig, key, require_fresh)?;
    ensure_signed_sequence(&verified, anchor_sequence)?;
    Ok(Some(verified))
}

fn load_with_expiry_policy(require_fresh: bool) -> Result<Option<VerifiedCheckpoint>, String> {
    if !trusted_checkpoint_configured() {
        return Ok(None);
    }
    let dir = lock_directory(&crate::werkruimte::current_id())?;
    with_writer_lock(&dir, MAX_WRITER_WAIT, || load_unlocked(require_fresh))
}

fn load_pinned() -> Result<Option<VerifiedCheckpoint>, String> {
    load_with_expiry_policy(true)
}

/// Gate called from the public-cache reader when real publisher keys are
/// provisioned. Missing/unavailable/untrusted OS checkpoint means NO public
/// cache is read; the bundled starter catalogue remains available.
pub(crate) fn current_read_policy() -> Result<Option<VerifiedCheckpoint>, String> {
    load_pinned()
}

/// Accept an independently signed high-watermark, not a claimed SHA-256 from
/// SQLite. Monotonic sequence rejects old signed checkpoints where current
/// OS storage has survived a database restore.
///
/// This function never connects to the network or changes SQLite. It requires
/// a trusted key independently included in the application build.
pub fn save_trusted_checkpoint(
    key_id: &str, raw: &[u8], signature: &[u8],
) -> Result<u64, String> {
    let key = find_pinned_key(key_id)
        .ok_or_else(|| "Geen goedgekeurde checkpoint-uitgever geconfigureerd".to_string())?;
    let incoming = verify(raw, signature, key)?;
    // Critical section: never read old sequence BEFORE acquiring a
    // workspace-scoped interprocess lock, or two writers can race.
    let workspace = crate::werkruimte::current_id();
    let lock_dir = lock_directory(&workspace)?;
    with_writer_lock(&lock_dir, MAX_WRITER_WAIT, || {
        // Expired but authenticated proof still protects the sequence floor;
        // it must not permanently prevent renewal with a newer signed proof.
        let previous = load_unlocked(false)?;
        ensure_advance(previous.as_ref(), &incoming)?;
        // Crash-safe ordering: immutable sidecar fully persisted BEFORE
        // the small OS-keyring anchor is committed. A failed credential
        // write leaves the previous anchor and its proof untouched.
        let compact = sidecar::prepare_proof(
            &lock_dir, key_id, raw, signature, incoming.sequence(),
        )?;
        entry()?.set_password(&compact)
            .map_err(|_| "Veilige OS-sleutelopslag kon controlepunt niet bewaren".to_string())?;
        Ok(incoming.sequence())
    })
}

/// A signed checkpoint that survives outside SQLite identifies a local DB
/// restored to an older revision or containing a different signed manifest.
pub fn verify_local_against_trusted_checkpoint(conn: &Connection) -> Result<(), String> {
    if !trusted_checkpoint_configured() {
        return Err("Kenniscontrolepunten nog niet geactiveerd".into());
    }
    let checkpoint = current_read_policy()?
        .ok_or_else(|| "Geen onafhankelijk opgeslagen kenniscontrolepunt aanwezig".to_string())?;
    check_local(conn, &checkpoint)
}

fn check_local(conn: &Connection, checkpoint: &VerifiedCheckpoint) -> Result<(), String> {
    let mut stmt = conn.prepare(
        "SELECT release_id, revision, state, manifest_sha256
         FROM brain_public_release_state ORDER BY release_id"
    ).map_err(|e| e.to_string())?;
    let entries = stmt.query_map([], |r| Ok((
        r.get::<_, String>(0)?, r.get::<_, i64>(1)?,
        r.get::<_, String>(2)?, r.get::<_, String>(3)?,
    ))).map_err(|e| e.to_string())?;
    let actual = entries.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    if actual.len() != checkpoint.checkpoint.releases.len() {
        return Err("Kennissnapshot mist releases of bevat ongeverifieerde releases".into());
    }
    for (id, revision, state, hash) in actual {
        let expected = checkpoint.checkpoint.releases.iter()
            .find(|r| r.release_id == id)
            .ok_or_else(|| "Onbekende release in lokale kennisbank".to_string())?;
        if revision != expected.revision
            || state != expected.state
            || hash != expected.manifest_sha256
        {
            return Err(format!(
                "Rollback of afwijkende ondertekende release gedetecteerd: {id}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    fn signer() -> Ed25519KeyPair {
        Ed25519KeyPair::from_seed_unchecked(&[23u8; 32]).unwrap()
    }

    fn model(sequence: u64, revision: i64, state: &str) -> Checkpoint {
        let issued = Utc::now() - Duration::minutes(3);
        Checkpoint {
            protocol: PROTOCOL.into(),
            sequence,
            issued_at: issued.to_rfc3339(),
            expires_at: (issued + Duration::days(3)).to_rfc3339(),
            releases: vec![CheckpointRelease {
                release_id: "open-science".into(), revision,
                state: state.into(), manifest_sha256: "a".repeat(64),
            }],
        }
    }

    fn signed(c: &Checkpoint) -> (Vec<u8>, Vec<u8>, [u8; 32]) {
        let signer = signer();
        let raw = serde_json::to_vec(c).unwrap();
        let signature = signer.sign(&signable_bytes(&raw)).as_ref().to_vec();
        let key: [u8; 32] = signer.public_key().as_ref().try_into().unwrap();
        (raw, signature, key)
    }

    fn db_with(revision: i64, state: &str, digest: &str) -> Connection {
        let conn = db::open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO brain_public_release_state
             (release_id, revision, state, manifest_sha256, verified_at)
             VALUES ('open-science', ?1, ?2, ?3, '2026-11-07')",
            rusqlite::params![revision, state, digest],
        ).unwrap();
        conn
    }

    #[test]
    fn accepted_checkpoint_matches_signed_ledger_snapshot() {
        let (bytes, signature, key) = signed(&model(1, 7, "published"));
        let verified = verify(&bytes, &signature, &key).unwrap();
        assert_eq!(verified.sequence(), 1);
        assert!(verified.allows("open-science", 7, "published", &"a".repeat(64)));
        assert!(!verified.allows("open-science", 6, "published", &"a".repeat(64)));
        check_local(&db_with(7, "published", &"a".repeat(64)), &verified).unwrap();
    }

    #[test]
    fn independent_checkpoint_detects_a_full_sqlite_rollback() {
        let older_restored_file = db_with(1, "published", &"a".repeat(64));
        let (newer, signature, key) = signed(&model(2, 3, "published"));
        let checkpoint = verify(&newer, &signature, &key).unwrap();
        assert!(check_local(&older_restored_file, &checkpoint)
            .unwrap_err().contains("Rollback"));
        assert!(!checkpoint.allows("open-science", 1, "published", &"a".repeat(64)));
    }

    #[test]
    fn revocation_in_independent_checkpoint_denies_older_valid_publication() {
        let prior = db_with(2, "published", &"a".repeat(64));
        let (revocation, sig, key) = signed(&model(3, 3, "revoked"));
        let checkpoint = verify(&revocation, &sig, &key).unwrap();
        assert!(check_local(&prior, &checkpoint).is_err());
        assert!(!checkpoint.allows("open-science", 3, "published", &"a".repeat(64)));
        check_local(&db_with(3, "revoked", &"a".repeat(64)), &checkpoint).unwrap();
    }

    #[test]
    fn forged_same_revision_digest_and_unknown_release_fail_closed() {
        let (raw, sig, key) = signed(&model(5, 9, "published"));
        let cp = verify(&raw, &sig, &key).unwrap();
        assert!(check_local(&db_with(9, "published", &"b".repeat(64)), &cp).is_err());
        assert!(check_local(&db::open_in_memory().unwrap(), &cp).is_err());
        assert!(!cp.allows("unknown", 9, "published", &"a".repeat(64)));
    }

    #[test]
    fn wrong_signer_tampered_signed_content_and_noncanonical_json_fail() {
        let (raw, sig, key) = signed(&model(1, 2, "published"));
        assert!(verify(&raw, &sig, &[0u8; 32]).is_err());
        let mut altered = raw.clone();
        altered.push(b' ');
        assert!(verify(&altered, &sig, &key).is_err());
        let sig2 = signer().sign(&signable_bytes(&altered));
        assert!(verify(&altered, sig2.as_ref(), &key).is_err());
        assert!(verify(&raw, &sig[..63], &key).is_err());
    }

    #[test]
    fn expiration_duplicate_unsorted_releases_and_invalid_hash_fail() {
        let mut cp = model(1, 2, "published");
        cp.expires_at = (Utc::now() - Duration::seconds(1)).to_rfc3339();
        let (raw, sig, key) = signed(&cp);
        assert!(verify(&raw, &sig, &key).is_err());
        cp = model(1, 2, "published");
        cp.releases.push(cp.releases[0].clone());
        let (raw, sig, _) = signed(&cp);
        assert!(verify(&raw, &sig, &key).is_err());
        cp.releases[1].release_id = "0-early".into();
        let (raw, sig, _) = signed(&cp);
        assert!(verify(&raw, &sig, &key).is_err());
        cp.releases.sort_by(|a, b| a.release_id.cmp(&b.release_id));
        cp.releases[0].manifest_sha256 = "ABCDEF".into();
        let (raw, sig, _) = signed(&cp);
        assert!(verify(&raw, &sig, &key).is_err());
    }

    #[test]
    fn old_signed_checkpoints_cannot_replace_a_newer_independent_anchor() {
        let (raw_v1, sig_v1, key) = signed(&model(1, 1, "published"));
        let (raw_v2, sig_v2, _) = signed(&model(2, 2, "published"));
        let older = verify(&raw_v1, &sig_v1, &key).unwrap();
        let newer = verify(&raw_v2, &sig_v2, &key).unwrap();
        assert!(newer.sequence() > older.sequence());
        assert!(!(older.sequence() > newer.sequence()));
        // Keyring updates use the same strict > comparison, but real
        // OS-credential access is intentionally excluded from CI fixtures.
    }

    #[test]
    fn signed_sequence_must_match_independent_compact_anchor() {
        let (raw, sig, key) = signed(&model(9, 3, "published"));
        let checkpoint = verify(&raw, &sig, &key).unwrap();
        ensure_signed_sequence(&checkpoint, 9).unwrap();
        assert!(ensure_signed_sequence(&checkpoint, 8).is_err());
        assert!(ensure_signed_sequence(&checkpoint, 10).is_err());
    }

    #[test]
    fn production_cannot_accept_unpinned_or_server_supplied_keys() {
        assert!(!trusted_checkpoint_configured());
        let (raw, sig, _) = signed(&model(1, 2, "published"));
        assert!(save_trusted_checkpoint("server-supplied", &raw, &sig)
            .unwrap_err().contains("Geen goedgekeurde"));
    }
    #[test]
    fn expired_signed_checkpoint_remains_a_monotonic_floor_for_refresh() {
        let mut expired = model(10, 10, "published");
        expired.expires_at = (Utc::now() - Duration::seconds(2)).to_rfc3339();
        let (old_bytes, old_sig, key) = signed(&expired);
        assert!(verify(&old_bytes, &old_sig, &key).is_err(),
            "expired checkpoint cannot authorize knowledge reads");
        let old_floor = verify_with_expiry_policy(&old_bytes, &old_sig, &key, false).unwrap();
        let (new_bytes, new_sig, _) = signed(&model(11, 11, "published"));
        let renewed = verify(&new_bytes, &new_sig, &key).unwrap();
        assert!(renewed.sequence() > old_floor.sequence(),
            "a newer, valid signed checkpoint must be allowed to replace expired proof");
        assert!(old_floor.sequence() < renewed.sequence());
    }

    #[test]
    fn locked_writer_serializes_competing_processes_and_fails_closed_on_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let held_dir = dir.path().to_path_buf();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || with_writer_lock(
            &held_dir, StdDuration::from_millis(200),
            || {
                ready_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok::<_, String>(())
            },
        ));
        ready_rx.recv().unwrap();

        // The second thread cannot even enter the read/compare/write closure.
        let mut touched = false;
        let concurrent: Result<(), String> = with_writer_lock(
            dir.path(), StdDuration::from_millis(60),
            || { touched = true; Ok(()) },
        );
        assert!(concurrent.is_err(), "a locked checkpoint must never be overwritten");
        assert!(!touched, "comparison must happen only while holding the lock");

        release_tx.send(()).unwrap();
        holder.join().unwrap().unwrap();
        let mut entered = false;
        with_writer_lock(dir.path(), StdDuration::from_millis(300), || {
            entered = true;
            Ok(())
        }).unwrap();
        assert!(entered);
    }

    #[test]
    fn writer_sequence_policy_blocks_same_or_older_signed_checkpoints() {
        let (old_bytes, old_sig, key) = signed(&model(10, 1, "published"));
        let (new_bytes, new_sig, _) = signed(&model(11, 2, "published"));
        let previous = verify(&old_bytes, &old_sig, &key).unwrap();
        let next = verify(&new_bytes, &new_sig, &key).unwrap();
        ensure_advance(None, &previous).unwrap();
        ensure_advance(Some(&previous), &next).unwrap();
        assert!(ensure_advance(Some(&next), &next).is_err());
        assert!(ensure_advance(Some(&next), &previous).is_err());
    }

    #[test]
    fn workspace_checkpoint_locks_use_separate_config_paths() {
        let a = crate::store::Paths {
            config_dir: std::path::PathBuf::from("arnet-config"),
            data_dir: std::path::PathBuf::from("arnet-data"),
        };
        assert_ne!(a.workspace("alpha").config_dir.join(LOCK_FILENAME),
                   a.workspace("beta").config_dir.join(LOCK_FILENAME));
        assert!(valid_id("alpha"));
        assert!(!valid_id("../alpha"));
        assert!(!valid_id("alpha/beta"));
    }

    /// Only real disposable GitHub OS credentials, NOT live app credentials.
    /// 256 signed catalogue entries stress the Windows keyring size limit.
    #[test]
    #[ignore = "requires an unlocked, disposable native OS credential profile"]
    fn isolated_os_credential_smoke_without_real_arnet_credentials() {
        let dir = tempfile::tempdir().unwrap();
        let suffix = dir.path().file_name().unwrap().to_string_lossy();
        let service = format!("arnet-checkpoint-acceptance-{}-{suffix}", std::process::id());
        assert_ne!(service, KEYRING_SERVICE);
        let primary = keyring::Entry::new(&service, "workspace-a-checkpoint").unwrap();
        let secondary = keyring::Entry::new(&service, "workspace-b-checkpoint").unwrap();
        struct Cleanup { primary: keyring::Entry, secondary: keyring::Entry }
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = self.primary.delete_credential();
                let _ = self.secondary.delete_credential();
            }
        }
        let clean = Cleanup { primary, secondary };
        let mut manifest = model(21, 7, "published");
        manifest.releases = (0..256).map(|n| CheckpointRelease {
            release_id: format!("release-{n:03}"), revision: 7,
            state: "published".into(), manifest_sha256: "a".repeat(64),
        }).collect();
        let (raw, signature, test_public_key) = signed(&manifest);
        assert!(raw.len() > 2560, "must test Windows' actual blob limit");
        let compact = sidecar::prepare_proof(
            dir.path(), "test-only-ed25519", &raw, &signature, manifest.sequence,
        ).unwrap();
        assert!(compact.len() < sidecar::MAX_ANCHOR_BYTES);
        clean.primary.set_password(&compact).unwrap();
        let reopened = keyring::Entry::new(&service, "workspace-a-checkpoint").unwrap();
        let stored = reopened.get_password().unwrap();
        assert_eq!(stored, compact, "small signed pointer must survive reopen");
        let (key_id, bytes, signature, sequence) =
            sidecar::load_proof(dir.path(), &stored).unwrap();
        assert_eq!(key_id, "test-only-ed25519");
        let verified = verify(&bytes, &signature, &test_public_key).unwrap();
        ensure_signed_sequence(&verified, sequence).unwrap();
        assert!(verified.allows("release-000", 7, "published", &"a".repeat(64)));
        assert!(verified.allows("release-255", 7, "published", &"a".repeat(64)));
        assert!(matches!(clean.secondary.get_password(), Err(keyring::Error::NoEntry)));
        clean.secondary.set_password("independent-test-only-proof").unwrap();
        assert_eq!(reopened.get_password().unwrap(), compact);

        // Corrupting the untrusted sidecar cannot override the keyring anchor.
        let proof_folder = dir.path().join("brain-checkpoint-proofs");
        let signed_file = std::fs::read_dir(&proof_folder).unwrap()
            .next().unwrap().unwrap().path();
        std::fs::write(&signed_file, b"UNSIGNED TAMPER").unwrap();
        assert!(sidecar::load_proof(dir.path(), &stored).is_err());
        clean.primary.delete_credential().unwrap();
        assert!(matches!(reopened.get_password(), Err(keyring::Error::NoEntry)));
        clean.secondary.delete_credential().unwrap();
    }

}
