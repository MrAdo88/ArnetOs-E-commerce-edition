-- PROPOSAL ONLY: NOT a deployed migration.
-- Target: separate ARNET OS Supabase project, PostgreSQL 17.
-- Generate a properly numbered migration with Supabase CLI AFTER acceptance.
-- This script contains PUBLIC LICENSED FACTS ONLY. Do NOT add user-specific
-- memories, chats, learn_chunks, documents, account information or secrets.
--
-- Trust model: publisher signs canonical manifest bytes with Ed25519 in a
-- backend process. Desktop verifies with a pinned publisher public key
-- shipped in the application; this database MUST NOT be treated as a
-- trusted key authority. SHA-256 alone is NOT a signature. Never promote
-- cached content solely from a row's status or checksum.
BEGIN;

CREATE TABLE public.brain_public_releases (
    release_id TEXT NOT NULL CHECK (length(release_id) BETWEEN 1 AND 100),
    revision INTEGER NOT NULL CHECK (revision > 0),
    state TEXT NOT NULL DEFAULT 'draft'
        CHECK (state IN ('draft', 'published', 'revoked')),
    signer_key_id TEXT NOT NULL CHECK (length(signer_key_id) BETWEEN 1 AND 100),
    manifest_bytes BYTEA NOT NULL
        CHECK (octet_length(manifest_bytes) BETWEEN 1 AND 1048576),
    manifest_sha256 TEXT NOT NULL CHECK (manifest_sha256 ~ '^[a-f0-9]{64}$'),
    signature_ed25519 BYTEA NOT NULL CHECK (octet_length(signature_ed25519) = 64),
    reviewed_at TIMESTAMPTZ NOT NULL,
    published_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (release_id, revision),
    CHECK (state <> 'published' OR (published_at IS NOT NULL AND revoked_at IS NULL)),
    CHECK (state <> 'revoked' OR revoked_at IS NOT NULL)
);

CREATE TABLE public.brain_public_entries (
    release_id TEXT NOT NULL,
    revision INTEGER NOT NULL,
    item_id TEXT NOT NULL CHECK (length(item_id) BETWEEN 1 AND 100),
    topic TEXT NOT NULL CHECK (length(topic) BETWEEN 1 AND 100),
    keywords TEXT NOT NULL CHECK (length(keywords) BETWEEN 1 AND 500),
    explanation TEXT NOT NULL CHECK (length(explanation) BETWEEN 1 AND 1000),
    source_url TEXT NOT NULL CHECK (source_url LIKE 'https://%'),
    source_title TEXT NOT NULL CHECK (length(source_title) BETWEEN 1 AND 300),
    license TEXT NOT NULL CHECK (license IN ('CC0-1.0', 'CC-BY-4.0')),
    license_attribution TEXT NOT NULL DEFAULT '',
    review_state TEXT NOT NULL DEFAULT 'pending'
        CHECK (review_state IN ('pending', 'approved', 'revoked')),
    content_sha256 TEXT NOT NULL CHECK (content_sha256 ~ '^[a-f0-9]{64}$'),
    reviewed_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (release_id, revision, item_id),
    FOREIGN KEY (release_id, revision)
        REFERENCES public.brain_public_releases(release_id, revision)
        ON DELETE RESTRICT,
    CHECK (license <> 'CC-BY-4.0' OR length(trim(license_attribution)) > 0)
);

CREATE INDEX brain_public_entries_topic_idx
    ON public.brain_public_entries (topic, item_id);

-- Defense in depth: even clients with a publishable key cannot submit data.
-- Keep everything in one transaction to avoid temporary default grants
-- exposing tables before RLS and REVOKE have been applied.
ALTER TABLE public.brain_public_releases ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.brain_public_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.brain_public_releases FORCE ROW LEVEL SECURITY;
ALTER TABLE public.brain_public_entries FORCE ROW LEVEL SECURITY;

REVOKE ALL ON public.brain_public_releases FROM PUBLIC, anon, authenticated;
REVOKE ALL ON public.brain_public_entries FROM PUBLIC, anon, authenticated;

GRANT SELECT ON public.brain_public_releases TO anon, authenticated;
GRANT SELECT ON public.brain_public_entries TO anon, authenticated;

-- A trusted backend holding a never-client-exposed service_role credential
-- manages review/publication; no client INSERT/UPDATE/DELETE RLS policies.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.brain_public_releases TO service_role;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.brain_public_entries TO service_role;

CREATE POLICY brain_public_release_read
    ON public.brain_public_releases
    FOR SELECT TO anon, authenticated
    USING (state IN ('published', 'revoked'));

CREATE POLICY brain_public_entry_read
    ON public.brain_public_entries
    FOR SELECT TO anon, authenticated
    USING (
        review_state = 'approved'
        AND EXISTS (
            SELECT 1 FROM public.brain_public_releases r
            WHERE r.release_id = brain_public_entries.release_id
              AND r.revision = brain_public_entries.revision
              AND r.state = 'published'
        )
    );

COMMIT;

-- The desktop MUST NOT trust any item until it independently:
-- (1) fetches release signature and manifest bytes; (2) checks pinned key,
-- (3) checks SHA-256; (4) parses canonical manifest and reconciles EVERY
-- returned item; (5) verifies revision monotonicity and revocation; and
-- (6) imports atomically into the per-workspace offline V49 cache.
--
-- Offline revocations cannot be guaranteed until reconnection.
-- This proposal does not create an importer, provider key, publisher or sync.
