// @vitest-environment node
// (Geen browseromgeving nodig: scheelt opstarttijd, zodat de rest van de tests niet trager wordt.)
import { describe, expect, it, vi } from "vitest";
import { REST_POSE } from "./avatarAnimator";
import { NO_CUSTOM } from "./avatarLooks";
import { createGlbAvatarRenderer, glbAvatarFile, jointMatrices, loadGlbModel, morphWeights, parseGlb } from "./avatarGlb";

// Node-modules zonder @types/node (dat zit niet in het project): via process.getBuiltinModule (Node ≥ 22).
const node = (globalThis as unknown as { process: { cwd(): string; getBuiltinModule(name: string): unknown } }).process;
const { readFileSync, statSync } = node.getBuiltinModule("node:fs") as {
  readFileSync(path: string): Uint8Array;
  statSync(path: string): { size: number };
};
const { resolve } = node.getBuiltinModule("node:path") as { resolve(...parts: string[]): string };
const FILE = resolve(node.cwd(), "public/avatars3d/malik.glb");
const bytes = () => { const b = readFileSync(FILE); return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer; };
let parsed: ReturnType<typeof parseGlb> | null = null;
const malik = () => (parsed ??= parseGlb(bytes()));
const SHAPE_KEYS = ["blink.L", "blink.R", "smile", "frown", "brows_up", "brows_down", "viseme_A", "viseme_E", "viseme_O", "viseme_U", "viseme_M"];

function apply(m: Float32Array, k: number, p: readonly number[]) {
  const o = k * 16;
  return [0, 1, 2].map((r) => m[o + r] * p[0] + m[o + 4 + r] * p[1] + m[o + 8 + r] * p[2] + m[o + 12 + r]);
}

describe("3D-avatar Malik (GLB)", () => {
  it("is een geldig, klein bestand met skelet en alle 11 shape keys", () => {
    expect(statSync(FILE).size).toBeLessThan(3 * 1024 * 1024);
    const model = malik();
    expect(model.joints.map((j) => j.name).sort()).toEqual(["eye.L", "eye.R", "head", "jaw", "neck", "root", "spine"].sort());
    const head = model.primitives.filter((p) => p.mesh === "Malik_Head");
    expect(head.length).toBeGreaterThan(0);
    for (const p of head) expect(p.targetNames).toEqual(SHAPE_KEYS);
    const triangles = model.primitives.reduce((n, p) => n + p.indices.length / 3, 0);
    expect(triangles).toBeGreaterThanOrEqual(8000);
    expect(triangles).toBeLessThanOrEqual(15000);
    // Geen textures in het bestand (alleen effen kleuren).
    expect(new TextDecoder().decode(new Uint8Array(bytes(), 0, 4000))).not.toContain("\"images\"");
  });

  it("weigert kapotte of vreemde bestanden", () => {
    expect(() => parseGlb(new ArrayBuffer(8))).toThrow();
    const wrong = bytes();
    new DataView(wrong).setUint32(0, 0x12345678, true);
    expect(() => parseGlb(wrong)).toThrow(/glTF 2.0/);
    const cut = bytes().slice(0, 4000);
    expect(() => parseGlb(cut)).toThrow();
  });

  it("staat in rust stil: elk bot laat het model op zijn plek", () => {
    const model = malik();
    const m = jointMatrices(model, REST_POSE);
    model.joints.forEach((_, k) => {
      const p = apply(m, k, [0.03, 0.4, 0.05]);
      expect(p[0]).toBeCloseTo(0.03, 4);
      expect(p[1]).toBeCloseTo(0.4, 4);
      expect(p[2]).toBeCloseTo(0.05, 4);
    });
  });

  it("draait hoofd en ogen om hun eigen draaipunt; romp blijft staan", () => {
    const model = malik();
    const m = jointMatrices(model, { ...REST_POSE, headYaw: 0.4, gazeX: 1 });
    const k = (name: string) => model.joints.findIndex((j) => j.name === name);
    const spine = apply(m, k("spine"), [0.1, 0.2, 0.05]);
    expect(spine[0]).toBeCloseTo(0.1, 5);
    const nose = apply(m, k("head"), [0, 0.42, 0.12]);
    expect(Math.abs(nose[0])).toBeGreaterThan(0.01);
    const eye = model.joints[k("eye.L")].pivot;
    const moved = apply(m, k("eye.L"), eye);
    const headOnly = apply(m, k("head"), eye);
    for (let i = 0; i < 3; i++) expect(moved[i]).toBeCloseTo(headOnly[i], 5);
  });

  it("vertaalt de pose eerlijk naar shape keys (mond alleen open als de animator dat zegt)", () => {
    const rest = morphWeights(REST_POSE);
    expect(Object.keys(rest).sort()).toEqual([...SHAPE_KEYS].sort());
    expect(rest["blink.L"]).toBe(0);
    expect(rest.viseme_A + rest.viseme_E + rest.viseme_O).toBe(0);
    expect(rest.smile).toBeCloseTo(0.3);
    const blink = morphWeights({ ...REST_POSE, blink: 1 });
    expect(blink["blink.L"]).toBe(1);
    expect(blink["blink.R"]).toBe(1);
    expect(morphWeights({ ...REST_POSE, smile: -1 }).frown).toBe(1);
    const round = morphWeights({ ...REST_POSE, mouthOpen: 1, mouthWide: 0.6 });
    expect(round.viseme_O).toBe(1);
    const broken = morphWeights({ ...REST_POSE, blink: NaN, mouthOpen: Infinity, smile: -Infinity });
    for (const v of Object.values(broken)) {
      expect(Number.isFinite(v)).toBe(true);
      expect(v).toBeGreaterThanOrEqual(0);
      expect(v).toBeLessThanOrEqual(1);
    }
  });

  it("gebruikt het 3D-model alleen voor bekende personages zonder eigen aanpassingen", () => {
    expect(glbAvatarFile("malik")).toBe("avatars3d/malik.glb");
    expect(glbAvatarFile("malik", { ...NO_CUSTOM })).toBe("avatars3d/malik.glb");
    expect(glbAvatarFile("malik", { ...NO_CUSTOM, skin: "#ffffff" })).toBeNull();
    expect(glbAvatarFile("nia")).toBeNull();
    expect(glbAvatarFile("__proto__")).toBeNull();
  });

  it("geeft een fout bij laden zonder bestand, en probeert het later opnieuw", async () => {
    const fetcher = vi.fn(async () => new Response(null, { status: 404 }));
    await expect(loadGlbModel("test/ontbreekt.glb", fetcher as unknown as typeof fetch)).rejects.toThrow(/404/);
    await expect(loadGlbModel("test/ontbreekt.glb", fetcher as unknown as typeof fetch)).rejects.toThrow();
    expect(fetcher).toHaveBeenCalledTimes(2);
  });

  it("valt terug als WebGL2 ontbreekt", () => {
    const canvas = { getContext: () => null } as unknown as HTMLCanvasElement;
    expect(createGlbAvatarRenderer(canvas, malik(), 128)).toBeNull();
  });
});
