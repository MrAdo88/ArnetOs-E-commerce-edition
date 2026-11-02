# ARNET LLM — Phase 3B: local GGUF library

This phase adds a **native local GGUF model library** to ARNET OS E-commerce Edition, building on merged PRs #116–#118. It does not require Ollama, cloud inference, a download service or new dependencies.

## Explicit user workflow

The AI Connect page now shows ARNET LLM separately from the optional Ollama provider. To import a model, the user obtains a GGUF file from its publisher, checks the publisher's licensing terms and independent SHA-256, pastes the SHA-256, acknowledges the license, then selects the file through the **native Tauri desktop picker**. No arbitrary source path may be supplied through the JavaScript IPC interface.

The new `arnet_llm_models` Rust module checks an ASCII-safe GGUF filename, regular (non-symlink) file, bounded size (8 bytes–256 GiB), `GGUF` magic header and SHA-256 **while copying**, streams through 128 KiB buffers, and writes the model and a minimal JSON sidecar in the managed `arnet-llm/models` folder. An OS file lock prevents concurrent imports by ARNET. No-clobber atomic persistence refuses to overwrite models. On manifest persistence failure it rolls back the new file. Inventory lists only local registered entries with matching filename and file length and avoids rehashing large weights on every page refresh; `NativeEngine::paths_checked` already rehashes weights before inference.

**Important:** a SHA-256 supplied by the user verifies integrity against that value. It cannot establish authentic provenance or commercial rights. The license checkbox is user acknowledgement, not an automated legal license review. Native inference is still disabled for the normal agents. A curated source registry, trustworthy signed manifest, verified llama.cpp installer, and actual GGUF execution on each OS are separate release gates.

## Safety/rollout

No model download, paid API calls, data migration, public ports, default provider/fallback changes, or automatic inference. This feature imports **weights only**, never executes imported files. A fresh model can only be used later with an explicitly verified native backend and user-opted-in agent route.

## Tests and pending work

Unit tests exercise import/list, checksum mismatch, corrupt GGUF magic, license refusal, unsafe names, invalid metadata and source/destination symlink refusal. CI must also verify React build, Rust core, Clippy and Tauri. Before release: test with a real GGUF >1 GiB, tampering while import is running, read-only storage, disk-full conditions, Windows file permissions and concurrent import processes, then independently verify the backend release and model licenses.

The model registry remains a first step toward the master's content-addressed registry; true blob deduplication, license metadata and clean dependency-aware deletion are still pending.
