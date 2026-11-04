# FinOps C4 — Organization Cost Audit

Stacked isolated draft on C3 (#149) > C2 (#148) > C1 (#147), repository MrAdo88/ArnetOs-E-commerce-edition. No merges or production releases.

## Scope

- SQLite schema version **40** adds append-only snapshots of reported UTC-day organization USD costs. Repeated identical readings are idempotent; revisions retain history and surface an alert.
- Two explicit **read-only** requests via separate admin credentials: OpenAI `GET https://api.openai.com/v1/organization/costs` (day buckets) and Anthropic `GET https://api.anthropic.com/v1/organizations/analytics/cost` (beta, 2026-08-24). The latter uses analytics beta header, UTC daily buckets and a verified freshness timestamp. Only user-initiated GET, never automatic paid generation.
- Dedicated `openai_admin_api_key` and `anthropic_admin_api_key` in the existing OS keyring; standard provider inference keys are NOT reused. No credentials in SQLite/desktop renderer, no plaintext logs, fixed HTTPS endpoints, no redirects, response byte cap, timeouts and strict JSON/UTC/currency/pagination checks.
- Amounts in integer USD micro-units; OpenAI native dollar amounts and Anthropic **cent-denominated** decimals are normalized with conservative round-UP. A partial page or malformed payload is rejected rather than pretending the data are complete.
- UI provides provider, UTC day, manual capture, historical snapshots, revisions and freshness warnings; browser demo never fabricates external organization receipts.
- Explicitly **does not modify** C1/C2 EUR budgets, C3 per-generation receipts, reservations, or `ai_usage`. Organization totals include unrelated apps/projects and are not attributable to an individual ARNET agent.
- Deterministic offline Rust tests: exact decimals, OpenAI/Anthropic parsing, pagination, mismatched days/currencies, deduplicated snapshots, discrepancy detection, no EUR-budget changes, invalid dates and provider.

## Verified provider documentation
- OpenAI organization costs: https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/usage/methods/costs
- Anthropic cost analytics: https://platform.claude.com/docs/en/manage-claude/usage-cost-analytics-api

## Known blockers and acceptance criteria

1. Both endpoints require special organization authorization; an ordinary inference API key is insufficient. Live account verification remains pending until the owner explicitly supplies admin credentials and consents to a read-only fetch.
2. Anthropic analytics data may lag or revise; the report is not an invoice, may exclude priority commitment fees, tax and credits. OpenAI provides no matching `data_refreshed_at` in the documented costs response.
3. C4 cannot reconcile a specific OpenAI/Claude request without a trustworthy per-request cost receipt; mapping organization totals to C1 reservations is explicitly prohibited.
4. C3 matching is currently only available for OpenRouter non-BYOK generations. Other provider reports are audit-only, no silent FX or downstream budget reductions.
5. Only first-page complete responses are stored; providers with more pages fail closed for now. For one UTC day with no grouping this should normally be a small response, but pagination cannot be ignored.
6. Run all frontend, Rust, Clippy, agent runtime, Tauri and dependency security CI on the exact head SHA. Native OS and real-account UAT are separate release gates.