# FinOps C7 — User acceptance and integration review

**Repository:** MrAdo88/ArnetOs-E-commerce-edition.
**Branch:** feature/finops-c7-user-acceptance-review-20261104.
**Stack:** C1 PR #147 > C2 #148 > C3 #149 > C4 #150 > C5 #151 > C6 #152. All draft/unmerged.

## Verified previous evidence

- C6 head `ba5e971495c9a1a68c2560cd85cfb70bdeb9868f`: GitHub run 41864627025 native **Windows/macOS/Linux** green (unsigned OS installer, paused native runtime and smoke, local tests); run 41864627124 frontend/Rust/Tauri/Clippy/security green.
- Native acceptance is a **smoke**, not proof of functioning user controls, live provider credentials or release signing.

## C7 changes

- Explicit frontend user-flow acceptance tests render the actual FinOps panels with an isolated native-backend contract: zero-cap budget, rejection of malformed input, no auto-save, per-generation EUR approval, source/rate-change revocation, read-only organization-cost lookup, local-audit errors and no false release clearance.
- Financially consequential EUR settlement consent is now **per verified reservation**, not one global checkbox shared across multiple generations; changing rate/source or refreshing an evidence receipt invalidates consent. This limits accidental cross-request settlement.
- No provider call or paid AI inference in the C7 acceptance fixtures. No new persistence schema or API grants.

## Manual user-acceptance test cases (NOT_RUN; owner/environment needed)

1. On native installed Windows, macOS and Linux, open AI Connect in normal and high-contrast themes. Navigate using keyboard, inspect visible labels, zoom, and confirm no clipped financial actions.
2. On a clean profile, set explicit zero EUR cap and confirm paid cloud calls are rejected, while local Ollama remains unaffected. Compare actual native SQLite policy before/after and after restart.
3. With a safe synthetic OpenRouter generation and permissioned read-only account, verify the provider ID/model, reject missing/mismatched/BYOK receipts, and confirm no implicit EUR settlement. Approve one receipt with a source-backed FX date and prove only that reservation settles once; another stays pending. Validate concurrent windows/processes.
4. With separate scoped **organization admin credentials**, fetch a historical day from OpenAI and Anthropic without sending prompts or creating model generations. Ensure figures are labeled organization-wide, timestamps/coverage credible, revisions append-only, and no EUR debits occur. Admin credentials never logged.
5. Trigger local C5 integrity review, inject synthetic uncertain and duplicate ID cases into a fresh offline fixture, verify blockers; restore clean fixture and confirm the UI still does **not** claim invoice/production certification.
6. Validate offline/no-key errors, expired admin permission, API pagination, SQLite busy lock, crash after provider generation before persistence, backup/restore, timezone boundaries, real invoice taxes/refunds/credits, and approval audit logs.

## Release blockers

- E2E native **user interactions** have not been run by this PR; jsdom panel tests and previous OS installer smoke do not prove them.
- Real provider generation receipts, organization admin invoices, and billing currency/cost semantics require explicit isolated test accounts and permissions; no credentials have been provided here.
- Human accessibility/security review and physical power-loss/native input acceptance not complete.
- All PRs remain draft. An all-green C7 code CI is only a development test PASS, not readiness to publish or merge. No merge, deploy, release or paid API calls authorized.
