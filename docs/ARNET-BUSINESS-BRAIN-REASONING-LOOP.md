# ARNET Business Brain — fase 2D: bounded local reasoning

Development status: code proposed in PR #132, **not released or merged**. This is **not** a claim of real-world LLM acceptance.

## User workflow

1. ARNET identifies a verified, non-demo business problem and completes the read-only specialist checks.
2. An internal CEO task gets a finished, evidence-bearing report; no automatic model invocation occurs.
3. User explicitly enables local AI advice and clicks the 2-step local advice button.
4. Policy checks: emergency stop, non-demo, CEO autonomy >=3, AI rights, named Ollama model, no fallback or retries, loopback-only.
5. Call 1: local model proposes 1–3 questions, each quoting exact source evidence.
6. Invalid questions stop the workflow. Call 2: model answers identical questions, cites the original source and proposes tentative alternatives with uncertainty.
7. Both outputs must pass strict bounded JSON checks; fabricated citations, mutated questions and unknown fields are rejected. On success the existing task receives the trace, original report and model call count.
8. Before storing, recheck latest settings and rights. A concurrent task edit prevents persistence with compare-and-swap.

## Hard boundaries

- Maximum two local generation calls for one explicit click, zero for disabled/invalid tasks.
- Both calls use the existing memory-admitted localhost Ollama adapter: no remote providers, HTTP proxy, redirect, arbitrary tool execution, paid fallback or hidden API credits.
- Model output capped by token and byte limits; source context limited to 6000 characters. No automatic retries.
- Questions do not authorize additional data access: evidence is limited to the already checked report.
- The AI's recommendations are hypotheses, not proven real-world outcomes; literal citations only prove text occurrence, not interpretation.
- Errors never persist partial results. An emergency stop between calls prevents the next local request.
- Running a local model still consumes electricity, CPU and possibly GPU resources.

## Remaining release gates

Exact-head CI, real local inference on Windows/macOS/Linux, UX acceptance, latency and token reporting, cancelable in-flight inference, and security review. This implementation is not multi-agent LLM self-direction; optional policy-gated read-only tool research remains future work.

## Phase 2E — bounded local research tool registry

The user-invoked two-pass reasoning feature now collects **additional current local evidence before invoking Ollama**. Exactly three predefined SQL read-only tools may be invoked for a stock incident (stock snapshot, recorded 7-day orders, recent product costs); one predefined tool for an agent-failure incident (real 7-day failure counts and task IDs). Source names and agent IDs are recorded in the evidence. This is not open-ended tool calling: neither model output nor product metadata can choose tool IDs, arguments, SQL, domains or queries. No network calls, payments, side effects or paid providers.

Each tool rechecks the specialist and CEO read permissions; Shopify snapshots older than 24 hours fail closed. Recent cost data is required for numeric margin differences, otherwise the result is explicitly unknown. Raw error strings, product names and personal/customer records are never sent to the reasoning model by the new tool registry. After the two model passes, the tool bundle is re-read and compared; changed data or revoked permissions invalidate the pending advice. The original task report remains unchanged on errors. If both stages succeed, the bounded evidence bundle and question/answer trace are appended to the existing report.

Tests check fresh stock, order and finance findings, stale source rejection, revoked permissions, prompt-injection string exclusion, demonstration isolation and emergency stop. CI and real-device LLM acceptance still need independent confirmation.


## Phase 2F — deterministic advice quality checks and local model metrics

After the two user-invoked local Ollama passes, a deterministic reviewer checks that each answer matches its question and that all quoted evidence occurs literally in the assembled trusted internal research material. It records counts for completed questions, unique cited fragments and directly supporting tool sources. Differences between an earlier structured Shopify specialist report and the later stock snapshot are flagged for **manual review**; neither side is silently treated as true. Missing cost data and unusually high certainty with weak independent source coverage also become visible warnings.

The audit is an explanation of evidence coverage and potential discrepancies, **not a percentage accuracy score** or proof that the AI interpretation is correct. Unsupportable references and structurally invalid advice stop persistence; warnings persist beside an otherwise valid advice draft. All existing source revalidation, user opt-in, emergency stop, permissions and compare-and-swap controls remain in place.

One user click remains capped to two local model invocations with no paid fallback. The saved audit also records elapsed milliseconds, plus real input/output token totals only if both inference passes report them; missing usage is shown as unknown, not zero. These metrics measure local resource use rather than business effect. Regression tests cover evidence coverage, conflicting stock snapshots, missing costs, excessive certainty, fabricated references and incomplete model runs.

CI, realistic business-scenario benchmarks and Windows/macOS/Linux native acceptance remain necessary before release.
