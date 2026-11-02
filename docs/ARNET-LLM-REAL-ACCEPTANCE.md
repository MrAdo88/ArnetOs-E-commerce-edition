# ARNET LLM — Real CPU inference acceptance (phase 3D)

This PR **does not** mean native inference passed. It creates a narrowly-triggered, reproducible acceptance workflow that will prove or falsify actual generation on GitHub's Linux x64 and Windows x64 CPU runners, without Ollama or paid model APIs.

- Official llama.cpp release: `ggml-org/llama.cpp` tag `b12038`, pinned asset SHA-256 values from official GitHub Releases API:
  - Windows x64 CPU zip: `e5446ab68d5c84daf0da925c815074d89766bafb28db520947e76878a8e06b72`
  - Ubuntu x64 CPU tar.gz: `46b89b9a84c7a0fa46e89911034c4f6d3024150cb5d477e1426b921f81f4ddab`
- A *real* tiny test GGUF: `ggml-org/tiny-llamas/stories15M-q4_0.gguf` from Hugging Face, 19.1 MB, expected SHA-256 `6151b1929d7f5aa3385d9ddef3393e55587c0a55de661562322bc51dfda93a04` (publisher file page).
- Windows test calls our actual `arnet_llm_install::install_windows_cpu` with the official ZIP and requires verified status; then runs `NativeEngine::generate`.
- Linux test unpacks verified official release into the same managed layout and calls the *same* `NativeEngine::generate`.
- Both tests verify the GGUF digest, run locally with a CPU-only hardware budget and make a non-empty answer assertion. The native adapter's file verification, process launch, timeout, output capture and cleanup are exercised.
- The default Rust CI only compiles this `#[ignore]` test. The special Actions workflow runs on push *only on the dedicated acceptance branch and only when the test or workflow file is changed*, or when explicitly selected via `workflow_dispatch`. No ordinary PR, main push or release triggers expensive model downloads.
- GitHub Actions jobs are bounded and require only read permission. They perform no model training and do not publish model weights or test data.

**Known limitations and gates:** This tiny model is a smoke fixture, not a usable enterprise AI model. Mac CPU, Apple Metal, NVIDIA, AMD, larger GGUF and real agent workflow/AI Connect routing remain untested; CPU runs cannot establish claimed VRAM savings or superior performance relative to Ollama. A green smoke run proves actual inference only on the specified CI runner and pinned assets, **not** security of all upstream code or product readiness.

Official runtime release: https://github.com/ggml-org/llama.cpp/releases/tag/b12038

Official GGUF file: https://huggingface.co/ggml-org/tiny-llamas/blob/main/stories15M-q4_0.gguf
