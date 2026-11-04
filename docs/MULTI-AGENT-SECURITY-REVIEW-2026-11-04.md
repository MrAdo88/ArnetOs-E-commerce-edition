# Multi-agent security and integration review — 4 November 2026

## Review scope and integrity

- Repository: `MrAdo88/ArnetOs-E-commerce-edition`, isolated stacked PRs #133–#139.
- Compared the combined review head of PR #139 against `main`: 15 commits, 0 commits behind at time of inspection.
- The combined changes consist of the `werk.rs` workflow engine, three functional documentation files and two isolated native/desktop CI workflows.
- Existing evidence: Command Center CI, cross-platform Rust native tests (Windows, macOS, Linux), and unsigned desktop build/install/start tests on those operating systems (including .deb and AppImage) all completed successfully on their tested heads.
- Note: all existing PRs remain Draft and have no recorded independent submitted code-review approval.
- This document is a **technical assistant review**, not an independent human sign-off, penetration test or production release authorization.

## Finding SEC-01 — outbound network permitted during a local recovery

**Severity: medium (data egress, policy mismatch).** A restarted child is described as local and read-only, but `web.lezen` is a read-only tool that makes outbound HTTP(S) requests. A model could construct a URL containing sensitive context in its query parameters. This undermines the intended conservative local recovery boundary even if the primary AI provider itself is local Ollama.

**Remediation:** implement `local_recovery_tool_allowed()` as an explicit allowlist of `gegevens.vraag` and `agents.lijst`. Enforce it in the agent prompt, action policy, and low-level tool execution. Future registered read-only tools are excluded by default. Leave ordinary (non-recovery) web permissions unchanged.

## Finding SEC-02 — fail-closed verification after provider configuration changes

**Severity: defense-in-depth.** Normal work processing rechecks that a recovered child uses local Ollama without fallback. The direct `finish()` code path historically had no independent provider check before verification via `agentconfig::generate`.

**Remediation:** re-check `local_ollama_only()` at the final verification boundary and enter `BLOCKED` before calling a model if the effective model configuration is no longer eligible. Only local-source tool results count as recovery completion evidence.

## Regression evidence required

1. A recovered agent with explicit web-read permission still cannot use `web.lezen` or leak via an external URL; the tool is absent from the recovery prompt.
2. Local read-only `agents.lijst` remains usable.
3. Changing default AI to OpenAI with an otherwise default agent blocks the recovered task's final verification.
4. The regular full Command Center / Rust-core / Clippy / vulnerability CI passes on the **new exact head**.

## Remaining release gates

- Independent code and security review by an authorized reviewer.
- Interactive GUI and end-user task acceptance (the CI desktop tests are start/heartbeat smoke tests, not full UI interaction).
- Real OAuth, live Ollama and network policies, credential handling, physical input and interrupted-workflow exercises where needed.
- Check final branch-protection and required-check policy using a repository administrator's credentials (the connector does not expose protected-branch configuration).
- Do not merge stacked Draft PRs or deploy until the review and production gates are met. Merge in order #133→#134→#135→#136→#137→#138→#139→this remediation, verifying base/head and CI after each merge.
