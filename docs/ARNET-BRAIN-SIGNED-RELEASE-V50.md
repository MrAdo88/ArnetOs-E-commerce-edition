# ARNET Brain — signed public knowledge bundles (SQLite V50)

**Status: prototype on an isolated branch. No automatic synchronization, no
production trust key, no network calls, no Supabase changes, no merge.**

This phase is stacked on PR #193 (the local V49 cache), independent of
PR #192 (provider consent/business analysis) and PR #194 (server proposal).

## Trust model

- The existing public starter catalogue remains readable offline.
- Only public, reviewed and independently **Ed25519-signed** releases may be
  imported. A remote service must never tell the client which verification
  key is trusted. Public keys require independent review and pinning in an
  application release. The production trust list is intentionally **empty**.
- Every release has a unique ID, monotonically increasing revision, and
  a signed `published` or `revoked` state. Revocation is a signed tombstone
  and removes the release's cached items in the *same SQLite transaction*.
  Republishing a revoked ID is forbidden; create a new release ID instead.
- Even entries labelled `approved` in the cache are ignored unless there
  is matching release metadata in `brain_public_release_state`.
- An item is further checked against a length-prefixed SHA-256 digest of
  its ID, release, revision, topic, keywords, explanation, URL, license and
  review timestamp. This is an **integrity** check, not a signature.
- Private memories, account identities, documents, conversations, usage
  metrics and model-provider credentials are never read or transmitted.
- The signer and server from PR #194 have **not** been implemented.

## Signed wire format V1

Use UTF-8 JSON serialized in the exact field order below, without
additional fields, whitespace, or pretty-printing. The signature covers
`b"ARNET-BRAIN-PUBLIC-RELEASE-V1\\0" + manifest_bytes` (the `\\0`
represents a single zero byte, not a slash-character).

```json
{
  "protocol": "arnet.brain.public.v1",
  "release_id": "open-science",
  "revision": 1,
  "state": "published",
  "issued_at": "2026-11-07T19:00:00+00:00",
  "expires_at": "2026-11-10T19:00:00+00:00",
  "items": [
    {
      "id": "photosynthesis",
      "topic": "biology",
      "keywords": "fotosynthese photosynthesis",
      "explanation": "Light powers photosynthesis in plants.",
      "source_url": "https://example.org/biology",
      "license": "CC0-1.0",
      "reviewed_at": "2026-11-07T19:00:00+00:00",
      "content_sha256": "<64 lowercase hex digits for the local cache item>"
    }
  ]
}
```

The example is explanatory, not canonical signed bytes: it is pretty
printed and does not contain a valid content digest or signature.
The schema's `manifest_bytes`, `signer_key_id` and
`signature_ed25519` from PR #194 can carry this protocol after review.

The *actual* importer validates signature **before parsing JSON**, requires
exact byte-for-byte reserialization, and rejects unknown/duplicate fields,
expired or future-dated manifests, durations above 30 days, over 128 items,
duplicate IDs, invalid sources, unlicensed content and wrong checksums.

Only **CC0-1.0** is currently importable. Although V49 supports CC BY in
its schema, the user interface does not yet preserve or show required
attribution. CC BY releases therefore fail closed until that is fixed.

## Installation and privacy

- SQLite migration V50 adds `brain_public_release_state` to the existing
  per-workspace database. It does **not** migrate or duplicate private data.
- Once the importer verifies the manifest, it acquires one SQLite write
  transaction, checks the stored revision, removes prior rows for that
  release, inserts approved items and advances the release state.
- All other releases and private tables remain untouched. Any SQL failure
  rolls the operation back.
- Replays, rollback to older revisions, invalid keys, malformed formats,
  invalid licenses, signature changes, or malformed data never update rows.
- A restored old backup could also restore an old release ledger. A future
  deployment needs an independent rollback-resistant checkpoint for that
  stronger threat model (for example an authenticated server checkpoint).
- Offline devices cannot learn about new revocations until reconnecting.
  Show last verification time in a future UI; never claim real-time freshness.

## Validation and release gate

Unit tests use a deterministic **test-only** Ed25519 key to check accepted
public content, private-memory isolation, forged keys, tampering, replay,
revocations, duplicates, unsupported licensing and expiry. The test seed
is not installed in production.

Full CI, cross-platform native acceptance, signature key provisioning,
actual server/publisher/RLS tests and product UX remain separate gates.
No automatic sync, network fetch, deployed migration or production release
is authorized by this proof-of-concept.
