// Runs only inside a dedicated, ephemeral Windows acceptance runner.
// Uses the installed Tauri/WebView2 app and its real Rust/SQLite commands, no mocks.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import path from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { nativeBrowserAcceptance } from './pr112-native-browser.mjs';

const exe = process.env.ARNET_ACCEPTANCE_EXE;
const firstPid = Number(process.env.ARNET_ACCEPTANCE_FIRST_PID);
const evidence = process.env.BEWIJS;
assert.equal(process.platform, 'win32');
assert.ok(exe && evidence && firstPid > 0 && process.env.PLAYWRIGHT_CORE_ENTRY);
const { chromium } = await import(pathToFileURL(process.env.PLAYWRIGHT_CORE_ENTRY).href);
await mkdir(evidence, { recursive: true });
let browser, second;
const result = { status: 'FAIL', storage: 'real Tauri IPC and SQLite', firstPid, physicalTouchpad: 'NOT_RUN' };
async function attach() {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    try { return await chromium.connectOverCDP('http://127.0.0.1:9222', { timeout: 3000 }); }
    catch { await delay(500); }
  }
  throw new Error('WebView2 CDP did not become available');
}
async function settings(page) {
  return page.evaluate(() => window.__TAURI_INTERNALS__.invoke('get_settings'));
}
async function openSettings(page) {
  await page.waitForFunction(() => typeof window.__TAURI_INTERNALS__?.invoke === 'function');
  await page.getByRole('navigation', { name: 'Hoofdmenu' }).getByRole('button', { name: 'Instellingen', exact: true }).click();
  await page.getByLabel('Bedrijfsnaam', { exact: true }).waitFor();
}
async function waitCompany(page, expected) {
  const deadline = Date.now() + 15_000;
  while (Date.now() < deadline) {
    if ((await settings(page)).company_name === expected) return;
    await delay(100);
  }
  assert.fail(`SQLite did not contain expected company ${expected}`);
}
try {
  browser = await attach();
  const context = browser.contexts()[0];
  assert.ok(context);
  const first = context.pages()[0];
  assert.ok(first);
  await first.waitForFunction(() => typeof window.__TAURI_INTERNALS__?.invoke === 'function');
  // Bootstrap only the disposable fixture, then use rendered UI for both writes.
  const initial = await settings(first);
  await first.evaluate(async revision => window.__TAURI_INTERNALS__.invoke('patch_settings', {
    patch: { revision, welcome_done: true, company_name: 'PR112 begin', demo_mode: false },
  }), initial.revision);
  await first.reload();
  assert.equal((await settings(first)).demo_mode, false, 'acceptance must use the real native backend outside demo mode');
  await openSettings(first);
  const knownPages = new Set(context.pages());
  second = spawn(exe, [], { env: process.env, windowsHide: true, stdio: 'ignore' });
  result.secondPid = second.pid;
  assert.ok(second.pid && second.pid !== firstPid);
  const deadline = Date.now() + 60_000;
  let other;
  while (Date.now() < deadline && !other) {
    assert.equal(second.exitCode, null, 'second native app exited');
    other = context.pages().find(p => !knownPages.has(p));
    if (!other) await delay(200);
  }
  assert.ok(other, 'second native WebView was not created');
  await openSettings(other);
  const firstSnapshot = await settings(first);
  const otherSnapshot = await settings(other);
  assert.equal(firstSnapshot.revision, otherSnapshot.revision);
  await first.getByLabel('Bedrijfsnaam', { exact: true }).fill('PR112 venster A');
  await first.getByRole('button', { name: 'Instellingen opslaan', exact: true }).click();
  await first.getByText(/Opgeslagen \(/).waitFor();
  await waitCompany(first, 'PR112 venster A');
  await other.getByLabel('Bedrijfsnaam', { exact: true }).fill('PR112 verouderd venster B');
  await other.getByRole('button', { name: 'Instellingen opslaan', exact: true }).click();
  await other.getByText(/Instellingen zijn intussen door een ander venster of proces gewijzigd/).waitFor();
  assert.equal(await other.getByLabel('Bedrijfsnaam', { exact: true }).inputValue(), 'PR112 verouderd venster B');
  assert.equal((await settings(other)).company_name, 'PR112 venster A');
  await other.screenshot({ path: path.join(evidence, 'two-native-windows-conflict.png'), fullPage: true });
  await other.getByRole('button', { name: 'Instellingen opnieuw laden', exact: true }).click();
  await other.getByText('Actuele instellingen geladen; niet-opgeslagen invoer is vervallen.').waitFor();
  assert.equal(await other.getByLabel('Bedrijfsnaam', { exact: true }).inputValue(), 'PR112 venster A');
  await other.getByLabel('Bedrijfsnaam', { exact: true }).fill('PR112 venster B na herladen');
  await other.getByRole('button', { name: 'Instellingen opslaan', exact: true }).click();
  await other.getByText(/Opgeslagen \(/).waitFor();
  await waitCompany(other, 'PR112 venster B na herladen');
  await first.reload();
  await openSettings(first);
  assert.equal(await first.getByLabel('Bedrijfsnaam', { exact: true }).inputValue(), 'PR112 venster B na herladen');
  await first.screenshot({ path: path.join(evidence, 'two-native-windows-reloaded.png'), fullPage: true });
  await nativeBrowserAcceptance(first, evidence, firstPid);
  result.nativeBrowser = 'PASS';
  result.status = 'PASS';
  result.checks = ['two distinct native processes and WebViews', 'stale UI write rejected', 'SQLite value preserved', 'explicit reload', 'retry saved and visible after reload in other native app'];
} catch (error) {
  result.error = String(error.stack || error);
  throw error;
} finally {
  await writeFile(path.join(evidence, 'two-native-windows.json'), JSON.stringify(result, null, 2));
  if (second && second.exitCode === null) second.kill();
  if (browser) await browser.close();
}
