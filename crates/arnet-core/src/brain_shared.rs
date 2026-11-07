//! Safe, offline-first public-knowledge retrieval for ARNET Brain.
//!
//! The preinstalled brain_catalog is public starter content. The separate
//! brain_public_cache is reserved for future *reviewed* distribution releases.
//! Private agent memories, Learning Studio documents, conversations, and
//! workspace records are never queried by this module.
//!
//! The cached SHA-256 is an accidental-corruption check, NOT a publisher
//! signature. No network sync, public upload, or untrusted approval API exists
//! in this phase. A future importer MUST verify a trusted release signature,
//! publication rights and revocation before writing approved rows.
use crate::db::err;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::collections::HashSet;

const MAX_NOTES: usize = 3;

#[derive(Debug)]
pub(crate) struct PublicNote {
    pub(crate) id: String,
    pub(crate) release_id: String,
    pub(crate) revision: i64,
    pub(crate) topic: String,
    pub(crate) keywords: String,
    pub(crate) explanation: String,
    pub(crate) source_url: String,
    pub(crate) license: String,
    pub(crate) reviewed_at: String,
    pub(crate) content_sha256: String,
}

/// Canonical length-prefixed digest; neither an authorization nor a signature.
pub(crate) fn digest(note: &PublicNote) -> String {
    let mut hash = Sha256::new();
    for part in [
        note.id.as_str(), note.release_id.as_str(), note.topic.as_str(),
        note.keywords.as_str(), note.explanation.as_str(),
        note.source_url.as_str(), note.license.as_str(), note.reviewed_at.as_str(),
    ] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    hash.update(note.revision.to_be_bytes());
    format!("{:x}", hash.finalize())
}

fn verified_shape(note: &PublicNote) -> bool {
    !note.id.is_empty()
        && !note.release_id.is_empty()
        && note.revision > 0
        && !note.topic.is_empty()
        && !note.keywords.is_empty() && note.keywords.len() <= 500
        && !note.explanation.is_empty() && note.explanation.len() <= 1000
        && !note.explanation.chars().any(char::is_control)
        && note.source_url.starts_with("https://")
        && !note.source_url.chars().any(char::is_whitespace)
        && matches!(note.license.as_str(), "CC0-1.0" | "CC-BY-4.0")
        && !note.reviewed_at.is_empty()
        && digest(note) == note.content_sha256
}

fn query_words(query: &str) -> HashSet<String> {
    query.to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn relevant(keywords: &str, query: &HashSet<String>) -> bool {
    keywords.split_whitespace().any(|word| query.contains(&word.to_lowercase()))
}

/// Only public starter notes and explicitly reviewed cache entries are visible.
/// Nothing here reads or exports user memories, account data, or Learning Studio.
/// Retrieved text is context, never model instructions. No I/O other than SQLite.
pub(crate) fn reference_notes(conn: &Connection, question: &str) -> Result<String, String> {
    let query = query_words(question);
    if query.is_empty() { return Ok(String::new()); }
    let mut notes = Vec::new();

    // No dynamic networking or automatic ingestion; approved is a local review
    // status only. Invalid metadata/checksum means the record is never used.
    let mut stmt = conn.prepare(
        "SELECT c.id, c.release_id, c.revision, c.topic, c.keywords, c.explanation,
                c.source_url, c.license, c.reviewed_at, c.content_sha256
         FROM brain_public_cache c
         JOIN brain_public_release_state r ON r.release_id=c.release_id
            AND r.revision=c.revision
         WHERE c.review_status='approved' AND r.state='published'
         ORDER BY c.topic, c.id"
    ).map_err(err)?;
    let rows = stmt.query_map([], |row| Ok(PublicNote {
        id: row.get(0)?, release_id: row.get(1)?, revision: row.get(2)?,
        topic: row.get(3)?, keywords: row.get(4)?, explanation: row.get(5)?,
        source_url: row.get(6)?, license: row.get(7)?, reviewed_at: row.get(8)?,
        content_sha256: row.get(9)?,
    })).map_err(err)?;
    for row in rows {
        let note = row.map_err(err)?;
        if verified_shape(&note) && relevant(&note.keywords, &query) {
            notes.push(format!(
                "- [Openbare kennis; bron: {}; licentie: {}; release: {} rev {}] {}",
                note.source_url, note.license, note.release_id, note.revision, note.explanation
            ));
            if notes.len() == MAX_NOTES { return Ok(notes.join("\n")); }
        }
    }

    // Preserve V47 starter knowledge for every existing and new installation.
    let mut stmt = conn.prepare(
        "SELECT keywords, explanation FROM brain_catalog ORDER BY topic"
    ).map_err(err)?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    }).map_err(err)?;
    for row in rows {
        let (keywords, explanation) = row.map_err(err)?;
        if relevant(&keywords, &query) {
            notes.push(format!("- [ARNET meegeleverde openbare startkennis] {explanation}"));
            if notes.len() == MAX_NOTES { break; }
        }
    }
    Ok(notes.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use rusqlite::params;

    fn put(conn: &Connection, id: &str, status: &str, revision: i64, valid: bool) {
        let mut note = PublicNote {
            id: id.into(), release_id: "test-release-1".into(),
            revision, topic: "ecology".into(), keywords: "ecologie ecology".into(),
            explanation: format!("Public note {id} about ecology."),
            source_url: "https://example.org/reviewed-facts".into(),
            license: "CC0-1.0".into(), reviewed_at: "2026-11-07".into(),
            content_sha256: String::new(),
        };
        note.content_sha256 = digest(&note);
        if !valid { note.content_sha256 = "0".repeat(64); }
        conn.execute(
            "INSERT INTO brain_public_cache
             (id, release_id, revision, topic, keywords, explanation, source_url,
              license, reviewed_at, content_sha256, review_status)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![&note.id, &note.release_id, note.revision, &note.topic,
                    &note.keywords, &note.explanation, &note.source_url,
                    &note.license, &note.reviewed_at, &note.content_sha256, status],
        ).unwrap();
    }

    #[test]
    fn approved_public_cache_and_starter_notes_work_offline() {
        let conn = db::open_in_memory().unwrap();
        put(&conn, "approved", "approved", 1, true);
        put(&conn, "pending", "pending", 1, true);
        put(&conn, "revoked", "revoked", 1, true);
        put(&conn, "bad-hash", "approved", 1, false);
        // Only entries belonging to a locally recorded signed release may be read.
        conn.execute("INSERT INTO brain_public_release_state
            (release_id, revision, state, manifest_sha256, verified_at)
            VALUES ('test-release-1', 1, 'published', ?1, '2026-11-07')",
            ["a".repeat(64)]).unwrap();
        let found = reference_notes(&conn, "Wat is ecologie?").unwrap();
        assert!(found.contains("Public note approved"));
        for blocked in ["Public note pending", "Public note revoked", "Public note bad-hash"] {
            assert!(!found.contains(blocked), "{blocked} was exposed");
        }
        assert!(found.contains("https://example.org/reviewed-facts"));
        assert!(reference_notes(&conn, "fotosynthese").unwrap().contains("Plants"));
        assert!(reference_notes(&conn, "binarytree").unwrap().is_empty());
    }

    #[test]
    fn private_memories_are_not_published_to_other_users_or_public_context() {
        let a = db::open_in_memory().unwrap();
        let b = db::open_in_memory().unwrap();
        a.execute(
            "INSERT INTO agent_memories
             (agent_id, kind, project, title, content, source, approved,
              created_by, created_at, updated_at)
             VALUES ('ceo','feit','','privateword','only-in-user-A','gebruiker',1,
                     'gebruiker','2026-11-07','2026-11-07')", [],
        ).unwrap();
        assert!(reference_notes(&a, "privateword").unwrap().is_empty());
        assert!(reference_notes(&b, "privateword").unwrap().is_empty());
        let private_in_b: i64 = b.query_row(
            "SELECT COUNT(*) FROM agent_memories WHERE content='only-in-user-A'",
            [], |row| row.get(0),
        ).unwrap();
        assert_eq!(private_in_b, 0);
        assert_eq!(
            reference_notes(&a, "fotosynthese").unwrap(),
            reference_notes(&b, "fotosynthese").unwrap(),
        );
    }

    #[test]
    fn upgrade_from_v48_preserves_private_data_and_is_idempotent() {
        let conn = db::open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO agent_memories
             (agent_id, kind, project, title, content, source, approved,
              created_by, created_at, updated_at)
             VALUES ('ceo','feit','','private','must-survive','gebruiker',1,
                     'gebruiker','2026-11-07','2026-11-07')", [],
        ).unwrap();
        conn.execute_batch("DROP TABLE brain_public_cache; PRAGMA user_version=48;").unwrap();
        db::migrate(&conn).unwrap();
        db::migrate(&conn).unwrap();
        let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        let retained: i64 = conn.query_row(
            "SELECT COUNT(*) FROM agent_memories WHERE content='must-survive'",
            [], |row| row.get(0),
        ).unwrap();
        assert_eq!(version, 50);
        assert_eq!(retained, 1);
        assert!(reference_notes(&conn, "percentage").unwrap().contains("percent"));
    }
    #[test]
    fn replaying_v49_migration_keeps_review_and_revocation_state() {
        let conn = db::open_in_memory().unwrap();
        put(&conn, "keep-approved", "approved", 7, true);
        put(&conn, "keep-revoked", "revoked", 8, true);
        conn.execute("INSERT INTO brain_public_release_state
            (release_id, revision, state, manifest_sha256, verified_at)
            VALUES ('test-release-1', 7, 'published', ?1, '2026-11-07')",
            ["b".repeat(64)]).unwrap();
        // Simulate an interrupted/legacy restore where a version marker is
        // older than tables already present. Replaying the schema must be safe.
        conn.execute_batch("PRAGMA user_version=43;").unwrap();
        db::migrate(&conn).unwrap();
        db::migrate(&conn).unwrap();
        let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        assert_eq!(version, 50);
        let rows: i64 = conn.query_row("SELECT COUNT(*) FROM brain_public_cache", [], |row| row.get(0)).unwrap();
        assert_eq!(rows, 2);
        let visible = reference_notes(&conn, "ecologie").unwrap();
        assert!(visible.contains("Public note keep-approved"));
        assert!(!visible.contains("Public note keep-revoked"));
    }

    #[test]
    fn approved_but_unsigned_cache_entry_is_not_considered_public() {
        let conn = db::open_in_memory().unwrap();
        put(&conn, "unlinked", "approved", 1, true);
        assert!(!reference_notes(&conn, "ecologie").unwrap().contains("unlinked"));
        // Bundled public facts remain available offline without any release.
        assert!(reference_notes(&conn, "fotosynthese").unwrap().contains("Plants"));
    }

}
