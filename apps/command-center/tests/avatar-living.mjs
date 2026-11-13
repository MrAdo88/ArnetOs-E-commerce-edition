// Echte beeldtest van de "levende" avatars in Chromium (WebGL2): alle 26 personages worden getekend,
// moeten zichtbaar zijn, moeten veranderen bij knipperen/praten/draaien en moeten na de rustpose weer
// exact hetzelfde beeld geven. Schrijft een overzichtsplaat (alle 26) en een plaat met uitdrukkingen.
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.ARNET_PLAYWRIGHT ?? "playwright");
const output = process.env.ARNET_AVATAR_EVIDENCE ?? "avatar-evidence";
const CELL = Number(process.env.ARNET_AVATAR_CELL ?? 192);
await mkdir(output, { recursive: true });
const origin = "http://127.0.0.1:4174";
const server = spawn(process.execPath, ["node_modules/vite/bin/vite.js", "--host", "127.0.0.1", "--port", "4174", "--strictPort"], { stdio: "ignore" });
let browser;
try {
  for (let attempt = 0; attempt < 60; attempt++) {
    if (server.exitCode !== null) throw Error("Vite terminated");
    if (await fetch(origin).then((r) => r.ok).catch(() => false)) break;
    await delay(500);
  }
  browser = await chromium.launch({ args: ["--enable-webgl", "--ignore-gpu-blocklist"] });
  const page = await browser.newPage({ deviceScaleFactor: 1 });
  page.on("console", (m) => { if (m.type() === "warning" || m.type() === "error") console.log("[browser]", m.text()); });
  await page.goto(origin);
  const result = await page.evaluate(async (CELL) => {
    const { AVATAR_PRESETS } = await import("/src/lib/avatarCatalog.ts");
    const { lookUniforms } = await import("/src/lib/avatarLooks.ts");
    const { createLivingAvatarRenderer } = await import("/src/lib/avatarSdfRenderer.ts");
    const { REST_POSE, targetPose } = await import("/src/lib/avatarAnimator.ts");
    const cols = 7;
    const atlas = document.createElement("canvas");
    atlas.width = cols * CELL;
    atlas.height = Math.ceil(AVATAR_PRESETS.length / cols) * CELL;
    const actx = atlas.getContext("2d");
    actx.fillStyle = "#1b2030";
    actx.fillRect(0, 0, atlas.width, atlas.height);
    const rows = [];
    let device, frameMs = 0;
    const acts = ["rust", "luistert", "denkt", "spreekt", "bezig", "voltooid", "fout", "wacht"];
    const sheet = document.createElement("canvas");
    sheet.width = (acts.length + 1) * CELL;
    sheet.height = 2 * CELL;
    const sctx = sheet.getContext("2d");
    sctx.fillStyle = "#1b2030";
    sctx.fillRect(0, 0, sheet.width, sheet.height);
    for (const [i, preset] of AVATAR_PRESETS.entries()) {
      const canvas = document.createElement("canvas");
      const r = createLivingAvatarRenderer(canvas, lookUniforms(preset.id), CELL);
      if (!r) throw Error("WebGL2/shader faalt: " + preset.id);
      const gl = canvas.getContext("webgl2");
      if (!device) {
        const dbg = gl.getExtension("WEBGL_debug_renderer_info");
        device = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
      }
      const grab = (pose) => {
        r.render(pose);
        const rgba = new Uint8Array(canvas.width * canvas.height * 4);
        gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
        if (gl.getError() !== gl.NO_ERROR) throw Error("WebGL-fout: " + preset.id);
        return rgba;
      };
      const diff = (a, b) => { let n = 0; for (let k = 0; k < a.length; k++) if (a[k] !== b[k]) n++; return n; };
      const rest = grab(REST_POSE);
      const visible = rest.filter((v, k) => k % 4 === 3 && v > 200).length;
      actx.drawImage(canvas, (i % cols) * CELL, Math.floor(i / cols) * CELL);
      const blink = diff(rest, grab({ ...REST_POSE, blink: 1 }));
      const talk = diff(rest, grab({ ...REST_POSE, mouthOpen: 0.8 }));
      const turn = diff(rest, grab({ ...REST_POSE, headYaw: 0.3 }));
      const bad = grab({ ...REST_POSE, headYaw: NaN, mouthOpen: Infinity, blink: -Infinity });
      const badVisible = bad.filter((v, k) => k % 4 === 3 && v > 200).length;
      const back = diff(rest, grab(REST_POSE));
      if (i === 0) frameMs = r.measure(REST_POSE);
      if (preset.id === "malik" || preset.id === "nia") {
        const row = preset.id === "malik" ? 0 : 1;
        r.render(REST_POSE);
        sctx.drawImage(canvas, 0, row * CELL);
        acts.forEach((a, k) => {
          const pose = targetPose(a, 1.1, a === "spreekt" ? 0.55 : null, 0.4);
          r.render(a === "rust" ? { ...pose, blink: 1 } : pose);
          sctx.drawImage(canvas, (k + 1) * CELL, row * CELL);
        });
      }
      rows.push({ id: preset.id, visible, blink, talk, turn, badVisible, back });
      r.dispose();
      gl.getExtension("WEBGL_lose_context")?.loseContext();
    }
    return { device, frameMs, rows, atlas: atlas.toDataURL("image/png").split(",")[1], sheet: sheet.toDataURL("image/png").split(",")[1] };
  }, CELL);
  // Het echte React-onderdeel: welke weergave kiest deze computer na de snelheidsmeting?
  const mode = await page.evaluate(async () => (await import("/tests/avatar-harness.tsx")).componentMode("nia"));
  assert.ok(["levend", "eenvoudig", "plaatje"].includes(mode), "onderdeel toont niets: " + mode);
  console.log("Weergave gekozen door het onderdeel op deze computer:", mode);
  await writeFile(output + "/living-avatars.png", Buffer.from(result.atlas, "base64"));
  await writeFile(output + "/living-expressions.png", Buffer.from(result.sheet, "base64"));
  await writeFile(output + "/living-results.json", JSON.stringify({ device: result.device, frameMs: result.frameMs, cell: CELL, componentMode: mode, presets: result.rows }, null, 2));
  assert.equal(new Set(result.rows.map((r) => r.id)).size, 26);
  for (const r of result.rows) {
    assert.ok(r.visible > CELL * CELL * 0.15, "te weinig zichtbaar: " + r.id);
    assert.ok(r.blink > 0 && r.talk > 0 && r.turn > 0, "beweegt niet: " + JSON.stringify(r));
    assert.ok(r.badVisible > CELL * CELL * 0.15, "ongeldige pose maakt het beeld leeg: " + r.id);
    assert.equal(r.back, 0, "rustpose niet exact hersteld: " + r.id);
  }
  console.log(result.device, "| 26 levende avatars OK |", result.frameMs.toFixed(1), "ms per beeld bij", CELL, "px");
} finally {
  await browser?.close();
  server.kill();
}
