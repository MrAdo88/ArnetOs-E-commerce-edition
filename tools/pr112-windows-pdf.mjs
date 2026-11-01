// Only the ephemeral PR112 Windows runner. Opens no account and changes no policy.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { access, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { setTimeout as delay } from 'node:timers/promises';

assert.equal(process.platform, 'win32');
assert.equal(process.env.GITHUB_ACTIONS, 'true');
assert.equal(process.env.GITHUB_REPOSITORY, 'MrAdo88/ArnetOs-E-commerce-edition');
const evidence = process.env.BEWIJS;
assert.ok(evidence && process.env.PLAYWRIGHT_CORE_ENTRY);
const endpoint = 'http://127.0.0.1:9223';
const stateFile = path.join(evidence, 'pdf-browser-windows.json');
if (process.argv[2] === 'prepare') {
  const exe = path.join(process.env['ProgramFiles(x86)'], 'Microsoft/Edge/Application/msedge.exe');
  await access(exe);
  // Use the disposable runner's default browser profile, so the actual shell
  // opener below reuses this browser. No authentication dialog is automated.
  const child = spawn(exe, ['--no-first-run', '--no-default-browser-check',
    '--remote-debugging-port=9223', '--remote-debugging-address=127.0.0.1', 'about:blank'],
  { stdio: 'ignore', windowsHide: true });
  child.on('error', error => { throw error; });
  child.unref();
  const deadline = Date.now() + 60_000;
  let ready = false;
  while (Date.now() < deadline) {
    assert.equal(child.exitCode, null, 'dedicated native browser exited');
    try {
      const response = await fetch(`${endpoint}/json/version`);
      ready = response.ok && Boolean((await response.json()).webSocketDebuggerUrl);
    } catch { /* browser starting */ }
    if (ready) break;
    await delay(500);
  }
  assert.ok(ready, 'dedicated native browser did not start');
  await writeFile(stateFile, JSON.stringify({ pid: child.pid, exe }));
} else {
  assert.equal(process.argv[2], 'verify');
  const expected = path.resolve(process.env.ARNET_TEST_OPEN).toLowerCase();
  const state = JSON.parse(await readFile(stateFile, 'utf8'));
  process.kill(state.pid, 0);
  const { chromium } = await import(pathToFileURL(process.env.PLAYWRIGHT_CORE_ENTRY).href);
  const browser = await chromium.connectOverCDP(endpoint, { timeout: 10_000 });
  try {
    const deadline = Date.now() + 60_000;
    let pdf;
    while (Date.now() < deadline && !pdf) {
      pdf = browser.contexts().flatMap(context => context.pages()).find(page => {
        try { return path.resolve(fileURLToPath(page.url())).toLowerCase() === expected; }
        catch { return false; }
      });
      if (!pdf) await delay(500);
    }
    assert.ok(pdf, 'actual shell opener did not create the exact PDF target');
    await pdf.bringToFront();
    const embed = pdf.locator('embed[type="application/pdf"]');
    await embed.waitFor({ state: 'visible', timeout: 60_000 });
    const bounds = await embed.boundingBox();
    assert.ok(bounds && bounds.width > 100 && bounds.height > 100, 'PDF plugin has no visible surface');
    await delay(5000);
    await pdf.screenshot({ path: path.join(evidence, 'pdf-windows.png') });
    await writeFile(path.join(evidence, 'pdf-viewer-windows.json'), JSON.stringify({
      status: 'ROUTING_PASS', pid: state.pid, browser: browser.version(), url: pdf.url(),
      title: await pdf.title(), visiblePdfPlugin: bounds, visualReview: 'REQUIRED',
    }, null, 2));
  } finally { await browser.close(); }
}
