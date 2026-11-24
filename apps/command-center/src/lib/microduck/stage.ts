// Eén gedeeld WebGL2-podium voor alle MicroDuck-avatars. Browsers staan maar een handvol
// WebGL-contexten toe, en de app toont soms 13+ avatars tegelijk: daarom tekent één verborgen
// context elk personage om de beurt en kopieert het resultaat naar het eigen <canvas> van de avatar.
// Modellen worden één keer per agent geladen (na elkaar, om de app niet te laten haperen),
// daarna staan ze op de GPU en wordt de CPU-kopie van de geometrie vrijgegeven.
import { AnimationPlayer, parseGLB, type AvatarModel } from "./gltf.mjs";
import { herbouw, type DuckPakket } from "./pakket.mjs";
import { cameraMatrices, mul } from "./math.mjs";
import { DUCK_REST_CLIP, MICRODUCK_SHARED, MICRODUCK_TEXTURE, type DuckClipPlan } from "./microducks";

const VS = `#version 300 es
precision highp float;
layout(location=0) in vec3 a_position;layout(location=1) in vec3 a_normal;layout(location=2) in vec4 a_joints;layout(location=3) in vec4 a_weights;layout(location=4) in vec2 a_uv;
uniform mat4 u_vp;uniform sampler2D u_bones;uniform bool u_skin;
out vec3 v_normal,v_world;out vec2 v_uv;
mat4 joint(float j){int i=int(j+.5);return mat4(texelFetch(u_bones,ivec2(0,i),0),texelFetch(u_bones,ivec2(1,i),0),texelFetch(u_bones,ivec2(2,i),0),texelFetch(u_bones,ivec2(3,i),0));}
void main(){mat4 s=mat4(1.0);if(u_skin)s=joint(a_joints.x)*a_weights.x+joint(a_joints.y)*a_weights.y+joint(a_joints.z)*a_weights.z+joint(a_joints.w)*a_weights.w;vec4 p=s*vec4(a_position,1.0);v_world=p.xyz;v_normal=normalize(mat3(s)*a_normal);v_uv=a_uv;gl_Position=u_vp*p;}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_normal,v_world;in vec2 v_uv;
uniform vec4 u_color;uniform vec3 u_emission,u_camera;uniform float u_rough,u_metal;uniform bool u_textured;uniform sampler2D u_tex;
out vec4 color;
vec3 aces(vec3 x){return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.);}
void main(){vec3 n=normalize(v_normal);if(!gl_FrontFacing)n=-n;
vec3 base=u_color.rgb;if(u_textured)base*=texture(u_tex,v_uv).rgb;
vec3 l=normalize(vec3(.55,1.,1.1)),l2=normalize(vec3(-.9,.3,.5)),rim=normalize(vec3(0.,.4,-1.));vec3 v=normalize(u_camera-v_world);
float diffuse=max(dot(n,l),0.),fill=max(dot(n,l2),0.),back=pow(1.-max(dot(n,v),0.),3.)*max(dot(n,rim)+.6,0.);
vec3 ambient=base*(.3+.15*max(n.y,0.));vec3 h=normalize(l+v);float shine=mix(8.,90.,1.-u_rough);vec3 f0=mix(vec3(.04),base,u_metal);
vec3 spec=f0*pow(max(dot(n,h),0.),shine)*mix(.35,1.3,1.-u_rough);
vec3 c=ambient+base*(diffuse*.85+fill*.3)*(1.-u_metal*.4)+spec+vec3(.55,.7,.9)*back*.18+u_emission*.6;
color=vec4(pow(aces(c),vec3(1./2.2)),1.);}`;

const MAX_JOINTS = 64;
const MAX_PIXELS = 1024;

interface GpuPrimitive {
  vao: WebGLVertexArrayObject;
  buffers: WebGLBuffer[];
  count: number;
  skin: number | undefined;
  color: number[];
  emission: number[];
  rough: number;
  metal: number;
  textured: boolean;
}

interface DuckModel {
  model: AvatarModel;
  prims: GpuPrimitive[];
}

export interface DuckViewOptions {
  agentId: string;
  url: string;
  canvas: HTMLCanvasElement;
  size: number;
  plan: DuckClipPlan;
  moving: boolean;
  /** Vaste startverschuiving (s) zodat avatars niet synchroon bewegen. */
  phase: number;
  onReady: () => void;
  onError: (error: unknown) => void;
}

export interface DuckViewHandle {
  update(next: { size: number; plan: DuckClipPlan; moving: boolean }): void;
  setVisible(visible: boolean): void;
  dispose(): void;
}

interface View extends DuckViewOptions {
  ctx: CanvasRenderingContext2D;
  visible: boolean;
  player: AnimationPlayer | null;
  playing: string | null;
  last: number;
  pending: boolean;
  disposed: boolean;
}

function shader(gl: WebGL2RenderingContext, type: number, source: string) {
  const s = gl.createShader(type)!;
  gl.shaderSource(s, source);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
    const e = gl.getShaderInfoLog(s);
    gl.deleteShader(s);
    throw Error(e ?? "Shader kon niet worden gemaakt");
  }
  return s;
}

/** Is live 3D hier mogelijk? (Niet in tests/jsdom of oude WebViews.) */
export function microDuckSupported(): boolean {
  return typeof window !== "undefined" && typeof WebGL2RenderingContext !== "undefined" && typeof requestAnimationFrame === "function";
}

class DuckStage {
  readonly canvas = document.createElement("canvas");
  readonly gl: WebGL2RenderingContext;
  private program: WebGLProgram;
  private u: Record<string, WebGLUniformLocation | null>;
  private bones: WebGLTexture;
  private boneData = new Float32Array(16 * MAX_JOINTS);
  private texture: WebGLTexture;
  private models = new Map<string, Promise<DuckModel>>();
  private sharedData: Promise<ArrayBuffer> | null = null;
  private queue: Promise<unknown> = Promise.resolve();
  private views = new Set<View>();
  private raf = 0;
  private lost = false;

  constructor() {
    this.canvas.width = this.canvas.height = 256;
    const gl = this.canvas.getContext("webgl2", { alpha: true, antialias: true, premultipliedAlpha: false, preserveDrawingBuffer: true, powerPreference: "low-power" });
    if (!gl) throw Error("WebGL2 is niet beschikbaar");
    this.gl = gl;
    const v = shader(gl, gl.VERTEX_SHADER, VS),
      f = shader(gl, gl.FRAGMENT_SHADER, FS);
    this.program = gl.createProgram()!;
    gl.attachShader(this.program, v);
    gl.attachShader(this.program, f);
    gl.linkProgram(this.program);
    gl.deleteShader(v);
    gl.deleteShader(f);
    if (!gl.getProgramParameter(this.program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(this.program) ?? "Shaderprogramma ongeldig");
    this.u = Object.fromEntries(["vp", "bones", "skin", "color", "emission", "camera", "rough", "metal", "textured", "tex"].map((k) => [k, gl.getUniformLocation(this.program, "u_" + k)]));

    this.bones = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.bones);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 4, MAX_JOINTS, 0, gl.RGBA, gl.FLOAT, this.boneData);
    for (const [k, val] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, val);

    // Tot de gedeelde texture binnen is: wit (de tintkleur van het materiaal blijft zichtbaar).
    this.texture = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255, 255, 255, 255]));
    void this.loadTexture();

    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.CULL_FACE);
    this.canvas.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      this.lost = true;
      for (const view of this.views) view.onError(Error("3D-weergave onderbroken"));
    });
  }

  private async loadTexture() {
    try {
      const res = await fetch(`${import.meta.env.BASE_URL}agents/microduck/${MICRODUCK_TEXTURE}`, { credentials: "same-origin" });
      if (!res.ok) return;
      const bitmap = await createImageBitmap(await res.blob(), { colorSpaceConversion: "none" });
      const gl = this.gl;
      gl.bindTexture(gl.TEXTURE_2D, this.texture);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, bitmap);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      bitmap.close();
      for (const view of this.views) view.pending = true;
      this.kick();
    } catch {
      /* Zonder texture blijven de effen materiaalkleuren over. */
    }
  }

  /** Het gedeelde bestand met modelgegevens; mislukt het ophalen, dan probeert een volgende eend het opnieuw. */
  private shared(): Promise<ArrayBuffer> {
    if (!this.sharedData) {
      const p = (async () => {
        const res = await fetch(`${import.meta.env.BASE_URL}agents/microduck/${MICRODUCK_SHARED}`, { credentials: "same-origin" });
        if (!res.ok) throw Error(`MicroDuck-gegevens niet gevonden: ${res.status}`);
        return res.arrayBuffer();
      })();
      p.catch(() => {
        if (this.sharedData === p) this.sharedData = null;
      });
      this.sharedData = p;
    }
    return this.sharedData;
  }

  private load(agentId: string, url: string): Promise<DuckModel> {
    let p = this.models.get(agentId);
    if (!p) {
      // Na elkaar laden: elk model kost ~0,25 s rekenwerk op de hoofdthread.
      p = this.queue.then(async () => {
        const res = await fetch(url, { credentials: "same-origin" });
        if (!res.ok) throw Error(`MicroDuck niet gevonden: ${res.status}`);
        // B286: het model is het kleine pakket van deze eend plus het gedeelde bestand (één keer opgehaald).
        const pakket = (await res.json()) as DuckPakket;
        const model = parseGLB(herbouw(await this.shared(), pakket));
        await new Promise((r) => setTimeout(r, 0));
        return this.upload(model);
      });
      this.queue = p.catch(() => undefined);
      p.catch(() => this.models.delete(agentId));
      this.models.set(agentId, p);
    }
    return p;
  }

  private upload(model: AvatarModel): DuckModel {
    const gl = this.gl;
    // TEXCOORD_0 in dezelfde volgorde als model.primitives (knopen → mesh-primitieven).
    const uvs: (Float32Array | null)[] = [];
    for (const n of model.nodes) {
      if (n.mesh === undefined) continue;
      for (const p of model.json.meshes[n.mesh].primitives) uvs.push(p.attributes.TEXCOORD_0 !== undefined ? model.accessor(p.attributes.TEXCOORD_0) : null);
    }
    const prims = model.primitives.map((p, i) => {
      const vao = gl.createVertexArray()!;
      gl.bindVertexArray(vao);
      const buffers: WebGLBuffer[] = [];
      const uv = uvs[i] ?? new Float32Array((p.positions.length / 3) * 2);
      for (const [loc, data, size] of [[0, p.positions, 3], [1, p.normals, 3], [2, p.joints, 4], [3, p.weights, 4], [4, uv, 2]] as const) {
        const b = gl.createBuffer()!;
        buffers.push(b);
        gl.bindBuffer(gl.ARRAY_BUFFER, b);
        gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        gl.enableVertexAttribArray(loc);
        gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0);
      }
      const index = gl.createBuffer()!;
      buffers.push(index);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, index);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, p.indices, gl.STATIC_DRAW);
      const mat = p.material,
        pbr = mat.pbrMetallicRoughness ?? {},
        strength = mat.extensions?.KHR_materials_emissive_strength?.emissiveStrength ?? 1;
      return {
        vao,
        buffers,
        count: p.indices.length,
        skin: model.nodes[p.node].skin,
        color: pbr.baseColorFactor ?? [0.8, 0.8, 0.8, 1],
        emission: (mat.emissiveFactor ?? [0, 0, 0]).map((c) => c * strength),
        rough: pbr.roughnessFactor ?? 0.5,
        metal: pbr.metallicFactor ?? 0,
        textured: typeof mat.extras?.arnet_basecolor === "string",
      };
    });
    gl.bindVertexArray(null);
    // Geometrie staat nu op de GPU: CPU-kopieën vrijgeven (animaties en skins blijven).
    const empty = new Float32Array(0);
    for (const p of model.primitives) {
      p.base = p.positions = p.normals = p.joints = p.weights = empty;
      p.indices = new Uint32Array(0);
      p.targets = [];
    }
    model.cache.clear();
    model.bin = null;
    return { model, prims };
  }

  add(view: View) {
    this.views.add(view);
    this.load(view.agentId, view.url).then(
      () => {
        if (view.disposed) return;
        view.pending = true;
        this.kick();
        view.onReady();
      },
      (e) => {
        if (!view.disposed) view.onError(e);
      },
    );
  }

  remove(view: View) {
    this.views.delete(view);
  }

  kick() {
    if (this.raf || this.lost) return;
    this.raf = requestAnimationFrame(this.tick);
  }

  private tick = (now: number) => {
    this.raf = 0;
    if (this.lost) return;
    let keepGoing = false;
    for (const view of this.views) {
      if (view.disposed) continue;
      const model = this.models.get(view.agentId);
      if (!model) continue;
      if (view.moving) keepGoing = true;
      if (!view.visible || document.hidden) continue;
      const fps = view.size < 100 ? 15 : 30;
      const due = view.pending || (view.moving && now - view.last >= 1000 / fps - 2);
      if (!due) continue;
      void model.then((m) => this.renderView(view, m, now)).catch((e) => view.onError(e));
    }
    if (keepGoing) this.kick();
  };

  private renderView(view: View, duck: DuckModel, now: number) {
    if (view.disposed || this.lost) return;
    const { model } = duck;
    const dt = view.last ? Math.min((now - view.last) / 1000, 0.1) : 0;
    view.last = now;
    view.pending = false;

    if (!view.player) view.player = new AnimationPlayer(model);
    const player = view.player;
    const wanted = view.moving ? view.plan.clip : DUCK_REST_CLIP;
    if (view.playing !== wanted) {
      const first = view.playing === null;
      player.update(0); // eigen pose terugzetten (het model wordt gedeeld) voor de overgang
      player.play(wanted, { loop: view.moving ? view.plan.loop : true, fade: first || !view.moving ? 0 : 0.3, restart: true });
      if (first && view.moving && view.plan.loop) player.time = view.phase;
      view.playing = wanted;
    }
    const ended = player.update(view.moving ? dt : 0);
    if (ended && view.moving && view.plan.then && view.playing === view.plan.clip) {
      player.play(view.plan.then, { loop: true, fade: 0.4 });
      view.playing = view.plan.then;
      player.update(0);
    }
    model.updateWorld();

    // Pixelmaat en (zo nodig) groter podium.
    const dpr = Math.min(globalThis.devicePixelRatio || 1, 2);
    const px = Math.max(16, Math.min(MAX_PIXELS, Math.round(view.size * dpr)));
    const gl = this.gl;
    if (this.canvas.width < px) {
      this.canvas.width = this.canvas.height = Math.min(MAX_PIXELS, Math.ceil(px / 128) * 128);
    }
    const H = this.canvas.height;

    // Kader: kleine avatars tonen kop en borst, grote het hele personage.
    const portrait = view.size < 120;
    const camera = portrait ? cameraMatrices(1, [0.55, 1.5, 2.25], [0, 1.4, 0]) : cameraMatrices(1, [0.8, 1.15, 3.85], [0, 1.0, 0]);

    gl.viewport(0, 0, px, px);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(0, 0, px, px);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.useProgram(this.program);
    gl.uniformMatrix4fv(this.u.vp, false, camera.vp);
    gl.uniform3fv(this.u.camera, camera.eye);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.bones);
    gl.uniform1i(this.u.bones, 0);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.uniform1i(this.u.tex, 1);

    let boundSkin: number | undefined = -1;
    for (const p of duck.prims) {
      if (p.skin !== boundSkin) {
        boundSkin = p.skin;
        if (p.skin !== undefined) {
          // glTF: bij een geskinde mesh telt alleen joint-wereld × inverse bind.
          const skin = model.skins[p.skin];
          const n = Math.min(skin.joints.length, MAX_JOINTS);
          for (let j = 0; j < n; j++) this.boneData.set(mul(model.nodes[skin.joints[j]].world, skin.inverses.subarray(j * 16, j * 16 + 16)), j * 16);
          gl.activeTexture(gl.TEXTURE0);
          gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 4, MAX_JOINTS, gl.RGBA, gl.FLOAT, this.boneData);
        }
      }
      gl.uniform1i(this.u.skin, p.skin !== undefined ? 1 : 0);
      gl.uniform4fv(this.u.color, p.color);
      gl.uniform3fv(this.u.emission, p.emission);
      gl.uniform1f(this.u.rough, p.rough);
      gl.uniform1f(this.u.metal, p.metal);
      gl.uniform1i(this.u.textured, p.textured ? 1 : 0);
      gl.bindVertexArray(p.vao);
      gl.drawElements(gl.TRIANGLES, p.count, gl.UNSIGNED_INT, 0);
    }
    gl.bindVertexArray(null);
    gl.disable(gl.SCISSOR_TEST);

    // WebGL tekent vanaf linksonder; in het beeld is dat de onderste px rijen.
    if (view.canvas.width !== px || view.canvas.height !== px) view.canvas.width = view.canvas.height = px;
    view.ctx.clearRect(0, 0, px, px);
    view.ctx.drawImage(this.canvas, 0, H - px, px, px, 0, 0, px, px);
  }
}

let stage: DuckStage | null = null;

/** Registreer een avatar-canvas bij het gedeelde podium. */
export function attachMicroDuck(options: DuckViewOptions): DuckViewHandle {
  const ctx = options.canvas.getContext("2d");
  if (!ctx) throw Error("Canvas niet beschikbaar");
  stage ??= new DuckStage();
  const s = stage;
  const view: View = { ...options, ctx, visible: true, player: null, playing: null, last: 0, pending: true, disposed: false };
  s.add(view);
  return {
    update(next) {
      const changed = next.size !== view.size || next.moving !== view.moving || next.plan.clip !== view.plan.clip;
      view.size = next.size;
      view.plan = next.plan;
      view.moving = next.moving;
      if (changed) {
        if (next.moving && next.plan.clip !== view.playing) view.playing = view.playing === null ? null : "";
        view.pending = true;
        s.kick();
      }
    },
    setVisible(visible) {
      if (visible === view.visible) return;
      view.visible = visible;
      if (visible) {
        view.pending = true;
        view.last = 0;
        s.kick();
      }
    },
    dispose() {
      view.disposed = true;
      s.remove(view);
    },
  };
}
