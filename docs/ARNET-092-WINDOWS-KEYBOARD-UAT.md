# ARNET 0.9.2 — Windows WebView2 keyboard acceptance (isolated)

## Development phase
After PRs #142–#144 landed on `main`, the Linux DEB/AppImage keyboard test and native Linux WebKit/Rust UAT are PASS. This change adds a distinct Windows input acceptance layer without changing product logic. It does **not** replace existing PR112 Windows browser/scroll/SQLite acceptance or the pending PR #131 ARNET LLM desktop flow.

## Real installed Windows acceptance
The PR-only workflow builds an unsigned Tauri NSIS installer from the **exact tested PR head** on a disposable `windows-2022` runner and installs it. It seeds a persistent emergency stop **before** launching ARNET, verifies the visible native window, fresh Rust runtime heartbeat (`paused:true`) and app ownership. It attaches only to the app's localhost WebView2 CDP endpoint and uses Windows Win32 `keybd_event` after verifying the exact window PID/title/foreground identity.

| Scenario | Required evidence |
| --- | --- |
| WIN-01 | Native app WebView2, real Tauri internals, active emergency stop; screenshot |
| WIN-02 | OS-injected Ctrl+K opens real accessible search dialog with focused input; screenshot |
| WIN-03 | OS-injected Escape closes it without removing active emergency stop; screenshot |
| WIN-04 | OS-injected Ctrl+K, text "Agents", Enter opens the actual Agents page; screenshot |

All four must pass, with mandatory WebView2 screenshots and JSON report. The final read-only native backend checks prove the emergency stop is still active and no work item was created by the test. No external accounts, signing, provider keys, paid model calls or production data. The temporary runner profile is required to be initially absent.

## Execution and limits
- Only this isolated PR branch triggers Windows acceptance, and only when the workflow/test/docs files change. No unnecessary runs on ordinary PRs, `main` or scheduled jobs.
- Win32 keyboard injection covers an automated Windows desktop runner, **not** real human/touchpad/assistive-technology acceptance.
- macOS **native keyboard UI** remains **NOT_RUN** (not falsified as PASS based on the existing macOS install/heartbeat smoke). That is the next independent platform gate, not a fallback to Linux or mock Chromium.
- Live OAuth (Gmail/Shopify/Outlook), ARNET/Ollama inference, GPU, physical devices, subscription/provider costs, release signing/notarization and customer sign-off remain **NOT_RUN**.
- `PASS` requires a green exact-head Windows acceptance run and general CI. No merge or deployment without separate approval.
