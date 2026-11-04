# ARNET OS — FinOps v2.1 Phase C1: atomic pre-request reservations

## Reuse
- Existing `agentconfig.rs` (per-agent configuration, `Budget`, `ai_usage`, `run()`, `record()`) remains authoritative.
- Existing SQLite WAL database gains only migration **37** and `ai_budget_reservations`, not a replacement usage database.
- New metered execution path is shared by regular agent generation, test runs, evaluations, and improvement proposals.
- Original opt-in ARNET LLM remains offline and keeps its own no-cloud-fallback policy; local Ollama behavior is preserved.

## Safety design
- SQLite migration 37 is idempotent when an older backup carries a newer reservation table; schema-34 restore regression is covered.
- A SQLite IMMEDIATE transaction atomically checks historical reported consumption **plus** `pending` and `uncertain` reservations (day and month) before reserving capacity.
- Limited cloud requests must specify `max_output_tokens` and, for monetary budgets, positive manual input/output prices; zero or unknown prices fail closed.
- Each retry reserves again; transport errors, empty/unknown provider usage, and crashes **do not refund** capacity automatically.
- Successful reports are recorded into historical `ai_usage` within the same transaction that settles a reservation.
- For a monetary cap, an alternate-provider/model fallback is blocked; unexpected provider-reported model substitution also keeps a reservation uncertain.
- The 512-byte protocol allowance plus input byte count is conservative but **not a hard tokenizer upper bound**. Hidden reasoning, tools, pricing tiers, external exchange rates and provider-billed costs may exceed predictions. Therefore do not advertise mathematical spending guarantees.
- Local Ollama token quotas still use the old nonreserved path; this PR protects capped cloud attempts first. Do not claim universal concurrency-safe quotas.

## Limitations requiring further Phase C PRs
1. Upstream models may ignore output limits, use extra tools or meter reasoning separately. Enforce provider/model-specific contractual upper limits to obtain hard caps.
2. Prior unmetered historical requests cannot be retroactively repaired. An API returning no usage holds a reservation as `uncertain` instead of writing fake zeroes.
3. Pending/uncertain rows conservatively remain until a verified reconciliation workflow exists. The UI does not yet expose reservations, so no automatic reset or hidden release is performed.
4. Per-provider pricing versions, org-wide budgets, per-request caps, actual bill reconciliation, cancellation receipts and currency FX require a follow-up.
5. Some legacy call paths outside agentconfig may use their own API adapters; strict all-provider FinOps coverage requires a full invocation census.
6. `ai::anthropic_with` has a server-side fallback opt-in on main. Draft PR #146 disables it; review and integrate independently before claiming strict model authorization.
7. Conflicts with draft #132 likely for `db.rs`; rebase before merge. Draft #145/146 also share AI-related logic but this change does not import their heads.

## Verification
- Deterministic multi-connection SQLite reservation race test.
- Unknown cost + crash/reopen persistence test.
- Successful settle and missing token usage test.
- Fail-closed paid budget test (no API key or paid traffic).
- Target CI: Rust core tests and Clippy, TypeScript checks, native builds where available.
**No paid API traffic, merge, release or deployment authorized.**
