// ARIA 2.5D — tekent de rig met PixiJS (B230). De afbeelding van ARIA ligt als een vervormbaar net
// (MeshSimple) op het scherm; per beeld krijgen alleen de hoekpunten een nieuwe plek uit deform.ts.
// De afbeeldingen gaan één keer naar de grafische kaart (opnieuw alleen bij een veel andere grootte).
//
// Volgorde per beeld: oogwit → iris → glans → binnenkant van de mond → ARIA (met gat bij de mond) →
// onderlip en kin. De oogbollen en de mond liggen dus onder het gezicht.
//
// PixiJS wordt pas geladen als iemand ARIA 2.5D ziet (de app start er niet trager door).
import "pixi.js/unsafe-eval"; // de app staat geen eval toe (CSP); dit laat PixiJS zonder eval werken
import { Application, Container, MeshSimple, Texture } from "pixi.js";
import type { AriaImages } from "./assetLoader";
import { buildGrid, deformGrid, headPoint, irisCenter, type Grid, type RigInput } from "./deform";
import { applyMouthMask } from "./mouthSplit";
import { EYES, MOUTH, RIG_H, RIG_W, type EyeRig } from "./rigData";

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

type Box = readonly [number, number, number, number];

/** Een plaatje (of een deel ervan) op de gevraagde schaal, als canvas. */
function scaled(image: CanvasImageSource & { naturalWidth: number; naturalHeight: number }, scale: number, box?: Box): HTMLCanvasElement {
  const [x0, y0, x1, y1] = box ?? [0, 0, image.naturalWidth, image.naturalHeight];
  const c = document.createElement("canvas");
  c.width = Math.max(4, Math.round((x1 - x0) * scale));
  c.height = Math.max(4, Math.round((y1 - y0) * scale));
  const g = c.getContext("2d");
  if (g) {
    g.imageSmoothingQuality = "high";
    g.drawImage(image, x0, y0, x1 - x0, y1 - y0, 0, 0, c.width, c.height);
  }
  return c;
}

/** Het mondvak van `target` (op schaal) bewerken met het kaakmasker. */
function maskMouth(target: HTMLCanvasElement, at: readonly [number, number], images: AriaImages, scale: number, keep: "boven" | "onder") {
  const g = target.getContext("2d", { willReadFrequently: true });
  if (!g) return;
  const [mx0, my0, mx1, my1] = MOUTH.vak;
  const w = Math.max(1, Math.round((mx1 - mx0) * scale)), h = Math.max(1, Math.round((my1 - my0) * scale));
  const x = Math.round(at[0] * scale), y = Math.round(at[1] * scale);
  const mask = document.createElement("canvas");
  mask.width = w;
  mask.height = h;
  const mg = mask.getContext("2d", { willReadFrequently: true });
  if (!mg) return;
  mg.drawImage(images.kaakmasker, 0, 0, w, h);
  const pixels = g.getImageData(x, y, w, h);
  applyMouthMask(pixels.data, mg.getImageData(0, 0, w, h).data, keep);
  g.putImageData(pixels, x, y);
}

function uvsFor(grid: Grid, box: Box): Float32Array {
  const [x0, y0, x1, y1] = box;
  const uv = new Float32Array(grid.rest.length);
  for (let i = 0; i < uv.length; i += 2) {
    uv[i] = (grid.rest[i] - x0) / (x1 - x0);
    uv[i + 1] = (grid.rest[i + 1] - y0) / (y1 - y0);
  }
  return uv;
}

/** Een vlakje met vier hoeken (oogwit, iris, glans, mond) dat met het hoofd meebeweegt. */
class Quad {
  readonly mesh: MeshSimple;
  private readonly corners = new Float32Array(8);
  private readonly point: [number, number] = [0, 0];
  constructor(texture: Texture) {
    this.mesh = new MeshSimple({ texture, vertices: new Float32Array(8), uvs: new Float32Array([0, 0, 1, 0, 1, 1, 0, 1]), indices: new Uint32Array([0, 1, 2, 0, 2, 3]) });
    this.mesh.autoUpdate = false;
  }
  place(x0: number, y0: number, x1: number, y1: number, input: RigInput) {
    const at = [x0, y0, x1, y0, x1, y1, x0, y1];
    for (let i = 0; i < 4; i++) {
      headPoint(at[i * 2], at[i * 2 + 1], input.face, this.point);
      this.corners[i * 2] = this.point[0];
      this.corners[i * 2 + 1] = this.point[1];
    }
    this.mesh.vertices = this.corners;
  }
}

/** Een net over (een deel van) de afbeelding, vervormd door de rig. */
class Sheet {
  mesh: MeshSimple | null = null;
  private grid: Grid;
  private target = new Float32Array(0);
  constructor(private readonly box: Box, private readonly lowerLip: boolean, private texture: Texture, private readonly parent: Container, private readonly index: number) {
    this.grid = buildGrid(2, 2, box);
  }
  setGrid(cols: number, rows: number) {
    this.grid = buildGrid(cols, rows, this.box);
    this.target = new Float32Array(this.grid.rest.length);
    const old = this.mesh;
    this.mesh = new MeshSimple({ texture: this.texture, vertices: this.grid.rest.slice(), uvs: uvsFor(this.grid, this.box), indices: Uint32Array.from(this.grid.indices) });
    this.mesh.autoUpdate = false;
    this.parent.addChildAt(this.mesh, Math.min(this.index, this.parent.children.length));
    if (old) {
      this.parent.removeChild(old);
      old.destroy();
    }
  }
  setTexture(texture: Texture) {
    this.texture = texture;
    if (this.mesh) this.mesh.texture = texture;
  }
  draw(input: RigInput) {
    if (!this.mesh) return;
    deformGrid(this.grid, input, this.lowerLip, this.target);
    this.mesh.vertices = this.target;
  }
}

/** Geeft null als PixiJS hier niet kan tekenen; de aanroeper toont dan het stilstaande beeld. */
export async function createRenderer(canvas: HTMLCanvasElement, images: AriaImages): Promise<AriaRenderer | null> {
  const app = new Application();
  try {
    await app.init({
      canvas,
      preference: "webgl",
      backgroundAlpha: 0,
      antialias: true,
      autoStart: false,
      autoDensity: false,
      resolution: 1,
      width: Math.max(1, canvas.width),
      height: Math.max(1, canvas.height),
      sharedTicker: false,
    });
  } catch {
    return null;
  }
  app.ticker?.stop();

  // Afbeeldingen (op schaal). Bij een nieuwe schaal worden ze één keer opnieuw gemaakt; de oude gaan weg.
  let scale = 0, uploadCount = 0;
  let textures: Record<"boven" | "onder" | "oogwitLinks" | "oogwitRechts" | "iris" | "glans" | "mond", Texture> | null = null;
  function bake(next: number): NonNullable<typeof textures> {
    const upper = scaled(images.personage, next);
    maskMouth(upper, [MOUTH.vak[0], MOUTH.vak[1]], images, next, "boven");
    const lower = scaled(images.personage, next, MOUTH.vak);
    maskMouth(lower, [0, 0], images, next, "onder");
    const make = (c: HTMLCanvasElement) => Texture.from(c);
    return {
      boven: make(upper),
      onder: make(lower),
      oogwitLinks: make(scaled(images.oogwitLinks, next)),
      oogwitRechts: make(scaled(images.oogwitRechts, next)),
      iris: make(scaled(images.iris, next)),
      glans: make(scaled(images.glans, next)),
      mond: make(scaled(images.mond, next)),
    };
  }
  textures = bake(0.25);

  const root = new Container();
  app.stage.addChild(root);
  const whiteL = new Quad(textures.oogwitLinks), whiteR = new Quad(textures.oogwitRechts);
  const irisL = new Quad(textures.iris), irisR = new Quad(textures.iris), glansL = new Quad(textures.glans), glansR = new Quad(textures.glans);
  const mouth = new Quad(textures.mond);
  root.addChild(whiteL.mesh, irisL.mesh, glansL.mesh, whiteR.mesh, irisR.mesh, glansR.mesh, mouth.mesh);
  const upper = new Sheet([0, 0, RIG_W, RIG_H], false, textures.boven, root, 7);
  const lower = new Sheet(MOUTH.vak, true, textures.onder, root, 8);
  upper.setGrid(66, 100);
  lower.setGrid(24, 14);

  function swap(next: number) {
    const old = textures;
    textures = bake(next);
    scale = next;
    uploadCount++;
    whiteL.mesh.texture = textures.oogwitLinks;
    whiteR.mesh.texture = textures.oogwitRechts;
    irisL.mesh.texture = irisR.mesh.texture = textures.iris;
    glansL.mesh.texture = glansR.mesh.texture = textures.glans;
    mouth.mesh.texture = textures.mond;
    upper.setTexture(textures.boven);
    lower.setTexture(textures.onder);
    if (old) for (const t of Object.values(old)) t.destroy(true);
  }

  function placeEye(eye: EyeRig, white: Quad, iris: Quad, glans: Quad, input: RigInput) {
    white.place(eye.vak[0], eye.vak[1], eye.vak[2], eye.vak[3], input);
    const [ix, iy] = irisCenter(eye, input.face);
    const r = eye.straal + 4;
    iris.place(ix - r, iy - r, ix + r, iy + r, input);
    const gx = ix + (eye.glans[0] - eye.iris[0]), gy = iy + (eye.glans[1] - eye.iris[1]);
    glans.place(gx - r, gy - r, gx + r, gy + r, input);
  }

  return {
    uploads: () => uploadCount,
    setGrid(cols, rows) {
      upper.setGrid(cols, rows);
      // De onderlip is klein: een vast, fijn net is genoeg.
    },
    resize(width, height) {
      app.renderer.resize(width, height);
      root.scale.set(width / RIG_W, height / RIG_H);
      const wanted = Math.min(1, Math.max(0.15, (height * 1.25) / RIG_H));
      if (scale === 0 || Math.abs(wanted - scale) / scale > 0.2) swap(wanted);
    },
    draw(input) {
      placeEye(EYES.links, whiteL, irisL, glansL, input);
      placeEye(EYES.rechts, whiteR, irisR, glansR, input);
      const open = input.face.mouthOpen > 0.01;
      mouth.mesh.visible = open;
      if (open) mouth.place(MOUTH.vak[0], MOUTH.vak[1], MOUTH.vak[2], MOUTH.vak[3], input);
      upper.draw(input);
      lower.draw(input);
      app.renderer.render(app.stage);
    },
    dispose() {
      const old = textures;
      textures = null;
      app.destroy({ removeView: false }, { children: true });
      if (old) for (const t of Object.values(old)) t.destroy(true);
    },
  };
}
