# FinOps C6: Native integration and acceptance

This C6 draft is stacked over C5 PR #151, then C4 #150, C3 #149, C2 #148, and C1 #147. Each pair was verified as ahead-only with zero divergence (behind=0).

The exact-PR-head workflow builds and tests using native GitHub-hosted Windows 2022, macOS 15, and Ubuntu 22.04 runners. Each host runs the full arnet-core tests including C1-C5 SQLite migrations, reservation settlement, backup and local integrity regressions; runtime tests; frontend mocked integration; Tauri Rust tests; and an unsigned installer build. It then installs its OS-specific package and checks a paused native-app heartbeat. Windows/Linux require native window evidence.

The job is triggered only by the C6 workflow itself, and only on the isolated C6 first-party PR branch. No AI keys, provider connections, paid inference, signing, deployments, publishing, user DB content, screenshots or personal invoices are needed.

Limitations remain: no live provider receipt or organization admin verification, no actual interactive FinOps UI walkthrough, no power-loss test, no human code review, no signed/notarized installer, no physical touchpad, no Intel Mac on Apple Silicon runners. An all-green C6 run means automated cross-OS smoke PASS, not full production acceptance.

Gate: any platform failure means C6 FAIL and the draft remains blocked. Changes require exact-new-SHA revalidation. Never merge to main without explicit user approval.
