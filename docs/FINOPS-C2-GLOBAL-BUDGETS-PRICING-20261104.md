# ARNET OS — FinOps C2 (stacked on C1)

Scope: only MrAdo88/ArnetOs-E-commerce-edition. This change **depends on PR #147**. Its PR targets the isolated C1 feature branch, not main.

## Implemented

- Reuse the existing agentconfig budget check, ai_usage, C1 ai_budget_reservations and all request/model dispatchers. No duplicate routing or usage system.
- SQLite migration 38 adds one organization-level/operator-owned policy. Capped requests atomically check global per-attempt, daily and monthly limits along with the pre-existing agent limits.
- Backwards-compatible per-agent cents_per_request field, with a UI in Agent Settings.
- AI Connect provides explicit shared budget controls and read-only outstanding reservation review; unknown billing is never silently released.
- User-triggered public HTTPS OpenRouter tariff lookup displays exact model-specific indicative USD-per-million-token pricing; never silently converted into EUR or used as budget pricing.
- Tests for shared multi-agent concurrency, per-call caps, unknown historical billing, reopening and exact-model public price parsing.

## Limitations and follow-up

1. Estimated cost is not a mathematically strict provider billing cap. Hidden reasoning, tiered rates, tool costs and provider-side model routing may exceed estimates.
2. OpenRouter tariffs are USD (not EUR) and can vary by provider/variant. No automatic FX, tax, tier or model-currency substitution is performed. Other provider price feeds remain pending.
3. A pending/uncertain entry requires individually matched provider billing/request evidence before it may be reconciled; no automatic write-down or refund until vendor request IDs can be captured reliably.
4. Shared limits cover processes using the same local SQLite database. A separate machine/install needs remote aggregate enforcement.
5. Legacy direct AI calls that bypass agentconfig::run_metered need an invocation census for full spend guarantees.
6. Anthropic server-side fallback patch is a separate draft PR #146; do not represent provider-side model selection as strictly controlled until resolved.
7. No merge, release, deployment, or paid API smoke tests are permitted without explicit approval.

## Verification gate

Final commit needs clean TypeScript frontend checks, Rust core test, Clippy, agent-runtime, Tauri and dependency audit CI before release recommendation. Native Windows/macOS/Linux acceptance remains a separate gate.