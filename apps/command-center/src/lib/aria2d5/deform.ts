// ARIA 2.5D — de vervorming (B228; getekend met PixiJS sinds B231). Hier wordt niets getekend: deze functies zeggen alleen waar elk
// punt van de goedgekeurde afbeelding terechtkomt bij een houding. De afbeelding zelf blijft dezelfde.
//
// Diepte: het hoofd wordt behandeld als een bol. Bij draaien of knikken schuift de neus het verst, de
// wangen minder en het achterhaar de andere kant op. Dat geeft de 2.5D-diepte zonder een 3D-model.
// De achtergrond doet hier niet aan mee: die staat op een eigen doek en wordt nooit vervormd.

import type { AvatarPose } from "../avatarAnimator";
import { clamp, smoothstep } from "./animationBlending";
import { BROWS, CHIN, EYES, FACE, MOUTH, NECK, NOSE, RIG_H, RIG_W, type EyeRig, type Point } from "./rigData";

/** Wat de rig nodig heeft: het gezicht uit de bestaande animator plus het nazwaaien van het haar. */
export interface RigInput {
  face: AvatarPose;
  hairLag: number;
}

const HEAD_RX = 470, HEAD_RY = 640, DEPTH = 330, DEPTH_PIVOT = 0.42;

/** 0 = lichaam (beweegt niet mee met het hoofd), 1 = hoofd en haar; daartussen de hals. */
export function headWeight(y: number): number {
  return 1 - smoothstep(1385, 1640, y);
}

/** Hoe ver een punt naar voren steekt (0 = rand van het hoofd, ±1 = neus). */
export function depthAt(x: number, y: number): number {
  const nx = (x - FACE[0]) / HEAD_RX, ny = (y - FACE[1]) / HEAD_RY;
  const sphere = Math.sqrt(Math.max(0, 1 - nx * nx - ny * ny));
  const dx = (x - NOSE[0]) / 85, dy = (y - NOSE[1]) / 105;
  return sphere + 0.22 * Math.exp(-(dx * dx + dy * dy));
}

function gauss(x: number, y: number, c: Point, sx: number, sy: number): number {
  const dx = (x - c[0]) / sx, dy = (y - c[1]) / sy;
  return Math.exp(-(dx * dx + dy * dy));
}

/** Lineair tussen de punten van een lijn; buiten de lijn de waarde van het uiteinde. `pts` oplopend in x. */
export function yOnLine(pts: readonly Point[], x: number): number {
  if (x <= pts[0][0]) return pts[0][1];
  for (let i = 1; i < pts.length; i++) {
    if (x <= pts[i][0]) {
      const [x0, y0] = pts[i - 1], [x1, y1] = pts[i];
      return y0 + ((y1 - y0) * (x - x0)) / (x1 - x0 || 1);
    }
  }
  return pts[pts.length - 1][1];
}

interface Lids {
  x0: number;
  x1: number;
  upper: Point[];
  lower: Point[];
}

/** Splitst de rand van de oogopening in de boven- en de onderrand (beide van links naar rechts). */
export function lidsOf(eye: EyeRig): Lids {
  const pts = eye.opening;
  let left = 0, right = 0;
  pts.forEach((p, i) => {
    if (p[0] < pts[left][0]) left = i;
    if (p[0] > pts[right][0]) right = i;
  });
  const upper: Point[] = [], lower: Point[] = [];
  for (let i = left; ; i = (i + 1) % pts.length) {
    upper.push(pts[i]);
    if (i === right) break;
  }
  for (let i = left; ; i = (i - 1 + pts.length) % pts.length) {
    lower.push(pts[i]);
    if (i === right) break;
  }
  return { x0: pts[left][0], x1: pts[right][0], upper, lower };
}

const LIDS = { links: lidsOf(EYES.links), rechts: lidsOf(EYES.rechts) };
const LIP_X0 = MOUTH.liplijn[0][0], LIP_X1 = MOUTH.liplijn[MOUTH.liplijn.length - 1][0];
const JAW_LOW = [...MOUTH.onder].reverse();
/** Hoe ver de onderlip hoogstens zakt (beeldpunten in de master). */
export const JAW_DROP = 30;

/** Knipperen: het bovenooglid (met wimperrand) schuift omlaag tot op het onderooglid. Geeft de verplaatsing in y. */
export function blinkShift(x: number, y: number, blink: number, lids: Lids): number {
  if (blink <= 0 || x <= lids.x0 || x >= lids.x1) return 0;
  const up = yOnLine(lids.upper, x), low = yOnLine(lids.lower, x);
  if (low <= up || y >= low) return 0;
  // Net niet helemaal (98,5%): zo klapt er geen driehoekje van het net om; het verschil is minder dan een schermpunt.
  const k = blink * 0.985;
  const travel = (low - up) * k;
  if (y >= up) return (low - y) * k; // binnen de opening: de opening knijpt dicht
  // boven de opening: de wimperrand gaat helemaal mee, de huid erboven rekt uit tot aan de wenkbrauw
  return travel * smoothstep(up - 120, up - 14, y);
}

/**
 * De vervorming die het hele hoofd deelt: ademhaling, draaien, knikken, kantelen. Oogbollen en de
 * binnenkant van de mond gebruiken alleen deze (ze zitten "in" het hoofd).
 */
export function headPoint(x: number, y: number, f: AvatarPose, out: [number, number]): void {
  const w = headWeight(y);
  // Ademhaling: schouders en hoofd komen iets omhoog; de onderrand blijft op zijn plek.
  const lift = f.breath * 5 * (1 - smoothstep(RIG_H - 420, RIG_H, y)) + f.bob * 240 * w;
  let nx = x, ny = y - lift;
  if (w > 0) {
    const z = depthAt(x, y) - DEPTH_PIVOT;
    const rx = x - NECK[0], ry = y - NECK[1];
    const roll = f.headRoll * 0.75;
    const c = Math.cos(roll), s = Math.sin(roll);
    nx += w * (rx * c - ry * s - rx + Math.sin(f.headYaw) * DEPTH * z);
    ny += w * (rx * s + ry * c - ry - Math.sin(f.headPitch) * DEPTH * z);
  }
  out[0] = nx;
  out[1] = ny;
}

/**
 * De volledige vervorming van de afbeelding van ARIA: het hoofd (zie headPoint) plus oogleden,
 * wenkbrauwen, mondhoeken, kin en nazwaaiend haar. `lowerLip` = dit punt hoort bij het deel onder de
 * liplijn (wordt apart getekend, zodat de mond echt opengaat en de binnenkant zichtbaar wordt).
 */
export function characterPoint(x: number, y: number, input: RigInput, lowerLip: boolean, out: [number, number]): void {
  const f = input.face;
  let sx = x, sy = y;
  // Oogleden
  sy += blinkShift(x, y, f.blink, LIDS.links) + blinkShift(x, y, f.blink, LIDS.rechts);
  // Wenkbrauwen: omhoog/omlaag per kant; schuin = de binnenkant apart
  const bl = gauss(x, y, BROWS.links, 135, 46), br = gauss(x, y, BROWS.rechts, 135, 46);
  sy -= 18 * (f.browL * bl + f.browR * br);
  sy += 20 * f.browTilt * (gauss(x, y, BROWS.binnenLinks, 62, 42) + gauss(x, y, BROWS.binnenRechts, 62, 42));
  // Mond: de master lacht al licht (0,3 = zoals op de afbeelding)
  const smile = f.smile - 0.3, wide = f.mouthWide - 1;
  const cl = gauss(x, y, MOUTH.liplijn[0], 62, 52), cr = gauss(x, y, MOUTH.liplijn[MOUTH.liplijn.length - 1], 62, 52);
  sx += (cr - cl) * (16 * wide + 5 * smile);
  sy -= (cl + cr) * 17 * smile;
  const open = clamp(f.mouthOpen, 0, 1);
  if (open > 0) {
    // De kin zakt een beetje mee (vloeiend, voor beide delen); de onderlip zakt het meest.
    sy += 7 * open * gauss(x, y, CHIN, 190, 95) * smoothstep(yOnLine(MOUTH.liplijn, x) + 20, yOnLine(MOUTH.liplijn, x) + 120, y);
    if (lowerLip && x > LIP_X0 && x < LIP_X1) {
      const lip = yOnLine(MOUTH.liplijn, x), low = yOnLine(JAW_LOW, x);
      const t = clamp((y - lip) / Math.max(1, low - lip), 0, 1);
      const across = Math.sin((Math.PI * (x - LIP_X0)) / (LIP_X1 - LIP_X0)) ** 0.8;
      sy += JAW_DROP * open * across * (1 - t) * (1 - t);
    }
  }
  // Haar: de losse krullen links en rechts zwaaien na; hoe verder naar de punt, hoe meer.
  if (input.hairLag !== 0) {
    const tip = smoothstep(1080, 1560, y) * (1 - smoothstep(1560, 1640, y));
    const side = smoothstep(430, 250, x) + smoothstep(1090, 1230, x);
    sx += input.hairLag * 1.6 * tip * side;
  }
  // Het hoofd als geheel. De diepte en het gewicht horen bij de plek in de afbeelding (x, y).
  const w = headWeight(y);
  const lift = f.breath * 5 * (1 - smoothstep(RIG_H - 420, RIG_H, y)) + f.bob * 240 * w;
  let nx = sx, ny = sy - lift;
  if (w > 0) {
    const z = depthAt(x, y) - DEPTH_PIVOT;
    const rx = sx - NECK[0], ry = sy - NECK[1];
    const roll = f.headRoll * 0.75;
    const c = Math.cos(roll), s = Math.sin(roll);
    nx += w * (rx * c - ry * s - rx + Math.sin(f.headYaw) * DEPTH * z);
    ny += w * (rx * s + ry * c - ry - Math.sin(f.headPitch) * DEPTH * z);
  }
  out[0] = nx;
  out[1] = ny;
}

export interface Grid {
  cols: number;
  rows: number;
  /** Rustplekken (x, y per punt) in de afbeelding. */
  rest: Float32Array;
  /** Driehoeken. */
  indices: Uint16Array;
}

/**
 * Een net over de afbeelding (of over een deel ervan: `box` = x0, y0, x1, y1 in de master).
 * Fijner rond ogen en mond is niet nodig bij ±20 punten per vakje.
 */
export function buildGrid(cols: number, rows: number, box: readonly [number, number, number, number] = [0, 0, RIG_W, RIG_H]): Grid {
  const [x0, y0, x1, y1] = box;
  const rest = new Float32Array((cols + 1) * (rows + 1) * 2);
  let k = 0;
  for (let r = 0; r <= rows; r++) for (let c = 0; c <= cols; c++) {
    rest[k++] = x0 + (c / cols) * (x1 - x0);
    rest[k++] = y0 + (r / rows) * (y1 - y0);
  }
  const indices = new Uint16Array(cols * rows * 6);
  k = 0;
  for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) {
    const a = r * (cols + 1) + c, b = a + 1, d = a + cols + 1, e = d + 1;
    indices[k++] = a; indices[k++] = b; indices[k++] = d;
    indices[k++] = b; indices[k++] = e; indices[k++] = d;
  }
  return { cols, rows, rest, indices };
}

const tmp: [number, number] = [0, 0];

/** Vult `target` met de vervormde plekken van het hele net. */
export function deformGrid(grid: Grid, input: RigInput, lowerLip: boolean, target: Float32Array): void {
  const { rest } = grid;
  for (let i = 0; i < rest.length; i += 2) {
    characterPoint(rest[i], rest[i + 1], input, lowerLip, tmp);
    target[i] = tmp[0];
    target[i + 1] = tmp[1];
  }
}

/** Waar de iris staat bij een blik (−1…1): een paar punten opzij en omhoog/omlaag, binnen het oog. */
export function irisCenter(eye: EyeRig, f: AvatarPose): [number, number] {
  return [eye.iris[0] + clamp(f.gazeX, -1, 1) * 15, eye.iris[1] - clamp(f.gazeY, -1, 1) * 9];
}
