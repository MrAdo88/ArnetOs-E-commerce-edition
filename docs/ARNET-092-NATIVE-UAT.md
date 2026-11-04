# ARNET OS 0.9.2 — native desktop interaction acceptance

This phase closes one **specific** gap left by the browser-based mock acceptance in PR #142: native, installed Linux WebKit/GTK user input. It is not a release authorization.

## Scope
- Build the existing Tauri app from the exact PR head with unsigned \`.deb\` and \`.AppImage\` bundles.
- Install and open each on a Linux GitHub runner in Xvfb + Openbox, using real native UI event dispatch via XTest/xdotool.
- Assert a fresh Rust runtime heartbeat, an X11-visible ARNET window and a still-running desktop process.
- Send **Ctrl+K**, assert a substantial visible change consistent with the search overlay; send **Escape** and assert it closes.
- Reopen search, type **Agents** and press **Return**, assert a substantial visible difference to baseline.
- Record PNGs, runtime JSON and non-zero pixel-change metrics for both installer types as acceptance evidence. Failure is fail-closed; display/input failure is not skipped.

## Boundaries
This is native Linux desktop UI **interaction**, unlike PR #142's Chromium/mock UI tests. However, screenshot differences cannot independently prove the semantic destination of a page. They should be manually inspected in the recorded screenshots. This workflow is deliberately **not** a real remote provider, OAuth, agent model invocation or full end-to-end action test. It makes no account change, sends no mail and uses a fresh emergency-stop file to guard native agent side effects.

Interactive Windows/macOS GUI controls, physical hardware, assistive tech, live OAuth, local Ollama inference, failure/crash recovery and actual customer/UAT signoff remain **NOT_RUN**. No release, tag, deployment or merge.
