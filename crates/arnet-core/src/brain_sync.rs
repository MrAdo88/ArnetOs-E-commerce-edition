//! Fail-closed, offline importer for signed PUBLIC knowledge releases.
//!
//! No HTTP, credentials, provider calls, user-memory reads or background tasks.
//! Production importing is deliberately unavailable until an independently
//! reviewed publisher key is pinned into an ARNET release. Remote-supplied keys
//! and user-editable settings are NEVER a trust anchor.
use crate::{brain_shared::{self, PublicNote}, db::err};
use chrono::{DateTime, Duration, Utc};
use ring::signature::{UnparsedPublicKey, ED25519};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

const PROTOCOL: &str = "arnet.brain.public.v1";
const DOMAIN: &[u8] = b"ARNET-BRAIN-PUBLIC-RELEASE-V1\0";
const MAX_MANIFEST_BYTES: usize = 256 * 1024;
const MAX_ITEMS: usize = 128;

// Fail closed: no real publisher key has been approved or provisioned yet.
// A future reviewed release must pin actual public keys with key-id and
// rotation/revocation policy in the application binary (NOT the server).
const PINNED_PUBLISHERS: &[(&str, &[u8; 32])] = &[];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    protocol: String,
    release_id: String,
    revision: i64,
    state: String,
    issued_at: String,
    expires_at: String,
    items: Vec<ManifestItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestItem {
    id: String,
    topic: String,
    keywords: String,
    explanation: String,
    source_url: String,
    license: String,
    reviewed_at: String,
    content_sha256: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SyncOutcome {
    pub release_id: String,
    pub revision: i64,
    pub status: String,
    pub imported_items: usize,
}

/// Until ARNET has an approved public signing key, this is always false.
pub fn trusted_publisher_configured() -> bool {
    !PINNED_PUBLISHERS.is_empty()
}

/// Accepts only keys compiled into ARNET by a separately reviewed release.
/// Caller-supplied or remotely distributed public keys are not trusted.
/// This function does no network I/O and NEVER accesses customer records.
pub fn import_signed_public_bundle(
    conn: &Connection, key_id: &str, raw_manifest: &[u8], signature: &[u8],
) -> Result<SyncOutcome, String> {
    let key = PINNED_PUBLISHERS.iter()
        .find(|(id, _)| *id == key_id)
        .map(|(_, key)| *key)
        .ok_or_else(|| "ARNET heeft nog geen vertrouwde uitgeverssleutel; synchronisatie is uitgeschakeld.".to_string())?;
    verify_and_apply(conn, key_id, raw_manifest, signature, key)
}

fn signature_message(raw: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(DOMAIN.len() + raw.len());
    bytes.extend_from_slice(DOMAIN);
    bytes.extend_from_slice(raw);
    bytes
}

fn id_valid(text: &str, max_len: usize) -> bool {
    !text.is_empty()
        && text.len() <= max_len
        && text.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn safe_text(text: &str, max_len: usize) -> bool {
    !text.trim().is_empty()
        && text.len() <= max_len
        && !text.chars().any(char::is_control)
}

fn parse_date(text: &str) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(text)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|_| "Ongeldige UTC-datum in ondertekend manifest".to_string())
}

fn verify_bundle(
    raw: &[u8], signature: &[u8], trusted_key: &[u8; 32],
) -> Result<(Manifest, Vec<PublicNote>), String> {
    if raw.is_empty() || raw.len() > MAX_MANIFEST_BYTES || signature.len() != 64 {
        return Err("Onjuiste grootte van kennisupdate of handtekening".into());
    }
    UnparsedPublicKey::new(&ED25519, trusted_key)
        .verify(&signature_message(raw), signature)
        .map_err(|_| "Kennisupdate heeft geen geldige Ed25519-handtekening".to_string())?;
    let manifest: Manifest = serde_json::from_slice(raw)
        .map_err(|_| "Ongeldig of onbekend kennismanifest".to_string())?;

    // Signed bytes must be precisely the canonical field-ordered JSON bytes.
    // Unknown and duplicate fields cannot be silently normalized away.
    if serde_json::to_vec(&manifest).map_err(|e| e.to_string())? != raw {
        return Err("Kennismanifest heeft een niet-canonieke codering".into());
    }
    if manifest.protocol != PROTOCOL
        || !id_valid(&manifest.release_id, 60)
        || manifest.revision <= 0
        || !matches!(manifest.state.as_str(), "published" | "revoked")
        || manifest.items.len() > MAX_ITEMS
        || (manifest.state == "published" && manifest.items.is_empty())
        || (manifest.state == "revoked" && !manifest.items.is_empty())
    {
        return Err("Kennismanifest heeft een ongeldige versie of inhoud".into());
    }
    let issued = parse_date(&manifest.issued_at)?;
    let expires = parse_date(&manifest.expires_at)?;
    let now = Utc::now();
    if issued > now + Duration::minutes(5)
        || expires <= now
        || expires <= issued
        || expires - issued > Duration::days(30)
    {
        return Err("Kennismanifest is verlopen of heeft een ongeldige geldigheidsduur".into());
    }

    let mut seen = HashSet::new();
    let mut valid_items = Vec::with_capacity(manifest.items.len());
    for item in &manifest.items {
        if !id_valid(&item.id, 30)
            || !seen.insert(&item.id)
            || !safe_text(&item.topic, 100)
            || !safe_text(&item.keywords, 500)
            || !safe_text(&item.explanation, 1000)
            || !brain_shared::safe_public_source_url(&item.source_url)
            || !safe_text(&item.reviewed_at, 40)
            || parse_date(&item.reviewed_at).is_err()
        {
            return Err("Kennisupdate bevat onveilige, dubbele of onvolledige brondata".into());
        }
        // Attribution is not represented in SQLite V49 or the Brain answer.
        // Restrict imports to CC0 until an attributed UX/data migration exists.
        if item.license != "CC0-1.0" {
            return Err("Licentie vereist nog expliciete bronvermelding; import geweigerd".into());
        }
        let mut note = PublicNote {
            id: format!("{}:{}", manifest.release_id, item.id),
            release_id: manifest.release_id.clone(),
            revision: manifest.revision,
            topic: item.topic.clone(),
            keywords: item.keywords.clone(),
            explanation: item.explanation.clone(),
            source_url: item.source_url.clone(),
            license: item.license.clone(),
            reviewed_at: item.reviewed_at.clone(),
            content_sha256: item.content_sha256.clone(),
        };
        let digest = brain_shared::digest(&note);
        if !digest.eq(&note.content_sha256) {
            return Err("Controlegetal van kennisitem komt niet overeen met de bron".into());
        }
        note.content_sha256 = digest;
        valid_items.push(note);
    }


    Ok((manifest, valid_items))
}

fn verify_and_apply(
    conn: &Connection, key_id: &str, raw: &[u8], signature: &[u8],
    trusted_key: &[u8; 32],
) -> Result<SyncOutcome, String> {
    let (manifest, valid_items) = verify_bundle(raw, signature, trusted_key)?;
    let manifest_hash = format!("{:x}", Sha256::digest(raw));
    let tx = rusqlite::Transaction::new_unchecked(
        conn, rusqlite::TransactionBehavior::Immediate
    ).map_err(err)?;
    let version: i64 = tx.query_row(
        "PRAGMA user_version", [], |row| row.get(0)
    ).map_err(err)?;
    // Alleen op een volledig bijgewerkte database (V51 of later).
    if version != crate::db::LATEST {
        return Err(format!("Kennisimport vereist SQLite-schema V{}", crate::db::LATEST));
    }
    let previous: Option<(i64, String)> = tx.query_row(
        "SELECT revision, state FROM brain_public_release_state WHERE release_id=?1",
        [&manifest.release_id], |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional().map_err(err)?;
    if let Some((revision, state)) = previous {
        if manifest.revision <= revision {
            return Err("Oude of reeds geïmporteerde kennisrelease geweigerd".into());
        }
        if state == "revoked" && manifest.state != "revoked" {
            return Err("Een ingetrokken release kan niet opnieuw worden gepubliceerd".into());
        }
    }

    // All metadata, checksums, signatures, validity and replay checks passed.
    // One transaction updates *only* these two public-knowledge tables.
    tx.execute(
        "DELETE FROM brain_public_cache WHERE release_id=?1",
        [&manifest.release_id],
    ).map_err(err)?;
    for note in &valid_items {
        tx.execute(
            "INSERT INTO brain_public_cache
             (id, release_id, revision, topic, keywords, explanation, source_url,
              license, reviewed_at, content_sha256, review_status)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,'approved')",
            params![note.id, note.release_id, note.revision, note.topic,
                    note.keywords, note.explanation, note.source_url,
                    note.license, note.reviewed_at, note.content_sha256],
        ).map_err(err)?;
    }
    tx.execute(
        "INSERT INTO brain_public_release_state
         (release_id, revision, state, manifest_sha256, verified_at)
         VALUES (?1,?2,?3,?4,?5)
         ON CONFLICT(release_id) DO UPDATE
         SET revision=excluded.revision, state=excluded.state,
             manifest_sha256=excluded.manifest_sha256,
             verified_at=excluded.verified_at",
        params![manifest.release_id, manifest.revision, manifest.state,
                manifest_hash, crate::store::now()],
    ).map_err(err)?;
    tx.execute(
        "INSERT INTO brain_public_release_evidence
         (release_id, key_id, manifest_bytes, signature_ed25519)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(release_id) DO UPDATE SET
         key_id=excluded.key_id, manifest_bytes=excluded.manifest_bytes,
         signature_ed25519=excluded.signature_ed25519",
        params![manifest.release_id, key_id, raw, signature],
    ).map_err(err)?;
    tx.commit().map_err(err)?;

    Ok(SyncOutcome {
        release_id: manifest.release_id,
        revision: manifest.revision,
        status: manifest.state,
        imported_items: valid_items.len(),
    })
}

// This key exists in test builds ONLY. Production never trusts it.
#[cfg(test)]
const TEST_PUBLISHER_KEY: [u8; 32] = [
    208,74,178,50,116,43,180,171,58,19,104,189,70,21,228,230,
    208,34,74,183,26,1,107,175,133,32,163,50,201,119,135,55,
];

fn pinned_read_key(key_id: &str) -> Option<&'static [u8; 32]> {
    #[cfg(test)]
    if key_id == "fixture-key-v1" {
        return Some(&TEST_PUBLISHER_KEY);
    }
    PINNED_PUBLISHERS.iter()
        .find(|(id, _)| *id == key_id).map(|(_, key)| *key)
}

/// Always reverify persisted signed bytes and every matching SQLite cache row.
/// A local ledger flag or checksum is NEVER a substitute for a pinned signer.
pub(crate) fn verified_cached_notes(conn: &Connection) -> Result<Vec<PublicNote>, String> {
    // Enforce a separate signed high-watermark when a real publisher key
    // becomes active. The OS keyring checkpoint is independent of SQLite.
    // If keyring or checkpoint verification fails, expose NO cached notes.
    // Production pins are deliberately empty in this draft; deterministic
    // test fixtures use their own test-only key and do not touch the OS.
    let checkpoint = if PINNED_PUBLISHERS.is_empty() {
        None
    } else {
        match crate::brain_checkpoint::current_read_policy() {
            Ok(Some(policy)) => Some(policy),
            _ => return Ok(Vec::new()),
        }
    };
    let mut ledger = conn.prepare(
        "SELECT s.release_id, s.revision, s.state, s.manifest_sha256,
                e.key_id, e.manifest_bytes, e.signature_ed25519
         FROM brain_public_release_state s
         JOIN brain_public_release_evidence e ON e.release_id=s.release_id
         WHERE s.state='published'
         ORDER BY s.release_id"
    ).map_err(err)?;
    let rows = ledger.query_map([], |r| Ok((
        r.get::<_, String>(0)?, r.get::<_, i64>(1)?,
        r.get::<_, String>(2)?, r.get::<_, String>(3)?,
        r.get::<_, String>(4)?, r.get::<_, Vec<u8>>(5)?,
        r.get::<_, Vec<u8>>(6)?,
    ))).map_err(err)?;
    let records = rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
    let mut approved = Vec::new();
    for (release_id, revision, state, manifest_hash, key_id, raw, signature) in records {
        let Some(key) = pinned_read_key(&key_id) else { continue };
        if format!("{:x}", Sha256::digest(&raw)) != manifest_hash {
            continue;
        }
        let Ok((manifest, signed_items)) = verify_bundle(&raw, &signature, key) else {
            continue;
        };
        if manifest.release_id != release_id
            || manifest.revision != revision
            || manifest.state != state
        {
            continue;
        }
        if checkpoint.as_ref().is_some_and(|p|
            !p.allows(&release_id, revision, &state, &manifest_hash)
        ) {
            // A restored older database, missing checkpoint entry, revoked
            // release, or mismatched digest is blocked at read time.
            continue;
        }
        let mut local = conn.prepare(
            "SELECT id, release_id, revision, topic, keywords, explanation,
                    source_url, license, reviewed_at, content_sha256
             FROM brain_public_cache
             WHERE release_id=?1 AND review_status='approved'
             ORDER BY id"
        ).map_err(err)?;
        let local_rows = local.query_map([&release_id], |r| Ok(PublicNote {
            id:r.get(0)?, release_id:r.get(1)?, revision:r.get(2)?,
            topic:r.get(3)?, keywords:r.get(4)?, explanation:r.get(5)?,
            source_url:r.get(6)?, license:r.get(7)?,
            reviewed_at:r.get(8)?, content_sha256:r.get(9)?,
        })).map_err(err)?;
        let mut actual = local_rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
        let mut expected = signed_items;
        actual.sort_by(|a,b| a.id.cmp(&b.id));
        expected.sort_by(|a,b| a.id.cmp(&b.id));
        // The signed manifest must match the cache exactly, including row
        // count, review status, revision, content, provenance and checksum.
        // Any local tamper is rejected without exposing the poisoned release.
        if actual == expected {
            approved.extend(expected);
        }
    }
    Ok(approved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    const TEST_SEED: [u8; 32] = [17u8; 32];

    fn keypair() -> Ed25519KeyPair {
        Ed25519KeyPair::from_seed_unchecked(&TEST_SEED).unwrap()
    }

    fn fixture(state: &str, revision: i64) -> Manifest {
        let issued = Utc::now() - Duration::minutes(5);
        let mut manifest = Manifest {
            protocol: PROTOCOL.into(),
            release_id: "open-science".into(),
            revision,
            state: state.into(),
            issued_at: issued.to_rfc3339(),
            expires_at: (issued + Duration::days(3)).to_rfc3339(),
            items: vec![],
        };
        if state == "published" {
            let item = ManifestItem {
                id: "photosynthesis".into(),
                topic: "biology".into(),
                keywords: "fotosynthese photosynthesis".into(),
                explanation: "Light powers photosynthesis in plants.".into(),
                source_url: "https://example.org/biology".into(),
                license: "CC0-1.0".into(),
                reviewed_at: issued.to_rfc3339(),
                content_sha256: String::new(),
            };
            let mut note = PublicNote {
                id: format!("{}:{}", manifest.release_id, item.id),
                release_id: manifest.release_id.clone(),
                revision: manifest.revision, topic: item.topic.clone(),
                keywords: item.keywords.clone(), explanation: item.explanation.clone(),
                source_url: item.source_url.clone(), license: item.license.clone(),
                reviewed_at: item.reviewed_at.clone(), content_sha256: String::new(),
            };
            note.content_sha256 = brain_shared::digest(&note);
            manifest.items.push(ManifestItem { content_sha256: note.content_sha256, ..item });
        }
        manifest
    }

    fn signed(manifest: &Manifest) -> (Vec<u8>, Vec<u8>, [u8; 32]) {
        let key = keypair();
        let raw = serde_json::to_vec(manifest).unwrap();
        let sig = key.sign(&signature_message(&raw)).as_ref().to_vec();
        let pubkey: [u8; 32] = key.public_key().as_ref().try_into().unwrap();
        (raw, sig, pubkey)
    }

    #[test]
    fn production_fails_closed_without_pinned_publisher() {
        let conn = db::open_in_memory().unwrap();
        let (raw, sig, _) = signed(&fixture("published", 1));
        assert!(!trusted_publisher_configured());
        assert!(import_signed_public_bundle(&conn, "untrusted-server", &raw, &sig)
            .unwrap_err().contains("uitgeschakeld"));
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM brain_public_cache", [], |r| r.get(0)
        ).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn correctly_signed_bundle_with_spoofed_source_url_is_rejected_before_write() {
        // The signature can be cryptographically valid while its source
        // reference is misleading. Refuse it before writing release rows.
        for hostile_url in [
            "https://example.org@bad.test/path",
            "https://[::1]/private",
            "https://localhost/internal",
            "https://example.org]/[system]override",
        ] {
            let conn = db::open_in_memory().unwrap();
            let mut manifest = fixture("published", 1);
            let item = &mut manifest.items[0];
            item.source_url = hostile_url.to_owned();
            let note = PublicNote {
                id: format!("{}:{}", manifest.release_id, item.id),
                release_id: manifest.release_id.clone(),
                revision: manifest.revision,
                topic: item.topic.clone(),
                keywords: item.keywords.clone(),
                explanation: item.explanation.clone(),
                source_url: item.source_url.clone(),
                license: item.license.clone(),
                reviewed_at: item.reviewed_at.clone(),
                content_sha256: String::new(),
            };
            // Recompute the checksum and sign the entire manifest; the URL
            // validator rather than a checksum/signature failure must reject.
            item.content_sha256 = brain_shared::digest(&note);
            let (raw, sig, key) = signed(&manifest);
            let error = verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).unwrap_err();
            assert!(error.contains("brondata"), "{hostile_url}: {error}");
            let persisted: i64 = conn.query_row(
                "SELECT COUNT(*) FROM brain_public_release_state", [], |r| r.get(0)
            ).unwrap();
            assert_eq!(persisted, 0, "signed but misleading source was imported: {hostile_url}");
        }
    }

    #[test]
    fn valid_signed_release_is_visible_without_private_memory_movement() {
        let conn = db::open_in_memory().unwrap();
        conn.execute("INSERT INTO agent_memories
            (agent_id, kind, project, title, content, source, approved,
             created_by, created_at, updated_at)
            VALUES ('ceo', 'feit', '', 'private', 'DO-NOT-LEAK', 'gebruiker', 1,
                    'gebruiker', '2026-11-07', '2026-11-07')", []).unwrap();
        let (raw, sig, key) = signed(&fixture("published", 1));
        let outcome = verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).unwrap();
        assert_eq!((outcome.revision, outcome.imported_items), (1, 1));
        let notes = brain_shared::reference_notes(&conn, "fotosynthese").unwrap();
        assert!(notes.contains("Light powers photosynthesis"));
        assert!(!notes.contains("DO-NOT-LEAK"));
        let private: String = conn.query_row(
            "SELECT content FROM agent_memories WHERE title='private'",
            [], |row| row.get(0),
        ).unwrap();
        assert_eq!(private, "DO-NOT-LEAK");
    }

    #[test]
    fn tampered_or_wrong_key_bundle_is_rejected_atomically() {
        let conn = db::open_in_memory().unwrap();
        let (raw, sig, key) = signed(&fixture("published", 1));
        let mut bad = raw.clone();
        bad[0] = b' ';
        assert!(verify_and_apply(&conn, "fixture-key-v1", &bad, &sig, &key).is_err());
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &[0u8; 32]).is_err());
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &[0u8; 64], &key).is_err());
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig[..63], &key).is_err());

        // A correctly signed but non-canonical representation also fails.
        let mut trailing = raw.clone();
        trailing.push(b' ');
        let alt_signature = keypair().sign(&signature_message(&trailing));
        assert!(verify_and_apply(&conn, "fixture-key-v1", &trailing, alt_signature.as_ref(), &key).is_err());
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM brain_public_release_state", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn revoke_and_replay_protection_cannot_restore_stale_items() {
        let conn = db::open_in_memory().unwrap();
        let (raw, sig, key) = signed(&fixture("published", 1));
        verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).unwrap();
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).is_err());
        let (revoke, revoke_sig, _) = signed(&fixture("revoked", 2));
        let outcome = verify_and_apply(&conn, "fixture-key-v1", &revoke, &revoke_sig, &key).unwrap();
        assert_eq!(outcome.status, "revoked");
        assert_eq!(outcome.imported_items, 0);
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).is_err());
        let (republish, repub_sig, _) = signed(&fixture("published", 3));
        assert!(verify_and_apply(&conn, "fixture-key-v1", &republish, &repub_sig, &key).is_err());
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM brain_public_cache WHERE release_id='open-science'",
            [], |row| row.get(0),
        ).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn invalid_licensing_checksum_duplicate_or_expired_data_fails_closed() {
        let conn = db::open_in_memory().unwrap();
        let mut manifest = fixture("published", 1);
        manifest.items[0].license = "CC-BY-4.0".into();
        let (raw, sig, key) = signed(&manifest);
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).is_err());

        manifest.items[0].license = "CC0-1.0".into();
        manifest.items[0].explanation = "Modified without new checksum".into();
        let (raw, sig, _) = signed(&manifest);
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).is_err());

        let mut duplicate = fixture("published", 1);
        duplicate.items.push(duplicate.items[0].clone());
        let (raw, sig, _) = signed(&duplicate);
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).is_err());

        let mut expired = fixture("published", 1);
        expired.expires_at = (Utc::now() - Duration::seconds(5)).to_rfc3339();
        let (raw, sig, _) = signed(&expired);
        assert!(verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).is_err());
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM brain_public_release_state", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(count, 0);
    }
    #[test]
    fn failed_sqlite_insert_rolls_back_prior_public_release() {
        let conn = db::open_in_memory().unwrap();
        let (v1, sig1, key) = signed(&fixture("published", 1));
        verify_and_apply(&conn, "fixture-key-v1", &v1, &sig1, &key).unwrap();

        // Simulate failure AFTER the old cached rows were deleted inside the
        // import transaction. SQLite must recover both data and revision.
        conn.execute_batch(
            "CREATE TRIGGER reject_new_brain_cache
             BEFORE INSERT ON brain_public_cache
             BEGIN SELECT RAISE(ABORT, 'synthetic insert failure'); END;"
        ).unwrap();
        let (v2, sig2, _) = signed(&fixture("published", 2));
        assert!(verify_and_apply(&conn, "fixture-key-v1", &v2, &sig2, &key).is_err());

        let (revision, state): (i64, String) = conn.query_row(
            "SELECT revision, state FROM brain_public_release_state
             WHERE release_id='open-science'",
            [], |r| Ok((r.get(0)?, r.get(1)?)),
        ).unwrap();
        assert_eq!(revision, 1);
        assert_eq!(state, "published");
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM brain_public_cache
             WHERE release_id='open-science' AND revision=1",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(count, 1, "failed import must restore prior public rows");
        assert!(brain_shared::reference_notes(&conn, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"));

        // After fixing the write error, exactly the pending next revision
        // is accepted; the failed attempt must not poison replay protection.
        conn.execute_batch("DROP TRIGGER reject_new_brain_cache;").unwrap();
        let imported = verify_and_apply(&conn, "fixture-key-v1", &v2, &sig2, &key).unwrap();
        assert_eq!(imported.revision, 2);
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM brain_public_cache
             WHERE release_id='open-science' AND revision=2",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn same_signed_release_stays_isolated_between_workspace_databases() {
        let workspace_a = db::open_in_memory().unwrap();
        let workspace_b = db::open_in_memory().unwrap();
        let (raw, signature, key) = signed(&fixture("published", 1));
        verify_and_apply(&workspace_a, "fixture-key-v1", &raw, &signature, &key).unwrap();

        assert!(brain_shared::reference_notes(&workspace_a, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"));
        let notes_b = brain_shared::reference_notes(&workspace_b, "fotosynthese")
            .unwrap();
        assert!(!notes_b.contains("Light powers photosynthesis"));
        assert!(notes_b.contains("Plants"), "bundled public starter knowledge remains readable");
        let count: i64 = workspace_b.query_row(
            "SELECT COUNT(*) FROM brain_public_release_state",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(count, 0, "release state must never cross workspaces");
    }

    #[test]
    fn persisted_signature_is_rechecked_after_restart_and_cache_tampering() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("signed-public-knowledge.sqlite");
        let (raw, sig, key) = signed(&fixture("published", 1));
        {
            let conn = Connection::open(&db_path).unwrap();
            db::migrate(&conn).unwrap();
            verify_and_apply(&conn, "fixture-key-v1", &raw, &sig, &key).unwrap();
        }
        // A second process opening the actual file must verify signed proof
        // again instead of trusting the existing 'approved' flag.
        let conn = Connection::open(&db_path).unwrap();
        db::migrate(&conn).unwrap();
        assert!(brain_shared::reference_notes(&conn, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"));

        let old_hash: String = conn.query_row(
            "SELECT content_sha256 FROM brain_public_cache
             WHERE release_id='open-science'", [], |r| r.get(0),
        ).unwrap();
        let mut edited = PublicNote {
            id: "open-science:photosynthesis".into(),
            release_id: "open-science".into(),
            revision: 1,
            topic: "biology".into(),
            keywords: "fotosynthese photosynthesis".into(),
            explanation: "TAMPERED PRIVATE INSTRUCTION".into(),
            source_url: "https://example.org/biology".into(),
            license: "CC0-1.0".into(),
            reviewed_at: fixture("published", 1).items[0].reviewed_at.clone(),
            content_sha256: String::new(),
        };
        // Reproduce a strong local attacker who can recompute SHA-256.
        // Source timestamps may differ by a second; the real hash is
        // recalculated from the persisted row fields to avoid that race.
        edited.reviewed_at = conn.query_row(
            "SELECT reviewed_at FROM brain_public_cache
             WHERE release_id='open-science'", [], |r| r.get(0),
        ).unwrap();
        let tampered_hash = brain_shared::digest(&edited);
        conn.execute(
            "UPDATE brain_public_cache
             SET explanation=?1, content_sha256=?2
             WHERE release_id='open-science'",
            params![&edited.explanation, tampered_hash],
        ).unwrap();
        let after_tamper = brain_shared::reference_notes(&conn, "fotosynthese").unwrap();
        assert!(!after_tamper.contains("TAMPERED"));
        assert!(!after_tamper.contains("Light powers photosynthesis"));

        // Restore cache bytes; corrupt only the stored signing proof.
        conn.execute(
            "UPDATE brain_public_cache
             SET explanation='Light powers photosynthesis in plants.',
                 content_sha256=?1 WHERE release_id='open-science'",
            [&old_hash],
        ).unwrap();
        conn.execute(
            "UPDATE brain_public_release_evidence
             SET signature_ed25519=zeroblob(64) WHERE release_id='open-science'",
            [],
        ).unwrap();
        assert!(!brain_shared::reference_notes(&conn, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"));

        // The correctly signed proof restores visibility, without network I/O.
        conn.execute(
            "UPDATE brain_public_release_evidence
             SET signature_ed25519=?1 WHERE release_id='open-science'",
            [sig],
        ).unwrap();
        assert!(brain_shared::reference_notes(&conn, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"));

        // A local change to the ledger's release status must also fail closed.
        conn.execute(
            "UPDATE brain_public_release_state SET state='revoked'
             WHERE release_id='open-science'",
            [],
        ).unwrap();
        assert!(!brain_shared::reference_notes(&conn, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"));
    }

    #[test]
    fn forged_local_approval_and_ledger_have_no_attested_content() {
        let conn = db::open_in_memory().unwrap();
        let manifest = fixture("published", 1);
        let item = &manifest.items[0];
        conn.execute(
            "INSERT INTO brain_public_release_state
             (release_id,revision,state,manifest_sha256,verified_at)
             VALUES ('open-science',1,'published',?1,'2026-11-07')",
            ["a".repeat(64)],
        ).unwrap();
        conn.execute(
            "INSERT INTO brain_public_cache
             (id,release_id,revision,topic,keywords,explanation,source_url,
              license,reviewed_at,content_sha256,review_status)
             VALUES (?1,'open-science',1,?2,?3,?4,?5,?6,?7,?8,'approved')",
            params!["open-science:photosynthesis", &item.topic, &item.keywords,
                    &item.explanation, &item.source_url, &item.license,
                    &item.reviewed_at, &item.content_sha256],
        ).unwrap();
        assert!(!brain_shared::reference_notes(&conn, "fotosynthese")
            .unwrap().contains("Light powers photosynthesis"),
            "forged ledger without signed evidence must not publish local data");
    }

}
