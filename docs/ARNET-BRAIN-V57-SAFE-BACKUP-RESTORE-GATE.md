# ARNET Brain V57 — fail-closed backup restore against signed checkpoint

**Draft; stacked on PR #201 (V56) → PR #200 (V55) → #199 → #198 → #197 → #196 → #195 → #193.**

## Behavior
- The public `backup::restore()` API still requires the user's explicit emergency
  stop, a valid password-protected backup, and SQLite integrity/migration checks.
- Before any live settings, database, pending log, proxy state or restoration
  data is touched, its **temporary** restored SQLite candidate is compared to
  the independently signed, pinned publisher checkpoint in OS credential
  storage plus the signed, hash-bound V56 sidecar.
- A full authenticated release ledger match is required: signed release ID,
  revision, published/revoked state, manifest digest, exact release count,
  valid checkpoint freshness and sequence.
- A restored older revision, missing or revoked entry, corrupt sidecar,
  unavailable/locked OS credential, expired signed proof or other validation
  error rejects the whole restore **before changing the live database**.
- A plain-language Dutch error tells the user the backup was not restored,
  the existing data was preserved, and they should use a matching verified
  backup or obtain a trusted public-knowledge update. **No skip switch** and
  no acceptance of user-provided public keys.
- The production trust list is still intentionally empty, therefore no OS
  checkpoint or remote publisher is activated by this phase. Legacy
  installations continue their existing private-data backup workflow.

## Risk decisions
- **Conservative rejection:** If an authenticated checkpoint differs, the
  whole backup is denied instead of silently importing older public notes.
  This protects integrity but may temporarily prevent recovery of unrelated
  private data. A future reviewed selective-private-data recovery workflow
  must quarantine all public knowledge safely and provide a separate UX.
- The code checks the candidate before committing it, not solely after the
  restore. Post-restore-only auditing is too late for data-loss avoidance.
- In-process test seam injects an independent synthetic checkpoint policy.
  The test asserts older candidate rejection preserves live tasks, settings,
  release ledger and log. Another test simulates an unavailable OS keyring.
  Cryptographic signing, 256-item sidecar and real native OS keyring are
  covered by preceding V50–V56 tests.
- The check relies on the existing workspace context chosen by ARNET and
  normal cooperative checkpoint writer-lock behavior. A malicious same-user
  actor, a compromised executable, rollback of *both* SQLite and keyring
  plus sidecar, or a false publisher signature remain outside the bounded
  local threat model.

## Acceptance and release blocks
- Targeted `backup::tests::checkpoint_mismatch_blocks_restore_before_live_database_or_settings_change`
  and `backup::tests::unavailable_os_checkpoint_fails_closed_before_restore`
  run on Ubuntu 24.04, Windows 2025 and macOS 15.
- Entire Command Center/Rust/Clippy CI must PASS at the exact final PR head.
- Real desktop restored backups with an activated publisher need independent
  E2E, failure/UX/accessibility and crash/restart tests before product launch.
- Independently reviewed key lifecycle and independent human security review
  required before any Ready/merge/release.

**No merges, deployments, production keys, real users, Supabase mutations,
remote sync or other repository changes.**
