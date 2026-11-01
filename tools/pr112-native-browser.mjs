// Real Windows/WebView2 regression, run only on the disposable acceptance runner.
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { execFile } from 'node:child_process';
import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as delay } from 'node:timers/promises';

async function bounded(operation, label, milliseconds = 15_000) {
  let timer;
  try {
    return await Promise.race([operation, new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`${label}: native UI did not respond`)), milliseconds);
    })]);
  } finally { clearTimeout(timer); }
}

export async function nativeBrowserAcceptance(main, evidence, mainPid) {
  assert.equal(process.env.GITHUB_ACTIONS, 'true');
  const result = { status: 'FAIL', fixture: 'local HTTP server', physicalTouchpad: 'NOT_RUN', checks: [] };
  const visits = new Set();
  const probes = new Map();
  const probeMessages = new Map();
  const server = createServer((request, response) => {
    const url = new URL(request.url, 'http://localhost');
    if (url.pathname === '/probe') {
      probes.set(url.searchParams.get('page'), url.searchParams.get('bridge'));
      if (url.searchParams.has('reason')) probeMessages.set(url.searchParams.get('page'), url.searchParams.get('reason'));
      response.writeHead(204).end();
      return;
    }
    visits.add(url.pathname);
    response.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    response.end(`<!doctype html><html><title>ARNET native browser fixture</title>
      <body style="min-height:1800px"><h1>ARNET browser acceptance</h1><button>Testknop</button>
      <script>(async()=>{let bridge='absent',reason='';if(typeof window.__TAURI_INTERNALS__?.invoke==='function'){
      bridge='timeout';try{await Promise.race([window.__TAURI_INTERNALS__.invoke('get_settings'),
      new Promise((_,reject)=>setTimeout(()=>reject(new Error('deadline')),3000))]);bridge='allowed';}
      catch(error){reason=String(error).slice(0,300);bridge=reason.includes('deadline')?'timeout':
      /(?:get_settings|ipc|tauri|origin|webview).*(?:not allowed|not permitted|forbidden|denied|untrusted)/i.test(reason)?'denied':'error';}}
      await fetch('/probe?page='+encodeURIComponent(location.pathname)+'&bridge='+bridge+'&reason='+encodeURIComponent(reason));})();</script></body></html>`);
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const invoke = (command, args = {}) => bounded(main.evaluate(({ command, args }) =>
    window.__TAURI_INTERNALS__.invoke(command, args), { command, args }), command);
  const waitFor = async (test, label) => {
    const deadline = Date.now() + 15_000;
    while (!test()) {
      if (Date.now() >= deadline) throw new Error(`${label}: deadline exceeded`);
      await delay(100);
    }
  };
  const standalone = new Set();
  let embedded;
  const nativeInput = async (action, x, y) => {
    const viewport = await main.evaluate(() => ({ cssWidth: window.innerWidth, cssHeight: window.innerHeight }));
    return new Promise((resolve, reject) => {
      const child = execFile('python', [fileURLToPath(new URL('./pr112-native-input.py', import.meta.url))],
        { timeout: 7000, windowsHide: true }, (error, stdout, stderr) => {
          if (error) reject(new Error(`Native input failed: ${error}; ${stderr}`));
          else resolve(JSON.parse(stdout));
        });
      child.stdin.end(JSON.stringify({ ...viewport, action, x, y, pid: mainPid }));
    });
  };
  try {
    await main.getByRole('navigation', { name: 'Hoofdmenu' }).getByRole('button', { name: 'Home', exact: true }).click();
    const panel = main.getByRole('region', { name: 'ARNET Browser', exact: true });
    await panel.getByRole('button', { name: 'Nieuw tabblad', exact: true }).click();
    await panel.getByLabel('Nieuw tabblad: adres of zoekwoorden', { exact: true }).fill(`${base}/embedded`);
    await panel.getByRole('button', { name: 'Openen', exact: true }).click();
    await waitFor(() => probes.has('/embedded'), 'embedded page load');
    assert.ok(['absent', 'denied'].includes(probes.get('/embedded')), 'website must not read ARNET settings');
    embedded = (await invoke('browser_embed_tabs')).find(tab => tab.url === `${base}/embedded`);
    assert.ok(embedded?.label.startsWith('embed-'), 'real embedded native WebView missing');
    await invoke('get_settings');
    result.checks.push('actual dashboard browser UI opens a real local page without deadlock', 'untrusted website cannot invoke get_settings');

    await invoke('browser_embed_go', { label: embedded.label, input: `${base}/navigated` });
    await waitFor(() => visits.has('/navigated'), 'embedded navigation');
    const before = new Set((await invoke('browser_tabs')).map(tab => tab.label));
    await invoke('browser_embed_action', { label: embedded.label, action: 'venster' });
    const detached = (await invoke('browser_tabs')).filter(tab => !before.has(tab.label));
    assert.equal(detached.length, 1, 'embedded page did not become a standalone native window');
    detached.forEach(tab => standalone.add(tab.label));
    embedded = null;
    await invoke('get_settings');
    const windowTab = await invoke('browser_open', { input: `${base}/standalone`, private: true, profile: 'pr112' });
    standalone.add(windowTab.label);
    await waitFor(() => probes.has('/standalone'), 'standalone page load');
    assert.ok(['absent', 'denied'].includes(probes.get('/standalone')));
    await invoke('get_settings');
    result.checks.push('embedded navigation and detach remain responsive', 'standalone browser opens a real page without privileged IPC');
    for (const label of standalone) await invoke('browser_action', { label, action: 'sluiten' });
    standalone.clear();

    await main.bringToFront();
    await main.getByRole('navigation', { name: 'Hoofdmenu' }).getByRole('button', { name: 'Instellingen', exact: true }).click();
    await main.getByLabel('Bedrijfsnaam', { exact: true }).click();
    assert.equal(await main.getByLabel('Bedrijfsnaam', { exact: true }).evaluate(el => el === document.activeElement), true);
    await main.evaluate(() => window.scrollTo(0, 0));
    const home = await main.getByRole('navigation', { name: 'Hoofdmenu' }).getByRole('button', { name: 'Home', exact: true }).boundingBox();
    assert.ok(home);
    await nativeInput('click', home.x + home.width / 2, home.y + home.height / 2);
    await bounded(main.getByRole('region', { name: 'ARNET Browser', exact: true }).waitFor(), 'native pointer navigation');
    const settingsButton = await main.getByRole('navigation', { name: 'Hoofdmenu' }).getByRole('button', { name: 'Instellingen', exact: true }).boundingBox();
    assert.ok(settingsButton);
    await nativeInput('click', settingsButton.x + settingsButton.width / 2, settingsButton.y + settingsButton.height / 2);
    await bounded(main.getByLabel('Bedrijfsnaam', { exact: true }).waitFor(), 'native pointer settings navigation');
    await main.evaluate(() => window.scrollTo(0, 0));
    const viewport = await main.evaluate(() => ({ width: innerWidth, height: innerHeight }));
    result.nativeWheel = await nativeInput('wheel', viewport.width * 0.8, viewport.height * 0.65);
    await bounded(main.waitForFunction(() => window.scrollY > 50), 'main window mouse-wheel scrolling');
    await invoke('get_settings');
    await main.screenshot({ path: path.join(evidence, 'browser-post-open-input.png') });
    result.checks.push('native Windows pointer clicks, mouse-wheel scrolling and IPC still work after browser close');
    result.status = 'PASS';
  } catch (error) {
    result.error = String(error.stack || error);
    await main.screenshot({ path: path.join(evidence, 'browser-failure.png'), timeout: 5000 }).catch(() => {});
    throw error;
  } finally {
    if (embedded) await invoke('browser_embed_action', { label: embedded.label, action: 'sluiten' }).catch(() => {});
    for (const label of standalone) await invoke('browser_action', { label, action: 'sluiten' }).catch(() => {});
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
    result.securityProbes = Object.fromEntries(probes);
    result.probeMessages = Object.fromEntries(probeMessages);
    await writeFile(path.join(evidence, 'native-browser.json'), JSON.stringify(result, null, 2));
  }
}
