// ARIA 2.5D — het personage als rig (B227).
// ARIA is opgebouwd uit losse onderdelen die elk apart worden aangestuurd: achterhaar, romp, hals,
// twee armen met elk een elleboog en een hand met losse vingers, oren, gezicht, ogen met oogleden,
// wenkbrauwen, neus, mond, voorhaar en de haarspeld. Diepte ontstaat doordat de onderdelen van het
// hoofd elk een eigen "afstand" hebben: bij draaien of knikken schuift de neus het verst, het gezicht
// iets minder, de oren en het achterhaar de andere kant op. De kamer doet daar niet aan mee.
//
// De onderdelen zijn hier getekend met lijnen en vlakken (vectoren) naar het goedgekeurde ontwerp:
// bruin haar, blauwe ogen, blauwe ARIA-accenten, donkerblauw ARNET OS-jack. Het is nadrukkelijk NIET
// het originele schilderwerk van het ontwerp: daarvan bestaan nog geen losse lagen (docs/ARIA-2D5.md).

import type { AvatarPose } from "../avatarAnimator";
import { clamp, lerp } from "./animationBlending";
import type { ArmPose, RigPose } from "./animationController";
import { drawMark } from "./scene";

type Ctx = CanvasRenderingContext2D;

const CX = 206;
/** Draaipunt van het hoofd (onderaan de hals) en het midden van het gezicht daarboven. */
const PIVOT = { x: 207, y: 152 };
const FACE_UP = 52;
export const SHOULDER_LEFT = { x: CX - 82, y: 226 };
export const SHOULDER_RIGHT = { x: CX + 82, y: 226 };
const UPPER = 60, FORE = 58;

const SKIN = "#f7d4bc", SKIN_SHADE = "#e7b69c", SKIN_LINE = "#b57f68";
const HAIR = "#6b3e29", HAIR_DARK = "#44251a", HAIR_LIGHT = "#94603f";
const JACKET = "#162040", JACKET_EDGE = "#0a1022", JACKET_LIGHT = "#26335e";
const BLUE = "#2f80ff", CYAN = "#62ccff";
const SHIRT = "#e1e5ee", SHIRT_SHADE = "#c2c9d8";

/** Twee botten (bovenarm, onderarm): waar zit de elleboog als de pols op (wx, wy) is? */
export function solveElbow(sx: number, sy: number, wx: number, wy: number, side: 1 | -1, a = UPPER, b = FORE): [number, number] {
  const dx = wx - sx, dy = wy - sy;
  const real = Math.hypot(dx, dy) || 1;
  const d = clamp(real, Math.abs(a - b) + 1, a + b - 0.5);
  const along = (a * a - b * b + d * d) / (2 * d);
  const h = Math.sqrt(Math.max(0, a * a - along * along));
  const ux = dx / real, uy = dy / real;
  const bx = sx + ux * along, by = sy + uy * along;
  const e1: [number, number] = [bx - uy * h, by + ux * h];
  const e2: [number, number] = [bx + uy * h, by - ux * h];
  // De elleboog wijst naar beneden en naar buiten, nooit door het lichaam heen.
  const score = (e: [number, number]) => e[1] + side * e[0] * 0.35;
  return score(e1) >= score(e2) ? e1 : e2;
}

function drawHand(c: Ctx, arm: ArmPose, side: 1 | -1) {
  c.save();
  c.translate(arm.x, arm.y);
  c.rotate(arm.rot);
  c.scale(1.3, 1.3);
  const curlAll = clamp(1 - arm.open, 0, 1);
  const lengths = [11.5, 13.5, 12.5, 9.5];
  const bases = [-5.4, -1.8, 1.8, 5.2];
  const lines: [number, number, number, number, number, number][] = [];
  for (let i = 0; i < 4; i++) {
    const curl = i === 0 ? lerp(curlAll, 0, arm.point) : lerp(curlAll, 1, arm.point);
    const angle = side * (i - 1.5) * 0.17 * (0.3 + 0.7 * arm.open);
    const len = lengths[i] * (1 - 0.5 * curl);
    const x0 = side * bases[i], y0 = -14.5;
    const x1 = x0 + Math.sin(angle) * len * 0.55, y1 = y0 - Math.cos(angle) * len * 0.55;
    const bend = angle - side * curl * 1.25;
    lines.push([x0, y0, x1, y1, x1 + Math.sin(bend) * len * 0.45, y1 - Math.cos(bend) * len * 0.45]);
  }
  const thumbCurl = Math.max(curlAll * 0.8, arm.point * 0.85);
  const ta = -side * (1.2 - 0.75 * thumbCurl);
  const tx0 = -side * 7, ty0 = -6;
  const thumb: [number, number, number, number] = [tx0, ty0, tx0 + Math.sin(ta) * 9.5, ty0 - Math.cos(ta) * 9.5];
  const palm = () => {
    c.beginPath();
    c.moveTo(-6.5, 2);
    c.lineTo(-8, -11);
    c.quadraticCurveTo(-8, -16, -4, -16);
    c.lineTo(4, -16);
    c.quadraticCurveTo(8, -16, 8, -11);
    c.lineTo(6.5, 2);
    c.closePath();
  };
  const strokes = (finger: number, thumbWidth: number, color: string) => {
    c.strokeStyle = color;
    c.lineCap = "round";
    c.lineJoin = "round";
    c.lineWidth = finger;
    for (const [x0, y0, x1, y1, x2, y2] of lines) {
      c.beginPath();
      c.moveTo(x0, y0);
      c.lineTo(x1, y1);
      c.lineTo(x2, y2);
      c.stroke();
    }
    c.lineWidth = thumbWidth;
    c.beginPath();
    c.moveTo(thumb[0], thumb[1]);
    c.lineTo(thumb[2], thumb[3]);
    c.stroke();
  };
  // Eerst de omlijning van de hele hand, dan de huid eroverheen: één gesloten vorm zonder losse randen.
  strokes(5.4, 5.8, SKIN_LINE);
  palm();
  c.lineWidth = 1.6;
  c.strokeStyle = SKIN_LINE;
  c.stroke();
  palm();
  c.fillStyle = SKIN;
  c.fill();
  strokes(4, 4.4, SKIN);
  c.restore();
}

function drawArm(c: Ctx, shoulder: { x: number; y: number }, arm: ArmPose, side: 1 | -1, lift: number) {
  const sx = shoulder.x, sy = shoulder.y + lift;
  const [ex, ey] = solveElbow(sx, sy, arm.x, arm.y, side);
  drawHand(c, arm, side);
  const sleeve = (upper: number, lower: number, color: string) => {
    c.strokeStyle = color;
    c.lineCap = "round";
    c.lineJoin = "round";
    c.lineWidth = upper;
    c.beginPath();
    c.moveTo(sx, sy);
    c.lineTo(ex, ey);
    c.stroke();
    c.lineWidth = lower;
    c.beginPath();
    c.moveTo(ex, ey);
    c.lineTo(arm.x, arm.y);
    c.stroke();
  };
  sleeve(31, 24.5, JACKET_EDGE);
  sleeve(28.5, 22, JACKET);
  // Blauwe bies langs de buitenkant van de onderarm en de manchet bij de pols.
  const fx = arm.x - ex, fy = arm.y - ey;
  const fl = Math.hypot(fx, fy) || 1;
  const nx = (-fy / fl) * side, ny = (fx / fl) * side;
  c.strokeStyle = BLUE;
  c.lineWidth = 1.5;
  c.beginPath();
  c.moveTo(ex + nx * 6 + (fx / fl) * 6, ey + ny * 6 + (fy / fl) * 6);
  c.lineTo(arm.x + nx * 6 - (fx / fl) * 9, arm.y + ny * 6 - (fy / fl) * 9);
  c.stroke();
  c.strokeStyle = JACKET_LIGHT;
  c.lineCap = "butt";
  c.lineWidth = 23;
  c.beginPath();
  c.moveTo(arm.x - (fx / fl) * 5, arm.y - (fy / fl) * 5);
  c.lineTo(arm.x + (fx / fl) * 1.5, arm.y + (fy / fl) * 1.5);
  c.stroke();
}

function drawTorso(c: Ctx) {
  // Kap achter de hals
  c.fillStyle = JACKET_EDGE;
  c.beginPath();
  c.moveTo(CX - 46, 200);
  c.bezierCurveTo(CX - 40, 170, CX + 40, 170, CX + 46, 200);
  c.closePath();
  c.fill();
  // Hals met schaduw onder de kin
  const neck = () => {
    c.beginPath();
    c.moveTo(CX - 15, 140);
    c.lineTo(CX - 17, 184);
    c.lineTo(CX - 31, 190);
    c.lineTo(CX - 24, 216);
    c.lineTo(CX + 24, 216);
    c.lineTo(CX + 31, 190);
    c.lineTo(CX + 17, 184);
    c.lineTo(CX + 15, 140);
    c.closePath();
  };
  neck();
  c.fillStyle = SKIN;
  c.fill();
  c.save();
  neck();
  c.clip();
  c.fillStyle = SKIN_SHADE;
  c.beginPath();
  c.ellipse(CX + 1, 152, 22, 15, 0, 0, Math.PI * 2);
  c.fill();
  c.restore();
  c.strokeStyle = "rgba(181,127,104,0.55)";
  c.lineWidth = 1;
  c.beginPath();
  c.moveTo(CX - 20, 197);
  c.quadraticCurveTo(CX - 10, 201, CX - 3, 198);
  c.moveTo(CX + 20, 197);
  c.quadraticCurveTo(CX + 10, 201, CX + 3, 198);
  c.stroke();
  // Shirt
  c.fillStyle = SHIRT;
  c.beginPath();
  c.moveTo(CX - 30, 300);
  c.lineTo(CX - 26, 210);
  c.quadraticCurveTo(CX, 224, CX + 26, 210);
  c.lineTo(CX + 30, 300);
  c.closePath();
  c.fill();
  c.fillStyle = SHIRT_SHADE;
  c.beginPath();
  c.moveTo(CX - 30, 300);
  c.lineTo(CX - 26, 210);
  c.lineTo(CX - 19, 215);
  c.lineTo(CX - 21, 300);
  c.closePath();
  c.fill();
  // Jack: twee panden, open aan de voorkant
  for (const s of [-1, 1] as const) {
    c.fillStyle = JACKET;
    c.beginPath();
    c.moveTo(CX + s * 22, 186);
    c.bezierCurveTo(CX + s * 50, 188, CX + s * 84, 195, CX + s * 98, 212);
    c.bezierCurveTo(CX + s * 108, 238, CX + s * 110, 272, CX + s * 110, 300);
    c.lineTo(CX + s * 29, 300);
    c.bezierCurveTo(CX + s * 30, 262, CX + s * 29, 228, CX + s * 22, 186);
    c.closePath();
    c.fill();
    c.strokeStyle = JACKET_EDGE;
    c.lineWidth = 1.2;
    c.stroke();
    c.strokeStyle = JACKET_LIGHT;
    c.lineWidth = 1.6;
    c.beginPath();
    c.moveTo(CX + s * 25, 214);
    c.bezierCurveTo(CX + s * 30, 240, CX + s * 31, 270, CX + s * 30, 300);
    c.stroke();
    c.strokeStyle = BLUE;
    c.lineWidth = 1.6;
    c.beginPath();
    c.moveTo(CX + s * 60, 226);
    c.bezierCurveTo(CX + s * 56, 250, CX + s * 50, 276, CX + s * 46, 300);
    c.stroke();
    // Kap-flap met blauwe voering
    c.beginPath();
    c.moveTo(CX + s * 19, 176);
    c.bezierCurveTo(CX + s * 40, 174, CX + s * 60, 184, CX + s * 64, 198);
    c.bezierCurveTo(CX + s * 50, 200, CX + s * 35, 208, CX + s * 25, 218);
    c.bezierCurveTo(CX + s * 27, 202, CX + s * 24, 188, CX + s * 19, 176);
    c.closePath();
    c.fillStyle = JACKET_EDGE;
    c.fill();
    c.beginPath();
    c.moveTo(CX + s * 19, 177);
    c.bezierCurveTo(CX + s * 33, 178, CX + s * 43, 186, CX + s * 46, 197);
    c.bezierCurveTo(CX + s * 38, 201, CX + s * 31, 208, CX + s * 25, 216);
    c.bezierCurveTo(CX + s * 27, 202, CX + s * 24, 188, CX + s * 19, 177);
    c.closePath();
    c.fillStyle = BLUE;
    c.fill();
  }
  drawMark(c, CX + 52, 232, 14, "#57b6ff");
  c.fillStyle = "#e3edff";
  c.font = "700 5.4px system-ui, -apple-system, 'Segoe UI', sans-serif";
  c.textAlign = "center";
  c.textBaseline = "middle";
  c.fillText("ARNET OS", CX + 52, 245);
  c.textAlign = "start";
}

/** Het achterhaar; `lag` laat de punten nazwaaien (de wortels blijven op het hoofd). */
function drawBackHair(c: Ctx, lag: number) {
  const tip = lag, mid = lag * 0.45;
  c.fillStyle = HAIR_DARK;
  c.beginPath();
  c.moveTo(-50, -28);
  c.bezierCurveTo(-58, -76, 58, -80, 54, -28);
  c.bezierCurveTo(62 + mid, 8, 71 + tip, 44, 66 + tip, 70);
  c.bezierCurveTo(62 + tip, 84, 46 + tip, 86, 36 + mid, 72);
  c.lineTo(-36 + mid, 72);
  c.bezierCurveTo(-46 + tip, 88, -68 + tip, 86, -71 + tip, 68);
  c.bezierCurveTo(-76 + tip, 40, -60 + mid, 6, -50, -28);
  c.closePath();
  c.fill();
}

function drawFrontHair(c: Ctx, lag: number, bang: number, effects: boolean) {
  const tip = lag, mid = lag * 0.5;
  const shape = () => {
    c.beginPath();
    // linker lok en pony
    c.moveTo(13, -57);
    c.bezierCurveTo(-22, -64, -54, -48, -53, -12);
    c.bezierCurveTo(-55, 10, -60 + mid, 30, -65 + tip, 48);
    c.bezierCurveTo(-72 + tip, 60, -62 + tip, 74, -46 + tip, 70);
    c.bezierCurveTo(-48 + mid, 46, -46, 20, -42, 0);
    c.bezierCurveTo(-40 + bang, -10, -30 + bang, -16, -20 + bang, -15);
    c.bezierCurveTo(-8 + bang, -17, 6, -30, 13, -57);
    // rechter lok
    c.moveTo(13, -57);
    c.bezierCurveTo(36, -62, 56, -44, 54, -10);
    c.bezierCurveTo(56, 12, 62 + mid, 34, 62 + tip, 52);
    c.bezierCurveTo(70 + tip, 62, 62 + tip, 74, 47 + tip, 68);
    c.bezierCurveTo(48 + mid, 44, 46, 20, 43, 2);
    c.bezierCurveTo(41 + bang, -12, 34 + bang, -20, 26 + bang * 0.5, -24);
    c.bezierCurveTo(19, -32, 14, -44, 13, -57);
    c.closePath();
  };
  shape();
  if (effects) {
    const g = c.createLinearGradient(0, -62, 0, 72);
    g.addColorStop(0, "#7a4930");
    g.addColorStop(0.5, HAIR);
    g.addColorStop(1, "#56301f");
    c.fillStyle = g;
  } else c.fillStyle = HAIR;
  c.fill();
  c.strokeStyle = HAIR_DARK;
  c.lineWidth = 1.1;
  c.lineJoin = "round";
  c.stroke();
  // Lokken en glans
  c.lineCap = "round";
  c.strokeStyle = "rgba(68,37,26,0.75)";
  c.lineWidth = 1;
  c.beginPath();
  c.moveTo(-8, -52);
  c.bezierCurveTo(-30, -44, -42, -28, -45, -6);
  c.moveTo(4, -48);
  c.bezierCurveTo(-6, -38, -16 + bang, -26, -24 + bang, -18);
  c.moveTo(24, -52);
  c.bezierCurveTo(40, -42, 47, -26, 48, -6);
  c.moveTo(-52, 12);
  c.bezierCurveTo(-56 + mid, 30, -58 + tip, 46, -54 + tip, 62);
  c.moveTo(52, 16);
  c.bezierCurveTo(56 + mid, 32, 57 + tip, 46, 53 + tip, 62);
  c.stroke();
  c.strokeStyle = effects ? "rgba(190,140,100,0.6)" : HAIR_LIGHT;
  c.lineWidth = 2.6;
  c.beginPath();
  c.moveTo(-36, -38);
  c.quadraticCurveTo(-18, -50, 4, -50);
  c.moveTo(26, -48);
  c.quadraticCurveTo(40, -42, 46, -30);
  c.stroke();
}

function drawEye(c: Ctx, x: number, y: number, side: 1 | -1, f: AvatarPose, scaleX: number, effects: boolean) {
  c.save();
  c.translate(x, y);
  c.scale(scaleX * 1.26, 1.26);
  const open = 1 - clamp(f.blink, 0, 1);
  const X = (v: number) => side * v;
  const topY = lerp(4.5, -14, open), botY = lerp(4.5, 11.5 - f.squint * 5, open);
  const shape = () => {
    c.beginPath();
    c.moveTo(X(-10.5), 2);
    c.quadraticCurveTo(X(0.5), topY, X(11), -1);
    c.quadraticCurveTo(X(0), botY, X(-10.5), 2);
    c.closePath();
  };
  if (open > 0.06) {
    shape();
    c.fillStyle = "#fbfcff";
    c.fill();
    c.save();
    shape();
    c.clip();
    const ix = f.gazeX * 3.4, iy = -f.gazeY * 2.4 + 0.4;
    if (effects) {
      const g = c.createLinearGradient(0, iy - 8, 0, iy + 8);
      g.addColorStop(0, "#17337f");
      g.addColorStop(0.55, "#2f7de8");
      g.addColorStop(1, "#7fd2ff");
      c.fillStyle = g;
    } else c.fillStyle = "#2f7de8";
    c.beginPath();
    c.ellipse(ix, iy, 7.2, 8, 0, 0, Math.PI * 2);
    c.fill();
    c.strokeStyle = "#132a66";
    c.lineWidth = 1.1;
    c.stroke();
    c.fillStyle = "#0c1638";
    c.beginPath();
    c.ellipse(ix, iy + 0.3, 3, 3.6, 0, 0, Math.PI * 2);
    c.fill();
    c.fillStyle = "#ffffff";
    c.beginPath();
    c.arc(ix - 2.6, iy - 3.4, 2.1, 0, Math.PI * 2);
    c.arc(ix + 2.8, iy + 2.8, 1, 0, Math.PI * 2);
    c.fill();
    // schaduw van het bovenooglid
    c.fillStyle = "rgba(40,30,60,0.16)";
    c.fillRect(-12, topY * 0.5 - 6, 24, 4.5);
    c.restore();
  }
  // Bovenooglid met wimper; bij een dicht oog blijft alleen deze boog over.
  c.strokeStyle = "#2c1811";
  c.lineCap = "round";
  c.lineWidth = 2.3;
  c.beginPath();
  c.moveTo(X(-10.5), 2);
  c.quadraticCurveTo(X(0.5), topY, X(11), -1);
  c.lineTo(X(13.4), -2.6 - 1.6 * open);
  c.stroke();
  if (open > 0.3) {
    c.strokeStyle = "rgba(120,70,55,0.5)";
    c.lineWidth = 0.9;
    c.beginPath();
    c.moveTo(X(-6), lerp(2, botY * 0.5 + 1.2, 0.9));
    c.quadraticCurveTo(X(1), botY * 0.55 + 1.6, X(8), 2.2);
    c.stroke();
  }
  c.restore();
}

function drawBrow(c: Ctx, x: number, y: number, side: 1 | -1, lift: number, tilt: number) {
  // tilt −1 = bezorgd (binnenkant omhoog), +1 = geconcentreerd (binnenkant omlaag)
  const inner = tilt * 3.6, outer = -tilt * 1.6;
  c.strokeStyle = HAIR_DARK;
  c.lineCap = "round";
  c.lineWidth = 2.1;
  c.beginPath();
  c.moveTo(x - side * 9.5, y - lift * 4.2 + inner);
  c.quadraticCurveTo(x + side * 1, y - lift * 4.2 - 3.2, x + side * 11, y - lift * 4.2 + outer + 0.6);
  c.stroke();
}

function drawMouth(c: Ctx, x: number, y: number, f: AvatarPose) {
  const smile = clamp(f.smile, -1, 1);
  const w = 8.6 * f.mouthWide * (1 + 0.14 * Math.max(0, smile));
  const corner = -smile * 3;
  const h = clamp(f.mouthOpen, 0, 1) * 12.5;
  c.save();
  c.translate(x, y);
  if (h > 0.6) {
    const shape = () => {
      c.beginPath();
      c.moveTo(-w, corner);
      c.quadraticCurveTo(0, corner + smile * 2 - 1.2 - h * 0.12, w, corner);
      c.quadraticCurveTo(0, corner + h * 1.9 + smile * 3, -w, corner);
      c.closePath();
    };
    shape();
    c.fillStyle = "#74262f";
    c.fill();
    c.save();
    shape();
    c.clip();
    c.fillStyle = "#fbf6f2";
    c.fillRect(-w, corner - 3, w * 2, Math.min(3.2, h * 0.3) + 3);
    c.fillStyle = "#e3727c";
    c.beginPath();
    c.ellipse(0, corner + h * 0.95 + smile * 1.5, w * 0.6, h * 0.42, 0, 0, Math.PI * 2);
    c.fill();
    c.restore();
    shape();
    c.strokeStyle = "#6b2c2c";
    c.lineWidth = 1.1;
    c.lineJoin = "round";
    c.stroke();
  } else {
    c.strokeStyle = "#8a4040";
    c.lineCap = "round";
    c.lineWidth = 1.5;
    c.beginPath();
    c.moveTo(-w, corner);
    c.quadraticCurveTo(0, corner + smile * 7.5 + h, w, corner);
    c.stroke();
  }
  c.restore();
}

/** Tekent ARIA in het tafereel (400×300). `effects` = zachte gloed en kleurverloop. */
export function drawCharacter(c: Ctx, pose: RigPose, effects: boolean) {
  const f = pose.face;
  const bob = f.bob * 300, lift = bob - f.shoulder * 300;
  const yaw = f.headYaw, pitch = f.headPitch;
  const depth = (z: number): [number, number] => [yaw * 40 * z, -pitch * 32 * z];
  const head = () => {
    c.translate(PIVOT.x + yaw * 9, PIVOT.y - pitch * 3 + bob * 1.3);
    c.rotate(f.headRoll);
    c.translate(0, -FACE_UP);
  };

  // 1. Achterhaar (het verst weg: schuift tegen de draairichting in)
  c.save();
  head();
  c.translate(...depth(-0.45));
  drawBackHair(c, pose.hairLag);
  c.restore();

  // 2. Romp met ademhaling
  c.save();
  c.translate(CX, 300 + lift);
  c.scale(1 + 0.008 * f.breath, 1 + 0.004 * f.breath);
  c.translate(-CX, -300);
  drawTorso(c);
  c.restore();

  // 3. Armen en handen
  drawArm(c, SHOULDER_LEFT, pose.left, -1, lift);
  drawArm(c, SHOULDER_RIGHT, pose.right, 1, lift);

  // 4. Hoofd: oren, gezicht, trekken, voorhaar, speld — elk op eigen diepte
  c.save();
  head();
  const [ex, ey] = depth(-0.2);
  c.fillStyle = SKIN_SHADE;
  for (const s of [-1, 1]) {
    c.beginPath();
    c.ellipse(s * 45 + ex, 4 + ey, 5, 9, 0, 0, Math.PI * 2);
    c.fill();
  }
  const face = () => {
    c.beginPath();
    c.moveTo(-45, -18);
    c.bezierCurveTo(-46, 10, -39, 27, -22, 41);
    c.bezierCurveTo(-13, 48, -5, 51, 0, 51);
    c.bezierCurveTo(5, 51, 13, 48, 22, 41);
    c.bezierCurveTo(39, 27, 46, 10, 45, -18);
    c.bezierCurveTo(44, -56, -44, -56, -45, -18);
    c.closePath();
  };
  face();
  c.fillStyle = SKIN;
  c.fill();
  c.strokeStyle = SKIN_LINE;
  c.lineWidth = 1;
  c.stroke();
  const [fx, fy] = depth(1);
  c.save();
  face();
  c.clip();
  // schaduw van het haar op het voorhoofd en een blos op de wangen
  c.fillStyle = "rgba(205,140,115,0.35)";
  c.beginPath();
  c.ellipse(pose.bangLag, -34, 50, 16, 0, 0, Math.PI * 2);
  c.fill();
  c.fillStyle = "rgba(255,125,115,0.2)";
  for (const s of [-1, 1]) {
    c.beginPath();
    c.ellipse(s * 27 + fx, 19 + fy, 9, 5, 0, 0, Math.PI * 2);
    c.fill();
  }
  c.restore();
  const farL = clamp(1 + 0.7 * yaw, 0.78, 1.12), farR = clamp(1 - 0.7 * yaw, 0.78, 1.12);
  drawEye(c, -24 + fx, 1 + fy, -1, f, farL, effects);
  drawEye(c, 24 + fx, 1 + fy, 1, f, farR, effects);
  drawBrow(c, -24 + fx, -21 + fy, -1, f.browL, f.browTilt);
  drawBrow(c, 24 + fx, -21 + fy, 1, f.browR, f.browTilt);
  const [nx, ny] = depth(1.4);
  c.strokeStyle = "rgba(190,125,100,0.8)";
  c.lineCap = "round";
  c.lineWidth = 1.3;
  c.beginPath();
  c.moveTo(-1.2 + nx, 15 + ny);
  c.lineTo(0.8 + nx, 17.4 + ny);
  c.stroke();
  drawMouth(c, fx, 31 + fy, f);
  const [hx, hy] = depth(0.75);
  c.save();
  c.translate(hx, hy);
  drawFrontHair(c, pose.hairLag * 0.8, pose.bangLag, effects);
  // Haarspeld met het ARIA-teken
  c.save();
  if (effects) {
    c.shadowColor = CYAN;
    c.shadowBlur = 5 + 5 * f.glow;
  }
  c.translate(40, -27);
  c.rotate(0.22);
  drawMark(c, 0, 0, 13, CYAN, "#f2fbff");
  c.restore();
  c.restore();
  c.restore();
}
