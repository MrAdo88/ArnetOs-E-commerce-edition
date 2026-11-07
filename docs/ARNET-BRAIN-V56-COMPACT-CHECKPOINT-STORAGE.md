# ARNET Brain V56 — compact keyring anchor and immutable signed proof

**Draft only.** Stacked on PR #200 → #199 → #198 → #197 → #196 → #195 → #193.
No production publisher key, cloud sync, real customer credentials, migration
to live systems, deployments or merges.

## Problem

The previous V52–V54 model encoded up to 64 KiB of signed checkpoint JSON
in a single operating-system credential. Windows Credential Manager's
`CREDENTIALW.CredentialBlob` is limited to 2,560 bytes. Small V54 one-release
smoke fixtures passed but did not exercise a full 256-release checkpoint.

## New storage protocol

1. The publisher signs a canonical, bounded, domain-separated Ed25519
   checkpoint. No external or user-provided public key is trusted.
2. Under the existing workspace-scoped interprocess file lock, compare the
   prior **authenticated** checkpoint sequence to the incoming sequence.
3. Write the full signed checkpoint (JSON container with base64 manifest,
   signature and pinned key ID) into a private, immutable, content-addressed
   sidecar at `<workspace-config>/brain-checkpoint-proofs/<sha256>.signed`.
   Use an unpredictable temporary file, sync its contents, then publish
   with no-clobber semantics. Never overwrite the previous proof.
4. After the sidecar is durable, save only a compact JSON anchor to the OS
   credential store: protocol, monotonic sequence, pinned signer ID and
   SHA-256 of the complete signed sidecar container. Anchor is explicitly
   limited to 512 bytes — below Windows' 2,560-byte threshold.
5. On **every** public-cache read: acquire the same workspace lock, read the
   OS credential, reject any malformed/unrecognized anchor, load the named
   sidecar, verify its exact hash, its signed manifest, its trusted pinned
   publisher, expiry, publication state and equality of signed sequence to
   credential sequence. The V51 cache check still verifies every row.
6. The sidecar remains outside SQLite, does not contain customer memories,
   and is not included in ARNET's SQLite backup. A restored earlier SQLite
   release fails against the current keyring high-watermark.
7. Any error (absent/tampered sidecar, locked keyring, invalid signature,
   sequence mismatch or untrusted publisher) fails closed for imported public
   cache; the compiled five-note starter catalogue remains available.

## Crash behavior

The full signed proof is made durable **before** committing the compact
OS credential anchor. If the process stops between these steps, the old
anchor and old proof remain valid. A new orphaned sidecar may remain but is
not trusted or used. If a credential update succeeds, its referenced sidecar
already exists. All cooperating writers use the per-workspace V53 OS lock.

## Automated evidence to require

- Pure Rust tests: 64-KiB payload, compact anchor below 512 bytes, corruption,
  deleted sidecar, path traversal, Unix symlink and simulated interruption.
- Signed checkpoint tests: Ed25519, 256 sorted release records, exact signed
  sequence vs OS anchor, expiry, revocation and monotonically increasing
  updates. The production publisher list remains empty.
- Native Windows Credential Manager / macOS Keychain / Linux Secret Service
  tests on isolated GitHub-hosted runners with 256 signed public release
  records and the compact anchor, plus isolated-credential cleanup.
- Regular Rust, Clippy, Tauri, frontend and security CI on exact final SHA.

## Open security limitations (not a release)

- A malicious process that compromises the OS credential store and both the
  sidecar and app trust keys can still forge or roll back state.
- Whole-device snapshots can restore SQLite, keyring and sidecars together.
  External authenticated checkpoint freshness is required to detect that.
- The pre-existing app config directory is assumed to be owned by the current
  user. Sidecar subdirectory and files are checked for symlinks and written
  privately on Unix; pre-existing parent-path symlink races and malicious
  same-user local processes require an additional OS-specific threat review.
- macOS/Windows filesystem crash-durability semantics differ; perform
  kill/restart and volume-failure acceptance on packaged desktop apps.
- Windows Credential Manager may not support storing/reading credentials
  when running without the normal user identity; the isolated CI test does
  not certify packaged app login sessions.
- An independent security review is necessary for key rotation, rollback
  threat modeling, directory integrity and any eventual production enablement.

**Do not Ready/merge/deploy until all CI, real desktop acceptance and independent
security review gates have passed.**
