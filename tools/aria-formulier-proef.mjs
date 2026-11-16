// Echte browserproef voor ARIA-formulieren (B132): voert de scripts uit aria_form.rs uit in Chromium
// op een testpagina en controleert wat er echt gebeurt.
//
//   mkdir -p /tmp/aria-form && ARIA_FORM_DUMP=/tmp/aria-form \
//     cargo test --lib scripts_wegschrijven -- --ignored   (in crates/arnet-core)
//   node tools/aria-formulier-proef.mjs /tmp/aria-form
//
// Nodig: Playwright met Chromium.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";

// Via require: zo vindt Node ook een Playwright die buiten het project is geïnstalleerd.
const { chromium } = createRequire(import.meta.url)("playwright");

const dir = process.argv[2];
const list = readFileSync(`${dir}/list.js`, "utf8");
const fill = readFileSync(`${dir}/fill.js`, "utf8");
const submit = readFileSync(`${dir}/submit.js`, "utf8");

const html = `<!doctype html><html><body>
<form id="zoek" onsubmit="event.preventDefault(); window.zoekVerstuurd = (window.zoekVerstuurd||0)+1;">
  <input type="search" name="q" placeholder="Zoeken">
</form>
<form id="contact" onsubmit="event.preventDefault(); window.contactVerstuurd = (window.contactVerstuurd||0)+1;">
  <label for="naam">Naam</label><input id="naam" name="naam" type="text">
  <label>E-mailadres <input name="email" type="email" autocomplete="email"></label>
  <input type="hidden" name="token" value="geheim-token">
  <input type="text" name="verstopt" style="display:none">
  <button type="submit">Verstuur</button>
</form>
<form id="login"><input type="password" name="pw" aria-label="Wachtwoord"></form>
<script>
  window.inputGezien = 0;
  document.getElementById('naam').addEventListener('input', () => window.inputGezien++);
</script>
</body></html>`;

const fail = (m) => {
  console.error("MISLUKT:", m);
  process.exit(1);
};
const browser = await chromium.launch();
const page = await browser.newPage();
await page.setContent(html);

// 1. Velden oplijsten: zichtbaar, geen verborgen velden, geen waarden.
const fields = JSON.parse(await page.evaluate(list));
const labels = fields.map((f) => f.label);
console.log("velden:", JSON.stringify(fields));
if (JSON.stringify(labels) !== JSON.stringify(["Zoeken", "Naam", "E-mailadres", "Wachtwoord"])) fail(`verkeerde velden: ${labels}`);
if (JSON.stringify(fields).includes("geheim-token")) fail("verborgen waarde gelekt");
const naam = fields.find((f) => f.label === "Naam");
if (naam.key !== "1" || naam.form !== 1 || naam.name !== "naam") fail(`naamveld klopt niet: ${JSON.stringify(naam)}`);

// 2. Invullen: waarde staat er echt in, de site merkt het (input-gebeurtenis), niets verstuurd.
const res = JSON.parse(await page.evaluate(fill));
const value = await page.inputValue("#naam");
const gezien = await page.evaluate(() => window.inputGezien);
const verstuurd = await page.evaluate(() => window.contactVerstuurd || 0);
console.log("invullen:", JSON.stringify(res), "waarde:", JSON.stringify(value), "input-gebeurtenissen:", gezien, "verstuurd:", verstuurd);
if (!res.ok || value !== 'Jan "de" Vries </script>' || gezien !== 1 || verstuurd !== 0) fail("invullen klopt niet");

// 3. Veld veranderd (andere naam): niets ingevuld.
await page.evaluate(() => document.getElementById("naam").setAttribute("name", "iets-anders"));
await page.fill("#naam", "");
const changed = JSON.parse(await page.evaluate(fill));
if (changed.ok || changed.error !== "veranderd" || (await page.inputValue("#naam")) !== "") fail(`veranderd veld toch ingevuld: ${JSON.stringify(changed)}`);
console.log("veranderd veld:", JSON.stringify(changed));

// 4. Versturen (pas na bevestiging aangeroepen): formulier 0 = zoekformulier.
const sent = JSON.parse(await page.evaluate(submit));
const zoek = await page.evaluate(() => window.zoekVerstuurd || 0);
console.log("versturen:", JSON.stringify(sent), "zoekformulier verstuurd:", zoek);
if (!sent.ok || zoek !== 1) fail("versturen klopt niet");

// 5. Formulier met wachtwoord wordt nooit verstuurd.
const pwSubmit = submit.replace("document.forms[0]", "document.forms[2]");
const pw = JSON.parse(await page.evaluate(pwSubmit));
if (pw.ok || pw.error !== "gevoelig") fail(`wachtwoordformulier verstuurd: ${JSON.stringify(pw)}`);
console.log("wachtwoordformulier:", JSON.stringify(pw));

await browser.close();
console.log("GESLAAGD: alle 5 controles in een echte browser (Chromium)");
