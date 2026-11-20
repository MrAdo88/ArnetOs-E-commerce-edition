// ARNET Visual Engine 3D (B229) — wat kan de grafische kaart van deze computer?
// Three.js vraagt WebGL2. Zonder WebGL2 valt alles terug op de bestaande 2D- en 2.5D-weergave.
// De controle gebeurt één keer per app-start, op een los proefdoek dat daarna meteen wordt vrijgegeven.

export interface GpuCapability {
  /** Kan de engine hier draaien? */
  webgl2: boolean;
  /** Waarom niet (in gewone taal), of null. */
  reason: string | null;
  /** Naam van de grafische kaart zoals de browser die doorgeeft (kan ontbreken). */
  renderer: string | null;
  /** Tekent de processor in plaats van een grafische kaart (bijv. SwiftShader, llvmpipe)? */
  software: boolean;
  maxTextureSize: number;
}

const SOFTWARE = /swiftshader|llvmpipe|softpipe|software|basic render|microsoft basic/i;

let cached: GpuCapability | null = null;

/** Alleen voor tests: vergeet de eerdere meting. */
export function resetGpuCapability() {
  cached = null;
}

export function detectGpu(make: () => HTMLCanvasElement = () => document.createElement("canvas")): GpuCapability {
  if (cached) return cached;
  let gl: WebGL2RenderingContext | null = null;
  try {
    gl = make().getContext("webgl2", { failIfMajorPerformanceCaveat: false }) as WebGL2RenderingContext | null;
  } catch {
    gl = null;
  }
  if (!gl) {
    cached = { webgl2: false, reason: "Deze computer of dit venster ondersteunt geen WebGL2; 3D is hier niet beschikbaar.", renderer: null, software: false, maxTextureSize: 0 };
    return cached;
  }
  let renderer: string | null = null;
  try {
    const info = gl.getExtension("WEBGL_debug_renderer_info");
    const value = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
    renderer = typeof value === "string" && value.trim() ? value.trim() : null;
  } catch {
    renderer = null;
  }
  const maxTextureSize = Number(gl.getParameter(gl.MAX_TEXTURE_SIZE)) || 0;
  gl.getExtension("WEBGL_lose_context")?.loseContext();
  cached = { webgl2: true, reason: null, renderer, software: renderer !== null && SOFTWARE.test(renderer), maxTextureSize };
  return cached;
}
