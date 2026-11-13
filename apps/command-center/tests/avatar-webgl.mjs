import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.ARNET_PLAYWRIGHT);
const output = process.env.ARNET_AVATAR_EVIDENCE;
await mkdir(output, { recursive: true });
const origin = "http://127.0.0.1:4173";
const server = spawn(process.execPath, ["node_modules/vite/bin/vite.js", "--host", "127.0.0.1", "--port", "4173", "--strictPort"], { stdio: "inherit" });
let browser;
try {
  for (let attempt = 0; attempt < 60; attempt++) {
    if (server.exitCode !== null) throw Error("Vite terminated");
    if (await fetch(origin).then(r => r.ok).catch(() => false)) break;
    await delay(500);
  }
  browser = await chromium.launch({ args: ["--enable-webgl"] });
  const page = await browser.newPage({ deviceScaleFactor: 1 });
  await page.goto(origin);
  const result = await page.evaluate(async () => {
    const { AVATAR_PRESETS } = await import("/src/lib/avatarCatalog.ts");
    const { buildAvatarMeshes } = await import("/src/lib/avatar3dScene.ts");
    const { createAvatarRenderer } = await import("/src/lib/avatar3dRenderer.ts");
    const canvas = document.createElement("canvas");
    const snapshots = [];
    const atlas = document.createElement("canvas");
    atlas.width = 6 * 128;
    atlas.height = Math.ceil(AVATAR_PRESETS.length / 6) * 128;
    const atlasContext = atlas.getContext("2d");
    let device;
    for (const [i, preset] of AVATAR_PRESETS.entries()) {
      const renderer = createAvatarRenderer(canvas, buildAvatarMeshes(preset), 128);
      if (!renderer) throw Error("WebGL2 initialization failed: " + preset.id);
      const gl = canvas.getContext("webgl2");
      try {
        if (!device) {
          const debug = gl.getExtension("WEBGL_debug_renderer_info");
          device = debug ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
        }
        function frame(time, moving) {
          renderer.render("bezig", time, moving);
          const rgba = new Uint8Array(canvas.width * canvas.height * 4);
          gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
          if (gl.getError() !== gl.NO_ERROR) throw Error("WebGL error: " + preset.id);
          return rgba;
        }
        const rest = frame(0, false), pose = frame(1, true);
        const visible = pose.filter((v, k) => k % 4 === 3 && v > 0).length;
        const changed = pose.filter((v, k) => v !== rest[k]).length;
        if (!visible || !changed) throw Error("Invisible or static preset: " + preset.id);
        atlasContext.drawImage(canvas, (i % 6) * 128, Math.floor(i / 6) * 128);
        if (frame(1, false).some((v, k) => v !== rest[k])) throw Error("Rest pose changed: " + preset.id);
        snapshots.push({ id: preset.id, visiblePixels: visible, changedChannels: changed });
      } finally { renderer.dispose(); }
    }
    return { device, snapshots, png: atlas.toDataURL("image/png").split(",")[1] };
  });
  assert.equal(new Set(result.snapshots.map(row => row.id)).size, 26);
  await writeFile(output + "/avatar-poses.png", Buffer.from(result.png, "base64"));
  await writeFile(output + "/results.json", JSON.stringify({ sha: process.env.GITHUB_SHA, device: result.device, presets: result.snapshots }, null, 2));
  console.log(result.device, result.snapshots.length, "presets passed");
} finally {
  await browser?.close();
  server.kill();
}
