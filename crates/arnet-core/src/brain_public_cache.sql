-- V49: Local, read-only consumption cache for future *reviewed public* releases.
-- This table contains no user/agent/workspace memory and is never auto-populated
-- from agent_memories, learn_sources, conversations or customer data.
-- A future sync adapter must verify a trusted publisher signature and licensing
-- BEFORE marking a row approved. SHA-256 provides integrity, NOT authenticity.
CREATE TABLE IF NOT EXISTS brain_public_cache (
    id               TEXT PRIMARY KEY NOT NULL CHECK(length(id) BETWEEN 1 AND 100),
    release_id       TEXT NOT NULL CHECK(length(release_id) BETWEEN 1 AND 100),
    revision         INTEGER NOT NULL CHECK(revision > 0),
    topic            TEXT NOT NULL CHECK(length(topic) BETWEEN 1 AND 100),
    keywords         TEXT NOT NULL CHECK(length(keywords) BETWEEN 1 AND 500),
    explanation      TEXT NOT NULL CHECK(length(explanation) BETWEEN 1 AND 1000),
    source_url       TEXT NOT NULL CHECK(source_url LIKE 'https://%'),
    license          TEXT NOT NULL CHECK(license IN ('CC0-1.0', 'CC-BY-4.0')),
    reviewed_at      TEXT NOT NULL CHECK(length(reviewed_at) BETWEEN 10 AND 40),
    content_sha256   TEXT NOT NULL CHECK(length(content_sha256) = 64),
    review_status    TEXT NOT NULL DEFAULT 'pending'
                     CHECK(review_status IN ('pending', 'approved', 'revoked'))
);
CREATE INDEX IF NOT EXISTS brain_public_cache_approved ON brain_public_cache(review_status, topic, id);
