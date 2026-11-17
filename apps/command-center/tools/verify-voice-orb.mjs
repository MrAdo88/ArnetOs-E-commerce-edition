/**
 * ARNET OS Concept B — local-only test/build gate.
 * node apps/command-center/tools/verify-voice-orb.mjs [--full] [--native]
 * No cloud CI, paid services, automatic downloads or merges.
 */
import { existsSync, mkdirSync, renameSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";

const project = resolve(fileURLToPath(new URL("..", import.meta.url)));
const evidence = resolve(project, ".voice-orb-validation", "last-run.json");
const args = process.argv.slice(2);
const native = args.includes("--native");
const full = native || args.includes("--full");
const unknown = args.filter((arg) => arg !== "--full" && arg !== "--native");
const gitValue = (gitArgs) => {
  const result = spawnSync("git", gitArgs, { cwd: project, encoding: "utf8" });
  return result.status === 0 ? result.stdout.trim() : null;
};
const report = {
  schema: 1,
  feature: "ARNET OS Concept B Voice Orb",
  started_at: new Date().toISOString(),
  finished_at: null,
  platform: process.platform,
  node: process.version,
  branch: gitValue(["branch", "--show-current"]),
  commit_sha: gitValue(["rev-parse", "HEAD"]),
  native_requested: native,
  full_suite_requested: full,
  status: "not-started",
  steps: [],
};
const fail = (message, code = 2) => {
  report.status = "blocked";
  report.error = message;
  console.error(message);
  process.exitCode = code;
};

if (unknown.length) {
  fail("Unknown options: " + unknown.join(", ") + ". Use --full or --native.");
} else if (native && process.platform !== "win32") {
  fail("--native requires Windows. No Windows build was started.");
} else if (!existsSync(resolve(project, "node_modules", "vitest", "package.json")) ||
           !existsSync(resolve(project, "node_modules", "vite", "package.json"))) {
  fail("Local project dependencies are missing. In apps/command-center, run npm ci explicitly first.");
} else {
  const npm = process.platform === "win32" ? "npm.cmd" : "npm";
  const stages = [["Focused visualizer + DOM tests", ["run", "test", "--", "src/components/VoiceOrb.test.ts", "src/components/VoiceOrb.dom.test.tsx"]]];
  // Tauri runs build.beforeBuildCommand (npm run build) itself: never compile frontend twice.
  if (!native) stages.push(["TypeScript + Vite production build", ["run", "build"]]);
  if (full) stages.push(["Complete Command Center frontend tests", ["run", "test"]]);
  if (native) stages.push(["Native Windows Tauri compilation", ["run", "tauri", "--", "build", "--no-bundle", "--config", "src-tauri/tauri.desktop.conf.json"]]);

  report.status = "running";
  for (const [name, command] of stages) {
    console.log("\n=== " + name + " ===");
    const started = Date.now();
    const result = spawnSync(npm, command, {
      cwd: project,
      stdio: "inherit",
      shell: process.platform === "win32", // npm.cmd on Windows
      env: process.env,
    });
    const exit_code = result.status ?? 1;
    report.steps.push({ name, command: [npm, ...command], exit_code, duration_ms: Date.now() - started, error: result.error?.message ?? null });
    if (result.error || exit_code !== 0) {
      report.status = "failed";
      process.exitCode = 1;
      console.error("FAILED " + name + " (exit " + exit_code + "). Leave main untouched.");
      break;
    }
    console.log("PASS " + name);
  }
  if (report.status === "running") {
    report.status = "passed";
    console.log("\nLOCAL BUILD GATE PASSED. This does not prove real Windows mic / TTS behavior.");
    console.log("Next on Windows: npm run tauri dev; verify mic permission, PTT, release, TTS, Hey ARIA and Voice Studio.");
  }
}

report.finished_at = new Date().toISOString();
try {
  mkdirSync(resolve(project, ".voice-orb-validation"), { recursive: true });
  writeFileSync(evidence + ".tmp", JSON.stringify(report, null, 2) + "\n", { mode: 0o600 });
  renameSync(evidence + ".tmp", evidence);
  console.log("Local evidence (no audio content): " + evidence);
} catch (error) {
  console.error("Could not save local evidence: " + error.message);
  if (!process.exitCode) process.exitCode = 2;
}
