// ARNET Desktop 0.9.2 — user-facing browser acceptance on the MOCK backend.
// Chromium really clicks/renders the Vite UI; no Tauri IPC, accounts, payments or live OAuth.
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const { chromium } = require(process.env.ARNET_UAT_PLAYWRIGHT || "playwright");
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const base = process.env.ARNET_UAT_URL || "http://127.0.0.1:4173";
const output = process.env.ARNET_UAT_DIR || "uat-evidence";
await mkdir(output, { recursive: true });
const results = [];
const browser = await chromium.launch({ headless: true });

async function nav(page, group, label) {
  const menu = page.getByRole("navigation", { name: "Hoofdmenu" });
  const pattern = new RegExp("^" + group + "(?:, \\d+ wachtend)?$");
  await menu.getByRole("button", { name: pattern }).first().click();
  if (label) {
    const sub = new RegExp("^" + label + "(?:, \\d+ wachtend)?$");
    await menu.getByRole("button", { name: sub }).first().click();
  }
}

async function scenario(id, title, body) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "nl-NL" });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  // Local-only browser test: prevent accidental access to real connector endpoints.
  await page.route("**/*", (route) => {
    const url = new URL(route.request().url());
    if (url.hostname === "127.0.0.1" || url.hostname === "localhost") return route.continue();
    errors.push("External URL blocked: " + url.origin);
    return route.abort();
  });
  const entry = { id, title, status: "FAIL", scope: "real Chromium UI / mocked backend", error: null, screenshot: id + ".png" };
  try {
    await page.goto(base, { waitUntil: "domcontentloaded", timeout: 25000 });
    await page.getByText("Systeemstatus", { exact: true }).first().waitFor({ timeout: 18000 });
    await body(page);
    if (errors.length) throw new Error(errors.join(" | "));
    entry.status = "PASS";
  } catch (e) {
    entry.error = String(e?.stack || e).slice(0, 3000);
    console.error("FAIL " + id + ": " + entry.error);
  }
  try { await page.screenshot({ path: join(output, entry.screenshot), fullPage: true, timeout: 12000 }); }
  catch (e) { entry.screenshot = null; console.error("Screenshot " + id + ": " + String(e)); }
  results.push(entry);
  console.log(entry.status + " " + id + " — " + title);
  await context.close();
}

await scenario("01-navigation", "Startpagina en navigatie zonder AI-sleutel", async (page) => {
  await page.getByText("Voorbeeldcijfers", { exact: true }).first().waitFor();
  await nav(page, "AI Workspace", "Agents");
  await page.getByRole("heading", { name: "Agents", exact: true }).waitFor();
  await nav(page, "AI Workspace", "Overzicht");
  await page.getByRole("heading", { name: "AI Workspace", exact: true }).waitFor();
  await nav(page, "Workflows", "Koppelingen");
  await page.getByRole("region", { name: "Koppelingen" }).waitFor();
  await page.getByRole("region", { name: "Microsoft" }).waitFor();
});

await scenario("02-workflow", "Opdracht naar Finance, uitvoeren, echt zichtbare demo-uitkomst", async (page) => {
  await nav(page, "AI Workspace", "Agents");
  await page.getByLabel("Agent voor werkstroom").selectOption("finance");
  await page.getByLabel("Titel werkstroom").fill("UAT weekcijfers");
  await page.getByLabel("Omschrijving werkstroom").fill("Controleer deze week de omzet op basis van lokale gegevens");
  await page.getByRole("button", { name: "Werkstroom starten" }).click();
  await page.getByText(/Werkstroom #1 staat in de wachtrij bij Finance/).waitFor();
  await page.getByRole("button", { name: "Nu uitvoeren" }).click();
  await page.getByText(/1 werkstroom\/-stromen bewerkt/).waitFor();
  await page.getByText(/Voorbeeldresultaat \(demo\)/).first().waitFor();
  await page.getByRole("button", { name: "UAT weekcijfers", exact: true }).click();
  await page.getByText(/Demo: er is geen echte AI gekoppeld/).first().waitFor();
});

await scenario("03-approval", "Wachtende demoactie mag expliciet worden afgewezen", async (page) => {
  await nav(page, "Activiteit", "Goedkeuringen");
  await page.getByRole("heading", { name: /Wacht op jou/ }).waitFor();
  await page.getByRole("button", { name: "Afwijzen" }).first().click();
  await page.getByRole("status").filter({ hasText: "Afgewezen:" }).waitFor();
  await page.getByRole("heading", { name: "Eerder afgehandeld" }).waitFor();
});

await scenario("04-emergency-stop", "Noodstop voorkomt uitvoering en herstart na gebruikersactie", async (page) => {
  await page.getByRole("button", { name: "Noodstop", exact: true }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill("Browser UAT: controle noodstop");
  await dialog.getByRole("button", { name: "Noodstop activeren" }).click();
  await page.getByRole("alert").filter({ hasText: "Noodstop actief" }).waitFor();

  await nav(page, "AI Workspace", "Agents");
  await page.getByLabel("Agent voor werkstroom").selectOption("finance");
  await page.getByLabel("Titel werkstroom").fill("UAT gepauzeerde taak");
  await page.getByLabel("Omschrijving werkstroom").fill("Controleer de factuurstatus, maar start niet tijdens noodstop");
  await page.getByRole("button", { name: "Werkstroom starten" }).click();
  await page.getByText(/Werkstroom #1 staat in de wachtrij bij Finance/).waitFor();
  await page.getByRole("button", { name: "Nu uitvoeren" }).click();
  await page.getByText(/0 werkstroom\/-stromen bewerkt/).waitFor();
  await page.getByRole("alert").filter({ hasText: "Noodstop actief" }).waitFor();

  await nav(page, "Home");
  await page.getByRole("button", { name: "Agents hervatten", exact: true }).click();
  await page.getByRole("alert").filter({ hasText: "Noodstop actief" }).waitFor({ state: "hidden" });
  await nav(page, "AI Workspace", "Agents");
  await page.getByRole("button", { name: "Nu uitvoeren" }).click();
  await page.getByText(/1 werkstroom\/-stromen bewerkt/).waitFor();
});

await browser.close();
const result = {
  tested_at: new Date().toISOString(),
  commit: process.env.GITHUB_SHA || "local",
  scope: "Real headless Chromium UI, simulated in-memory backend; no live services",
  results,
  not_run: [
    "Native Tauri WebView interaction on physical Windows/macOS/Linux devices",
    "Live OAuth and external email/Shopify/calendar accounts",
    "Real model inference through Ollama or paid providers",
    "OS touchpad, accessibility hardware, user acceptance by a human"
  ]
};
await writeFile(join(output, "summary.json"), JSON.stringify(result, null, 2));
const passed = results.filter((r) => r.status === "PASS").length;
console.log("ARNET UAT: " + passed + "/" + results.length + " Chromium scenarios passed");
if (passed !== results.length) process.exitCode = 1;
