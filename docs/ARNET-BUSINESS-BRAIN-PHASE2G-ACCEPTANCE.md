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