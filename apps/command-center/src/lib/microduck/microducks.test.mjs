import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { parseGLB } from "./gltf.mjs";
import { DUCK_REST_CLIP, duckClipFor, duckMoves, MICRODUCK_SHARED, MICRODUCKS } from "./microducks.ts";
import { herbouw, pak } from "./pakket.mjs";



const pub = join(process.cwd(), "public/agents/microduck");
const bron = join(process.cwd(), "modellen/microduck");
const buffer = (b) => b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength);
const gedeeld = () => buffer(readFileSync(join(pub, MICRODUCK_SHARED)));
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");

describe("MicroDucks ingepakt (B286)", () => {
  it("elk model wordt byte voor byte gelijk aan het bronmodel opgebouwd", () => {
    const deel = gedeeld();
    const ids = Object.keys(MICRODUCKS).sort();
    expect(readdirSync(bron).filter((f) => f.endsWith(".glb")).map((f) => f.replace(/\.glb$/, "")).sort()).toEqual(ids);
    for (const id of ids) {
      const origineel = readFileSync(join(bron, `${id}.glb`));
      const opgebouwd = Buffer.from(herbouw(deel, JSON.parse(readFileSync(join(pub, `${id}.duck.json`), "utf8"))));
      expect(opgebouwd.length, id).toBe(origineel.length);
      expect(sha(opgebouwd), id).toBe(sha(origineel));
    }
  }, 120_000);

  it("de ingepakte bestanden horen bij de bronmodellen, er wordt geen los model meegeleverd en het pakket is veel kleiner", () => {
    const bestanden = Object.keys(MICRODUCKS).sort().map((id) => [id, buffer(readFileSync(join(bron, `${id}.glb`)))]);
    const { gedeeld: nieuw, pakketten } = pak(bestanden, sha);
    expect(sha(nieuw)).toBe(sha(readFileSync(join(pub, MICRODUCK_SHARED))));
    for (const [id, pakket] of Object.entries(pakketten)) expect(JSON.parse(readFileSync(join(pub, `${id}.duck.json`), "utf8")), id).toEqual(pakket);
    expect(readdirSync(pub).filter((f) => f.endsWith(".glb"))).toEqual([]);
    const voor = bestanden.reduce((n, [, b]) => n + b.byteLength, 0);
    const na = readdirSync(pub).filter((f) => f !== "microduck-basecolor.jpg").reduce((n, f) => n + readFileSync(join(pub, f)).length, 0);
    expect(na).toBeLessThan(voor / 5);
  }, 120_000);

  it("een pakket dat buiten de gegevens wijst wordt geweigerd", () => {
    const deel = new ArrayBuffer(16);
    expect(() => herbouw(deel, { json: "{}  ", lengte: 8, delen: [[0, 12, 8]] })).toThrow(/buiten de gegevens/);
    expect(() => herbouw(deel, { json: "{}  ", lengte: 8, delen: [[4, 0, 8]] })).toThrow(/buiten de gegevens/);
    expect(() => herbouw(deel, { json: "{}", lengte: 8, delen: [] })).toThrow(/Ongeldig/);
    expect(new Uint8Array(herbouw(deel, { json: "{}  ", lengte: 8, delen: [[0, 8, 8]] })).length).toBe(28 + 4 + 8);
  });
});

describe("MicroDucks", () => {
  it("elk model is een geldige GLB met rig en alle clips die de toestanden gebruiken", () => {
    for (const id of Object.keys(MICRODUCKS)) {
      // B286: het model zoals de app het opbouwt, uit het pakket van de eend en het gedeelde bestand.
      const model = parseGLB(herbouw(gedeeld(), JSON.parse(readFileSync(join(pub, `${id}.duck.json`), "utf8"))));
      expect(model.skins[0].joints.length, id).toBe(30);
      expect(model.json.asset?.extras?.arnet_agent, id).toBe(id);
      const names = new Set(model.animations.map((a) => a.name));
      for (const m of ["rust", "bezig", "wacht", "fout", "voltooid", "gepauzeerd", "neutraal"]) {
        const plan = duckClipFor(m);
        expect(names.has(plan.clip), `${id}: ${plan.clip}`).toBe(true);
        if (plan.then) expect(names.has(plan.then), `${id}: ${plan.then}`).toBe(true);
      }
      expect(names.has(DUCK_REST_CLIP)).toBe(true);
    }
  }, 120_000);

  it("gepauzeerd en neutraal staan altijd stil; eenmalige gebaren keren terug naar rust", () => {
    expect(duckMoves("gepauzeerd", true)).toBe(false);
    expect(duckMoves("neutraal", true)).toBe(false);
    expect(duckMoves("bezig", false)).toBe(false);
    expect(duckMoves("bezig", true)).toBe(true);
    expect(duckClipFor("fout")).toEqual({ clip: "Agent_Warning", loop: false, then: "Idle_Breathing" });
    expect(duckClipFor("voltooid").then).toBe("Idle_Breathing");
  }, 120_000);
});
