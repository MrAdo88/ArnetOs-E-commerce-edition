# ARNET Business Brain phase 2G: reproducible acceptance

New integration tests: crates/arnet-core/tests/business_brain_acceptance.rs.
The default test suite runs with isolated SQLite and deterministic fake model completions. It covers two-pass limits, evidence completeness, quality warnings, missing or invented sources, revoked read permission, emergency stop and protection against unintended database mutations. It does NOT claim that a real LLM ran.

The already existing manual cross-platform-acceptance.yml workflow is extended to run these native Rust tests on Linux, Windows and macOS; it remains workflow_dispatch-only to conserve GitHub Actions minutes.

Opt-in actual local model acceptance (not run by automatic CI):

From crates/arnet-core, ensure Ollama is already running and the selected model is installed locally. Then execute:
  export ARNET_BRAIN_TEST_OLLAMA_MODEL=qwen2.5:7b
  cargo test --locked --test business_brain_acceptance live_installed_ollama_acceptance -- --ignored --nocapture

On Windows PowerShell set $env:ARNET_BRAIN_TEST_OLLAMA_MODEL = 'qwen2.5:7b' then run the cargo test. ARNET_BRAIN_TEST_OLLAMA_URL can override the default loopback address only to another direct localhost URL. No model is automatically downloaded and only temporary synthetic business data is used.

Release gates still outstanding: run native matrix, run genuine local inference on target machines, validate graphical UI/installer and measure latency and actual memory use. Real model output must meet the strict JSON contract; failures should not silently weaken safeguards.

### Phase 2H model-compatibility hardening (2026-11-03)
The first real Linux Ollama test passed OS/native checks but failed generating questions without a JSON-mode constraint. Adding plain JSON mode moved the failure to the synthesis stage, whose required nested fields and arrays remained unfulfilled by the small model. Both failures were **correctly rejected by the validators**; this is not a release PASS.

The dedicated Business Brain Ollama path now sends an explicit per-stage JSON Schema in Ollama's `format` field, while preserving the original strict serde decoders, literal evidence checks, authorization, no-retry policy, and no cloud or paid fallback. The synthesis stage receives a bounded 1024 output-token allowance. The normal Ollama adapter's freeform behavior is unaffected. Synthetic integration + schema request regression tests run automatically; the isolated real-model validation must be rerun and confirmed before claiming success.


### Phase 2H: enforce literal evidence choices (after real-model failure)
A live Qwen2.5 1.5B test using the first JSON Schema still failed because it supplied a question citation that was not a verbatim substring of the source. ARNET correctly rejected the answer. In this change, ARNET deterministically extracts up to 16 bounded, sanitized evidence snippets **only from authorized read-only tool facts** and constrains every JSON-schema evidence field to the exact snippets using `enum`. The same excerpts are passed as reference data in each request. The existing literal citation validator, user permissions, source-recheck, no-retry limit and safety locks are *not* relaxed. If a model fails any other requirement, the result still fails closed.
