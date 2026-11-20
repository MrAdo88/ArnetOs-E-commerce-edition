// ARIA 2.5D — het tafereel (B227). Belangrijkste regel: de wereld blijft stil, ARIA komt tot leven.
//
// Het tafereel heeft twee doeken boven elkaar:
//   1. VAST   — de kamer: lucht, skyline, raam, muur, hologram, bureau, stoel. Wordt één keer getekend
//               (en alleen opnieuw als de grootte verandert) en daarna nooit meer aangeraakt.
//   2. LEVEND — alles wat mag bewegen: plantenbladeren, de oplichtende hologramregel en ARIA zelf.
// Het hoofd van ARIA kan het vaste doek dus niet verschuiven, schalen of vervormen.

export const SCENE_W = 400;
export const SCENE_H = 300;

export interface SceneLayer {
  id: string;
  kind: "vast" | "levend";
  parts: string[];
}

/** De opbouw van het tafereel, van achter naar voor. */
export const SCENE_GRAPH: readonly SceneLayer[] = [
  { id: "omgeving", kind: "vast", parts: ["lucht", "skyline", "bomen", "raamkozijn", "muur", "plafondlicht", "hologram", "bureau", "stoel", "laptop", "plantenpot"] },
  { id: "omgeving-levend", kind: "levend", parts: ["plantenbladeren", "hologramregel"] },
  { id: "aria", kind: "levend", parts: ["achterhaar", "romp", "hals", "arm-links", "hand-links", "arm-rechts", "hand-rechts", "oren", "gezicht", "ogen", "oogleden", "wenkbrauwen", "neus", "mond", "voorhaar", "haarspeld"] },
  { id: "effecten", kind: "levend", parts: ["statusgloed"] },
];

type Ctx = CanvasRenderingContext2D;

const HOLO = { x: 22, y: 34, w: 98, h: 144 };
export const HOLO_ROWS = ["Productiviteit", "Creativiteit", "Automatisering", "Toekomst"];
const rowY = (i: number) => HOLO.y + 62 + i * 21;

function roundRect(c: Ctx, x: number, y: number, w: number, h: number, r: number) {
  c.beginPath();
  c.moveTo(x + r, y);
  c.arcTo(x + w, y, x + w, y + h, r);
  c.arcTo(x + w, y + h, x, y + h, r);
  c.arcTo(x, y + h, x, y, r);
  c.arcTo(x, y, x + w, y, r);
  c.closePath();
}

/** Het ARNET-teken (zelfde vorm als public/brand/arnet-symbol.svg), `s` = hoogte. */
export function drawMark(c: Ctx, x: number, y: number, s: number, color: string, inner = "#e9f0ff") {
  const k = s / 96;
  c.save();
  c.translate(x - 64 * k, y - 57 * k);
  c.scale(k, k);
  c.fillStyle = color;
  c.beginPath();
  c.moveTo(18, 105);
  c.lineTo(57, 21);
  c.quadraticCurveTo(64, 8, 72, 21);
  c.lineTo(112, 105);
  c.lineTo(86, 105);
  c.lineTo(65, 57);
  c.lineTo(44, 105);
  c.closePath();
  c.fill();
  c.fillStyle = inner;
  c.globalAlpha *= 0.85;
  c.beginPath();
  c.moveTo(50, 78);
  c.lineTo(79, 78);
  c.lineTo(88, 97);
  c.lineTo(42, 97);
  c.closePath();
  c.fill();
  c.restore();
}

// Vaste lijst gebouwen: [x, breedte, hoogte, spits]. Geen toeval per beeld, dus altijd hetzelfde.
const FAR: [number, number, number, number][] = [[132, 16, 46, 0], [150, 12, 62, 0], [166, 20, 38, 0], [240, 14, 58, 6], [258, 18, 44, 0], [280, 12, 70, 0], [296, 16, 52, 0], [362, 14, 66, 0], [380, 20, 48, 0]];
const NEAR: [number, number, number, number][] = [[126, 22, 34, 0], [246, 16, 50, 0], [268, 20, 76, 10], [292, 14, 40, 0], [312, 18, 118, 26], [334, 16, 62, 0], [358, 22, 96, 18], [384, 16, 54, 0]];

/** De hele vaste kamer. Eén keer aanroepen per grootte; `effects` = zachte gloed. */
export function drawStaticEnvironment(c: Ctx, effects: boolean) {
  // Muur
  const wall = c.createLinearGradient(0, 0, 0, SCENE_H);
  wall.addColorStop(0, "#0a1024");
  wall.addColorStop(1, "#0d1630");
  c.fillStyle = wall;
  c.fillRect(0, 0, SCENE_W, SCENE_H);

  // Raam: lucht, wolken, skyline, bomen
  const win = { x: 128, y: 22, w: 272, h: 156 };
  c.save();
  c.beginPath();
  c.rect(win.x, win.y, win.w, win.h);
  c.clip();
  const sky = c.createLinearGradient(0, win.y, 0, win.y + win.h);
  sky.addColorStop(0, "#3b86e4");
  sky.addColorStop(0.6, "#7fbdf6");
  sky.addColorStop(1, "#bfe2ff");
  c.fillStyle = sky;
  c.fillRect(win.x, win.y, win.w, win.h);
  c.fillStyle = "rgba(255,255,255,0.75)";
  for (const [x, y, rx, ry] of [[150, 52, 20, 6], [166, 48, 14, 6], [298, 44, 22, 7], [318, 40, 14, 6], [376, 60, 20, 6], [228, 74, 16, 4]]) {
    c.beginPath();
    c.ellipse(x, y, rx, ry, 0, 0, Math.PI * 2);
    c.fill();
  }
  const ground = win.y + win.h - 12;
  const tower = (list: [number, number, number, number][], fill: string, glint: string) => {
    for (const [x, w, h, spire] of list) {
      c.fillStyle = fill;
      c.fillRect(x, ground - h, w, h + 14);
      if (spire) {
        c.beginPath();
        c.moveTo(x + 2, ground - h);
        c.lineTo(x + w / 2, ground - h - spire);
        c.lineTo(x + w - 2, ground - h);
        c.closePath();
        c.fill();
        c.fillRect(x + w / 2 - 0.5, ground - h - spire - 8, 1, 9);
      }
      c.fillStyle = glint;
      for (let yy = ground - h + 5; yy < ground - 4; yy += 7) c.fillRect(x + 2.5, yy, w - 5, 1.2);
    }
  };
  tower(FAR, "#8db9ea", "rgba(255,255,255,0.22)");
  tower(NEAR, "#4f83cb", "rgba(200,230,255,0.28)");
  c.fillStyle = "#3d8f79";
  for (let x = win.x - 4; x < SCENE_W + 8; x += 11) {
    c.beginPath();
    c.arc(x, ground + 6 + ((x * 7) % 5) * 0.5, 8, 0, Math.PI * 2);
    c.fill();
  }
  c.fillStyle = "rgba(190,225,255,0.18)"; // nevel boven de stad
  c.fillRect(win.x, ground - 26, win.w, 40);
  c.restore();

  // Raamkozijn
  c.fillStyle = "#070c1c";
  c.fillRect(win.x - 4, win.y - 2, 4, win.h + 4);
  c.fillRect(354, win.y, 3.5, win.h);
  c.fillRect(win.x - 4, win.y + win.h, win.w + 8, 9);
  c.fillStyle = "rgba(120,190,255,0.5)";
  c.fillRect(win.x, win.y + win.h, win.w, 1);

  // Plafond met lichtstrook
  c.fillStyle = "#060a18";
  c.fillRect(0, 0, SCENE_W, 22);
  c.save();
  if (effects) {
    c.shadowColor = "#3aa0ff";
    c.shadowBlur = 8;
  }
  c.strokeStyle = "#5cc3ff";
  c.lineWidth = 2;
  c.beginPath();
  c.moveTo(14, 12);
  c.lineTo(150, 6);
  c.lineTo(SCENE_W, 9);
  c.stroke();
  c.restore();

  // Hologram met het ARNET OS-menu
  c.save();
  if (effects) {
    c.shadowColor = "rgba(60,150,255,0.8)";
    c.shadowBlur = 12;
  }
  const holo = c.createLinearGradient(0, HOLO.y, 0, HOLO.y + HOLO.h);
  holo.addColorStop(0, "rgba(40,110,225,0.62)");
  holo.addColorStop(1, "rgba(24,70,170,0.5)");
  roundRect(c, HOLO.x, HOLO.y, HOLO.w, HOLO.h, 7);
  c.fillStyle = holo;
  c.fill();
  c.restore();
  roundRect(c, HOLO.x, HOLO.y, HOLO.w, HOLO.h, 7);
  c.strokeStyle = "rgba(130,205,255,0.85)";
  c.lineWidth = 1.2;
  c.stroke();
  drawMark(c, HOLO.x + 20, HOLO.y + 24, 20, "#58bdff");
  c.fillStyle = "#e6f3ff";
  c.textBaseline = "middle";
  c.font = "700 10.5px system-ui, -apple-system, 'Segoe UI', sans-serif";
  c.fillText("ARNET OS", HOLO.x + 36, HOLO.y + 26);
  c.font = "500 7.6px system-ui, -apple-system, 'Segoe UI', sans-serif";
  HOLO_ROWS.forEach((label, i) => {
    const y = rowY(i);
    c.strokeStyle = "rgba(210,235,255,0.9)";
    c.lineWidth = 1;
    roundRect(c, HOLO.x + 14, y - 5, 9, 10, 2.5);
    c.stroke();
    c.fillStyle = "rgba(230,243,255,0.95)";
    c.fillText(label, HOLO.x + 29, y + 0.5);
  });

  // Bureau achterlangs en console onder het hologram
  c.fillStyle = "#0a1022";
  c.fillRect(0, 187, SCENE_W, 113);
  c.fillStyle = "#11193a";
  c.fillRect(0, 187, SCENE_W, 20);
  c.fillStyle = "#0c1330";
  c.fillRect(26, 180, 92, 9);
  c.save();
  if (effects) {
    c.shadowColor = "#2f80ff";
    c.shadowBlur = 7;
  }
  c.fillStyle = "#3d95ff";
  c.fillRect(0, 222, 124, 2);
  c.fillRect(300, 192, 100, 1.5);
  c.restore();

  // Laptop rechts
  c.fillStyle = "#0b1126";
  c.fillRect(346, 262, 54, 6);
  c.save();
  c.translate(358, 232);
  c.transform(1, 0.06, -0.12, 1, 0, 0);
  c.fillStyle = "#101a3a";
  c.fillRect(0, 0, 44, 30);
  c.fillStyle = "#3f9dff";
  c.fillRect(3, 3, 38, 24);
  c.fillStyle = "rgba(235,246,255,0.85)";
  for (let i = 0; i < 4; i++) c.fillRect(6, 6 + i * 5, 14 + ((i * 9) % 16), 1.6);
  c.restore();

  // Plantenpot (de bladeren zijn een levende laag)
  c.fillStyle = "#5c6677";
  c.beginPath();
  c.moveTo(0, 198);
  c.lineTo(22, 198);
  c.lineTo(19, 224);
  c.lineTo(0, 224);
  c.closePath();
  c.fill();
  c.fillStyle = "#7b8698";
  c.fillRect(0, 196, 23, 4);

  // Stoel achter ARIA
  c.fillStyle = "#070b18";
  c.beginPath();
  c.moveTo(126, SCENE_H);
  c.bezierCurveTo(124, 220, 130, 172, 160, 166);
  c.lineTo(252, 166);
  c.bezierCurveTo(282, 172, 288, 220, 286, SCENE_H);
  c.closePath();
  c.fill();
  c.strokeStyle = "rgba(90,150,255,0.22)";
  c.lineWidth = 1;
  c.stroke();

  // Zachte donkere rand
  const vignette = c.createRadialGradient(200, 140, 130, 200, 150, 290);
  vignette.addColorStop(0, "rgba(0,0,0,0)");
  vignette.addColorStop(1, "rgba(2,4,12,0.45)");
  c.fillStyle = vignette;
  c.fillRect(0, 0, SCENE_W, SCENE_H);
}

const LEAVES: [number, number, number][] = [[-1.05, 34, 1], [-0.62, 46, 0.7], [-0.2, 52, 1.2], [0.22, 44, 0.8], [0.62, 36, 1.1], [0.98, 26, 0.6]];

/** De levende omgevingslaag: plantenbladeren (heel licht) en de hologramregel waar ARIA echt mee bezig is. */
export function drawDynamicEnvironment(c: Ctx, leaf: number, highlight: number, t: number) {
  if (highlight > 0.01) {
    const pulse = 0.28 + 0.1 * Math.sin(t * 3);
    c.fillStyle = `rgba(120,215,255,${(pulse * highlight).toFixed(3)})`;
    roundRect(c, HOLO.x + 8, rowY(2) - 8.5, HOLO.w - 16, 17, 4);
    c.fill();
    c.strokeStyle = `rgba(190,240,255,${(0.7 * highlight).toFixed(3)})`;
    c.lineWidth = 1;
    c.stroke();
  }
  for (const [angle, length, sway] of LEAVES) {
    c.save();
    c.translate(11, 197);
    c.rotate(angle + leaf * sway);
    c.fillStyle = sway > 0.9 ? "#2f8a55" : "#3ea368";
    c.beginPath();
    c.moveTo(0, 0);
    c.bezierCurveTo(-7, -length * 0.4, -5, -length * 0.85, 0, -length);
    c.bezierCurveTo(5, -length * 0.8, 6, -length * 0.35, 0, 0);
    c.fill();
    c.strokeStyle = "rgba(20,70,45,0.6)";
    c.lineWidth = 0.7;
    c.beginPath();
    c.moveTo(0, -2);
    c.lineTo(0, -length + 3);
    c.stroke();
    c.restore();
  }
}

/** Statusgloed langs de rand (bijv. "wacht op jou" of "klaar"); 0 = niets. */
export function drawStatusGlow(c: Ctx, glow: number) {
  if (glow <= 0.01) return;
  c.strokeStyle = `rgba(110,200,255,${(0.55 * glow).toFixed(3)})`;
  c.lineWidth = 3;
  c.strokeRect(1.5, 1.5, SCENE_W - 3, SCENE_H - 3);
}
