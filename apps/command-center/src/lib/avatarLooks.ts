// ARNET Avatar Collection — uiterlijk per personage (fase 3D, "levende avatars").
// Elke van de 26 avatars krijgt eigen gelaatsvorm, ogen, kapselvariant, kleding en accessoires.
// Alles is eigen, procedureel ontwerp: geen gekopieerde personages of gekochte modellen.
import { getAvatarPreset, type AvatarPreset } from "./avatarCatalog";

/** 0 pak/blazer, 1 hoodie, 2 T-shirt, 3 coltrui, 4 tech-jack (met lichtlijnen). */
export type AvatarOutfit = 0 | 1 | 2 | 3 | 4;

export interface AvatarLook {
  /** Breedte van het gezicht (1 = gemiddeld). */
  faceWidth: number;
  jaw: number;
  chin: number;
  nose: number;
  eyeSize: number;
  eyeColor: string;
  brow: number;
  /** 0 geen, 1 stoppels, 2 volle baard. */
  beard: 0 | 1 | 2;
  outfit: AvatarOutfit;
  /** Variant binnen het kapsel van de preset (0–3). */
  hairVariant: 0 | 1 | 2 | 3;
  headphones: boolean;
  earrings: boolean;
  lip: string;
}

const HAIR_INDEX: Record<AvatarPreset["hairStyle"], number> = { short: 0, long: 1, curly: 2, braids: 3, bun: 4, hijab: 5 };

type Row = [faceWidth: number, jaw: number, chin: number, nose: number, eyeSize: number, eyeColor: string, brow: number, beard: 0 | 1 | 2, outfit: AvatarOutfit, hairVariant: 0 | 1 | 2 | 3, headphones: 0 | 1, earrings: 0 | 1, lip: string];

const LOOKS: Record<string, Row> = {
  atlas: [1.03, 1.1, 1.05, 1.0, 0.98, "#4f7397", 1.15, 0, 0, 1, 0, 0, "#b9705f"],
  kai: [0.97, 0.98, 0.95, 0.92, 1.0, "#2f2a2c", 1.0, 0, 4, 2, 0, 0, "#c08572"],
  malik: [1.02, 1.05, 1.0, 1.15, 1.02, "#3a2416", 1.2, 1, 1, 1, 1, 1, "#7d4638"],
  leo: [1.0, 1.0, 0.98, 1.0, 1.06, "#5b7f4a", 1.05, 0, 1, 0, 1, 0, "#b56d5c"],
  amir: [1.0, 1.08, 1.05, 1.08, 0.98, "#3b2a1e", 1.3, 2, 3, 0, 0, 0, "#9a5a4a"],
  dante: [0.98, 1.0, 1.0, 1.05, 1.0, "#4a3528", 1.1, 1, 2, 1, 0, 1, "#a05e50"],
  hugo: [1.04, 1.06, 1.08, 1.1, 0.94, "#6d8aa3", 1.25, 2, 0, 1, 0, 0, "#b27a6c"],
  ravi: [0.98, 0.98, 0.96, 1.08, 1.0, "#2e2019", 1.15, 0, 3, 0, 0, 0, "#8f5445"],
  noah: [1.0, 0.96, 0.95, 0.96, 1.08, "#4e86b8", 0.95, 0, 2, 3, 0, 0, "#c47d6c"],
  elias: [1.0, 1.04, 1.02, 1.04, 0.98, "#4b3a2a", 1.1, 1, 3, 2, 0, 0, "#98594a"],
  samuel: [1.04, 1.06, 1.04, 1.18, 1.0, "#2a1a12", 1.2, 0, 0, 2, 0, 0, "#6d3c31"],
  jin: [0.96, 0.94, 0.92, 0.9, 1.1, "#3a4a7a", 0.9, 0, 4, 2, 0, 1, "#c58a7a"],
  omar: [1.05, 1.1, 1.08, 1.12, 0.96, "#3d2b1f", 1.3, 2, 0, 0, 0, 0, "#93584a"],
  maya: [0.98, 0.94, 0.94, 1.02, 1.08, "#3a2417", 0.95, 0, 0, 0, 0, 1, "#8a3f45"],
  amina: [0.98, 0.94, 0.94, 0.98, 1.1, "#4a3020", 0.95, 0, 0, 0, 0, 0, "#a8505a"],
  zoe: [0.97, 0.92, 0.92, 0.9, 1.12, "#4f93a8", 0.85, 0, 1, 0, 0, 1, "#d27a82"],
  nia: [1.0, 0.95, 0.94, 1.08, 1.1, "#33200f", 1.0, 0, 1, 0, 1, 1, "#8c3b4f"],
  sofia: [0.98, 0.95, 0.95, 0.96, 1.06, "#5a7a45", 0.9, 0, 0, 1, 0, 1, "#c0585f"],
  hana: [0.96, 0.92, 0.9, 0.88, 1.12, "#2e2a30", 0.85, 0, 4, 3, 0, 0, "#cf7f86"],
  valentina: [1.0, 0.95, 0.95, 1.0, 1.08, "#6b4a2a", 1.0, 0, 2, 0, 0, 1, "#b8434f"],
  iris: [0.99, 0.95, 0.96, 0.98, 1.0, "#6f8fa8", 0.85, 0, 3, 0, 0, 1, "#b5626a"],
  elena: [0.97, 0.93, 0.93, 0.95, 1.04, "#55708c", 0.9, 0, 0, 0, 0, 0, "#c0666c"],
  aya: [0.96, 0.9, 0.88, 0.86, 1.16, "#8a5fd0", 0.8, 0, 1, 2, 1, 0, "#dd7f93"],
  grace: [1.02, 0.97, 0.96, 1.12, 1.06, "#2c1b12", 1.0, 0, 0, 1, 0, 1, "#7a3340"],
  luna: [0.96, 0.92, 0.9, 0.9, 1.12, "#a070ff", 0.8, 0, 4, 3, 0, 1, "#c27aa8"],
  priya: [0.99, 0.94, 0.94, 1.0, 1.1, "#3c2415", 0.95, 0, 2, 1, 0, 1, "#a8484f"],
};

const DEFAULT_ROW: Row = [1, 1, 1, 1, 1, "#3a2a22", 1, 0, 2, 0, 0, 0, "#a86058"];

export function lookFor(avatarId: string): AvatarLook {
  const r = LOOKS[avatarId] ?? DEFAULT_ROW;
  return { faceWidth: r[0], jaw: r[1], chin: r[2], nose: r[3], eyeSize: r[4], eyeColor: r[5], brow: r[6], beard: r[7], outfit: r[8], hairVariant: r[9], headphones: r[10] === 1, earrings: r[11] === 1, lip: r[12] };
}

function rgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  const v = Number.isFinite(n) ? n : 0x888888;
  return [(v >> 16) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255];
}

/** Alles wat de tekenroutine over één personage moet weten, als getallen (uniforms). */
export interface AvatarLookUniforms {
  skin: [number, number, number];
  hair: [number, number, number];
  cloth: [number, number, number];
  accent: [number, number, number];
  eye: [number, number, number];
  lip: [number, number, number];
  /** faceWidth, jaw, chin, nose */
  shape: [number, number, number, number];
  /** eyeSize, brow, beard, female(0/1) */
  face: [number, number, number, number];
  /** hairStyle(0–5), hairVariant, outfit, shoulderWidth */
  style: [number, number, number, number];
  /** glasses, headphones, earrings, reserve */
  acc: [number, number, number, number];
}

export function lookUniforms(avatarId: string): AvatarLookUniforms | null {
  const p = getAvatarPreset(avatarId);
  if (!p) return null;
  const l = lookFor(avatarId);
  const female = p.gender === "vrouw" ? 1 : 0;
  return {
    skin: rgb(p.skin),
    hair: rgb(p.hair),
    cloth: rgb(p.clothing),
    accent: rgb(p.accent),
    eye: rgb(l.eyeColor),
    lip: rgb(l.lip),
    shape: [l.faceWidth, l.jaw, l.chin, l.nose],
    face: [l.eyeSize, l.brow, l.beard, female],
    style: [HAIR_INDEX[p.hairStyle], l.hairVariant, l.outfit, female ? 0.9 : 1.08],
    acc: [p.glasses ? 1 : 0, l.headphones ? 1 : 0, l.earrings ? 1 : 0, 0],
  };
}
