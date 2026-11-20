// ARIA 2.5D — tekent de rig met de grafische kaart (WebGL). De afbeelding van ARIA ligt als een net
// van driehoeken op het scherm; per beeld krijgen alleen de hoekpunten een nieuwe plek (deform.ts).
// De afbeeldingen zelf worden één keer naar de grafische kaart gestuurd en daarna hergebruikt.
//
// Volgorde per beeld: oogwit → iris → glans → binnenkant van de mond → ARIA zelf. De oogbollen en de
// mond liggen dus onder het gezicht en zijn alleen zichtbaar door de oogopening en tussen de lippen.

import type { AriaImages } from "./assetLoader";
import { buildGrid, deformGrid, headPoint, irisCenter, type Grid, type RigInput } from "./deform";
import { EYES, MOUTH, RIG_H, RIG_W, type EyeRig } from "./rigData";

const VERTEX = `
attribute vec2 a_pos; attribute vec2 a_uv; varying vec2 v_uv;
void main() { v_uv = a_uv; gl_Position = vec4(a_pos.x / ${RIG_W}.0 * 2.0 - 1.0, 1.0 - a_pos.y / ${RIG_H}.0 * 2.0, 0.0, 1.0); }`;
const FRAGMENT = `
precision mediump float;
uniform sampler2D u_tex; uniform sampler2D u_mask; uniform vec4 u_rect; uniform float u_mode; varying vec2 v_uv;
void main() {
  vec4 c = texture2D(u_tex, v_uv);
  if (u_mode > 0.5) {
    vec2 m = (v_uv - u_rect.xy) / u_rect.zw;
    vec4 k = (m.x > 0.0 && m.x < 1.0 && m.y > 0.0 && m.y < 1.0) ? texture2D(u_mask, m) : vec4(0.0);
    // rood = het deel dat zakt; groen = het (iets kleinere) stuk dat uit de bovenste beurt wegblijft
    c *= u_mode > 1.5 ? k.r : 1.0 - k.g;
  }
  gl_FragColor = c;
}`;

export interface AriaRenderer {
  /** Grootte van het doek in schermpunten; stuurt de afbeeldingen opnieuw als ze veel scherper of grover moeten. */
  resize: (width: number, height: number) => void;
  /** Fijnheid van het net (kolommen × rijen). */
  setGrid: (cols: number, rows: number) => void;
  draw: (input: RigInput) => void;
  /** Hoe vaak de afbeeldingen naar de grafische kaart zijn gestuurd (hoort niet per beeld te stijgen). */
  uploads: () => number;
  dispose: () => void;
}

type Tex = { texture: WebGLTexture; image: HTMLImageElement };

export function createRenderer(canvas: HTMLCanvasElement, images: AriaImages): AriaRenderer | null {
  let gl: WebGLRenderingContext | null = null;
  try {
    gl = canvas.getContext("webgl", { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: false });
  } catch {
    return null;
  }
  if (!gl) return null;
  const g = gl;

  const compile = (type: number, source: string) => {
    const shader = g.createShader(type);
    if (!shader) return null;
    g.shaderSource(shader, source);
    g.compileShader(shader);
    return g.getShaderParameter(shader, g.COMPILE_STATUS) ? shader : null;
  };
  const vs = compile(g.VERTEX_SHADER, VERTEX), fs = compile(g.FRAGMENT_SHADER, FRAGMENT);
  const program = g.createProgram();
  if (!vs || !fs || !program) return null;
  g.attachShader(program, vs);
  g.attachShader(program, fs);
  g.linkProgram(program);
  if (!g.getProgramParameter(program, g.LINK_STATUS)) return null;
  g.useProgram(program);
  const aPos = g.getAttribLocation(program, "a_pos"), aUv = g.getAttribLocation(program, "a_uv");
  const uMode = g.getUniformLocation(program, "u_mode"), uRect = g.getUniformLocation(program, "u_rect");
  g.uniform1i(g.getUniformLocation(program, "u_tex"), 0);
  g.uniform1i(g.getUniformLocation(program, "u_mask"), 1);
  g.uniform4f(uRect, MOUTH.vak[0] / RIG_W, MOUTH.vak[1] / RIG_H, (MOUTH.vak[2] - MOUTH.vak[0]) / RIG_W, (MOUTH.vak[3] - MOUTH.vak[1]) / RIG_H);
  g.enable(g.BLEND);
  g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA);
  g.clearColor(0, 0, 0, 0);
  g.enableVertexAttribArray(aPos);
  g.enableVertexAttribArray(aUv);

  // Afbeeldingen: verkleind tot wat het scherm nodig heeft (scherper heeft geen zin en kost geheugen).
  const names = ["personage", "oogwitLinks", "oogwitRechts", "iris", "glans", "mond", "kaakmasker"] as const;
  const textures = {} as Record<(typeof names)[number], Tex>;
  for (const n of names) {
    const texture = g.createTexture();
    if (!texture) return null;
    textures[n] = { texture, image: images[n] };
  }
  const scratch = document.createElement("canvas");
  let texScale = 0, uploadCount = 0;
  function upload(scale: number) {
    texScale = scale;
    uploadCount++;
    g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
    for (const n of names) {
      const { texture, image } = textures[n];
      const w = Math.max(4, Math.round(image.naturalWidth * scale)), h = Math.max(4, Math.round(image.naturalHeight * scale));
      scratch.width = w;
      scratch.height = h;
      const c = scratch.getContext("2d");
      if (!c) continue;
      c.imageSmoothingQuality = "high";
      c.clearRect(0, 0, w, h);
      c.drawImage(image, 0, 0, w, h);
      g.bindTexture(g.TEXTURE_2D, texture);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, scratch);
      g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR);
      g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAG_FILTER, g.LINEAR);
      g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE);
      g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE);
    }
    scratch.width = scratch.height = 1;
  }

  // Het net van ARIA
  let grid: Grid = buildGrid(2, 2), positions = new Float32Array(0);
  const gridPos = g.createBuffer(), gridUv = g.createBuffer(), gridIndex = g.createBuffer();
  function setGrid(cols: number, rows: number) {
    grid = buildGrid(cols, rows);
    positions = new Float32Array(grid.rest.length);
    const uv = new Float32Array(grid.rest.length);
    for (let i = 0; i < uv.length; i += 2) {
      uv[i] = grid.rest[i] / RIG_W;
      uv[i + 1] = grid.rest[i + 1] / RIG_H;
    }
    g.bindBuffer(g.ARRAY_BUFFER, gridUv);
    g.bufferData(g.ARRAY_BUFFER, uv, g.STATIC_DRAW);
    g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, gridIndex);
    g.bufferData(g.ELEMENT_ARRAY_BUFFER, grid.indices, g.STATIC_DRAW);
    g.bindBuffer(g.ARRAY_BUFFER, gridPos);
    g.bufferData(g.ARRAY_BUFFER, positions.byteLength, g.DYNAMIC_DRAW);
  }
  setGrid(66, 100);

  // Losse vlakjes (oogwit, iris, glans, mond): vier hoekpunten die met het hoofd meebewegen
  const quadPos = g.createBuffer(), quadUv = g.createBuffer();
  g.bindBuffer(g.ARRAY_BUFFER, quadUv);
  g.bufferData(g.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), g.STATIC_DRAW);
  const quad = new Float32Array(8), point: [number, number] = [0, 0];

  function drawQuad(tex: Tex, x0: number, y0: number, x1: number, y1: number, input: RigInput) {
    const corners = [x0, y0, x1, y0, x0, y1, x1, y1];
    for (let i = 0; i < 4; i++) {
      headPoint(corners[i * 2], corners[i * 2 + 1], input.face, point);
      quad[i * 2] = point[0];
      quad[i * 2 + 1] = point[1];
    }
    g.bindBuffer(g.ARRAY_BUFFER, quadPos);
    g.bufferData(g.ARRAY_BUFFER, quad, g.DYNAMIC_DRAW);
    g.vertexAttribPointer(aPos, 2, g.FLOAT, false, 0, 0);
    g.bindBuffer(g.ARRAY_BUFFER, quadUv);
    g.vertexAttribPointer(aUv, 2, g.FLOAT, false, 0, 0);
    g.activeTexture(g.TEXTURE0);
    g.bindTexture(g.TEXTURE_2D, tex.texture);
    g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
  }

  function drawEye(eye: EyeRig, white: Tex, input: RigInput) {
    drawQuad(white, eye.vak[0], eye.vak[1], eye.vak[2], eye.vak[3], input);
    const [ix, iy] = irisCenter(eye, input.face);
    const r = eye.straal + 4;
    drawQuad(textures.iris, ix - r, iy - r, ix + r, iy + r, input);
    const gx = ix + (eye.glans[0] - eye.iris[0]), gy = iy + (eye.glans[1] - eye.iris[1]);
    drawQuad(textures.glans, gx - r, gy - r, gx + r, gy + r, input);
  }

  function drawGrid(input: RigInput, mode: 0 | 1 | 2) {
    deformGrid(grid, input, mode === 2, positions);
    g.uniform1f(uMode, mode);
    g.bindBuffer(g.ARRAY_BUFFER, gridPos);
    g.bufferSubData(g.ARRAY_BUFFER, 0, positions);
    g.vertexAttribPointer(aPos, 2, g.FLOAT, false, 0, 0);
    g.bindBuffer(g.ARRAY_BUFFER, gridUv);
    g.vertexAttribPointer(aUv, 2, g.FLOAT, false, 0, 0);
    g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, gridIndex);
    g.activeTexture(g.TEXTURE1);
    g.bindTexture(g.TEXTURE_2D, textures.kaakmasker.texture);
    g.activeTexture(g.TEXTURE0);
    g.bindTexture(g.TEXTURE_2D, textures.personage.texture);
    g.drawElements(g.TRIANGLES, grid.indices.length, g.UNSIGNED_SHORT, 0);
    g.uniform1f(uMode, 0);
  }

  return {
    setGrid,
    uploads: () => uploadCount,
    resize(width, height) {
      g.viewport(0, 0, width, height);
      const wanted = Math.min(1, Math.max(0.15, (height * 1.25) / RIG_H));
      if (texScale === 0 || Math.abs(wanted - texScale) / texScale > 0.2) upload(wanted);
    },
    draw(input) {
      g.clear(g.COLOR_BUFFER_BIT);
      g.uniform1f(uMode, 0);
      drawEye(EYES.links, textures.oogwitLinks, input);
      drawEye(EYES.rechts, textures.oogwitRechts, input);
      const open = input.face.mouthOpen > 0.01;
      if (open) drawQuad(textures.mond, MOUTH.vak[0], MOUTH.vak[1], MOUTH.vak[2], MOUTH.vak[3], input);
      // Dichte mond: één keer tekenen. Open mond: eerst alles boven de liplijn, dan het deel eronder (dat zakt).
      if (!open) drawGrid(input, 0);
      else {
        drawGrid(input, 1);
        drawGrid(input, 2);
      }
    },
    dispose() {
      for (const n of names) g.deleteTexture(textures[n].texture);
      for (const b of [gridPos, gridUv, gridIndex, quadPos, quadUv]) g.deleteBuffer(b);
      g.deleteProgram(program);
      g.deleteShader(vs);
      g.deleteShader(fs);
    },
  };
}

