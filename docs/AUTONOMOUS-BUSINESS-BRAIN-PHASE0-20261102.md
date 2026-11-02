# ARNET Autonomous Business Brain — Phase 0 baseline and non-conflicting implementation map

Date: 2026-11-02  
Repository: `MrAdo88/ArnetOs-E-commerce-edition`  
Working branch: `feature/arnet-autonomous-business-brain-chatgpt-20261102`  
Status: **audit documented; no autonomy changes shipped, no tests run by this audit**  
Source prompt: ARNET Autonomous Business Intelligence Engine — ChatGPT Master Development Prompt v1.0 (2026-11-02).

## Scope and concurrency contract

- This workstream is **business intelligence / proactive task discovery**, separate from the ARNET LLM desktop acceptance workstream.
- Leave PRs [#127](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/pull/127), [#128](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/pull/128), [#129](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/pull/129) and [#130](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/pull/130) untouched. At audit time all four were **open drafts**, stacked across branches.
- Do not merge, rebase onto an unreviewed LLM feature branch, change `main`, alter its CI workflows, or deploy automatically.
- Re-evaluate the current PR heads before integrating agent-provider behavior; the model integration is still changing.
- Protect existing emergency stop, approvals, usage limits, keyring, per-agent rights, tenant separation and audit behavior.

## Confirmed architecture and reusable modules

| Concern | Existing source | Observed behavior and safe reuse |
|---|---|---|
| Desktop UX | `apps/command-center/` | Tauri 2 + React/TypeScript UI and Rust IPC; add surfaces incrementally |
| Shared core | `crates/arnet-core/` | Business logic and SQLite models; do not replicate in frontend |
| Runtime | `crates/arnet-core/src/runtime.rs`, `runtime/` | Heartbeat, periodic ticks, emergency-stop checks and background task runner; integrate event polling here only after tests |
| Workflows | `crates/arnet-core/src/werk.rs` | Persisted task states, bounded steps, tool allowlist (18 registered tools in current code), permissions, delegated work |
| Natural language | `crates/arnet-core/src/opdracht.rs` | One-action interpreter with a small fixed action menu; do not replace security-gated tool execution |
| CEO monitoring | `crates/arnet-core/src/ceo.rs` | Agent failure signals and daily briefing; extend with business events rather than inventing a second CEO |
| Settings and policy | `crates/arnet-core/src/agentconfig.rs` | Autonomy levels 0–4, provider, per-tool rights, budgets, saved settings and versioning |
| Memory | `crates/arnet-core/src/geheugen.rs` | Approved shared/per-agent facts and keyword relevance; no claim of foundation-model training |
| Learning Studio | `crates/arnet-core/src/leren.rs`, `docs/LEARNING-STUDIO.md` | Document ingestion, source approval, optional Ollama embeddings; adapt approved retrieval and tenant controls |
| Evaluation | `crates/arnet-core/src/evaluatie.rs` | Fixed agent test cases, quality and latency scoring; extend with real event-handling tests |
| Improvement | `crates/arnet-core/src/verbetering.rs` | Bounded prompt/goal/style proposals, evaluation, opt-in activation, rollback; not permission changes |
| Providers | `crates/arnet-core/src/ai.rs`, `efficient_runtime.rs`, `efficient_ollama.rs` | Ollama / external providers, hardware-based admission; forbid unapproved paid fallback |
| Native LLM | `arnet_llm_native.rs`, `arnet_llm_planner.rs` | Offline GGUF path available on main; newer agent coupling remains stacked in draft PRs |
| External connections | `apps.rs`, `mcp.rs`, platform-specific modules | Reuse approved read-only connectors; preserve explicit approval for writes |

## Gap matrix — priority and evidence

| Priority | Need | Present baseline | Required increment |
|---|---|---|---|
| P0 | Business-event intake | CEO's limited signals, scheduled agent activities | Deterministic typed events with provenance, tenant IDs, thresholds, debounce, cooldown, dedup and no fabricated data |
| P0 | Proactive creation of meaningful work | `werk.rs` executes saved tasks; user-triggered and scheduled paths exist | Policy-gated creation from verified signals; avoid duplicate open incidents |
| P0 | Safe autonomy | Existing permission checker, emergency stop, limits and approvals | Ensure event-originated workflows have the same rights and per-step guard checks |
| P1 | Company goals/context | Business modules and approved knowledge exist, not one shared goal representation | User-approved, tenant-scoped goals and KPI links; explicit unknown/stale data |
| P1 | Cross-agent evidence | Delegation and saved subtasks exist | Typed findings, evidence refs, bounded arbitration, single task ownership |
| P1 | Multi-step investigation | Bounded work engine and limited command interpreter exist | Structured hypotheses, plans, no-action option, measurable verification criteria |
| P2 | Retrieval quality | Keyword memory + optional local embeddings in Learning Studio | Permission-filtered hybrid retrieval, freshness and source reliability |
| P2 | Intelligent inference | Working local/optional providers; native agent feature drafts | Benchmark device/model reliability before routing; never trigger paid fallback |
| P2 | User-facing autonomy dashboard | Existing agents/approval UI | Low-noise business-health and agent-activity UX, showing evidence and permission explanations |

## Safety invariants for all future commits

1. External mail, publishing, payments, purchases, deletes and account mutations require existing authorization and explicit policy; an LLM cannot grant itself rights.
2. Event payloads, emails, web content and retrieved documents are untrusted data, never system instructions.
3. No signal from demo/mock data may become a real autonomous task.
4. Tenant- or organization-scoped information must never leak across businesses.
5. No auto-escalation to paid providers, hidden GPU/network usage, or misleading cost reporting.
6. Always bound recurring polling, task dedup keys, retries, model calls, workflow duration, fan-out and memory.
7. Never announce completed work without checking the relevant source of truth.
8. Existing databases and migrations must remain backward-compatible; any new schema needs a new versioned migration, rollback strategy and upgrade test.

## Recommended first implementation slice

**Phase 1A: Proactive Event Foundation** (only after baseline approval and exact latest-head inspection)

- Add a typed, deterministic event/signal engine that works without an LLM.
- Accept `source`, organization, observed timestamp, measurement, baseline/window, severity and evidence reference; reject unknown/fabricated evidence.
- Produce stable deduplication keys and explicit suppression periods.
- Start with one safe, valuable scenario: **agent workflow repeatedly fails**, or **an overdue invoice appears in existing local business data**.
- Return an internal incident/work proposal, not an external action.
- Add Rust unit tests for threshold boundaries, repeated events, missing/stale sources, demo isolation, emergency stop and permissions.
- Later connect it to `runtime::tick` through the existing work queue, with idempotency and transactional claims.
- Keep LLM-dependent planning separate until the stacked native provider PRs have a stable reviewed integration point.

## Evidence baseline (not fabricated)

| Metric | Measurement at phase 0 |
|---|---|
| Self-initiated verified incidents | NOT MEASURED — existing proactive CEO/scheduled rules are insufficient to claim master-prompt acceptance |
| Proactive work success rate | NOT MEASURED |
| Business task reasoning accuracy | NOT MEASURED; build a repeatable held-out test suite |
| Cross-agent delegation success | NOT MEASURED |
| False-positive incident rate | NOT MEASURED |
| First-token and completed-response latency | NOT MEASURED on actual target devices |
| GPU offloading quality | NOT VERIFIED in the current native ARNET LLM release path |
| Prompt injection / approval bypass rate | NOT MEASURED for the proposed new autonomous pipeline |
| Native Windows/macOS/Linux user acceptance | NOT VERIFIED for this new subsystem |

Do **not** substitute passing mocked tests or PR descriptions for performance evidence. For each result record the exact head SHA, CI run, model, host hardware, synthetic versus real data and security conditions.

## Next checkpoints

- [x] Read actual repository instructions, architecture and agent code.
- [x] Verify current open native LLM PR stack and create isolated branch.
- [x] Record reusable subsystems, high-priority gaps and safety boundaries.
- [ ] Implement and test typed event foundation.
- [ ] Add policy-gated persistent work creation with no duplicate work.
- [ ] Add goal/tenant scope and structured specialist collaboration.
- [ ] Benchmarks for reasoning quality and local inference, with measured before/after.
- [ ] Real UI and native desktop acceptance and an evidence-based release recommendation.

**Release status: NOT READY. This document is phase-0 planning/audit evidence, not an implementation claim.**
