# ARNET Brain phase 2I — safe, visible advice acceptance

The Tasks page previously displayed the entire evidence review as raw JSON. It now renders a compact and clearly marked draft: suggested next steps are NOT executed, model certainty is NOT factual correctness, and source limitations/warnings are visible.

The read-only React component BrainAdviceReport.tsx validates the stored schema and checks each presented source excerpt is literally present in the report. Invalid or corrupted JSON is not presented as validated. Source text is escaped through normal React text rendering, not executed.

The user can expand original research evidence, Q&A and metrics. No network calls, model invocations, approvals, payments or business side effects were introduced.

UI tests cover warnings, malformed payloads, forged figures, normal task results, HTML-like content and explicit non-execution labels.

These display checks supplement — never replace — the Rust source and policy validation. Installed desktop WebView, hardware, signed/notarized installers and real-account workflows still require separate acceptance.