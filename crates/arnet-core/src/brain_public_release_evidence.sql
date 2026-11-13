-- V51: persist Ed25519 proofs for offline re-verification of PUBLIC releases.
-- A checksum/status row alone is not trustworthy. Read paths must verify the
-- pinned publisher key, signed bytes and exact cache content before use.
CREATE TABLE IF NOT EXISTS brain_public_release_evidence (
    release_id TEXT PRIMARY KEY NOT NULL CHECK(length(release_id) BETWEEN 1 AND 60),
    key_id TEXT NOT NULL CHECK(length(key_id) BETWEEN 1 AND 100),
    manifest_bytes BLOB NOT NULL CHECK(length(manifest_bytes) BETWEEN 1 AND 262144),
    signature_ed25519 BLOB NOT NULL CHECK(length(signature_ed25519) = 64),
    FOREIGN KEY (release_id) REFERENCES brain_public_release_state(release_id)
);
