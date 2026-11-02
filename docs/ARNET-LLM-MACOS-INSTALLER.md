# ARNET LLM — macOS Apple Silicon offline installer (phase 5A)

Scope: a conservative extension of the green CPU backend to the macOS ARM64 desktop app. On macOS Apple Silicon, AI Connect opens a native tar.gz picker; Windows keeps its ZIP installer. No paid AI calls, default agent routing or GPU offload.

## Pinned release
- Official ggml-org/llama.cpp release: b12038.
- Archive: llama-b12038-bin-macos-arm64.tar.gz (16,513,855 bytes).
- Official GitHub SHA-256: 29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322.
- The user downloads the archive and explicitly selects it using the system's file picker, acknowledging the source and MIT license.

## Security
- Reject mismatched platform/name/size/hash, symbolic-link archive path, duplicate component names, oversized files, unsafe archive paths, and existing installation.
- Copy to a private temporary file and verify the pinned SHA-256 before parsing.
- System tar is used only with -xO to stream selected llama-cli and dynamic library bytes to create_new private files; never grant tar arbitrary filesystem extraction.
- Use cross-process inference lock, stage new files before activation, record SHA-256 of all installed dylibs and the CLI, and rehash all components on subsequent status checks.
- Retain the same NativeEngine, explicit CPU-only preview, imported GGUF checksum, global emergency stop, and no implicit network or agent routing.

## Quality gates
- First: normal frontend/core/Clippy/Tauri/dependency security CI.
- Then: dedicated macOS Apple Silicon hosted runner importing the official package through the ACTUAL new installer, validating full manifest, and invoking real NativeEngine GGUF generation.
- Prior phase-4 macOS CPU test tested native CLI execution but not this installer. Do not conflate the two.

Not included: Apple Metal acceleration, Windows GPU, model download, Linux installer, keychain signing or notarization, automatic agent activation, or public release.