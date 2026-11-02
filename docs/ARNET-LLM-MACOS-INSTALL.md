# ARNET LLM — Pinned macOS Apple Silicon installer (phase 4C)

ARNET LLM can import the **official llama.cpp b12038 Apple Silicon ARM64** CPU runtime offline, using the same controlled AI Connect file-picker workflow as Windows. The app does **not** download runtimes automatically, call a paid AI API or assign the local engine to any agents.

## Only approved package

Official upstream: https://github.com/ggml-org/llama.cpp/releases/tag/b12038

Choose exactly \`llama-b12038-bin-macos-arm64.tar.gz\` (16,513,855 bytes) after reviewing the source and MIT terms. Hardcoded SHA-256: \`29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322\`. Intel Macs, Linux desktop, unknown architectures and modified archives are **not** supported by this installer.

The installer rejects symlinked source files; makes an immutable private copy; hashes it before passing it to the fixed macOS \`/usr/bin/tar\` executable; preflights tar member paths; unpacks only inside private temporary staging; rejects traversal, special entries, directory links and links resolving outside the private archive; installs only \`llama-cli\` and required \`.dylib\`, \`.so\`, \`.metal\` and \`.metallib\` support files; bounds file count, copied bytes and per-file sizes; writes a manifest with SHA-256 **for every installed component**, including libraries; and atomically publishes the bin directory and manifest without overwriting a previous install. The same cross-process lock is used as Windows.

Each status query revalidates the manifest and hashes **every** executable/shared library. A local preview in AI Connect only executes a registered, rehashed GGUF after explicit user action, within the existing RAM budget, emergency stop and timeout controls. The planner passes CPU-only hardware flags even when Apple Silicon graphics are detected.

## Real acceptance evidence

The dedicated \`arnet-llm-macos-smoke.yml\` workflow is now configured to exercise the **actual installer** using the real, pinned upstream tarball on a macOS ARM64 runner and then call \`NativeEngine::generate\` with the verified \`stories15M-q4_0.gguf\` test model (SHA-256 \`6151b1929d7f5aa3385d9ddef3393e55587c0a55de661562322bc51dfda93a04\`). The previous phase verified native inference but **did not** test the installer; this new test must be green before merging.

Safety limits: SHA-256 verifies integrity of the selected upstream bytes, **not** binary trustworthiness in general. This is a CPU-only installer; no Metal/GPU offload, performance advantage, signing, notarization, user-machine acceptance or permission-based agent routing is certified. Mac model quality and production readiness are outside the tiny smoke-test scope.

The macOS workflow is scoped to its dedicated feature branch and can be manually dispatched; avoid running large Mac jobs for normal PR changes. Keep all existing provider settings and agents unchanged.
