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
