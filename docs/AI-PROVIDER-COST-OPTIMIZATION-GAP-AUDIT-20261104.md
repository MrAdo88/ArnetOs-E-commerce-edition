# ARNET AI Provider & FinOps v2.1 — audit-first gap report
Audit 2026-11-04. Main baseline: `e95911e02e260f8f7d74a8487a4031e4d5c547e3`. Repository: E-commerce Edition only.

| Feature | Reuse | Outstanding gap |
|---|---|---|
| Existing compatible providers and /models discovery | `ai.rs` | Add direct DeepSeek and xAI; avoid duplicate adapters |
| Per-agent model primary/fallback configuration | `agentconfig.rs` | Allow new IDs; preserve ARNET LLM local-only policy |
| Default settings | `store.rs` | Register providers without changing stored defaults |
| Secure credentials | `secrets.rs` | New keyring names, no plaintext frontend storage |
| AI Connect and Settings UI | Existing `rules.ts` and screens | Extend provider list; do not introduce second screen |
| Agent specialization | `werk.rs` | Already present; no duplicate router |
| Native GGUF model runtime | Existing ARNET LLM modules | Preserve separate opt-in local path |
| Budget and usage | Existing `ai_usage`, `check_budget`, `record` | Concurrent reservations, correct unknown-token handling |
| Model quality and costs | Existing manual prices and tests | Needs versioned pricing and cost-per-successful-task benchmarks |

## Open PR conflict review
#130 and #131 modify ARNET LLM/Agent Settings; #132 Business Brain modifies `store.rs` and `types.ts`.
#142, #143, #144 are stacked browser/Linux UAT drafts. This PR is based only on main,
not any of these branches. Recheck conflicts after #132 changes, never overwrite them.

## Scope of this first draft PR
- Register `deepseek` at https://api.deepseek.com and `xai` at https://api.x.ai/v1 using the existing adapter and model discovery.
- Use separate OS-keyring secrets and maintain the independent `groq` provider.
- No fixed model default and no paid test requests; user chooses a dynamically listed model.
- Add Rust mock HTTP contract tests and a TypeScript registry regression test.

## Explicitly NOT complete
Streaming, function/tool calls, JSON schema enforcement, reasoning capability discovery,
pricing tier discovery, reliable reasoning/cache token metering, concurrency-safe hard budgets,
Free Local routing, smart model selection and platform acceptance must be built/tested in later PRs.
Current Anthropic API code opts in to provider-side fallback, and existing token decoding reports
missing usage as zero; both require a separate fail-closed FinOps fix before strict budgeting.
Do not advertise production readiness from successful compilation alone.

Documentation: https://api-docs.deepseek.com/api/list-models/ and
https://docs.x.ai/developers/rest-api-reference/inference/models.
No merge, paid smoke test or deployment without explicit approval.
