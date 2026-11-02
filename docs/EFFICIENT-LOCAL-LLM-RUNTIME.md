# ARNET OS — Efficient Local LLM Runtime

Source: owner-supplied, seven-page Efficient Local LLM Runtime Master Prompt and Complete Software Architecture (November 2026). Integrate this architecture into the existing ARNET OS E-commerce Edition; do not start another app or edit other repositories.

## Existing architecture to preserve

- crates/arnet-core/src/ai.rs: already supports Ollama, OpenAI-compatible and other AI providers.
- crates/arnet-core/src/ollama_beheer.rs: already discovers and manages Ollama models, runs speed tests, explicitly unloads models and explains API costs.
- crates/arnet-core/src/studio_engine.rs: already detects Windows, macOS and Linux hardware, RAM, GPU and storage.
- crates/arnet-core/src/agentconfig.rs: per-agent model choice, budget, retries and permissions.
- crates/arnet-core/src/werk.rs: existing agent workflow orchestration.
- apps/command-center/src/pages/AiConnect.tsx: existing Ollama model management UI.
- Existing agent permissions, manual approvals, audit logs and free-local-by-default behavior must remain intact.

## Architectural phases and order

1. **Foundation (this PR):** add an isolated Rust resource-accounting and admission module, efficient_runtime.rs. It computes conservative initial capacity limits using the existing hardware types. It allows one or two simultaneous agent requests depending on memory, counts a model only once when it is shared across agents, and suggests LRU unloading of idle models when needed. It never removes an active model or assumes that request completion means VRAM has been freed. Unit tests cover unknown capacity, sharing, concurrent slots, sleep proposals, cancellation, unsafe attempts to unload active models and budget boundaries.
2. **Real backend adapter (next PR):** integrate the controller with the existing local Ollama inference path and a serializable local service. Confirm actual backend model loading/unloading, timeouts, cancellation and crash cleanup; synchronize multiple ARNET processes. Do not start enforcing a scheduler until its resource predictions and concurrency behavior have passed real integration tests.
3. **OWN inference backend and registry:** fixed and verified llama.cpp version first; GGUF loading, license checks, hash-verified content-addressed registry, local-only HTTP APIs matching OpenAI/Ollama patterns, and model format conversion under explicit user control. Retain Ollama as a fallback or alternative, not a paid provider.
4. **Demand paging and KV:** backend-supported paged KV (consider 16–64 token pages), prefix reference counts, prompt sharing, cancellation cleanup, context sizing, quantized KV and reliable memory release; verify the backend truly supports each feature.
5. **Hybrid CPU/GPU and MoE:** support warm CPU/pinned RAM and cold mmap/disk tiers; optional expert streaming, speculative decoding and continuous batching only after the selected inference backend can perform them safely and with acceptable latency.
6. **Sleep and knowledge:** unloading a model is NOT equivalent to training the model. Optional sleep-phase summaries or local RAG memory come first. Weight updates, MoE expansion, dreaming or RL as proposed by Google SLEEP require a distinct, opt-in training pipeline with evaluation, source ownership/consent, resource budgets, rollback and protection against catastrophic forgetting.
7. **Desktop acceptance:** run actual Windows/NVIDIA, Linux CPU/GPU, macOS Apple Silicon and CPU-only tests, agent concurrency and long-context stress, interrupted downloads, crashes, power failures, permissions, and zero unapproved cloud spending.

## Honest status and guardrails

This PR implements **only resource-planning foundations**, not a full local engine and not an active scheduler for current ARNET agents. The reservations are bookkeeping, not real VRAM. The future backend MUST confirm physical model unload before confirm_sleep is called; finish/cancel only decrease request references. Memory readings are totals, not real-time free-memory counters; the following phase must add current free VRAM/RAM and dynamic remeasurement. Unknown hardware measurements must fail closed rather than claim unlimited resources.

No new server, paid API, account, model download, model training, GPU kernels, database migration, UI redesign or automatic background process is created here. Existing Ollama and other providers are unaffected. The additional module must not be advertised as faster than Ollama before verified benchmarks.

## Evidence required before performance claims

Benchmark against the same pinned Ollama and model/backend version on the same hardware: p50/p95 time-to-first-token, tokens/s, quality metrics, peak/resident/idle VRAM, RAM, CPU usage, power, disk transfer cost, load/wake/sleep times, OOM and failure rates. Use identical GGUF models, quantization, context, prompts and concurrent request traces (1/2/4/8 agents). Test both limited-VRAM laptops and machines with ample VRAM, where unnecessary paging can hurt performance.

Sources to verify during backend implementation:
- Ollama official API: https://github.com/ollama/ollama/blob/main/docs/api.md
- Google Research SLEEP framework (27 October 2026): https://research.google/blog/the-sleep-framework-a-new-way-for-llms-to-retain-knowledge-in-continual-learning/

## Next acceptance criteria

- Rust module compiles with the existing arnet-core version, no new dependencies.
- All existing tests, new admission tests, Clippy and Windows/macOS/Linux builds remain green.
- Integration is opt-in only after full real backend tests; do not change user-selected provider/fallback behavior.
