# ARNET Brain phase 2I — safe, visible advice acceptance

The Tasks page previously displayed the entire evidence review as raw JSON. It now renders a compact and clearly marked draft: suggested next steps are NOT executed, model certainty is NOT factual correctness, and source limitations/warnings are visible.

The read-only React component BrainAdviceReport.tsx validates the stored schema and checks each presented source excerpt is literally present in the report. Invalid or corrupted JSON is not presented as validated. Source text is escaped through normal React text rendering, not executed.

The user can expand original research evidence, Q&A and metrics. No network calls, model invocations, approvals, payments or business side effects were introduced.

UI tests cover warnings, malformed payloads, forged figures, normal task results, HTML-like content and explicit non-execution labels.

These display checks supplement — never replace — the Rust source and policy validation. Installed desktop WebView, hardware, signed/notarized installers and real-account workflows still require separate acceptance.
## Phase 2I — measured slow-model deadline

The genuine Windows and macOS Qwen2.5 1.5B tests failed after the previous fixed 60-second local HTTP call: both had already installed and contacted their official pinned local Ollama process, then returned the generic transport error during long inference.

An isolated macOS diagnostic proved the same model can generate a warm-up response in 5.8 seconds while keeping the local server alive; it still timed out in the long ARNET prompt after 60 seconds. Rather than changing evidence/citation requirements or silently falling back to paid providers, the two explicit calls now receive capped per-call deadlines of 150 seconds for question generation and 180 seconds for synthesis. There are still only two calls and zero automatic retries. The UI warns about multi-minute CPU/slow-device execution.

A transport error now includes only its safe transport-kind classification, not the URL or credentials. This does not bypass security or prove the model will pass in the longer window; native acceptance must be repeated on representative machines.