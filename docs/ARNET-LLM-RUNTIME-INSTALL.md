# ARNET LLM — Pinned llama.cpp runtime installer (phase 3C)

This change is built on merged PRs #116–119 and implements the **first secure runtime-package install path**, not a public release.

## Source and pin

The release `b12038` was inspected from the official GitHub release API of `ggml-org/llama.cpp` on 2026-11-02. The initial supported package is:

- Windows x86_64 CPU: `llama-b12038-bin-win-cpu-x64.zip`
- Exact size: `24582705` bytes
- GitHub asset digest: `sha256:e5446ab68d5c84daf0da925c815074d89766bafb28db520947e76878a8e06b72`
- Release URL: https://github.com/ggml-org/llama.cpp/releases/tag/b12038
- Upstream license: MIT — https://github.com/ggml-org/llama.cpp/blob/master/LICENSE

This is a **pinned prerelease** rather than an automatically tracked "latest". We do not silently move to nightly releases, and a SHA-256 digest attests to bytes matching the reviewed artifact, not guaranteed malware safety. An upstream vulnerability/compromise would still be a risk.

## Behavior

On Windows x64, the new AI Connect installation section:
1. Opens only the exact official upstream GitHub release page at user request.
2. Requires the user to inspect the package/license and opt into installation.
3. Opens the native OS ZIP file picker; no arbitrary file path from webpage or agents.
4. Checks exact asset filename, exact size and hardcoded SHA-256 before extraction.
5. Unpacks only `llama-cli.exe` and the `*.dll` runtime files from the archive to a temporary folder with per-file/total size bounds, no zip-slip, no symlinks, no duplicate filenames and no scripts.
6. Atomically renames the complete staged runtime into `arnet-llm/bin`, then persists a manifest with the executable SHA-256 and its pinned source package.
7. Refuses to overwrite an existing installation, and checks the executable hash when reporting the runtime as installed.
8. Shares the existing cross-process inference lock to prevent installation while cooperating native/Ollama tasks run.

**No model download or execution happens during installation.** The existing native runner remains opt-in and is not automatically selected by agents. The user must separately supply a verified GGUF.

## Unsupported / release gates

- Linux, macOS, Windows ARM64, GPU-specific CUDA/ROCm/Vulkan and driver-specific packages are **not yet installable through the new installer**. The UI clearly reports this and still permits independent GGUF model registration.
- This is **offline import** of the official package, not fully automated download/installer yet. Automated download needs pinned TLS/redirect and network safeguards, progress and cancellation with additional tests.
- Real Windows execution with the downloaded official artifact is not proven by CI; the CI tests use mock ZIP payloads.
- The dynamic library set and correct backend arguments require real acceptance tests with a legitimate GGUF. The existing native llama-cli adapter still must be validated on a real model.
- macOS/Linux archives are tar.gz and need secure, separately reviewed extraction, executable permissions, dependency installation and code-signature considerations.
- The current native subprocess terminator does not yet supervise process descendants, a Windows Job Object or Linux process groups. No public enablement before validating this.
- Windows test of the installer must include large files, invalid/truncated archive, modified checksum, malicious ZIP path, symlink, duplicate DLL, missing CLI, disk-full recovery and same-directory power-loss.

## Acceptance

New Rust tests check package refusal, ZIP extraction with a fake executable, zip-slip rejection, missing CLI, and unregistered binary refusal. Full GitHub Rust/Clippy/frontend/Tauri/security CI required on the exact PR head before review. No merge, deploy or release unless green.


## macOS Apple Silicon (ARNET LLM phase 4C)

A separate pinned, offline, CPU-only macOS ARM64 installer is available in AI Connect. Select the \`llama-b12038-bin-macos-arm64.tar.gz\` archive from the same official upstream release. The file picker and Rust backend verify its fixed filename, length and SHA-256 \`29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322\` before installing. SHA-256 verification of every installed library is repeated on status checks. The local test is opt-in and no agents or paid providers are enabled. See \`ARNET-LLM-MACOS-INSTALL.md\` and the dedicated macOS acceptance workflow.
