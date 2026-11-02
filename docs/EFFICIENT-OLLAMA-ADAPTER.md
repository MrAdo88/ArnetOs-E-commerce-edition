# ARNET Efficient Runtime — Phase 2: local Ollama backend adapter

This phase integrates the owner-supplied Efficient Local LLM Runtime prompt with ARNET's existing local Ollama backend, stacked on phase 1 (PR #116).

## Implemented in this PR

- Opt-in Rust OllamaAdapter, using local HTTP only (localhost or 127.0.0.1 with explicit port). It reuses the existing ai::Request and ai::Completion types. The HTTP client pins the destination to 127.0.0.1 and rejects redirects and proxies, including redirects towards paid or external AI providers.
- Uses Ollama /api/tags for model metadata and /api/ps for resident models. Estimates model size × 1.25 + 512 MiB and passes it to the existing AdmissionController, which uses the existing hardware detector.
- Serializes cooperating ARNET processes through an exclusive OS file lock in ARNET's data directory (existing fs2 dependency). The OS releases the lock after a crash; cancellation or timeout during lock waiting is supported.
- Refuses to evict different models already resident in Ollama, which could belong to third-party clients. If the requested model itself was already resident before the request, the adapter still generates but DOES NOT automatically unload it; another app could be using the same model.
- Optional sleep_after: Ollama is requested to unload using keep_alive: 0, then /api/ps is polled. If the model is still resident, returns SleepStatus::Unconfirmed, not a false claim of VRAM release.
- Tests: localhost-only restrictions, mock HTTP generation, confirmed/unconfirmed sleep, foreign model protection, cancellation, file-lock contention and missing hardware handling.

## Safety and limitations

The adapter is working code, but not yet switched on in the existing agent inference path. This prevents changes to user-selected provider settings, AI budgets and existing workflows before real desktop acceptance tests.

The lock is shared only by ARNET processes participating in this adapter, not by external Ollama clients. Current policy deliberately allows one active adapter request at a time even if the phase-1 accounting module can plan two. Fair scheduling and continuous batching will require a resident ownership registry, locks and additional tests.

Memory estimates use stored model metadata, not real-time free GPU VRAM. They may reject runnable CPU/GPU hybrid models. During cancellation, an already-running Ollama request can continue until HTTP returns or times out; only cooperative cancellation outside active generation is currently guaranteed. No remote API/provider or automatic paid fallback is introduced.

The adapter is not a replacement for Ollama; the future owned GGUF/llama.cpp runtime, paged KV allocator, MoE expert streaming and model-consolidation pipeline are separate stages and still need actual development and benchmarks.

Next: opt-in UI and orchestrated provider selection, cancellation-aware streaming, hardware telemetry, multi-process ownership and Windows/macOS/Linux acceptance tests. No merge before exact-head CI passes; no downloads, release or public tunnel.
