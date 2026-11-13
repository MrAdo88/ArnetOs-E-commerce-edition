# ARNET Brain V51 — offline Ed25519 evidence revalidation

**Draft security hardening stacked on PR #195, which depends on PR #193.
Not a released or deployed synchronisation service.**

## What changed

- SQLite V51 adds a per-workspace `brain_public_release_evidence` table with
  `release_id`, `key_id`, `manifest_bytes` and `signature_ed25519`.
- Signed evidence and V50 release ledger updates are stored atomically with
  the public note cache. Private memories and workspace data are never used
  to generate public releases.
- The Brain's reader ignores an `approved` cache row unless the corresponding
  release proof exists **and** is verified against a locally pinned trusted
  publisher's Ed25519 public key.
- Reading independently checks domain-separated signature, canonical JSON,
  manifest SHA-256, release ID, revision, publication state, time bounds,
  licensing, metadata digests and a byte-for-byte-equivalent cache item set.
  A forged `approved` row and locally recomputed SHA-256 are insufficient.
- Releases with missing, changed, expired or unsigned proof are omitted.
  The five bundled starter knowledge topics continue to work offline.
- Database migration is transactional and idempotent. V50 databases without
  persisted proofs fail closed: their former cached notes do not become
  remotely trusted merely because a legacy `approved` flag exists.
- A future trusted publisher can install a separately reviewed public key
  in the app build. The production trust list is deliberately empty today;
  no remote sync, signing service, API key or migration was deployed.

## Threat model and limitations

This protects public-cache reads against edits to the writable SQLite
cache and ledger made **without** the trusted publisher's private key.
The importer and reader verify the same signed canonical manifest, and
the full cached item set must match that manifest exactly.

It does **not** protect against:
- An attacker who replaces the executable or its compiled key pins.
- An attacker with the trusted publisher's signing key.
- A full rollback of the entire database to an older, still-valid **signed**
  publication before the client receives a revocation. Strong rollback
  resistance needs a second independently authenticated checkpoint.
- An offline device learning a server-side revocation or key rotation that
  occurred while disconnected.
- Edits to the *bundled* starter catalogue, which is a separate trust domain.
- Malware modifying unrelated private workspace records.

Every signed manifest currently expires within 30 days, so a device offline
past expiry falls back to the built-in catalogue rather than claiming freshness.

## Tests and remaining release gates

Unit tests prove:
- Import a signed release, close/reopen the SQLite file, reverify and read.
- Recompute SHA-256 after editing a cache row: the signed bundle still rejects it.
- Tamper with the stored signature or ledger status: notes become invisible.
- Forge an `approved` cache entry and release ledger without a signed proof:
  it is not returned.
- Existing V50 signature, revocation, replay, expiration, license and rollback
  tests, plus the synthetic schema-34 backup test, continue to pass.
- Source and user data stay separate per workspace.

The test-only deterministic signing seed/public key are compiled under
`#[cfg(test)]`; they are **not** accepted by the production importer.

Still required: CI success on exact final head; confirmed Ubuntu/Windows/macOS
native matrix; external security review; key-management lifecycle, issuance
and revocation, trusted update infrastructure, genuine signer setup, actual
Supabase RLS acceptance, and desktop package E2E.

**No merge, deployment, Ready transition, signing key activation or live
database mutation is authorized by this security prototype.**
