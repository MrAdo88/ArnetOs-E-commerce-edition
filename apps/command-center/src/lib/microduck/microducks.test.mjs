import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { parseGLB } from "./gltf.mjs";
import { DUCK_REST_CLIP, duckClipFor, duckMoves, MICRODUCKS } from "./microducks.ts";



describe("MicroDucks", () => {
  it("elk model is een geldige GLB met rig en alle clips die de toestanden gebruiken", () => {
    for (const id of Object.keys(MICRODUCKS)) {
      const file = join(process.cwd(), "public/agents/microduck", `${id}.glb`);
      const b = readFileSync(file);
      const model = parseGLB(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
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
