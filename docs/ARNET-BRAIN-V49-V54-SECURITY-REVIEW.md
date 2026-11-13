# ARNET Brain V49–V54 — internal source-security review and release gate

**Status: Draft; internal code review, NOT an independent external security audit or production release authorization.**

**Baseline verified:** PR #199 at exact head `9a8e0881309919d262181cc193bd8a1974537f10`.
Regular CI run `42422218787`: completed/success. Native OS credential run
`42422176573`: Windows 2025, macOS 15, Ubuntu 24.04 each completed/success.
PRs #193, #195, #196, #197, #198, #199 remain stacked Draft.
No merge/deployment/production publisher key/live database mutation.

**Scope:** `brain_shared.rs`, `brain_catalog.sql`, `brain_public_cache.sql`,
`brain_sync.rs`, `brain_checkpoint.rs`, `brain.rs`, `db.rs`, `backup.rs`,
workspace/keyring code and isolated acceptance workflows.

## Findings, severity and reproducible evidence

| ID | Severity | Status | Finding and required follow-up |
| --- | --- | --- | --- |
| S-01 | HIGH | **FIX IN THIS DRAFT — CI PENDING** | The bundled V47 notes were read directly from mutable SQLite `brain_catalog` in `brain_shared::reference_notes`. A local database writer could inject a matching keyword/explanation into the Brain's system prompt with no Ed25519 check. This patch makes the five starter notes compiled-in Rust constants; SQLite catalog remains only for backward-compatible migration. Tests change/insert/drop SQLite catalog entries and require unchanged trusted built-ins; seed-parity test guards drift. |
| S-02 | HIGH | **OPEN** | The checkpoint proof is stored in one OS credential as base64 of a potentially 64-KiB signed manifest plus JSON. Microsoft documents `CRED_MAX_CREDENTIAL_BLOB_SIZE` as **5×512 = 2,560 bytes** for `CREDENTIALW.CredentialBlobSize`. The V54 smoke saves only a small one-release fixture, not the maximum 256-release catalogue. This will prevent larger legitimate checkpoints from being saved on Windows. Before production, store a *small authenticated digest/sequence anchor* in OS storage and the full signed proof in an authenticated sidecar with safe crash recovery, or document and enforce a much smaller limit. Add size-boundary E2E on all three OSes. Source: https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw |
| S-03 | MEDIUM | **OPEN** | `backup::restore` migrates an archived database but does not itself notify the user that the external signed high-watermark differs. `verified_cached_notes` blocks mismatched cached notes whenever a production publisher key is pinned; the **user-facing restore flow** still needs explicit post-restore checkpoint audit + warning/recovery UX. |
| S-04 | MEDIUM | **OPEN** | `brain_shared::reference_notes` appends signed publisher explanations into model reference text. `brain::SYSTEM` tells the model to treat notes as data, not instructions, but that alone is not a strict execution boundary. Before production signer activation: test adversarial signed-source prompt injection, provenance labels and constrained output. |
| S-05 | LIMITATION | **OPEN** | Whole-device rollback (including both SQLite and OS credential store), compromised local executable or signing key are outside the stated threat model. Offline clients cannot learn future key revocation. Plan authenticated remote/freshness checks and key-rotation policy before relying on this for real-time knowledge. |
| S-06 | RELEASE GATE | **OPEN** | Real publisher trust pins remain empty. No signing service, verified key rotation/revocation, actual Supabase/RLS acceptance, packaged Tauri desktop E2E, locked OS user-session tests or independent human security review. CI green is not a production signoff. |
| S-07 | AVAILABILITY | **OPEN** | A corrupt/blocked SQLite public-cache query can make `reference_notes` error before returning the embedded starter catalogue. A future phase should implement bounded, observable fail-closed cache fallback without swallowing genuine database corruption. |

## Verified PASS — scope-limited

- **V49 private/public separation by reviewed reader paths:** `brain_shared` reads only verified public cache and the bundled notes, not agent memory, documents or conversations. Existing tests demonstrate workspace/agent separation. This is not a global proof that every unrelated app or remote integration is isolated.
- **V50 Ed25519 import**: domain-separated signature, fixed protocol, canonical manifest, bounds, license gate, SHA-256, release revision/revocation checks; production publisher pins empty.
- **V51 persisted evidence**: reader rechecks full persisted signature and exact cache row set on access, including after SQLite restart. Unsigned approval flag alone is not enough.
- **V52 external checkpoint**: signed independent high-watermark verifies release digest/state/revision; expired proof blocks public-cache usage. Full-device rollback remains out of scope.
- **V53 cooperative writer lock**: per-workspace OS file lock serializes keyring read/compare/write; bounded contention fails closed; advisory lock not a hardware security boundary.
- **V54 real hosted-runner credential smoke**: exact baseline SHA passed Windows Credential Manager, macOS Keychain and Linux GNOME Secret Service with disposable test credentials; **not** packaged desktop or a real end-user session.
- **Consent in `brain.rs`**: non-local provider requests require explicit selected provider consent and budget check in the reviewed call path. Other app routes not exhaustively audited.

## Required security acceptance before merge/Ready

1. Prove S-01's new tests and the full regular CI on the **exact final head of this Draft**; confirm the targeted Ubuntu/Windows/macOS matrix on the same SHA. Do not inherit PASS from an older head.
2. Fix S-02 Windows credential capacity, test max supported signed checkpoint and atomic sidecar/keyring recovery.
3. Integrate restore audit and user-visible rollback/revocation alerts; test offline expiry and controlled recovery.
4. Perform actual desktop-package acceptance with real, locked/unlocked user profiles on all three operating systems.
5. Implement independently reviewed publisher key lifecycle (no remote-supplied anchors), explicit sync consent and Supabase row-level security tests.
6. Obtain an **independent human security review** and threat-model approval, then assess the complete stacked PR sequence before any Ready, merge or deployment.

**No automatic real credentials, production keys, cloud data transfers or deployments are permitted.**
