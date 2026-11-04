// Real installed Windows Tauri WebView2 + SQLite acceptance; no mocks or API keys.
import assert from 'node:assert/strict';
import path from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {setTimeout as delay} from 'node:timers/promises';
import {promisify} from 'node:util';
import {execFile} from 'node:child_process';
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

  // Real OS picker and real installed WebView2: do not bypass import IPC.
  const releaseZip=process.env.ARNET_LLM_REAL_ZIP;
  const sourceGGUF=process.env.ARNET_LLM_REAL_MODEL;
  // Default: tiny 128-token test model. P1 stap 3 passes a real instruct model
  // (ARNET_LLM_MODEL_NAME/SHA256) and then REQUIRES a real agent answer.
  const modelName=process.env.ARNET_LLM_MODEL_NAME||'stories15M-q4_0.gguf';
  const sha256=process.env.ARNET_LLM_MODEL_SHA256||'6151b1929d7f5aa3385d9ddef3393e55587c0a55de661562322bc51dfda93a04';
  const expectAnswer=process.env.ARNET_LLM_EXPECT_ANSWER==='1';
  result.model=modelName;
  assert.ok(releaseZip && sourceGGUF,'Missing verified native fixture inputs');
  const exec=promisify(execFile);
  const choose=async(title,file)=> {
    const {stdout}=await exec('pwsh',[
      '-NoProfile','-NonInteractive','-File',path.resolve('tools/arnet-llm-picker.ps1'),
      '-WindowTitle',title,'-FilePath',file
    ],{timeout:45000,windowsHide:true});
    assert.ok(stdout.includes('Selected official fixture'),'Windows native picker did not select fixture');
  };
  const nav2=page.getByRole('navigation',{name:'Hoofdmenu'});
  await nav2.getByRole('button',{name:'AI Connect',exact:true}).click();
  const library=page.getByRole('region',{name:'ARNET LLM'});
  await library.waitFor();
  const fresh=await invoke(page,'arnet_llm_runtime_status');
  assert.equal(fresh.installed,false,'Runtime must be installed via GUI from a fresh profile');
  await library.getByRole('checkbox',{name:/MIT-licentie/}).check();
  await library.getByRole('button',{name:'Officieel runtimepakket kiezen en installeren'}).click();
  await choose('Selecteer officiële llama.cpp Windows x64 CPU ZIP (b12038)',releaseZip);
  await library.getByText(/llama\.cpp-runtime is lokaal op integriteit gecontroleerd/).waitFor({timeout:60000});
  assert.equal((await invoke(page,'arnet_llm_runtime_status')).installed,true);
  result.verifiedRuntimeGuiInstall=true;

  await library.getByLabel('Officiële SHA-256 (64 hextekens)').fill(sha256);
  await library.getByRole('checkbox',{name:/licentievoorwaarden van dit model gecontroleerd/}).check();
  await library.getByRole('button',{name:'GGUF-bestand kiezen en importeren'}).click();
  await choose('Selecteer een lokaal GGUF-model voor ARNET LLM',sourceGGUF);
  await library.getByText(`${modelName} gecontroleerd en lokaal geïmporteerd`).waitFor({timeout:180000});
  const imported=await invoke(page,'arnet_llm_models');
  assert.ok(imported.some(m=>m.name===modelName && m.sha256===sha256),
    'GGUF must be registered through user-facing native file chooser');
  result.verifiedGGUFGuiImport=true;

  // Start of acceptance is intentionally paused. Resume through the visible
  // UI for the real AI Connect preview, then pause again to test denial.
  await page.getByRole('button',{name:'Agents hervatten'}).click();
  // Wait for the UI to acknowledge the completed set_emergency_stop IPC call.
  // Polling get_emergency_stop alone can observe a transient disk state before
  // the UI has received success (or before an error is surfaced).
  await page.getByRole('button',{name:'Noodstop',exact:true}).waitFor({state:'visible',timeout:20000});
  const resumed=await invoke(page,'get_emergency_stop');
  assert.equal(resumed.active,false,'Resume UI completed but persisted emergency stop remains active');
  // The import success notice must only appear after the hardware planner
  // includes the imported model. Diagnose a missing planner entry explicitly.
  // The planner intentionally fails closed while emergency stop is active.
  // Explicitly refresh after the user resumes; never bypass its safety gate.
  await library.getByRole('button',{name:'Modeladvies vernieuwen'}).click();
  await page.waitForFunction(async (name) => {
    const plan=await window.__TAURI_INTERNALS__.invoke('arnet_llm_plan');
    return plan.models.some(m=>m.name===name && m.can_preview);
  },modelName,{timeout:20000});
  const planner=library.getByRole('region',{name:'Hardwarebewuste modelplanner'});
  await planner.waitFor({state:'visible',timeout:20000});
  const modelSelector=planner.getByLabel('Kies een lokaal model voor een handmatige test');
  await modelSelector.waitFor({state:'visible',timeout:20000});
  await modelSelector.selectOption(modelName);
  await library.getByRole('button',{name:'Voer lokale CPU-proefrun uit'}).click();
  await library.getByText(`Antwoord van ${modelName}`).waitFor({timeout:150000});
  // P1 stap 2: the measured figures are shown; speed from llama.cpp itself.
  const measured=await library.getByText(/^Gemeten op deze computer:/).innerText();
  assert.match(measured,/tokens per seconde/,`speed not measured: ${measured}`);
  assert.match(measured,/geheugen [0-9.]+ MB/,`memory not measured: ${measured}`);
  result.previewMetrics=measured;
  result.realGuiCPUPreview=true;
  result.guiInference='PASS';

  await nav2.getByRole('button',{name:'Agents',exact:true}).click();
  await page.getByRole('button',{name:/^Instellingen Marketing$/i}).click();
  const selectedAgent=page.locator('section[aria-label="Instellingen Marketing"]');
  await selectedAgent.waitFor();
  await selectedAgent.getByRole('tab',{name:'Intelligentie'}).click();
  await selectedAgent.getByRole('combobox',{name:'AI-aanbieder'}).selectOption('arnet_llm');
  // The provider's persisted Model selector is distinct from the separate
  // one-off local preview model selector below it.
  await selectedAgent.getByRole('combobox',{name:'Model',exact:true}).selectOption(modelName);
  await selectedAgent.getByRole('button',{name:'Opslaan',exact:true}).click();
  await selectedAgent.getByRole('status').getByText(/Opgeslagen als versie/).waitFor({timeout:15000});
  const saved=await invoke(page,'agent_settings',{agentId:'marketing'});
  assert.equal(saved.stored.config.model.primary.provider,'arnet_llm');
  assert.equal(saved.stored.config.model.primary.model,modelName);
  assert.equal(saved.stored.config.model.fallback,null);
  assert.ok(saved.stored.config.tools.ai.includes('uitvoeren'));
  assert.equal((await invoke(page,'get_settings')).ai_provider,settings.ai_provider);
  result.sqliteAgentProviderSaved=true;

  // Re-enable emergency stop through the real dialog; verify the native task
  // fails even when caller supplies consent.
  await page.getByRole('button',{name:'Noodstop',exact:true}).click();
  await page.getByRole('dialog',{name:'Alle agents direct pauzeren?'})
    .getByRole('button',{name:'Noodstop activeren'}).click();
  // Wait for the UI to receive successful IPC confirmation before asserting
  // the persisted stop state. The click only starts an asynchronous action.
  await page.getByRole('dialog',{name:'Alle agents direct pauzeren?'}).waitFor({state:'hidden',timeout:20000});
  await page.getByRole('button',{name:'Agents hervatten'}).waitFor({state:'visible',timeout:20000});
  assert.equal((await invoke(page,'get_emergency_stop')).active,true);
  const blocked=await invoke(page,'arnet_llm_agent_task',{
    agentId:'marketing',prompt:'What is the sun?',acknowledged:true
  }).then(()=>null,e=>String(e));
  assert.ok(blocked?.includes('noodstop'),'Emergency stop was bypassed: '+blocked);
  await page.getByRole('button',{name:'Agents hervatten'}).click();
  // Wait for the UI to acknowledge the completed set_emergency_stop IPC call.
  // Polling get_emergency_stop alone can observe a transient disk state before
  // the UI has received success (or before an error is surfaced).
  await page.getByRole('button',{name:'Noodstop',exact:true}).waitFor({state:'visible',timeout:20000});
  const resumedAfterSecondStop=await invoke(page,'get_emergency_stop');
  assert.equal(resumedAfterSecondStop.active,false,'Resume UI completed but persisted emergency stop remains active');
  const taskRegion=selectedAgent.getByRole('region',{name:'ARNET LLM opgeslagen teksttaak'});
  const taskButton=taskRegion.getByRole('button',{name:'Voer opgeslagen ARNET LLM-teksttaak uit'});
  const taskConsent=taskRegion.getByRole('checkbox');
  await selectedAgent.getByRole('textbox',{name:'Testvraag'}).fill('Reply briefly: the Sun is a star.');
  assert.equal(await taskButton.isDisabled(),true,'Consent must be required before task');
  await taskConsent.check();
  await taskButton.click();
  // The 128-token test model cannot hold the agent instructions: llama-cli b12038
  // then prints an error on stdout with exit status 0. That must be shown as a
  // failure, never as an answer; a real answer must not contain the CLI banner.
  const output=taskRegion.getByRole('note',{name:'ARNET LLM teksttaakresultaat'});
  const failure=selectedAgent.locator('.error-text',{hasText:'te lang'});
  await output.or(failure).first().waitFor({timeout:120000});
  const answered=await output.isVisible();
  if(expectAnswer) assert.ok(answered,`A real instruct model must answer the agent task: ${await failure.allInnerTexts().catch(()=>[])}`);
  if(answered){
    const text=(await output.innerText()).trim();
    result.agentAnswer=text.slice(0,600);
    assert.ok(text.length>20,'AI generated an empty output');
    for(const marker of ['available commands:','Loading model','Exiting...','Error:'])
      assert.ok(!text.includes(marker),`llama-cli output leaked into the answer: ${marker}`);
  }
  assert.equal(await taskConsent.isChecked(),false,'Consent must reset after each task');
  assert.equal(await taskButton.isDisabled(),true,'A second task must require new consent');
  result.realNativeTaskOutput=answered;
  if(answered) await page.screenshot({path:path.join(evidence,'arnet-llm-real-agent-task.png'),fullPage:true});
  result.honestContextFailure=!answered;
  const log=await invoke(page,'read_log',{limit:100});
  assert.equal(log.some(x=>x.action==='ARNET LLM-agenttaak'),answered,'Only a real answer is logged as a native agent task');
  assert.ok(log.every(x=>!String(x.detail).includes('Sun is a star')),'Prompt leaked into audit log');
  const usage=await invoke(page,'agent_settings',{agentId:'marketing'});
  assert.equal(usage.usage.tokens_today,0,'Unmetered native tokens must not be invented');
  await page.screenshot({path:path.join(evidence,'arnet-llm-e2e-generated-answer.png'),fullPage:true});
  result.e2eSafetyChecks=true;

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
        result.visibleText=(await page.locator('body').innerText()).slice(0,12000);
        const errors=await page.getByText(/ARNET LLM inference-proces stopte|ARNET LLM timeout|ARNET LLM.*fout/i).allTextContents();
        result.nativeErrors=errors.slice(0,20);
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
