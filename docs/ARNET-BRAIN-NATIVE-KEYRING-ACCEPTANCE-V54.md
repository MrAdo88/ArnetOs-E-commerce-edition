# ARNET Brain — V54 native OS credential acceptance (Draft)

This phase tests **real operating-system credential backends**, not only
in-memory mocks. It builds upon PR #198, which depends on PR #197 → #196 →
#195 → #193. Nothing is merged or deployed.

## Isolated scope

The existing `#[ignore]` native smoke test in `brain_checkpoint.rs` is
explicitly invoked by the dedicated workflow:

```
cargo test --locked --lib brain_checkpoint::tests::isolated_os_credential_smoke_without_real_arnet_credentials -- --ignored --exact --nocapture
```

Each attempt creates a unique test-only keyring **service** and two independent
test-only credential **accounts**. It signs a synthetic public checkpoint with
an in-process deterministic *test-only* Ed25519 key, saves the exact signed
bytes, reopens a credential handle, verifies both stored bytes and signature,
checks an in-memory public release ledger, rejects access to another
workspace's test account, then deletes the credentials. A Drop guard also
provides best-effort cleanup if the test fails.

This does **not** install a production publisher key, request external
credentials, use customer workspaces or contact any remote service.

## Operating systems

- **Windows 2025 runner:** direct Windows Credential Manager backend.
- **macOS 15 runner:** direct Apple Keychain backend.
- **Ubuntu 24.04 runner:** fresh, headless D-Bus session with a dedicated
  ephemeral GNOME Secret Service instance. The runner profile is isolated.
- All jobs run on separate GitHub-hosted runners, with read-only repository
  permissions. There are no repository or cloud secrets, no live account
  login and no API calls to LLM providers.
- A single dedicated cross-platform matrix runs on the targeted workflow
  change; normal source commits do not repeatedly consume three OS runners.

## What successful tests prove

- Backend access is possible in the configured isolated CI session.
- Saved test-only credential bytes survive reopening of the handle.
- A real OS keyring can round-trip a domain-separated, signed checkpoint.
- Namespace separation works between two test credential identities.
- Explicit credential deletion works on that runner.

## What tests do *not* prove

- Real end-user keyring access in Tauri desktop apps or locked profiles.
- Actual production publisher identity/signing/key rotation.
- Atomic credential compare-and-swap across independent non-cooperating
  processes (PR #198 covers cooperating processes via advisory file lock).
- Survivability of host reinstall/OS credential migration or a malicious
  system snapshot restoring both SQLite and the OS keyring.
- Supabase policy correctness, production syncing, packaging, WebView,
  Ollama, external OAuth or real user data.

CI on the exact commit, a separate security review and human desktop
acceptance remain mandatory before any release.

**No merges, Ready status, deployments, publications, production signing
keys or live database writes are authorized by this branch.**
