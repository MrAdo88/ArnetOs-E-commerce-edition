/**
 * Echte 3D-avatars uit een GLB-bestand (glTF 2.0, gemaakt in Blender: tools/blender/).
 *
 * Eigen, kleine lezer en tekenroutine (WebGL2), zonder 3D-bibliotheek: alleen wat de avatars nodig
 * hebben (skelet met 8 botten max., shape keys, effen kleuren). Lukt iets niet, dan geeft alles
 * null/een fout terug en valt de weergave terug op de getekende avatar (avatarSdfRenderer).
 */
import { sanitizePose, type AvatarPose } from "./avatarAnimator";
import { isCustomized } from "./avatarLooks";
import type { AvatarCustom } from "./types";

/** Personages met een echt 3D-model (pad binnen public/). */
export const GLB_AVATARS: Readonly<Record<string, string>> = Object.freeze({ malik: "avatars3d/malik.glb" });

/** Bestand voor dit personage, of null. Eigen keuzes uit de studio gelden alleen voor de getekende avatar. */
export function glbAvatarFile(avatarId: string, custom?: AvatarCustom | null): string | null {
  if (isCustomized(custom)) return null;
  return Object.prototype.hasOwnProperty.call(GLB_AVATARS, avatarId) ? GLB_AVATARS[avatarId] : null;
}

export const MAX_JOINTS = 8;
const MAX_BYTES = 8 * 1024 * 1024;

export interface GlbPrimitive {
  mesh: string;
  positions: Float32Array;
  normals: Float32Array;
  joints: Float32Array;
  weights: Float32Array;
  indices: Uint32Array;
  color: [number, number, number];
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
}

export interface GlbModel {
  primitives: GlbPrimitive[];
  joints: GlbJoint[];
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
const aroundPivot = (r: M4, p: readonly number[]) => mul(translation(p[0], p[1], p[2]), mul(r, translation(-p[0], -p[1], -p[2])));

// ---------------------------------------------------------------- GLB lezen
const COMPONENTS: Record<string, number> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const BYTES: Record<number, number> = { 5120: 1, 5121: 1, 5122: 2, 5123: 2, 5125: 4, 5126: 4 };

interface Json {
  asset?: { version?: string };
  accessors?: { bufferView?: number; byteOffset?: number; componentType: number; count: number; type: string; normalized?: boolean }[];
  bufferViews?: { byteOffset?: number; byteLength: number; byteStride?: number }[];
  meshes?: { name?: string; extras?: { targetNames?: string[] }; primitives: { attributes: Record<string, number>; indices?: number; material?: number; targets?: Record<string, number>[] }[] }[];
  materials?: { pbrMetallicRoughness?: { baseColorFactor?: number[]; metallicFactor?: number; roughnessFactor?: number } }[];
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
    return { name: nodes[node].name ?? "bone" + k, parent: jp, pivot: [w[12], w[13], w[14]], bind: mul(w, inv) };
  });
  // Ouders altijd vóór kinderen, zodat de keten in één ronde klopt.
  joints.forEach((jt, k) => { if (jt.parent >= k) throw new Error("GLB: onverwachte botvolgorde"); });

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
      const pbr = prim.material !== undefined ? j.materials?.[prim.material]?.pbrMetallicRoughness : undefined;
      const bc = pbr?.baseColorFactor ?? [0.8, 0.8, 0.8, 1];
      primitives.push({
        mesh: mesh.name ?? "", positions: pos.values, normals: nor, joints: jnt, weights: wgt, indices: idx,
        color: [bc[0], bc[1], bc[2]], metallic: pbr?.metallicFactor ?? 1, roughness: pbr?.roughnessFactor ?? 1,
        targetNames: names.slice(0, targets.length), targets,
      });
    }
  }
  if (primitives.length === 0) throw new Error("GLB: geen meshes");
  return { primitives, joints, min, max };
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
 * zegt (dus alleen bij echt geluid); viseme_U en viseme_M zijn er voor echte lipsync later.
 */
export function morphWeights(raw: AvatarPose): Record<string, number> {
  const p = sanitizePose(raw);
  const brow = (p.browL + p.browR) / 2;
  const open = clamp01(p.mouthOpen);
  const round = clamp01((1 - p.mouthWide) / 0.4);
  const wide = clamp01((p.mouthWide - 1) / 0.4);
  return {
    "blink.L": clamp01(p.blink + p.squint * 0.3),
    "blink.R": clamp01(p.blink + p.squint * 0.3),
    smile: clamp01(p.smile),
    frown: clamp01(-p.smile),
    brows_up: clamp01(brow),
    brows_down: clamp01(-brow + Math.max(0, p.browTilt) * 0.5),
    viseme_A: open * (1 - round) * (1 - wide),
    viseme_E: open * wide,
    viseme_O: open * round,
    viseme_U: 0,
    viseme_M: 0,
  };
}

/** Skinmatrix per bot voor deze pose (kolom-voor-kolom, 16 getallen per bot). */
export function jointMatrices(model: GlbModel, raw: AvatarPose): Float32Array {
  const p = sanitizePose(raw);
  const local = (name: string): M4 => {
    switch (name) {
      case "neck": return rotationYXZ(p.headYaw * 0.35, -p.headPitch * 0.35, p.headRoll * 0.3);
      case "head": return rotationYXZ(p.headYaw * 0.65, -p.headPitch * 0.65, p.headRoll * 0.7);
      case "eye.L":
      case "eye.R": return rotationYXZ(p.gazeX * 0.35, -p.gazeY * 0.25, 0);
      case "root": return translation(0, p.bob * 0.5, 0);
      default: return identity();
    }
  };
  const chain: M4[] = [];
  const out = new Float32Array(MAX_JOINTS * 16);
  model.joints.forEach((jt, k) => {
    const d = aroundPivot(local(jt.name), jt.pivot);
    chain[k] = jt.parent >= 0 ? mul(chain[jt.parent], d) : d;
    out.set(mul(chain[k], jt.bind), k * 16);
  });
  for (let k = model.joints.length; k < MAX_JOINTS; k++) out.set(identity(), k * 16);
  return out;
}

// ---------------------------------------------------------------- tekenen (WebGL2)
const VERT = `#version 300 es
precision highp float;
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNor;
layout(location=2) in vec4 aJoint;
layout(location=3) in vec4 aWeight;
uniform mat4 uViewProj;
uniform mat4 uJoints[${MAX_JOINTS}];
out vec3 vNor;
out vec3 vPos;
void main(){
  float total = aWeight.x + aWeight.y + aWeight.z + aWeight.w;
  mat4 s = total < 0.001 ? mat4(1.0) :
    aWeight.x * uJoints[int(aJoint.x)] + aWeight.y * uJoints[int(aJoint.y)] +
    aWeight.z * uJoints[int(aJoint.z)] + aWeight.w * uJoints[int(aJoint.w)];
  vec4 p = s * vec4(aPos, 1.0);
  vPos = p.xyz;
  vNor = mat3(s) * aNor;
  gl_Position = uViewProj * p;
}`;

const FRAG = `#version 300 es
precision highp float;
in vec3 vNor;
in vec3 vPos;
uniform vec3 uColor;
uniform vec2 uMat;
uniform vec3 uEye;
out vec4 color;
void main(){
  vec3 n = normalize(vNor);
  vec3 v = normalize(uEye - vPos);
  if (dot(n, v) < 0.0) n = -n;
  vec3 keyL = normalize(vec3(-0.6, 0.9, 0.9)), fillL = normalize(vec3(0.8, 0.2, 0.7)), rimL = normalize(vec3(0.3, 0.7, -0.9));
  float metal = uMat.x, rough = max(uMat.y, 0.05);
  vec3 base = uColor * (1.0 - metal * 0.6);
  vec3 lit = base * (0.32 + 0.9 * max(dot(n, keyL), 0.0) + 0.35 * max(dot(n, fillL), 0.0));
  lit += vec3(0.55, 0.5, 0.75) * pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.6 * max(dot(n, rimL) + 0.4, 0.0);
  float shine = pow(max(dot(n, normalize(keyL + v)), 0.0), mix(80.0, 6.0, rough)) * (1.0 - rough) * 0.8;
  lit += mix(vec3(shine), uColor * shine * 2.0, metal);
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

function viewProjection(model: GlbModel): { m: M4; eye: [number, number, number] } {
  // Hoofd en schouders in beeld: bovenste ±80% van het model.
  const h = model.max[1] - model.min[1];
  const top = model.max[1] + 0.02, bottom = model.min[1] + 0.22 * h;
  const cy = (top + bottom) / 2, half = (top - bottom) / 2;
  const fov = (24 * Math.PI) / 180, near = 0.05, far = 10;
  const dist = half / Math.tan(fov / 2);
  const cz = (model.min[2] + model.max[2]) / 2;
  const eye: [number, number, number] = [0, cy, cz + dist];
  const f = 1 / Math.tan(fov / 2);
  const proj = new Float32Array([f, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0]);
  return { m: mul(proj, translation(-eye[0], -eye[1], -eye[2])), eye };
}

export interface GlbAvatarRenderer {
  render: (pose: AvatarPose) => void;
  dispose: () => void;
}

/** Tekenroutine voor een geladen model; null als WebGL2 ontbreekt of niet werkt op deze computer. */
export function createGlbAvatarRenderer(canvas: HTMLCanvasElement, model: GlbModel, size: number): GlbAvatarRenderer | null {
  let gl: WebGL2RenderingContext | null;
  try { gl = canvas.getContext("webgl2", { alpha: true, antialias: true, premultipliedAlpha: true, powerPreference: "low-power" }); }
  catch { return null; }
  if (!gl) return null;
  const gpu = gl;
  let vs: WebGLShader | undefined, fs: WebGLShader | undefined, prog: WebGLProgram | null = null;
  const made: { vao: WebGLVertexArrayObject | null; buffers: (WebGLBuffer | null)[] }[] = [];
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
    };
    const cam = viewProjection(model);
    gpu.uniformMatrix4fv(u.viewProj, false, cam.m);
    gpu.uniform3fv(u.eye, cam.eye);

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
      const morphing = prim.targets.length > 0;
      const pos = attr(0, prim.positions, 3, morphing);
      const bufs = [pos, attr(1, prim.normals, 3), attr(2, prim.joints, 4), attr(3, prim.weights, 4)];
      const idx = gpu.createBuffer();
      gpu.bindBuffer(gpu.ELEMENT_ARRAY_BUFFER, idx);
      gpu.bufferData(gpu.ELEMENT_ARRAY_BUFFER, prim.indices, gpu.STATIC_DRAW);
      bufs.push(idx);
      gpu.bindVertexArray(null);
      made.push({ vao, buffers: bufs });
      return { prim, vao, pos, count: prim.indices.length, morphed: new Float32Array(prim.positions), last: "" };
    });

    const ratio = Math.min(1.5, Math.max(1, typeof window === "undefined" ? 1 : window.devicePixelRatio || 1));
    const px = Math.max(1, Math.round(size * ratio));
    canvas.width = px;
    canvas.height = px;
    gpu.viewport(0, 0, px, px);

    return {
      render(pose) {
        if (gpu.isContextLost()) return;
        const weights = morphWeights(pose);
        gpu.uniformMatrix4fv(u.joints, false, jointMatrices(model, pose));
        gpu.clearColor(0, 0, 0, 0);
        gpu.clear(gpu.COLOR_BUFFER_BIT | gpu.DEPTH_BUFFER_BIT);
        for (const part of parts) {
          const { prim } = part;
          if (prim.targets.length) {
            const ws = prim.targetNames.map((n) => weights[n] ?? 0);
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
          gpu.uniform3fv(u.color, prim.color);
          gpu.uniform2f(u.mat, prim.metallic, prim.roughness);
          gpu.bindVertexArray(part.vao);
          gpu.drawElements(gpu.TRIANGLES, part.count, gpu.UNSIGNED_INT, 0);
        }
        gpu.bindVertexArray(null);
      },
      dispose() {
        for (const m of made) { m.buffers.forEach((b) => gpu.deleteBuffer(b)); gpu.deleteVertexArray(m.vao); }
        gpu.deleteProgram(prog);
        gpu.deleteShader(vs!);
        gpu.deleteShader(fs!);
      },
    };
  } catch (e) {
    if (typeof console !== "undefined") console.warn("ARNET-avatar: 3D-model niet beschikbaar", e);
    for (const m of made) { m.buffers.forEach((b) => gpu.deleteBuffer(b)); gpu.deleteVertexArray(m.vao); }
    if (prog) gpu.deleteProgram(prog);
    if (vs) gpu.deleteShader(vs);
    if (fs) gpu.deleteShader(fs);
    return null;
  }
}
