# ARNET LLM — macOS Apple Silicon safe native installer (phase 5A)

This isolated PR adds **offline, explicitly user-approved**, **pinned** import of the official llama.cpp b12038 macOS ARM64 TAR.GZ package to ARNET LLM. It does not download on behalf of the user, auto-run executables, alter agent routing, or enable GPU offloading.

## Security boundaries

- Supported on **macOS ARM64 only**. Rejects Intel macOS, Linux, Windows or wrong archives for this install path. Windows x64 ZIP import remains unchanged.
- Expected artifact: \`llama-b12038-bin-macos-arm64.tar.gz\`, **16,513,855 bytes**, SHA-256 \`29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322\` from official \`ggml-org/llama.cpp\` release b12038. SHA-256 integrity is not a general code-safety guarantee.
- Imports to private same-volume staging after copying, syncing and verifying the pinned digest. No system tar shell extraction and **no filesystem symlinks** are created. Custom bounded streaming gzip/TAR parser verifies header checksums, member names, sizes and traversal; it copies only the CLI and \`.dylib\` dependencies. Upstream library aliases become regular byte copies.
- The manifest pins the archive name, SHA-256, CLI binary SHA-256 and **every installed library hash**; any tampering, missing or extra files invalidates runtime status.
- Uses ARNET's existing cross-process inference lock and never silently replaces existing managed runtime.
- The Tauri picker constrains archive type and provides explicit confirmation. No arbitrary filesystem path is accepted over IPC. The initial GPU mode remains CPU-only (the planner explicitly disables GPU offload).
- The browser demo never installs or executes native models.

## Verification
- Rust unit tests cover path traversal, missing CLI, malformed archive and library-alias copying.
- Dedicated workflow \`.github/workflows/arnet-llm-macos-installer.yml\` tests **the actual installer** on a hosted Apple Silicon Mac with an official pinned runtime and a tiny pinned GGUF, exercising real \`NativeEngine::generate\`. Its pinned model fixture is for acceptance, not good assistant quality.
- General CI must pass on the exact latest PR head before merge, including interface, Rust, Clippy, Tauri and dependency checks.

## Not yet production release gates
Linux end-user installer, notarization/signing, sandbox/platform permissions, Apple Metal, CUDA/AMD GPU offload, large-model benchmarks, and opt-in agent access. A successful CPU smoke run does not establish these. Mac users must still manually download the official package and choose it in ARNET OS.
