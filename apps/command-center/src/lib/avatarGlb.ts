/**
 * Echte 3D-avatars uit een GLB-bestand (glTF 2.0, gemaakt in Blender: tools/blender/).
 *
 * Eigen, kleine lezer en tekenroutine (WebGL2), zonder 3D-bibliotheek: alleen wat de avatars nodig
 * hebben: skelet (ook een volledig lichaam), shape keys, effen kleuren of een kleurtexture en
 * animatieclips (avatarClips.ts). Lukt iets niet, dan geeft alles null/een fout terug en valt de
 * weergave terug op de getekende avatar (avatarSdfRenderer).
 *
 * Eisen aan een GLB (zie docs/AVATAR-3D.md): textures in het bestand zelf, geen Draco- of
 * meshopt-compressie, hoogstens 128 botten en 16 MB.
 */
import { sanitizePose, type AvatarPose } from "./avatarAnimator";
import { POSE_STRIDE, type ClipTrack, type GlbClip, type VisemeWeights } from "./avatarClips";
import { isCustomized } from "./avatarLooks";
import type { AvatarCustom } from "./types";

/** Personages met een echt 3D-model (pad binnen public/). */
export const GLB_AVATARS: Readonly<Record<string, string>> = Object.freeze({ malik: "avatars3d/malik.glb" });

/** Bestand voor dit personage, of null. Eigen keuzes uit de studio gelden alleen voor de getekende avatar. */
export function glbAvatarFile(avatarId: string, custom?: AvatarCustom | null): string | null {
  if (isCustomized(custom)) return null;
  return Object.prototype.hasOwnProperty.call(GLB_AVATARS, avatarId) ? GLB_AVATARS[avatarId] : null;
}

export const MAX_JOINTS = 128;
const MAX_BYTES = 16 * 1024 * 1024;
const MAX_CLIPS = 64;

export interface GlbPrimitive {
  mesh: string;
  positions: Float32Array;
  normals: Float32Array;
  joints: Float32Array;
  weights: Float32Array;
  indices: Uint32Array;
  /** Plek op de texture per hoekpunt (nullen als het model geen texture gebruikt). */
  uvs: Float32Array;
  /** Nummer in `GlbModel.images`, of -1 voor een effen kleur. */
  image: number;
  /** Onder deze dekking wordt een pixel niet getekend (0 = alles tekenen); voor haar en wimpers. */
  alphaCutoff: number;
  color: [number, number, number, number];
  metallic: number;
  roughness: number;
  targetNames: string[];
  targets: Float32Array[];
}

export interface GlbJoint {
  name: string;
  parent: number;
  /** Rustpositie in modelruimte (draaipunt). */
  pivot: [number, number, number];
  /** Rust-wereldmatrix × inverse bind-matrix (kolom-voor-kolom). */
  bind: Float32Array;
  /** Inverse bind-matrix (voor clips). */
  ibm: Float32Array;
  /** Rust-wereldmatrix van de ouder als die geen bot is (bijv. het Armature-object), anders null. */
  base: Float32Array | null;
}

export interface GlbImage {
  mime: string;
  bytes: Uint8Array;
}

export interface GlbModel {
  primitives: GlbPrimitive[];
  joints: GlbJoint[];
  /** Rusthouding per bot (t3, q4, s3), de basis voor clips. */
  rest: Float32Array;
  clips: GlbClip[];
  images: GlbImage[];
  min: [number, number, number];
  max: [number, number, number];
}

// ---------------------------------------------------------------- 4×4-matrices (kolom-voor-kolom)
type M4 = Float32Array;
const identity = (): M4 => { const m = new Float32Array(16); m[0] = m[5] = m[10] = m[15] = 1; return m; };
function mul(a: M4, b: M4): M4 {
  const o = new Float32Array(16);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) {
    let s = 0;
    for (let k = 0; k < 4; k++) s += a[k * 4 + r] * b[c * 4 + k];
    o[c * 4 + r] = s;
  }
  return o;
}
const translation = (x: number, y: number, z: number): M4 => { const m = identity(); m[12] = x; m[13] = y; m[14] = z; return m; };
function fromTRS(t: number[] = [0, 0, 0], q: number[] = [0, 0, 0, 1], s: number[] = [1, 1, 1]): M4 {
  const [x, y, z, w] = q;
  const m = new Float32Array([
    (1 - 2 * (y * y + z * z)) * s[0], 2 * (x * y + z * w) * s[0], 2 * (x * z - y * w) * s[0], 0,
    2 * (x * y - z * w) * s[1], (1 - 2 * (x * x + z * z)) * s[1], 2 * (y * z + x * w) * s[1], 0,
    2 * (x * z + y * w) * s[2], 2 * (y * z - x * w) * s[2], (1 - 2 * (x * x + y * y)) * s[2], 0,
    t[0], t[1], t[2], 1,
  ]);
  return m;
}
/** Draaiing in modelruimte: eerst kantelen (Z), dan knikken (X), dan draaien (Y). */
function rotationYXZ(yaw: number, pitch: number, roll: number): M4 {
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cx = Math.cos(pitch), sx = Math.sin(pitch), cz = Math.cos(roll), sz = Math.sin(roll);
  const ry = new Float32Array([cy, 0, -sy, 0, 0, 1, 0, 0, sy, 0, cy, 0, 0, 0, 0, 1]);
  const rx = new Float32Array([1, 0, 0, 0, 0, cx, sx, 0, 0, -sx, cx, 0, 0, 0, 0, 1]);
  const rz = new Float32Array([cz, sz, 0, 0, -sz, cz, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  return mul(ry, mul(rx, rz));
}
/** Haalt verplaatsing, draaiing en schaal uit een matrix (zonder scheeftrekking). */
function decompose(m: ArrayLike<number>): { t: number[]; q: number[]; s: number[] } {
  const s = [Math.hypot(m[0], m[1], m[2]) || 1, Math.hypot(m[4], m[5], m[6]) || 1, Math.hypot(m[8], m[9], m[10]) || 1];
  const r00 = m[0] / s[0], r10 = m[1] / s[0], r20 = m[2] / s[0], r01 = m[4] / s[1], r11 = m[5] / s[1], r21 = m[6] / s[1], r02 = m[8] / s[2], r12 = m[9] / s[2], r22 = m[10] / s[2];
  const trace = r00 + r11 + r22;
  let q: number[];
  if (trace > 0) { const k = Math.sqrt(trace + 1) * 2; q = [(r21 - r12) / k, (r02 - r20) / k, (r10 - r01) / k, k / 4]; }
  else if (r00 > r11 && r00 > r22) { const k = Math.sqrt(1 + r00 - r11 - r22) * 2; q = [k / 4, (r01 + r10) / k, (r02 + r20) / k, (r21 - r12) / k]; }
  else if (r11 > r22) { const k = Math.sqrt(1 + r11 - r00 - r22) * 2; q = [(r01 + r10) / k, k / 4, (r12 + r21) / k, (r02 - r20) / k]; }
  else { const k = Math.sqrt(1 + r22 - r00 - r11) * 2; q = [(r02 + r20) / k, (r12 + r21) / k, k / 4, (r10 - r01) / k]; }
  return { t: [m[12], m[13], m[14]], q, s };
}
const aroundPivot = (r: M4, p: readonly number[]) => mul(translation(p[0], p[1], p[2]), mul(r, translation(-p[0], -p[1], -p[2])));

// ---------------------------------------------------------------- GLB lezen
const COMPONENTS: Record<string, number> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const BYTES: Record<number, number> = { 5120: 1, 5121: 1, 5122: 2, 5123: 2, 5125: 4, 5126: 4 };

interface Json {
  asset?: { version?: string };
  accessors?: { bufferView?: number; byteOffset?: number; componentType: number; count: number; type: string; normalized?: boolean }[];
  bufferViews?: { byteOffset?: number; byteLength: number; byteStride?: number }[];
  meshes?: { name?: string; extras?: { targetNames?: string[] }; primitives: { attributes: Record<string, number>; indices?: number; material?: number; targets?: Record<string, number>[] }[] }[];
  materials?: { alphaMode?: string; alphaCutoff?: number; pbrMetallicRoughness?: { baseColorFactor?: number[]; metallicFactor?: number; roughnessFactor?: number; baseColorTexture?: { index: number } } }[];
  textures?: { source?: number; extensions?: { EXT_texture_webp?: { source?: number } } }[];
  images?: { bufferView?: number; mimeType?: string; uri?: string }[];
  animations?: {
    name?: string;
    channels: { sampler: number; target: { node?: number; path: string } }[];
    samplers: { input: number; output: number; interpolation?: string }[];
  }[];
  extensionsRequired?: string[];
  nodes?: { name?: string; children?: number[]; mesh?: number; skin?: number; translation?: number[]; rotation?: number[]; scale?: number[]; matrix?: number[] }[];
  skins?: { joints: number[]; inverseBindMatrices?: number }[];
}

/** Leest een GLB-bestand; gooit een fout als het geen geldig of bruikbaar avatarmodel is. */
export function parseGlb(buffer: ArrayBuffer): GlbModel {
  if (buffer.byteLength < 20 || buffer.byteLength > MAX_BYTES) throw new Error("GLB: onverwachte grootte");
  const view = new DataView(buffer);
  if (view.getUint32(0, true) !== 0x46546c67 || view.getUint32(4, true) !== 2) throw new Error("GLB: geen glTF 2.0-bestand");
  const total = Math.min(view.getUint32(8, true), buffer.byteLength);
  let offset = 12, json: Json | null = null, bin: DataView | null = null;
  while (offset + 8 <= total) {
    const len = view.getUint32(offset, true), type = view.getUint32(offset + 4, true);
    const start = offset + 8;
    if (start + len > total) throw new Error("GLB: afgebroken blok");
    if (type === 0x4e4f534a) json = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, start, len))) as Json;
    else if (type === 0x004e4942) bin = new DataView(buffer, start, len);
    offset = start + len + ((4 - (len % 4)) % 4);
  }
  if (!json || !bin) throw new Error("GLB: JSON- of datablok ontbreekt");
  const j = json, data = bin;
  for (const ext of j.extensionsRequired ?? []) {
    if (/draco|meshopt/i.test(ext)) throw new Error("GLB: gecomprimeerde meshes (" + ext + ") worden niet ondersteund; exporteer zonder compressie");
  }

  const read = (index: number | undefined): { values: Float32Array; size: number; count: number } => {
    const acc = index === undefined ? undefined : j.accessors?.[index];
    if (!acc) throw new Error("GLB: ontbrekende accessor");
    const size = COMPONENTS[acc.type], bytes = BYTES[acc.componentType];
    if (!size || !bytes) throw new Error("GLB: onbekend gegevenstype");
    const values = new Float32Array(acc.count * size);
    if (acc.bufferView === undefined) return { values, size, count: acc.count };
    const bv = j.bufferViews?.[acc.bufferView];
    if (!bv) throw new Error("GLB: ontbrekende bufferView");
    const stride = bv.byteStride || size * bytes;
    const base = (bv.byteOffset ?? 0) + (acc.byteOffset ?? 0);
    if (base + stride * (acc.count - 1) + size * bytes > data.byteLength) throw new Error("GLB: gegevens buiten het bestand");
    const max = acc.componentType === 5121 ? 255 : acc.componentType === 5123 ? 65535 : acc.componentType === 5120 ? 127 : 32767;
    for (let i = 0; i < acc.count; i++) for (let c = 0; c < size; c++) {
      const at = base + i * stride + c * bytes;
      let v: number;
      switch (acc.componentType) {
        case 5126: v = data.getFloat32(at, true); break;
        case 5125: v = data.getUint32(at, true); break;
        case 5123: v = data.getUint16(at, true); break;
        case 5122: v = data.getInt16(at, true); break;
        case 5121: v = data.getUint8(at); break;
        default: v = data.getInt8(at);
      }
      values[i * size + c] = acc.normalized ? Math.max(v / max, -1) : v;
    }
    return { values, size, count: acc.count };
  };

  // Wereldmatrices van alle knopen (in rust).
  const nodes = j.nodes ?? [];
  const parent = new Array<number>(nodes.length).fill(-1);
  nodes.forEach((n, i) => n.children?.forEach((c) => { if (c >= 0 && c < nodes.length) parent[c] = i; }));
  const world: (M4 | null)[] = new Array(nodes.length).fill(null);
  const worldOf = (i: number, depth = 0): M4 => {
    if (depth > 64) throw new Error("GLB: kringloop in de knopen");
    const cached = world[i];
    if (cached) return cached;
    const n = nodes[i];
    const local = n.matrix?.length === 16 ? new Float32Array(n.matrix) : fromTRS(n.translation, n.rotation, n.scale);
    const w = parent[i] >= 0 ? mul(worldOf(parent[i], depth + 1), local) : local;
    world[i] = w;
    return w;
  };

  const skin = j.skins?.[0];
  if (!skin || skin.joints.length === 0 || skin.joints.length > MAX_JOINTS) throw new Error("GLB: geen bruikbaar skelet");
  const ibm = skin.inverseBindMatrices !== undefined ? read(skin.inverseBindMatrices).values : null;
  const joints: GlbJoint[] = skin.joints.map((node, k) => {
    const w = worldOf(node);
    const inv = ibm ? ibm.slice(k * 16, k * 16 + 16) : identity();
    let p = parent[node], jp = -1;
    while (p >= 0 && jp < 0) { jp = skin.joints.indexOf(p); p = parent[p]; }
    const direct = parent[node];
    const base = direct >= 0 && skin.joints.indexOf(direct) < 0 ? worldOf(direct) : null;
    return { name: nodes[node].name ?? "bone" + k, parent: jp, pivot: [w[12], w[13], w[14]], bind: mul(w, inv), ibm: inv, base };
  });
  // Ouders altijd vóór kinderen, zodat de keten in één ronde klopt.
  joints.forEach((jt, k) => { if (jt.parent >= k) throw new Error("GLB: onverwachte botvolgorde"); });

  // Rusthouding per bot en de animatieclips (alleen sporen die een bot bewegen).
  const rest = new Float32Array(joints.length * POSE_STRIDE);
  skin.joints.forEach((node, k) => {
    const n = nodes[node];
    const trs = n.matrix?.length === 16 ? decompose(n.matrix) : { t: n.translation ?? [0, 0, 0], q: n.rotation ?? [0, 0, 0, 1], s: n.scale ?? [1, 1, 1] };
    rest.set(trs.t, k * POSE_STRIDE);
    rest.set(trs.q, k * POSE_STRIDE + 3);
    rest.set(trs.s, k * POSE_STRIDE + 7);
  });
  const PATHS: Record<string, ClipTrack["path"]> = { translation: "t", rotation: "r", scale: "s" };
  const clips: GlbClip[] = (j.animations ?? []).slice(0, MAX_CLIPS).map((anim, i) => {
    const tracks: ClipTrack[] = [];
    let duration = 0;
    for (const ch of anim.channels ?? []) {
      const path = PATHS[ch.target?.path];
      const joint = ch.target?.node === undefined ? -1 : skin.joints.indexOf(ch.target.node);
      const sampler = anim.samplers?.[ch.sampler];
      if (!path || joint < 0 || !sampler) continue;
      const times = read(sampler.input).values;
      const raw = read(sampler.output).values;
      const width = path === "r" ? 4 : 3;
      let values = raw;
      if (sampler.interpolation === "CUBICSPLINE") {
        // Per sleutel: raaklijn in, waarde, raaklijn uit. Alleen de waarde gebruiken.
        values = new Float32Array(times.length * width);
        for (let n = 0; n < times.length; n++) for (let c = 0; c < width; c++) values[n * width + c] = raw[(n * 3 + 1) * width + c];
      }
      if (times.length === 0 || values.length !== times.length * width) throw new Error("GLB: animatiespoor past niet");
      for (let n = 0; n < values.length; n++) if (!Number.isFinite(values[n])) throw new Error("GLB: ongeldige animatiewaarde");
      const end = times[times.length - 1];
      if (!Number.isFinite(end) || end < 0) throw new Error("GLB: ongeldige animatietijd");
      duration = Math.max(duration, end);
      tracks.push({ joint, path, times, values, step: sampler.interpolation === "STEP" });
    }
    return { name: anim.name ?? "clip" + i, duration, tracks };
  }).filter((c) => c.tracks.length > 0);

  // Kleurtextures: alleen plaatjes die in het GLB zelf zitten.
  const images: GlbImage[] = [];
  const imageSlot = new Map<number, number>();
  const imageFor = (texture: number | undefined): number => {
    if (texture === undefined) return -1;
    const tex = j.textures?.[texture];
    const source = tex?.source ?? tex?.extensions?.EXT_texture_webp?.source;
    const img = source === undefined ? undefined : j.images?.[source];
    if (source === undefined || !img) throw new Error("GLB: ontbrekende texture");
    const known = imageSlot.get(source);
    if (known !== undefined) return known;
    const bv = img.bufferView === undefined ? undefined : j.bufferViews?.[img.bufferView];
    if (!bv) throw new Error("GLB: losse texturebestanden worden niet ondersteund; bewaar textures in het GLB zelf");
    const start = bv.byteOffset ?? 0;
    if (start + bv.byteLength > data.byteLength) throw new Error("GLB: texture buiten het bestand");
    images.push({ mime: img.mimeType ?? "image/png", bytes: new Uint8Array(data.buffer, data.byteOffset + start, bv.byteLength) });
    imageSlot.set(source, images.length - 1);
    return images.length - 1;
  };

  const primitives: GlbPrimitive[] = [];
  const min: [number, number, number] = [Infinity, Infinity, Infinity], max: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const mesh of j.meshes ?? []) {
    const names = mesh.extras?.targetNames ?? [];
    for (const prim of mesh.primitives) {
      const pos = read(prim.attributes.POSITION);
      const nor = prim.attributes.NORMAL !== undefined ? read(prim.attributes.NORMAL).values : new Float32Array(pos.values.length);
      const jnt = prim.attributes.JOINTS_0 !== undefined ? read(prim.attributes.JOINTS_0).values : new Float32Array(pos.count * 4);
      const wgt = prim.attributes.WEIGHTS_0 !== undefined ? read(prim.attributes.WEIGHTS_0).values : new Float32Array(pos.count * 4);
      for (let i = 0; i < jnt.length; i++) if (jnt[i] >= joints.length) throw new Error("GLB: verwijzing naar onbekend bot");
      const idx = prim.indices !== undefined ? Uint32Array.from(read(prim.indices).values) : Uint32Array.from({ length: pos.count }, (_, i) => i);
      for (let i = 0; i < idx.length; i++) if (idx[i] >= pos.count) throw new Error("GLB: driehoek buiten de mesh");
      const targets = (prim.targets ?? []).map((t) => {
        const d = read(t.POSITION).values;
        if (d.length !== pos.values.length) throw new Error("GLB: shape key past niet");
        return d;
      });
      for (let i = 0; i < pos.values.length; i++) {
        const c = i % 3;
        min[c] = Math.min(min[c], pos.values[i]);
        max[c] = Math.max(max[c], pos.values[i]);
      }
      const material = prim.material !== undefined ? j.materials?.[prim.material] : undefined;
      const pbr = material?.pbrMetallicRoughness;
      const image = imageFor(pbr?.baseColorTexture?.index);
      const bc = pbr?.baseColorFactor ?? (image >= 0 ? [1, 1, 1, 1] : [0.8, 0.8, 0.8, 1]);
      const uv = prim.attributes.TEXCOORD_0 !== undefined ? read(prim.attributes.TEXCOORD_0).values : new Float32Array(pos.count * 2);
      if (uv.length !== pos.count * 2) throw new Error("GLB: textureplekken passen niet");
      const mode = material?.alphaMode ?? "OPAQUE";
      primitives.push({
        mesh: mesh.name ?? "", positions: pos.values, normals: nor, joints: jnt, weights: wgt, indices: idx,
        uvs: uv, image, alphaCutoff: mode === "OPAQUE" ? 0 : (material?.alphaCutoff ?? 0.5),
        color: [bc[0], bc[1], bc[2], bc[3] ?? 1], metallic: pbr?.metallicFactor ?? 1, roughness: pbr?.roughnessFactor ?? 1,
        targetNames: names.slice(0, targets.length), targets,
      });
    }
  }
  if (primitives.length === 0) throw new Error("GLB: geen meshes");
  return { primitives, joints, rest, clips, images, min, max };
}

const cache = new Map<string, Promise<GlbModel>>();

/** Laadt (één keer per bestand) en leest het model. */
export function loadGlbModel(url: string, fetcher: typeof fetch = fetch): Promise<GlbModel> {
  const known = cache.get(url);
  if (known) return known;
  const p = fetcher(url)
    .then((r) => { if (!r.ok) throw new Error("GLB: niet gevonden (" + r.status + ")"); return r.arrayBuffer(); })
    .then(parseGlb);
  p.catch(() => cache.delete(url));
  cache.set(url, p);
  return p;
}

// ---------------------------------------------------------------- pose → shape keys en botten
const clamp01 = (v: number) => Math.max(0, Math.min(1, v));

/**
 * Vertaalt de pose van de animator naar shape keys. De mond gaat alleen open als de animator dat
 * zegt (dus alleen bij echt geluid). Geeft de app getimede mondvormen mee (`visemes`, van een
 * spraakmotor), dan bepalen die de mond: dat is echte lipsync.
 */
export function morphWeights(raw: AvatarPose, visemes?: VisemeWeights | null): Record<string, number> {
  const p = sanitizePose(raw);
  const brow = (p.browL + p.browR) / 2;
  const open = clamp01(p.mouthOpen);
  const round = clamp01((1 - p.mouthWide) / 0.4);
  const wide = clamp01((p.mouthWide - 1) / 0.4);
  const timed = (v: number | undefined) => (typeof v === "number" && Number.isFinite(v) ? clamp01(v) : 0);
  return {
    "blink.L": clamp01(p.blink + p.squint * 0.3),
    "blink.R": clamp01(p.blink + p.squint * 0.3),
    smile: clamp01(p.smile),
    frown: clamp01(-p.smile),
    brows_up: clamp01(brow),
    brows_down: clamp01(-brow + Math.max(0, p.browTilt) * 0.5),
    viseme_A: visemes ? timed(visemes.viseme_A) : open * (1 - round) * (1 - wide),
    viseme_E: visemes ? timed(visemes.viseme_E) : open * wide,
    viseme_O: visemes ? timed(visemes.viseme_O) : open * round,
    viseme_U: visemes ? timed(visemes.viseme_U) : 0,
    viseme_M: visemes ? timed(visemes.viseme_M) : 0,
  };
}

const plain = (name: string) => name.toLowerCase().replace(/^mixamorig\d*[:_]?/, "").replace(/[^a-z0-9]/g, "");

/** Andere gangbare namen voor dezelfde shape keys (ARKit, Oculus-visemes), zodat elk model past. */
const TARGET_ALIASES: Record<string, string> = {
  blinkl: "blink.L", blinkleft: "blink.L", eyeblinkleft: "blink.L", eyeblinkl: "blink.L",
  blinkr: "blink.R", blinkright: "blink.R", eyeblinkright: "blink.R", eyeblinkr: "blink.R",
  smile: "smile", mouthsmile: "smile", mouthsmileleft: "smile", mouthsmileright: "smile",
  frown: "frown", mouthfrown: "frown", mouthfrownleft: "frown", mouthfrownright: "frown",
  browsup: "brows_up", browinnerup: "brows_up", browouterupleft: "brows_up", browouterupright: "brows_up",
  browsdown: "brows_down", browdownleft: "brows_down", browdownright: "brows_down",
  visemea: "viseme_A", visemeaa: "viseme_A", jawopen: "viseme_A",
  visemee: "viseme_E", visemei: "viseme_E",
  visemeo: "viseme_O", visemeoh: "viseme_O",
  visemeu: "viseme_U", visemeou: "viseme_U",
  visemem: "viseme_M", visemepp: "viseme_M",
};

/** De vaste naam van een shape key in het model, of null als ARNET hem niet aanstuurt. */
export function targetKey(name: string): string | null {
  return TARGET_ALIASES[plain(name)] ?? null;
}

type Role = "neck" | "head" | "eye" | "root" | null;
function roleOf(name: string): Role {
  const n = plain(name);
  if (n === "head") return "head";
  if (n === "neck") return "neck";
  if (n === "eyel" || n === "eyer" || n === "lefteye" || n === "righteye" || n === "eyeleft" || n === "eyeright") return "eye";
  if (n === "root") return "root";
  return null;
}

/**
 * Skinmatrix per bot voor deze pose (kolom-voor-kolom, 16 getallen per bot). `locals` is de houding
 * uit een animatieclip (avatarClips.ts); zonder clip geldt de rusthouding. Hoofd, nek en ogen
 * krijgen daar bovenop de levende beweging van de animator.
 */
export function jointMatrices(model: GlbModel, raw: AvatarPose, locals?: Float32Array | null): Float32Array {
  const p = sanitizePose(raw);
  const clip = locals && locals.length === model.joints.length * POSE_STRIDE ? locals : null;
  const extra = (role: Role): M4 | null => {
    switch (role) {
      case "neck": return rotationYXZ(p.headYaw * 0.35, -p.headPitch * 0.35, p.headRoll * 0.3);
      case "head": return rotationYXZ(p.headYaw * 0.65, -p.headPitch * 0.65, p.headRoll * 0.7);
      case "eye": return rotationYXZ(p.gazeX * 0.35, -p.gazeY * 0.25, 0);
      // Met een clip doet de clip het ademen en bewegen van het lichaam.
      case "root": return clip ? null : translation(0, p.bob * 0.5, 0);
      default: return null;
    }
  };
  const chain: (M4 | null)[] = [], world: M4[] = [];
  const out = new Float32Array(model.joints.length * 16);
  model.joints.forEach((jt, k) => {
    let pivot: readonly number[] = jt.pivot, skin = jt.bind;
    if (clip) {
      const o = k * POSE_STRIDE;
      const local = fromTRS([clip[o], clip[o + 1], clip[o + 2]], [clip[o + 3], clip[o + 4], clip[o + 5], clip[o + 6]], [clip[o + 7], clip[o + 8], clip[o + 9]]);
      const w = jt.base ? mul(jt.base, local) : jt.parent >= 0 ? mul(world[jt.parent], local) : local;
      world[k] = w;
      pivot = [w[12], w[13], w[14]];
      skin = mul(w, jt.ibm);
    }
    const above = jt.parent >= 0 ? chain[jt.parent] : null;
    const own = extra(roleOf(jt.name));
    const d = own ? aroundPivot(own, pivot) : null;
    chain[k] = above && d ? mul(above, d) : (above ?? d);
    const total = chain[k];
    out.set(total ? mul(total, skin) : skin, k * 16);
  });
  return out;
}

// ---------------------------------------------------------------- tekenen (WebGL2)
// De botmatrices staan in een texture (4 pixels per bot): zo past ook een volledig skelet, wat met
// losse uniforms niet op elke grafische kaart lukt.
const VERT = `#version 300 es
precision highp float;
precision highp sampler2D;
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNor;
layout(location=2) in vec4 aJoint;
layout(location=3) in vec4 aWeight;
layout(location=4) in vec2 aUv;
uniform mat4 uViewProj;
uniform sampler2D uJoints;
out vec3 vNor;
out vec3 vPos;
out vec2 vUv;
mat4 joint(float j){
  int i = int(j + 0.5);
  return mat4(texelFetch(uJoints, ivec2(0, i), 0), texelFetch(uJoints, ivec2(1, i), 0), texelFetch(uJoints, ivec2(2, i), 0), texelFetch(uJoints, ivec2(3, i), 0));
}
void main(){
  float total = aWeight.x + aWeight.y + aWeight.z + aWeight.w;
  mat4 s = total < 0.001 ? mat4(1.0) :
    (aWeight.x * joint(aJoint.x) + aWeight.y * joint(aJoint.y) + aWeight.z * joint(aJoint.z) + aWeight.w * joint(aJoint.w)) / total;
  vec4 p = s * vec4(aPos, 1.0);
  vPos = p.xyz;
  vNor = mat3(s) * aNor;
  vUv = aUv;
  gl_Position = uViewProj * p;
}`;

const FRAG = `#version 300 es
precision highp float;
in vec3 vNor;
in vec3 vPos;
in vec2 vUv;
uniform vec4 uColor;
uniform vec2 uMat;
uniform vec3 uEye;
uniform sampler2D uTex;
uniform float uCutoff;
out vec4 color;
void main(){
  vec4 tex = texture(uTex, vUv);
  if (uColor.a * tex.a < uCutoff) discard;
  vec3 albedo = uColor.rgb * tex.rgb;
  vec3 n = normalize(vNor);
  vec3 v = normalize(uEye - vPos);
  if (dot(n, v) < 0.0) n = -n;
  vec3 keyL = normalize(vec3(-0.6, 0.9, 0.9)), fillL = normalize(vec3(0.8, 0.2, 0.7)), rimL = normalize(vec3(0.3, 0.7, -0.9));
  float metal = uMat.x, rough = max(uMat.y, 0.05);
  vec3 base = albedo * (1.0 - metal * 0.6);
  vec3 lit = base * (0.32 + 0.9 * max(dot(n, keyL), 0.0) + 0.35 * max(dot(n, fillL), 0.0));
  lit += vec3(0.55, 0.5, 0.75) * pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.6 * max(dot(n, rimL) + 0.4, 0.0);
  float shine = pow(max(dot(n, normalize(keyL + v)), 0.0), mix(80.0, 6.0, rough)) * (1.0 - rough) * 0.8;
  lit += mix(vec3(shine), albedo * shine * 2.0, metal);
  color = vec4(pow(lit, vec3(1.0 / 2.2)), 1.0);
}`;

function compile(gl: WebGL2RenderingContext, type: number, src: string): WebGLShader {
  const sh = gl.createShader(type);
  if (!sh) throw new Error("WebGL-shader kon niet worden aangemaakt");
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    const log = gl.getShaderInfoLog(sh);
    gl.deleteShader(sh);
    throw new Error("WebGL-shaderfout: " + log);
  }
  return sh;
}

/** "buste" = hoofd en schouders (of bij een heel lichaam: hoofd tot middel); "lichaam" = alles. */
export type GlbFraming = "buste" | "lichaam";

/** Hoogte (meter) die een buste hoogstens laat zien van een model met een heel lichaam. */
const BUST_HEIGHT = 0.8;

export function viewProjection(model: GlbModel, framing: GlbFraming = "buste"): { m: M4; eye: [number, number, number] } {
  const h = model.max[1] - model.min[1];
  const top = model.max[1] + 0.02;
  // Buste: bovenste ±80% van een bustemodel, en nooit meer dan 0,8 m van een heel lichaam.
  const bottom = framing === "lichaam" ? model.min[1] - 0.02 : Math.max(model.min[1] + 0.22 * h, top - BUST_HEIGHT);
  const cy = (top + bottom) / 2, half = (top - bottom) / 2;
  const fov = (24 * Math.PI) / 180, near = 0.05, far = 20;
  const dist = half / Math.tan(fov / 2);
  const cz = (model.min[2] + model.max[2]) / 2;
  const eye: [number, number, number] = [0, cy, cz + dist];
  const f = 1 / Math.tan(fov / 2);
  const proj = new Float32Array([f, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0]);
  return { m: mul(proj, translation(-eye[0], -eye[1], -eye[2])), eye };
}

export interface GlbRenderInput {
  /** Houding uit een animatieclip (avatarClips.ts), of null voor de rusthouding. */
  locals?: Float32Array | null;
  /** Getimede mondvormen van een spraakmotor, of null om de mond het geluid te laten volgen. */
  visemes?: VisemeWeights | null;
}

export interface GlbAvatarRenderer {
  render: (pose: AvatarPose, input?: GlbRenderInput) => void;
  /** Klaar zodra de textures zijn ingelezen; mislukt dat, dan is het model niet bruikbaar. */
  ready: Promise<void>;
  dispose: () => void;
}

/** Tekenroutine voor een geladen model; null als WebGL2 ontbreekt of niet werkt op deze computer. */
export function createGlbAvatarRenderer(canvas: HTMLCanvasElement, model: GlbModel, size: number, framing: GlbFraming = "buste"): GlbAvatarRenderer | null {
  let gl: WebGL2RenderingContext | null;
  try { gl = canvas.getContext("webgl2", { alpha: true, antialias: true, premultipliedAlpha: true, powerPreference: "low-power" }); }
  catch { return null; }
  if (!gl) return null;
  const gpu = gl;
  let vs: WebGLShader | undefined, fs: WebGLShader | undefined, prog: WebGLProgram | null = null;
  const made: { vao: WebGLVertexArrayObject | null; buffers: (WebGLBuffer | null)[] }[] = [];
  const textures: (WebGLTexture | null)[] = [];
  let disposed = false;
  const release = () => {
    disposed = true;
    for (const m of made) { m.buffers.forEach((b) => gpu.deleteBuffer(b)); gpu.deleteVertexArray(m.vao); }
    textures.forEach((t) => gpu.deleteTexture(t));
    if (prog) gpu.deleteProgram(prog);
    if (vs) gpu.deleteShader(vs);
    if (fs) gpu.deleteShader(fs);
  };
  try {
    vs = compile(gpu, gpu.VERTEX_SHADER, VERT);
    fs = compile(gpu, gpu.FRAGMENT_SHADER, FRAG);
    prog = gpu.createProgram();
    if (!prog) throw new Error("Geen WebGL-programma");
    gpu.attachShader(prog, vs);
    gpu.attachShader(prog, fs);
    gpu.linkProgram(prog);
    if (!gpu.getProgramParameter(prog, gpu.LINK_STATUS)) throw new Error("WebGL linkfout: " + gpu.getProgramInfoLog(prog));
    gpu.useProgram(prog);
    gpu.enable(gpu.DEPTH_TEST);
    gpu.depthFunc(gpu.LEQUAL);
    gpu.disable(gpu.CULL_FACE);
    const u = {
      viewProj: gpu.getUniformLocation(prog, "uViewProj"), joints: gpu.getUniformLocation(prog, "uJoints"),
      color: gpu.getUniformLocation(prog, "uColor"), mat: gpu.getUniformLocation(prog, "uMat"), eye: gpu.getUniformLocation(prog, "uEye"),
      tex: gpu.getUniformLocation(prog, "uTex"), cutoff: gpu.getUniformLocation(prog, "uCutoff"),
    };
    const cam = viewProjection(model, framing);
    gpu.uniformMatrix4fv(u.viewProj, false, cam.m);
    gpu.uniform3fv(u.eye, cam.eye);
    gpu.uniform1i(u.joints, 0);
    gpu.uniform1i(u.tex, 1);

    // Botmatrices: één rij van 4 pixels per bot.
    const jointTex = gpu.createTexture();
    textures.push(jointTex);
    gpu.activeTexture(gpu.TEXTURE0);
    gpu.bindTexture(gpu.TEXTURE_2D, jointTex);
    gpu.texParameteri(gpu.TEXTURE_2D, gpu.TEXTURE_MIN_FILTER, gpu.NEAREST);
    gpu.texParameteri(gpu.TEXTURE_2D, gpu.TEXTURE_MAG_FILTER, gpu.NEAREST);
    gpu.texParameteri(gpu.TEXTURE_2D, gpu.TEXTURE_WRAP_S, gpu.CLAMP_TO_EDGE);
    gpu.texParameteri(gpu.TEXTURE_2D, gpu.TEXTURE_WRAP_T, gpu.CLAMP_TO_EDGE);
    gpu.texImage2D(gpu.TEXTURE_2D, 0, gpu.RGBA32F, 4, model.joints.length, 0, gpu.RGBA, gpu.FLOAT, jointMatrices(model, { ...sanitizePose({}) }));

    // Effen wit voor delen zonder texture; echte textures komen erbij zodra ze zijn ingelezen.
    const white = gpu.createTexture();
    textures.push(white);
    gpu.activeTexture(gpu.TEXTURE1);
    gpu.bindTexture(gpu.TEXTURE_2D, white);
    gpu.texImage2D(gpu.TEXTURE_2D, 0, gpu.RGBA8, 1, 1, 0, gpu.RGBA, gpu.UNSIGNED_BYTE, new Uint8Array([255, 255, 255, 255]));
    const colorTex: (WebGLTexture | null)[] = model.images.map(() => null);
    const decode = typeof createImageBitmap === "function" ? createImageBitmap : null;
    const ready: Promise<void> = model.images.length === 0 ? Promise.resolve() : !decode
      ? Promise.reject(new Error("GLB: textures inlezen kan hier niet"))
      : Promise.all(model.images.map(async (img, i) => {
        const bitmap = await decode(new Blob([img.bytes as BlobPart], { type: img.mime }), { premultiplyAlpha: "none", colorSpaceConversion: "none" });
        try {
          if (disposed || gpu.isContextLost()) return;
          const t = gpu.createTexture();
          textures.push(t);
          gpu.activeTexture(gpu.TEXTURE1);
          gpu.bindTexture(gpu.TEXTURE_2D, t);
          // sRGB-texture: de grafische kaart rekent zelf om naar lineair licht.
          gpu.texImage2D(gpu.TEXTURE_2D, 0, gpu.SRGB8_ALPHA8, gpu.RGBA, gpu.UNSIGNED_BYTE, bitmap);
          gpu.generateMipmap(gpu.TEXTURE_2D);
          gpu.texParameteri(gpu.TEXTURE_2D, gpu.TEXTURE_MIN_FILTER, gpu.LINEAR_MIPMAP_LINEAR);
          gpu.texParameteri(gpu.TEXTURE_2D, gpu.TEXTURE_MAG_FILTER, gpu.LINEAR);
          colorTex[i] = t;
        } finally { bitmap.close(); }
      })).then(() => undefined);
    // Niemand hoeft op `ready` te wachten: een mislukte texture mag geen losse foutmelding geven.
    ready.catch(() => undefined);

    const parts = model.primitives.map((prim) => {
      const vao = gpu.createVertexArray();
      gpu.bindVertexArray(vao);
      const attr = (loc: number, values: Float32Array, size: number, dynamic = false) => {
        const b = gpu.createBuffer();
        gpu.bindBuffer(gpu.ARRAY_BUFFER, b);
        gpu.bufferData(gpu.ARRAY_BUFFER, values, dynamic ? gpu.DYNAMIC_DRAW : gpu.STATIC_DRAW);
        gpu.enableVertexAttribArray(loc);
        gpu.vertexAttribPointer(loc, size, gpu.FLOAT, false, 0, 0);
        return b;
      };
      // Alleen shape keys die ARNET aanstuurt tellen mee; de rest blijft in rust.
      const keys = prim.targetNames.map(targetKey);
      const morphing = keys.some((k) => k !== null);
      const pos = attr(0, prim.positions, 3, morphing);
      const bufs = [pos, attr(1, prim.normals, 3), attr(2, prim.joints, 4), attr(3, prim.weights, 4), attr(4, prim.uvs, 2)];
      const idx = gpu.createBuffer();
      gpu.bindBuffer(gpu.ELEMENT_ARRAY_BUFFER, idx);
      gpu.bufferData(gpu.ELEMENT_ARRAY_BUFFER, prim.indices, gpu.STATIC_DRAW);
      bufs.push(idx);
      gpu.bindVertexArray(null);
      made.push({ vao, buffers: bufs });
      return { prim, vao, pos, keys, morphing, count: prim.indices.length, morphed: morphing ? new Float32Array(prim.positions) : null, last: "" };
    });

    const ratio = Math.min(1.5, Math.max(1, typeof window === "undefined" ? 1 : window.devicePixelRatio || 1));
    const px = Math.max(1, Math.round(size * ratio));
    canvas.width = px;
    canvas.height = px;
    gpu.viewport(0, 0, px, px);

    return {
      ready,
      render(pose, input) {
        if (disposed || gpu.isContextLost()) return;
        const weights = morphWeights(pose, input?.visemes);
        gpu.activeTexture(gpu.TEXTURE0);
        gpu.bindTexture(gpu.TEXTURE_2D, jointTex);
        gpu.texSubImage2D(gpu.TEXTURE_2D, 0, 0, 0, 4, model.joints.length, gpu.RGBA, gpu.FLOAT, jointMatrices(model, pose, input?.locals));
        gpu.activeTexture(gpu.TEXTURE1);
        gpu.clearColor(0, 0, 0, 0);
        gpu.clear(gpu.COLOR_BUFFER_BIT | gpu.DEPTH_BUFFER_BIT);
        for (const part of parts) {
          const { prim } = part;
          if (part.morphing && part.morphed) {
            const ws = part.keys.map((k) => (k ? weights[k] ?? 0 : 0));
            const key = ws.map((w) => w.toFixed(3)).join(",");
            if (key !== part.last) {
              const out = part.morphed;
              out.set(prim.positions);
              ws.forEach((w, t) => {
                if (w < 0.001) return;
                const d = prim.targets[t];
                for (let i = 0; i < out.length; i++) out[i] += d[i] * w;
              });
              gpu.bindBuffer(gpu.ARRAY_BUFFER, part.pos);
              gpu.bufferSubData(gpu.ARRAY_BUFFER, 0, out);
              part.last = key;
            }
          }
          gpu.bindTexture(gpu.TEXTURE_2D, (prim.image >= 0 ? colorTex[prim.image] : null) ?? white);
          gpu.uniform4fv(u.color, prim.color);
          gpu.uniform2f(u.mat, prim.metallic, prim.roughness);
          gpu.uniform1f(u.cutoff, prim.alphaCutoff);
          gpu.bindVertexArray(part.vao);
          gpu.drawElements(gpu.TRIANGLES, part.count, gpu.UNSIGNED_INT, 0);
        }
        gpu.bindVertexArray(null);
      },
      dispose: release,
    };
  } catch (e) {
    if (typeof console !== "undefined") console.warn("ARNET-avatar: 3D-model niet beschikbaar", e);
    release();
    return null;
  }
}
