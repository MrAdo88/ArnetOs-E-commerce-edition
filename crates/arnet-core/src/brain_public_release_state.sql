-- V50: replay-resistant state for independently verified PUBLIC releases.
-- Never written from user, agent, account, or private document content.
-- Only an Ed25519-verified bundle may advance the release revision.
CREATE TABLE IF NOT EXISTS brain_public_release_state (
    release_id TEXT PRIMARY KEY NOT NULL CHECK(length(release_id) BETWEEN 1 AND 60),
    revision INTEGER NOT NULL CHECK(revision > 0),
    state TEXT NOT NULL CHECK(state IN ('published', 'revoked')),
    manifest_sha256 TEXT NOT NULL CHECK(length(manifest_sha256) = 64),
    verified_at TEXT NOT NULL
);
