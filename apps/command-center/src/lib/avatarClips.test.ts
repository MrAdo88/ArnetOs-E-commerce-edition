// @vitest-environment node
import { describe, expect, it } from "vitest";
import { REST_POSE } from "./avatarAnimator";
import { CLIP_FADE, POSE_STRIDE, clipForActivity, clipForGesture, createClipController, sampleClip, visemeTrack } from "./avatarClips";
import { MAX_JOINTS, jointMatrices, morphWeights, parseGlb, targetKey, viewProjection } from "./avatarGlb";

// ---------------------------------------------------------------- een klein proefmodel (GLB) in code
// Skelet: Armature (geen bot) → Hips → Spine → Head, plus 8 vingerbotten aan Spine (11 botten: meer
// dan de 8 van de eerste lezer). Eén driehoek met texture, drie clips.
const Q_Z90 = [0, 0, Math.SQRT1_2, Math.SQRT1_2];

function buildGlb(options: { requireDraco?: boolean; brokenClip?: boolean } = {}): ArrayBuffer {
  const chunks: Uint8Array[] = [];
  const bufferViews: { byteOffset: number; byteLength: number }[] = [];
  const accessors: { bufferView: number; componentType: number; count: number; type: string }[] = [];
  let length = 0;
  const view = (bytes: Uint8Array) => {
    const pad = (4 - (length % 4)) % 4;
    if (pad) { chunks.push(new Uint8Array(pad)); length += pad; }
    bufferViews.push({ byteOffset: length, byteLength: bytes.byteLength });
    chunks.push(bytes);
    length += bytes.byteLength;
    return bufferViews.length - 1;
  };
  const floats = (values: number[], type: string, width: number) => {
    accessors.push({ bufferView: view(new Uint8Array(new Float32Array(values).buffer)), componentType: 5126, count: values.length / width, type });
    return accessors.length - 1;
  };
  const bytes = (values: number[], type: string, width: number) => {
    accessors.push({ bufferView: view(new Uint8Array(values)), componentType: 5121, count: values.length / width, type });
    return accessors.length - 1;
  };

  const fingers = Array.from({ length: 8 }, (_, i) => ({ name: "Finger" + i, translation: [0.05 * (i - 4), 0.1, 0] }));
  const nodes = [
    { name: "Armature", translation: [0, 0.1, 0], children: [1] },
    { name: "Hips", translation: [0, 1, 0], children: [2] },
    { name: "Spine", translation: [0, 0.3, 0], children: [3, ...fingers.map((_, i) => 4 + i)] },
    { name: "Head", translation: [0, 0.3, 0] },
    ...fingers,
    { name: "Body", mesh: 0, skin: 0 },
  ];
  const joints = [1, 2, 3, ...fingers.map((_, i) => 4 + i)];
  // Wereldposities in rust (alleen verplaatsingen), voor de inverse bind-matrices.
  const world = [[0, 1.1, 0], [0, 1.4, 0], [0, 1.7, 0], ...fingers.map((f) => [f.translation[0], 1.5, 0])];
  const ibm = world.flatMap((p) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -p[0], -p[1], -p[2], 1]);

  const position = floats([-0.1, 1.7, 0, 0.1, 1.7, 0, 0, 1.9, 0], "VEC3", 3);
  const normal = floats([0, 0, 1, 0, 0, 1, 0, 0, 1], "VEC3", 3);
  const uv = floats([0, 1, 1, 1, 0.5, 0], "VEC2", 2);
  const joint = bytes([2, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0], "VEC4", 4);
  const weight = floats([1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0], "VEC4", 4);
  const index = bytes([0, 1, 2], "SCALAR", 1);
  const inverse = floats(ibm, "MAT4", 16);
  const image = view(new Uint8Array([0x89, 0x50, 0x4e, 0x47, 1, 2, 3, 4]));

  const idleTimes = floats([0, 1, 2], "SCALAR", 1);
  const idleValues = floats([0, 0, 0, 1, ...Q_Z90, 0, 0, 0, 1], "VEC4", 4);
  const pointTimes = floats([0, 0.5], "SCALAR", 1);
  const pointValues = floats(options.brokenClip ? [0, 1, 0] : [0, 1, 0, 0.2, 1, 0], "VEC3", 3);
  const thinkTimes = floats([0, 1], "SCALAR", 1);
  // CUBICSPLINE: per sleutel raaklijn-in, waarde, raaklijn-uit.
  const thinkValues = floats([9, 9, 9, 0, 1, 0, 9, 9, 9, 9, 9, 9, 0, 1.5, 0, 9, 9, 9], "VEC3", 3);

  const json = {
    asset: { version: "2.0" },
    extensionsRequired: options.requireDraco ? ["KHR_draco_mesh_compression"] : undefined,
    buffers: [{ byteLength: 0 }],
    bufferViews, accessors, nodes,
    skins: [{ joints, inverseBindMatrices: inverse }],
    meshes: [{ name: "Body", primitives: [{ attributes: { POSITION: position, NORMAL: normal, TEXCOORD_0: uv, JOINTS_0: joint, WEIGHTS_0: weight }, indices: index, material: 0 }] }],
    materials: [{ alphaMode: "MASK", pbrMetallicRoughness: { baseColorTexture: { index: 0 } } }],
    textures: [{ source: 0 }],
    images: [{ bufferView: image, mimeType: "image/png" }],
    animations: [
      { name: "Idle", channels: [{ sampler: 0, target: { node: 2, path: "rotation" } }], samplers: [{ input: idleTimes, output: idleValues }] },
      { name: "Point Left", channels: [{ sampler: 0, target: { node: 1, path: "translation" } }], samplers: [{ input: pointTimes, output: pointValues }] },
      { name: "thinking", channels: [{ sampler: 0, target: { node: 1, path: "translation" } }], samplers: [{ input: thinkTimes, output: thinkValues, interpolation: "CUBICSPLINE" }] },
    ],
  };
  let text = new TextEncoder().encode(JSON.stringify(json));
  const padded = new Uint8Array(Math.ceil(text.length / 4) * 4).fill(0x20);
  padded.set(text);
  text = padded;
  const binLength = Math.ceil(length / 4) * 4;
  const out = new Uint8Array(12 + 8 + text.length + 8 + binLength);
  const dv = new DataView(out.buffer);
  dv.setUint32(0, 0x46546c67, true); dv.setUint32(4, 2, true); dv.setUint32(8, out.length, true);
  dv.setUint32(12, text.length, true); dv.setUint32(16, 0x4e4f534a, true);
  out.set(text, 20);
  dv.setUint32(20 + text.length, binLength, true); dv.setUint32(24 + text.length, 0x004e4942, true);
  let at = 28 + text.length;
  for (const c of chunks) { out.set(c, at); at += c.length; }
  return out.buffer;
}

function apply(m: Float32Array, k: number, p: readonly number[]) {
  const o = k * 16;
  return [0, 1, 2].map((r) => m[o + r] * p[0] + m[o + 4 + r] * p[1] + m[o + 8 + r] * p[2] + m[o + 12 + r]);
}

const model = parseGlb(buildGlb());
const clip = (name: string) => model.clips.find((c) => c.name === name)!;

describe("3D-avatar: volledig skelet, textures en clips lezen", () => {
  it("leest meer dan 8 botten, de texture en de drie clips", () => {
    expect(model.joints.length).toBe(11);
    expect(model.joints.length).toBeLessThanOrEqual(MAX_JOINTS);
    expect(model.joints[0].base).not.toBeNull();
    expect(model.joints[1].base).toBeNull();
    expect(model.clips.map((c) => c.name)).toEqual(["Idle", "Point Left", "thinking"]);
    expect(clip("Idle").duration).toBe(2);
    expect(model.images).toHaveLength(1);
    expect(model.images[0].mime).toBe("image/png");
    expect(Array.from(model.images[0].bytes.slice(0, 4))).toEqual([0x89, 0x50, 0x4e, 0x47]);
    const prim = model.primitives[0];
    expect(prim.image).toBe(0);
    expect(prim.alphaCutoff).toBe(0.5);
    expect(Array.from(prim.uvs)).toEqual([0, 1, 1, 1, 0.5, 0]);
    expect(prim.color).toEqual([1, 1, 1, 1]);
  });

  it("weigert gecomprimeerde modellen en kapotte clips met een duidelijke melding", () => {
    expect(() => parseGlb(buildGlb({ requireDraco: true }))).toThrow(/compressie/);
    expect(() => parseGlb(buildGlb({ brokenClip: true }))).toThrow(/animatiespoor/);
  });

  it("de rusthouding als clip geeft hetzelfde als geen clip", () => {
    const a = jointMatrices(model, REST_POSE), b = jointMatrices(model, REST_POSE, model.rest);
    expect(a.length).toBe(11 * 16);
    for (let i = 0; i < a.length; i++) expect(b[i]).toBeCloseTo(a[i], 5);
    const p = apply(a, 2, [0.05, 1.8, 0.1]);
    expect(p[0]).toBeCloseTo(0.05, 5);
    expect(p[1]).toBeCloseTo(1.8, 5);
  });

  it("een clip beweegt de botten: de romp draait, het hoofd gaat mee", () => {
    const pose = new Float32Array(model.rest.length);
    sampleClip(model, clip("Idle"), 1, true, pose);
    expect(Array.from(pose.slice(POSE_STRIDE + 3, POSE_STRIDE + 7))).toEqual(Q_Z90.map((v) => Math.fround(v)));
    const m = jointMatrices(model, REST_POSE, pose);
    // Hoofd stond op (0, 1.7); een kwartslag om de romp (0, 1.4) brengt het naar (-0.3, 1.4).
    const head = apply(m, 2, [0, 1.7, 0]);
    expect(head[0]).toBeCloseTo(-0.3, 4);
    expect(head[1]).toBeCloseTo(1.4, 4);
    // Heupen blijven staan.
    expect(apply(m, 0, [0, 1.1, 0])[1]).toBeCloseTo(1.1, 5);
    // Halverwege: een achtste slag; aan het eind van de lus weer het begin.
    sampleClip(model, clip("Idle"), 0.5, true, pose);
    expect(pose[POSE_STRIDE + 5]).toBeCloseTo(Math.sin(Math.PI / 8), 2);
    sampleClip(model, clip("Idle"), 2, true, pose);
    expect(pose[POSE_STRIDE + 6]).toBeCloseTo(1, 5);
  });

  it("leest CUBICSPLINE-clips (alleen de waarden) en houdt een eenmalige clip aan het eind vast", () => {
    const pose = new Float32Array(model.rest.length);
    sampleClip(model, clip("thinking"), 0.5, true, pose);
    expect(pose[1]).toBeCloseTo(1.25, 5);
    sampleClip(model, clip("Point Left"), 99, false, pose);
    expect(pose[0]).toBeCloseTo(0.2, 5);
    sampleClip(model, clip("Point Left"), NaN, false, pose);
    expect(pose[0]).toBe(0);
  });

  it("buste van een heel lichaam toont hoofd tot middel; 'lichaam' toont alles", () => {
    const tall = { ...model, min: [-0.4, 0, -0.2] as [number, number, number], max: [0.4, 1.7, 0.2] as [number, number, number] };
    const bust = viewProjection(tall).eye, body = viewProjection(tall, "lichaam").eye;
    expect(bust[1]).toBeCloseTo(1.32, 2);
    expect(body[1]).toBeCloseTo(0.85, 2);
    expect(body[2]).toBeGreaterThan(bust[2]);
  });
});

describe("3D-avatar: de juiste clip bij de echte toestand", () => {
  it("kiest op naam, ongeacht hoofdletters en spaties, met Idle als vangnet", () => {
    expect(clipForActivity(model.clips, "rust")?.name).toBe("Idle");
    expect(clipForActivity(model.clips, "denkt")?.name).toBe("thinking");
    expect(clipForActivity(model.clips, "bezig")?.name).toBe("thinking");
    expect(clipForActivity(model.clips, "spreekt")?.name).toBe("Idle");
    expect(clipForActivity(model.clips, "voltooid")?.name).toBe("Idle");
    expect(clipForGesture(model.clips, "wijs_links")?.name).toBe("Point Left");
    expect(clipForGesture(model.clips, "groet")).toBeNull();
    expect(clipForActivity([], "rust")).toBeNull();
  });

  it("een model zonder clips krijgt geen houding (de rusthouding blijft)", () => {
    const none = createClipController({ rest: model.rest, clips: [] });
    expect(none.step("bezig", 1)).toBeNull();
    expect(none.current()).toBeNull();
  });

  it("gaat vloeiend over, ook bij heel snelle wissels (geen sprongen, geen wachtrij)", () => {
    const c = createClipController(model);
    const states = ["rust", "denkt", "fout", "bezig", "luistert", "spreekt", "voltooid"] as const;
    let previous = Float32Array.from(c.step("rust", 0)!);
    let worst = 0;
    for (let i = 1; i <= 600; i++) {
      // Elke 3 beelden een andere toestand, 60 beelden per seconde.
      const now = i / 60;
      const pose = c.step(states[Math.floor(i / 3) % states.length], now)!;
      for (let k = 0; k < pose.length; k++) {
        expect(Number.isFinite(pose[k])).toBe(true);
        worst = Math.max(worst, Math.abs(pose[k] - previous[k]));
      }
      previous = Float32Array.from(pose);
    }
    // Per beeld hoogstens een kleine stap (de clips zelf bewegen ±0,5 per seconde).
    expect(worst).toBeLessThan(0.08);
  });

  it("is na de overgangstijd precies de nieuwe clip", () => {
    const c = createClipController(model);
    c.step("rust", 0);
    c.step("denkt", 1);
    expect(c.current()).toBe("thinking");
    const pose = c.step("denkt", 1 + CLIP_FADE + 0.5)!;
    const expected = new Float32Array(model.rest.length);
    sampleClip(model, clip("thinking"), CLIP_FADE + 0.5, true, expected);
    for (let k = 0; k < pose.length; k++) expect(pose[k]).toBeCloseTo(expected[k], 5);
  });

  it("speelt een gebaar één keer en keert dan terug; een nieuw nummer speelt opnieuw", () => {
    const c = createClipController(model);
    c.step("rust", 0);
    c.step("rust", 1, { name: "wijs_links", id: 1 });
    expect(c.current()).toBe("Point Left");
    c.step("rust", 1.3, { name: "wijs_links", id: 1 });
    expect(c.current()).toBe("Point Left");
    c.step("rust", 1.6, { name: "wijs_links", id: 1 });
    expect(c.current()).toBe("Idle");
    c.step("rust", 5, { name: "wijs_links", id: 1 });
    expect(c.current()).toBe("Idle");
    c.step("rust", 6, { name: "wijs_links", id: 2 });
    expect(c.current()).toBe("Point Left");
    // Een gebaar dat het model niet heeft, verandert niets.
    c.step("rust", 9, { name: "groet", id: 3 });
    expect(c.current()).toBe("Idle");
  });

  it("minder beweging: stilstaand eerste beeld van de clip, zonder gebaar", () => {
    const c = createClipController(model);
    const pose = c.step("denkt", 7.3, { name: "wijs_links", id: 1 }, false)!;
    expect(c.current()).toBe("thinking");
    expect(pose[1]).toBeCloseTo(1, 5);
  });
});

describe("3D-avatar: lipsync op tijd en namen van shape keys", () => {
  it("geeft per tijdstip de mondvorm, met korte overgangen en een dichte mond ervoor en erna", () => {
    const at = visemeTrack([{ time: 0.2, viseme: "A" }, { time: 0.5, viseme: "O", weight: 0.8 }, { time: 0.8, viseme: "rust" }, { time: 1.0, viseme: "M" }]);
    expect(at(0)).toEqual({});
    expect(at(0.4)).toEqual({ viseme_A: 1 });
    const mix = at(0.535);
    expect(mix.viseme_A).toBeCloseTo(0.5, 5);
    expect(mix.viseme_O).toBeCloseTo(0.4, 5);
    expect(at(0.7)).toEqual({ viseme_O: 0.8 });
    expect(at(0.9)).toEqual({});
    expect(at(1.1)).toEqual({ viseme_M: 1 });
    expect(at(1.3)).toEqual({});
    expect(at(NaN)).toEqual({});
    expect(visemeTrack([])(0.5)).toEqual({});
    expect(visemeTrack([{ time: NaN, viseme: "A" }, { time: 0, viseme: "E", weight: 7 }])(0.2)).toEqual({ viseme_E: 1 });
  });

  it("getimede mondvormen gaan vóór de geluidssterkte; zonder blijft de mond het geluid volgen", () => {
    const loud = { ...REST_POSE, mouthOpen: 1, mouthWide: 1 };
    expect(morphWeights(loud).viseme_A).toBe(1);
    const timed = morphWeights(loud, { viseme_M: 1, viseme_U: NaN });
    expect(timed.viseme_A).toBe(0);
    expect(timed.viseme_M).toBe(1);
    expect(timed.viseme_U).toBe(0);
    expect(morphWeights(loud, null).viseme_A).toBe(1);
  });

  it("herkent gangbare namen van andere makers", () => {
    expect(targetKey("blink.L")).toBe("blink.L");
    expect(targetKey("eyeBlinkLeft")).toBe("blink.L");
    expect(targetKey("mouthSmileRight")).toBe("smile");
    expect(targetKey("viseme_aa")).toBe("viseme_A");
    expect(targetKey("viseme_PP")).toBe("viseme_M");
    expect(targetKey("Basis")).toBeNull();
    expect(targetKey("__proto__")).toBeNull();
  });
});
