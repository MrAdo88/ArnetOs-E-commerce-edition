// 0.9.2: native installed Windows Tauri/WebView2 UI acceptance via Win32 keyboard.
// Runs only against a disposable Windows GitHub runner with an active emergency stop.
// CDP reads native WebView2 DOM; keyboard is injected by the Windows OS, never DOM JS.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setTimeout as delay } from "node:timers/promises";

assert.equal(process.platform, "win32");
assert.equal(process.env.GITHUB_ACTIONS, "true");
assert.equal(process.env.GITHUB_REPOSITORY, "MrAdo88/ArnetOs-E-commerce-edition");
const pid = Number(process.env.ARNET_UAT_PID);
const evidence = process.env.ARNET_UAT_EVIDENCE;
const rtFile = process.env.ARNET_UAT_RUNTIME;
const expected = process.env.ARNET_UAT_HEAD;
assert.ok(Number.isInteger(pid) && pid > 0 && evidence && rtFile && expected);
assert.ok(process.env.PLAYWRIGHT_CORE_ENTRY);
await mkdir(evidence, { recursive: true });
const { chromium } = await import(pathToFileURL(process.env.PLAYWRIGHT_CORE_ENTRY).href);
let browser;
const result = {
  status: "FAIL",
  head: expected,
  runtime: "real Rust/Tauri in installed Windows NSIS",
  input: "Win32 native keyboard + native WebView2 via CDP assertion",
  scenarios: [],
  not_run: ["macOS keyboard", "physical touchpad", "live OAuth", "paid API/model", "production release"],
};

async function nativeKeys(action) {
  const script = fileURLToPath(new URL("./arnet-092-windows-native-keys.py", import.meta.url));
  return new Promise((resolve, reject) => {
    const child = execFile("python", [script], { timeout: 9000, windowsHide: true }, (err, stdout, stderr) => {
      if (err) return reject(new Error("Win32 keyboard failed: " + String(err) + " " + stderr));
      try {
        const output = JSON.parse(stdout);
        assert.equal(output.action, action);
        assert.equal(output.pid, pid);
        resolve(output);
      } catch (error) { reject(error); }
    });
    child.stdin.end(JSON.stringify({ action, pid }));
  });
}

async function attach() {
  const until = Date.now() + 60000;
  while (Date.now() < until) {
    try { return await chromium.connectOverCDP("http://127.0.0.1:9222", { timeout: 3500 }); }
    catch { await delay(500); }
  }
  throw new Error("Native WebView2 debug endpoint unavailable");
}

async function runtime() {
  const s = JSON.parse(await readFile(rtFile, "utf8"));
  assert.equal(s.pid, pid, "Runtime does not belong to actual native process");
  assert.match(s.version, /^app /, "Runtime heartbeat is not desktop app");
  assert.equal(s.paused, true, "Emergency stop is not acknowledged by runtime");
  assert.ok(!s.last_error, "Native runtime reported error");
  return s;
}

async function scenario(id, task, page) {
  const row = { id, status: "FAIL", screenshot: id + ".png" };
  result.scenarios.push(row);
  await task();
  await runtime();
  // A missing screenshot is a failed scenario; do not mark PASS prematurely.
  await page.screenshot({ path: path.join(evidence, row.screenshot), timeout: 15000 });
  row.status = "PASS";
  console.log("PASS " + id);
}

async function invoke(page, name) {
  assert.ok(["get_emergency_stop", "work_list"].includes(name), "Only read-only Tauri commands allowed");
  return page.evaluate(command => window.__TAURI_INTERNALS__.invoke(command), name);
}

try {
  browser = await attach();
  const context = browser.contexts()[0];
  assert.ok(context, "No native WebView2 browser context");
  const page = context.pages()[0] ?? await context.waitForEvent("page", { timeout: 20000 });
  assert.ok(page, "No installed app WebView2 page");
  await page.waitForFunction(() => typeof window.__TAURI_INTERNALS__?.invoke === "function", null, { timeout: 30000 });
  const welcome = page.getByRole("dialog", { name: "Welkom bij ARNET" });
  if (await welcome.isVisible().catch(() => false)) {
    await welcome.getByRole("button", { name: "Overslaan", exact: true }).click();
    await welcome.waitFor({ state: "hidden" });
  }
  await page.getByText("AI Agent Status", { exact: false }).first().waitFor({ timeout: 25000 });
  await page.getByText("Noodstop actief", { exact: false }).first().waitFor({ timeout: 25000 });
  assert.equal((await invoke(page, "get_emergency_stop")).active, true);
  const before = (await invoke(page, "work_list")).map(item => item.id).sort((a,b) => a - b);
  await page.bringToFront();

  await scenario("01-native-windows-home", async () => {
    assert.equal(await page.getByRole("dialog", { name: "Zoeken" }).count(), 0);
  }, page);

  await scenario("02-native-ctrl-k", async () => {
    await nativeKeys("ctrl_k");
    const dialog = page.getByRole("dialog", { name: "Zoeken" });
    await dialog.waitFor({ state: "visible", timeout: 12000 });
    const input = dialog.getByRole("combobox", { name: "Zoek een app, agent of instelling" });
    assert.equal(await input.evaluate(element => element === document.activeElement), true, "Native keyboard palette did not focus search input");
  }, page);

  await scenario("03-native-escape", async () => {
    await nativeKeys("escape");
    await page.getByRole("dialog", { name: "Zoeken" }).waitFor({ state: "hidden", timeout: 12000 });
    await page.getByText("Noodstop actief", { exact: false }).first().waitFor();
  }, page);

  await scenario("04-native-agents-navigation", async () => {
    await nativeKeys("ctrl_k");
    const dialog = page.getByRole("dialog", { name: "Zoeken" });
    await dialog.waitFor({ state: "visible" });
    const input = dialog.getByRole("combobox", { name: "Zoek een app, agent of instelling" });
    await nativeKeys("type_agents");
    await input.waitFor();
    assert.equal(await input.inputValue(), "Agents", "Native Win32 typing did not reach search input");
    await page.getByRole("option", { name: /^Agents(?:\s|$)/ }).first().waitFor({ timeout: 12000 });
    await nativeKeys("enter");
    await dialog.waitFor({ state: "hidden", timeout: 12000 });
    await page.getByRole("heading", { name: "Agents", exact: true }).waitFor({ timeout: 20000 });
  }, page);

  assert.equal((await invoke(page, "get_emergency_stop")).active, true, "Native emergency stop changed during UAT");
  assert.deepEqual((await invoke(page, "work_list")).map(item => item.id).sort((a,b) => a - b), before,
    "Keyboard test must not create or execute agent workflows");
  await runtime();
  result.status = "PASS";
  console.log("ARNET WINDOWS NATIVE KEYBOARD: " + result.scenarios.filter(s => s.status === "PASS").length + "/4 PASS");
} catch (error) {
  result.error = String(error.stack || error).slice(0,2800);
  console.error("FAIL native Windows keyboard UAT: " + result.error);
  process.exitCode = 1;
} finally {
  await writeFile(path.join(evidence, "summary.json"), JSON.stringify(result, null, 2));
  if (browser) await browser.close();
}
