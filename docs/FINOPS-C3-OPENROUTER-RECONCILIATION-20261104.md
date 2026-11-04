# ARNET OS — FinOps C3: verified per-generation receipt reconciliation

Stacked draft on C2 PR #148. No merges, releases or paid provider generation tests.

## What actually works

- Migration 39 creates idempotent, durable provider request links and immutable per-generation receipts. No destructive changes to earlier budget tables.
- Cloud completions with a recorded response `id` create a link to the existing SQLite budget reservation (including successful responses that did not report token usage).
- Users explicitly initiate an authenticated read-only OpenRouter GET /api/v1/generation?id=<id>, using their existing API key in the OS keyring. No prompt or completion data sent.
- Receipt validation requires matching generation ID and exact model; BYOK receipts fail closed because upstream provider billing may be separate. Duplicate IDs, missing tokens, malformed/negative costs and unexpected payloads are rejected.
- Verified USD receipts are immutable; no EUR balance is modified until a user explicitly verifies a documented FX source/date and confirms. Conversion uses integer arithmetic, rounding up to milli-cents.
- EUR settlement updates the existing ai_usage row or inserts one for a formerly uncertain attempt, with its original request day, in the same SQLite transaction as the reservation and receipt. Repeated approvals are idempotent.
- AI Connect shows matching OpenRouter reservations, invoice evidence and FX approval status. Browser demo has no fake settlement capabilities.
- Tests cover BYOK, ID/model mismatch, persistence, conversion, idempotence, prior estimate replacement and duplicate generation IDs without paid requests.

## Critical limitations

1. This verifies **OpenRouter generation cost/usage**, not an invoice/bank settlement, provider taxes, discounts, refunds, or other external provider bills.
2. OpenAI, Anthropic, Gemini, DeepSeek, Grok and arbitrary compatible providers lack a verified, exact equivalent to the OpenRouter generation API in this phase. Their request IDs can be retained but no auto-reconciliation is attempted.
3. A failed HTTP request without a response ID cannot be paired safely to a generation; its reservation remains uncertain. Crashes between receiving a response and persisting the ID can also leave an unmatchable row.
4. Converted EUR totals rely on an **operator-supplied FX rate and source**; this cannot establish official or bank billing amounts automatically.
5. Caps cover only paths that use agentconfig::run_metered in the same local DB. Agent workflows bypassing this router, cross-machine aggregation, and native acceptance are still outstanding.
6. OpenRouter BYOK is deliberately not trusted to represent total upstream cost; a nonzero cost could still exclude taxes and other account charges.
7. Existing fallback PR #146 is independent. Neither provider account credentials nor paid requests are used by CI.

## Gate

Require green TypeScript, Rust core, Clippy, agent runtime, Tauri and security CI on the exact final SHA; production readiness also requires a supervised real account read-only acceptance test and native Windows/macOS/Linux testing.