// Real installed Windows Tauri WebView2 + SQLite acceptance; no mocks or API keys.
import assert from 'node:assert/strict';
import path from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {setTimeout as delay} from 'node:timers/promises';
assert.equal(process.platform,'win32');
const evidence=process.env.ARNET_UI_EVIDENCE;
assert.ok(evidence && process.env.PLAYWRIGHT_CORE_ENTRY);
const {chromium}=await import(pathToFileURL(process.env.PLAYWRIGHT_CORE_ENTRY).href);
await mkdir(evidence,{recursive:true});
let browser;
const result={status:'FAIL',mode:'real Tauri WebView2 and SQLite',cloud:'no requests',guiInference:'NOT_RUN'};
const invoke=(page,command,args={})=>page.evaluate(([cmd,params])=>window.__TAURI_INTERNALS__.invoke(cmd,params),[command,args]);
try {
  const until=Date.now()+60000;
  while(!browser && Date.now()<until) {
    try {browser=await chromium.connectOverCDP('http://127.0.0.1:9222',{timeout:3000});}
    catch {await delay(500);}
  }
  assert.ok(browser,'Could not connect to genuine WebView2 CDP');
  const page=browser.contexts()[0]?.pages()[0];
  assert.ok(page,'No app page in native WebView2');
  await page.waitForFunction(()=>typeof window.__TAURI_INTERNALS__?.invoke==='function');
  const settings=await invoke(page,'get_settings');
  await invoke(page,'patch_settings',{patch:{revision:settings.revision,welcome_done:true,demo_mode:false,simple_view:false}});
  await page.reload();
  await page.waitForFunction(()=>typeof window.__TAURI_INTERNALS__?.invoke==='function');
  assert.equal((await invoke(page,'get_settings')).demo_mode,false);
  const denied=await invoke(page,'arnet_llm_agent_task',{agentId:'marketing',prompt:'One sunflower.',acknowledged:false}).then(()=>null,e=>String(e));
  assert.ok(denied?.includes('Bevestig'),'No-consent task was not rejected: '+denied);
  const absent=await invoke(page,'arnet_llm_agent_task',{agentId:'marketing',prompt:'One sunflower.',acknowledged:true}).then(()=>null,e=>String(e));
  assert.ok(absent?.includes('Kies en bewaar ARNET LLM'),'Non-local task was not rejected: '+absent);
  const initial=await invoke(page,'agent_settings',{agentId:'marketing'});
  assert.notEqual(initial.stored.config.model.primary.provider,'arnet_llm');
  const nav=page.getByRole('navigation',{name:'Hoofdmenu'});
  await nav.getByRole('button',{name:'AI Workspace',exact:true}).click();
  await nav.getByRole('button',{name:'Agents',exact:true}).click();
  await page.getByRole('button',{name:/^Instellingen Marketing$/i}).click();
  const panel=page.locator('section[aria-label="Instellingen Marketing"]');
  await panel.waitFor({state:'visible'});
  // Bound the selector to the actual agent panel. Wait for async real IPC load.
  // A missing field becomes a diagnosed UI failure rather than a silent timeout.
  await panel.getByRole('tab',{name:'Intelligentie'}).click();
  const provider=panel.locator('select[aria-label="AI-aanbieder"]');
  await provider.waitFor({state:'visible',timeout:20000});
  await provider.selectOption('arnet_llm');
  const region=panel.getByRole('region',{name:'ARNET LLM opgeslagen teksttaak'});
  await region.waitFor({state:'visible'});
  assert.equal(await region.getByRole('button',{name:'Voer opgeslagen ARNET LLM-teksttaak uit'}).isDisabled(),true);
  assert.equal(await region.getByRole('checkbox').isDisabled(),true);
  await panel.getByRole('button',{name:'Opslaan',exact:true}).click();
  await panel.getByRole('status').getByText(/Selecteer één veilig geregistreerd GGUF-model/).waitFor();
  const current=await invoke(page,'agent_settings',{agentId:'marketing'});
  assert.equal(current.stored.version,initial.stored.version);
  assert.equal(current.stored.config.model.primary.provider,initial.stored.config.model.primary.provider);
  assert.equal((await invoke(page,'get_settings')).ai_provider,settings.ai_provider);
  await page.screenshot({path:path.join(evidence,'arnet-llm-real-desktop-denied.png'),fullPage:true});
  result.status='PASS';
  result.checks=['real native UI','consent blocks native task','saved nonlocal model refused','local provider visible','unsaved choice cannot execute','invalid GGUF rejected','settings unchanged'];
} catch(error) {
  result.error=String(error?.stack||error);
  if(browser) {
    try {
      const page=browser.contexts()[0]?.pages()[0];
      if(page && !page.isClosed()) {
        result.pageTitle=await page.title();
        result.agentPanels=await page.locator('section[aria-label^="Instellingen"]').count();
        result.visibleText=(await page.locator('body').innerText()).slice(0,3500);
        await page.screenshot({path:path.join(evidence,'arnet-llm-native-ui-failure.png'),fullPage:true});
      }
    } catch(diagnosticError) {
      result.diagnosticError=String(diagnosticError);
    }
  }
  throw error;
} finally {
  await writeFile(path.join(evidence,'native-agent-ui.json'),JSON.stringify(result,null,2));
  if(browser)await browser.close();
}
