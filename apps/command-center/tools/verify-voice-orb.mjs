/**
 * ARNET OS Concept B — free LOCAL verification.
 * Run from anywhere: node apps/command-center/tools/verify-voice-orb.mjs [--full] [--native]
 * Does not start a GitHub workflow or install dependencies.
 */
import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";

const project = resolve(fileURLToPath(new URL("..", import.meta.url)));
const native = process.argv.includes("--native");
const full = native || process.argv.includes("--full");
const unknown = process.argv.slice(2).filter((flag) => flag !== "--full" && flag !== "--native");
if (unknown.length) {
  console.error(`Unknown options: ${unknown.join(", ")}. Use --full for all frontend tests or --native for a local Windows desktop build.`);
  process.exitCode = 2;
} else if (native && process.platform !== "win32") {
  console.error("--native requires Windows. No native build was started.");
  process.exitCode = 2;
} else if (!existsSync(resolve(project, "node_modules", "vitest", "package.json")) ||
           !existsSync(resolve(project, "node_modules", "vite", "package.json"))) {
  console.error("Local npm dependencies are missing. From apps/command-center, run 'npm ci' first.");
  console.error("This script never downloads packages or starts GitHub Actions by itself.");
  process.exitCode = 2;
} else {
  const command = process.platform === "win32" ? "npm.cmd" : "npm";
  const checks = [
    ["Focused visualizer and DOM tests", ["run", "test", "--", "src/components/VoiceOrb.test.ts", "src/components/VoiceOrb.dom.test.tsx"]],
    ["TypeScript + production frontend build", ["run", "build"]],
  ];
  if (full) checks.push(["Full Command Center test suite", ["run", "test"]]);
  // Native compilation only when explicitly asked. --no-bundle skips installers, not Rust/Tauri build.
  if (native) checks.push(["Native Windows Tauri desktop build", ["run", "tauri", "--", "build", "--no-bundle", "--config", "src-tauri/tauri.desktop.conf.json"]]);

  let failed = false;
  for (const [title, args] of checks) {
    console.log(`\n=== ${title} ===`);
    const result = spawnSync(command, args, {
      cwd: project,
      stdio: "inherit",
      shell: process.platform === "win32", // npm.cmd compatibility on Windows
      env: process.env,
    });
    if (result.error) console.error(`Failed to start: ${result.error.message}`);
    if (result.error || result.status !== 0) {
      failed = true;
      console.error(`FAILED ${title} (exit ${result.status ?? "unknown"}).`);
      break;
    }
    console.log(`PASS ${title}`);
  }

  if (failed) {
    console.error("\nDo not merge Concept B until the failing check is fixed and rerun locally.");
    process.exitCode = 1;
  } else {
    console.log(native ? "\nLOCAL FRONTEND + NATIVE COMPILATION GATES PASSED. Real mic/TTS still require manual acceptance." : "\nLOCAL CODE GATE PASSED. This does NOT prove the real Windows microphone / TTS path.");
    console.log("Next: run 'npm run tauri dev' on the target Windows computer, then manually verify:");
    console.log("  1. Mic permission + push-to-talk: cyan halo follows voice; no movement in silence.");
    console.log("  2. Release PTT: microphone stops; no stale audio bars remain.");
    console.log("  3. Spoken reply: violet halo reacts to TTS audio, then stops.");
    console.log("  4. Wake-word mode: live listening and speaking have the correct state and sound levels.");
    console.log("  5. Voice Studio test + voiceover preview; verify status/errors and narrow right rail.");
    console.log("  6. Stop/reopen and low-motion setting; no unexpected audio capture.");
    console.log("Record pass/fail observations before marking native Windows acceptance complete.");
  }
}
