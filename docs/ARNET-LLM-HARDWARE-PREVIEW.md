# ARNET LLM — Hardware-aware local CPU planner and explicit preview (phase 4A)

This phase adds a read-only **model planner** to AI Connect and a button for a **user-initiated local CPU test**. It does **not** automatically route agents to ARNET LLM, enable GPU offload, use Ollama, or make paid API calls.

## Model safety
- The plan uses the existing hardware detector and imported GGUF registry. The memory estimate exactly matches NativeEngine: ceil(GGUF MiB) × 1.25 + 512 MiB.
- Only **total system RAM** contributes to the preliminary CPU budget: 25% reserve or at least 2 GiB. Detected VRAM or Apple unified memory GPU capacity is **not** counted, because the shipped, pinned Windows package is CPU-only.
- Missing RAM => unknown => do not run. Insufficient budget => do not run. Tight fit => show a warning and do not offer the preview. Recommended / fits + a checksum-verified installed runtime => an explicit preview becomes available.
- These are rough safe **estimates**, not live free-memory measurements. Concurrent applications can cause memory pressure even if a model is classified as fitting.
- A preview accepts only a registered **name** and a <=4 KiB prompt. It does NOT accept arbitrary executable paths, digests, APIs, provider names or shell commands. It reloads the registered digest and verified runtime and runs NativeEngine (which rehashes GGUF and CLI).
- The global emergency stop is enforced. The execution cap is 64 output tokens and 120 s. No prompts or replies are added to the general log.
- The model is never started in a hook, background effect or default agent route: only the explicit user button can call the preview.
- In browser-demo mode the feature is disabled, not emulated as success.

## Supported platforms
The UI displays hardware hints across systems, but this release supports **explicit local preview only on Windows x64 with the pinned CPU runtime installer**. Linux and macOS desktop installation remain blocked. Windows/Linux headless CI inference from phase 3D is not a substitute for actual macOS acceptance. Future phased PRs will add the pinned macOS release installer, real macOS inference, hardware-specific GPU artifact selection, and permission-based opt-in routing for agents.

## Tests
- Memory rankings with 8 GiB RAM and several GGUF sizes
- No false GPU capacity when only CPU binaries are available
- Fail-closed when system RAM cannot be detected or the native runtime is not verified
- Reject empty/oversized prompts or unregistered model invocation

Re-run frontend, Rust core, Clippy, Tauri and security checks. Do not merge without green CI and review. The new UI does not change any persisted provider setting or affect existing workflows.