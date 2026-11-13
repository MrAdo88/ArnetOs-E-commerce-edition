# ARNET Brain v49 — Public knowledge cache (phase 1)

## Purpose

This is an offline-first **public-knowledge cache foundation**, not a live
multi-user cloud service. It extends the existing /brain general-question
path (PR #191) with provenance-labelled public notes, while preserving
existing user memories, Learning Studio records, and the five built-in
topics. It does not change the selected provider or its consent gate.

### Data boundaries

| Data | Storage | Used by /brain public notes? |
| --- | --- | --- |
| Built-in public starter catalogue | `brain_catalog` (local SQLite) | Yes |
| Future reviewed public releases | `brain_public_cache` (local SQLite) | Only approved and integrity-checked rows |
| Personal/per-agent memories | `agent_memories` (workspace SQLite) | **No** |
| Private documents and embeddings | `learn_sources` / `learn_chunks` | **No** |
| Conversations, accounts, customer records | Existing local tables | **No** |

A new install and an upgraded install receive the same bundled public
starter topics. Each workspace continues to use its own SQLite file.

## Version 49

`brain_public_cache.sql` adds an initially **empty** table with
`id`, `release_id`, `revision`, `topic`, `keywords`,
`explanation`, `source_url`, `license`, `reviewed_at`,
`content_sha256`, and `review_status` (pending/approved/revoked).

Only `approved` rows with well-shaped metadata and a matching canonical
SHA-256 integrity digest enter general-question context. The reader
returns at most three matching notes, and falls back to the original
starter catalogue. No personal table is ever queried by the public reader.

**Important:** A checksum is not a publisher signature. An approved
SQLite flag alone is not proof that remote material is authentic or
legally reusable. No remote import or approval API is exposed here.

## Required gate before cloud sync

A future central PostgreSQL/pgvector distribution service must:

1. Sign release manifests with a trusted, rotated publishing key.
2. Authenticate server responses and verify the signature locally.
3. Check content licensing, provenance, review status, revision monotonicity
   and the manifest's full content digest before committing an update.
4. Apply all inserts, replacements and revocations atomically and
   preserve a rollback path.
5. Separate globally licensed knowledge from private user/workspace
   memories at the server and in access policies (including RLS).
6. Never upload user messages, agent memories, document content, embeddings,
   secrets or task results by default.
7. Keep synchronization optional; fail safely when offline and allow
   administrators to revoke bad releases.
8. Verify GDPR rights, deletion propagation and security tests before
   offering account-wide cloud synchronization.

No public cache publication or cloud sync must be enabled until all
the above conditions are implemented and tested.

## Acceptance and known limitations

The Rust tests cover:

- Bundled starter knowledge still accessible on a clean install.
- Only approved and integrity-checked cached notes are visible.
- Pending, revoked and corrupted cached notes are excluded.
- Private memories never appear in public knowledge context.
- Two separate workspace databases cannot see one another's private rows.
- Repeated migration from 48 to 49 retains user memory and keeps the
  existing catalogue.

**Not yet delivered:** provider-authenticated sync, signatures, ingestion
review dashboard, cloud account/tenant isolation, remote key management,
user-facing controls, package installer/E2E acceptance or live provider
verification. PR #192 remains an independent in-progress business Brain
change; this branch must be rebased and revalidated if it later affects
the same files.

Do not mark this phase release-ready until its exact final commit passes
CI and a separate reviewer confirms these boundaries.
