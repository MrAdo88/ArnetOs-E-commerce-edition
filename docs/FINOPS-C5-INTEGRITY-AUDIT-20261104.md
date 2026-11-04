# FinOps C5 — Read-only local ledger integrity gate

Branch: \`feature/finops-c5-ledger-integrity-gate-20261104\`. Stacked as a draft on C4 PR #150. C1–C4 remain unmerged.

## Scope

- No new database schema or migrations; this is an **offline, read-only** audit on the existing C1–C4 SQLite tables.
- A single **deferred snapshot transaction** provides internally consistent counts. It is rolled back and creates no usage, reservations, receipts or provider transactions.
- Detects unresolved \`pending\`/\`uncertain\` reservations, \`settled\` without usage, duplicate provider generation IDs, mismatched provider IDs/models, USD receipts awaiting confirmed EUR conversion, and mismatched finalized EUR receipts vs usage (costs, day, model, agent, tokens).
- Flags historical cloud usage with missing cost, cloud usage outside budget reservations, missing global spend limits, absent account-cost snapshots, changed provider totals, and partial/unknown report freshness.
- The new AI Connect panel **only runs on demand** and reports counts/actions. Browser-demo implementation refuses to fabricate a successful audit.
- Deterministic SQLite tests create malformed ledger states and prove they are detected; clean tables do not produce a production-pass claim, and total SQLite changes are unchanged by auditing.

## Release gates not proven

- A clean local ledger is **not** an invoice verification, a cross-machine budget check or a release certificate.
- Native Windows/macOS/Linux functional acceptance tests, real OAuth, and user-approved read-only provider-account checks remain outstanding.
- No automatic US dollar conversion; company-wide USD totals are never attributed to individual agents or mapped to EUR without verified request-level evidence.
- User action needed before any PR merge, deployment or publication; this PR stays draft until exact-head CI is fully green.

## Ordered PR dependency

\`#147 C1\` -> \`#148 C2\` -> \`#149 C3\` -> \`#150 C4\` -> \`C5\` (this branch).
