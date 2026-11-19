// ARNET Avatar Collection — animatie-engine (fase 3D).
// Een avatar "leeft": ademen, knipperen, rondkijken, hoofdbewegingen, gezichtsuitdrukkingen en een
// mond die meebeweegt met ECHT geluid. De bron is altijd de echte toestand van ARIA of een agent
// (luistert, denkt, spreekt, bezig, klaar, fout, wacht op jou); er wordt geen activiteit verzonnen.
// Elke waarde schuift vloeiend naar zijn doel (geen sprongen) en is altijd eindig en begrensd.

import type { Viseme } from "./viseme";

export type AvatarActivity = "rust" | "luistert" | "denkt" | "spreekt" | "bezig" | "voltooid" | "fout" | "wacht" | "gepauzeerd" | "neutraal";

export interface AvatarPose {
  /** Hoofd: draaien (links/rechts), knikken (op/neer), kantelen. Radialen. */
  headYaw: number;
  headPitch: number;
  headRoll: number;
  /** Hele lichaam op en neer (meter) en ademhaling (0–1). */
  bob: number;
  breath: number;
  shoulder: number;
  /** Ogen: 0 open … 1 dicht; kijkrichting −1…1; samenknijpen 0–1. */
  blink: number;
  gazeX: number;
  gazeY: number;
  squint: number;
  /** Wenkbrauwen: omhoog/omlaag per kant (−1…1) en schuin (−1 bezorgd … 1 geconcentreerd). */
  browL: number;
  browR: number;
  browTilt: number;
  /** Mond: open 0–1, breed 0.6–1.4, glimlach −1…1. */
  mouthOpen: number;
  mouthWide: number;
  smile: number;
  /** Lichtrand in de accentkleur (0–1), bijv. bij "wacht op jou". */
  glow: number;
}

export const REST_POSE: Readonly<AvatarPose> = Object.freeze({
  headYaw: 0, headPitch: 0, headRoll: 0, bob: 0, breath: 0, shoulder: 0, blink: 0, gazeX: 0, gazeY: 0, squint: 0,
  browL: 0, browR: 0, browTilt: 0, mouthOpen: 0, mouthWide: 1, smile: 0.3, glow: 0,
});

const LIMITS: Record<keyof AvatarPose, [number, number]> = {
  headYaw: [-0.45, 0.45], headPitch: [-0.3, 0.3], headRoll: [-0.25, 0.25], bob: [-0.05, 0.05], breath: [0, 1], shoulder: [-0.04, 0.06],
  blink: [0, 1], gazeX: [-1, 1], gazeY: [-1, 1], squint: [0, 1], browL: [-1, 1], browR: [-1, 1], browTilt: [-1, 1],
  mouthOpen: [0, 1], mouthWide: [0.6, 1.4], smile: [-1, 1], glow: [0, 1],
};
const KEYS = Object.keys(LIMITS) as (keyof AvatarPose)[];

/** Hoe snel elk kanaal naar zijn doel beweegt (per seconde). Mond en ogen snel, houding rustig. */
const RATE: Record<keyof AvatarPose, number> = {
  headYaw: 5, headPitch: 5, headRoll: 4, bob: 6, breath: 8, shoulder: 5, blink: 60, gazeX: 16, gazeY: 16, squint: 8,
  browL: 9, browR: 9, browTilt: 7, mouthOpen: 26, mouthWide: 18, smile: 7, glow: 4,
};

function clampTo(key: keyof AvatarPose, v: number): number {
  const [lo, hi] = LIMITS[key];
  if (!Number.isFinite(v)) return REST_POSE[key];
  return Math.max(lo, Math.min(hi, v));
}

/** Maakt elke pose veilig om te tekenen: eindig en binnen de grenzen. */
export function sanitizePose(p: Partial<AvatarPose>): AvatarPose {
  const out = { ...REST_POSE } as AvatarPose;
  for (const k of KEYS) out[k] = clampTo(k, p[k] ?? REST_POSE[k]);
  return out;
}

function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function seedFor(id: string): number {
  let h = 2166136261;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 16777619);
  return h >>> 0;
}

/** Eén knipper: snel dicht (60 ms), even dicht, rustiger open (110 ms). `age` = seconden sinds de start. */
export function blinkCurve(age: number): number {
  if (!Number.isFinite(age) || age < 0 || age > 0.2) return 0;
  if (age < 0.06) return age / 0.06;
  if (age < 0.09) return 1;
  return 1 - (age - 0.09) / 0.11;
}

/**
 * Het doel waar de avatar naartoe beweegt voor een activiteit, op tijdstip `t` (seconden).
 * `audio` = echte geluidssterkte 0–1 van de stem, of null als er geen geluid gemeten wordt:
 * zonder geluid blijft de mond dicht (geen nep-lipsync).
 */
export function targetPose(activity: AvatarActivity, t: number, audio: number | null, phase = 0, viseme: Viseme | null = null): AvatarPose {
  const time = Number.isFinite(t) ? t : 0;
  const s = (f: number, o = 0) => Math.sin(time * f + phase + o);
  const p: AvatarPose = { ...REST_POSE };
  if (activity === "gepauzeerd" || activity === "neutraal") return p;
  // Ademen hoort bij elke levende toestand.
  p.breath = 0.5 + 0.5 * s(1.45);
  p.shoulder = 0.006 * s(1.45);
  p.bob = 0.004 * s(1.45, 0.6);
  switch (activity) {
    case "rust":
      p.headYaw = 0.07 * s(0.37);
      p.headPitch = 0.02 * s(0.29, 1.3);
      p.headRoll = 0.02 * s(0.23, 2.1);
      p.smile = 0.34;
      break;
    case "luistert":
      p.headRoll = 0.09 + 0.01 * s(0.5);
      p.headPitch = 0.05 + 0.035 * Math.max(0, s(1.9)) ** 6; // af en toe een knikje
      p.headYaw = 0.03 * s(0.4);
      p.browL = p.browR = 0.35;
      p.smile = 0.22;
      break;
    case "denkt":
      p.headYaw = -0.13 + 0.02 * s(0.5);
      p.headRoll = -0.06;
      p.headPitch = -0.04;
      p.gazeX = -0.55 + 0.12 * s(0.7);
      p.gazeY = 0.55;
      p.browL = 0.55;
      p.browR = -0.1;
      p.browTilt = 0.2;
      p.smile = -0.04;
      p.mouthWide = 0.86;
      break;
    case "spreekt": {
      const level = audio === null || !Number.isFinite(audio) ? 0 : Math.max(0, Math.min(1, audio));
      // Mondvorm (B183): uit de klankkleur van het echte geluid als die er is; anders alleen open/dicht
      // op de sterkte. Zonder geluid geen beweging.
      const v = viseme && level > 0 ? viseme : null;
      p.mouthOpen = Math.min(1, level * 1.7 * (v ? v.open : 1));
      p.mouthWide = v ? v.wide : 1;
      p.headYaw = 0.05 * s(0.9);
      p.headPitch = 0.02 * s(1.7) + 0.05 * level;
      p.headRoll = 0.025 * s(0.6, 1.0);
      p.browL = p.browR = 0.15 + 0.5 * level;
      p.smile = 0.2;
      break;
    }
    case "bezig":
      p.headPitch = -0.09;
      p.headYaw = 0.05 * s(0.8);
      p.gazeY = -0.45;
      p.gazeX = 0.5 * s(1.3);
      p.browTilt = 0.28;
      p.browL = p.browR = -0.12;
      p.squint = 0.12;
      p.smile = 0.05;
      break;
    case "voltooid":
      p.smile = 0.95;
      p.squint = 0.32;
      p.browL = p.browR = 0.5;
      p.headPitch = 0.07 * s(2.6);
      p.headRoll = 0.04 * s(1.3);
      p.glow = 0.55 + 0.25 * s(2.2);
      break;
    case "fout":
      p.browTilt = -0.75;
      p.browL = p.browR = 0.25;
      p.smile = -0.38;
      p.mouthWide = 0.9;
      p.headRoll = 0.07;
      p.headPitch = -0.03;
      p.headYaw = 0.025 * s(2.4);
      break;
    case "wacht":
      p.browL = p.browR = 0.62;
      p.headRoll = 0.11 + 0.015 * s(0.8);
      p.headPitch = 0.03 + 0.03 * Math.max(0, s(1.4)) ** 8;
      p.smile = 0.14;
      p.glow = 0.5 + 0.5 * s(2.0);
      break;
  }
  return sanitizePose(p);
}

export interface AvatarAnimator {
  /** Volgende pose. `now` in seconden (oplopend); `moving` false = rustpose zonder beweging. */
  step: (activity: AvatarActivity, now: number, audio: number | null, moving?: boolean, viseme?: Viseme | null) => AvatarPose;
  /** Meteen terug naar de rustpose (bijv. bij "minder beweging"). */
  reset: () => void;
}

/** Een animator per avatar; `seed` zorgt dat avatars niet synchroon knipperen of kijken. */
export function createAnimator(seed: number): AvatarAnimator {
  const rnd = mulberry32(seed || 1);
  const phase = rnd() * Math.PI * 2;
  let pose: AvatarPose = { ...REST_POSE };
  let last: number | null = null;
  let blinkAt = 1.2 + rnd() * 3;
  let saccadeAt = 0.8 + rnd() * 2;
  let lookX = 0, lookY = 0;

  return {
    reset() {
      pose = { ...REST_POSE };
      last = null;
    },
    step(activity, now, audio, moving = true, viseme = null) {
      const t = Number.isFinite(now) ? now : 0;
      if (!moving || activity === "gepauzeerd" || activity === "neutraal") {
        pose = { ...REST_POSE };
        last = t;
        return { ...pose };
      }
      // dt begrensd: na een pauze (tabblad verborgen) geen sprong, maar rustig bijtrekken.
      const dt = last === null ? 1 / 30 : Math.max(0, Math.min(0.1, t - last));
      last = t;
      const target = targetPose(activity, t, audio, phase, viseme);

      if (t >= saccadeAt) {
        lookX = (rnd() - 0.5) * 0.5;
        lookY = (rnd() - 0.5) * 0.3;
        saccadeAt = t + 1.1 + rnd() * 2.6;
      }
      // Kleine oogbewegingen bovenop de kijkrichting van de activiteit; bij luisteren/wachten kijkt hij je aan.
      const attentive = activity === "luistert" || activity === "wacht" || activity === "spreekt";
      target.gazeX = clampTo("gazeX", target.gazeX + lookX * (attentive ? 0.25 : 1));
      target.gazeY = clampTo("gazeY", target.gazeY + lookY * (attentive ? 0.25 : 1));

      if (t >= blinkAt + 0.2) blinkAt = t + 2.2 + rnd() * 3.8;
      const blink = blinkCurve(t - blinkAt);

      for (const k of KEYS) {
        if (k === "blink") continue;
        const a = 1 - Math.exp(-RATE[k] * dt);
        pose[k] = clampTo(k, pose[k] + (target[k] - pose[k]) * a);
      }
      // Lachen knijpt de ogen iets dicht; knipperen gaat er altijd overheen.
      pose.blink = clampTo("blink", Math.max(blink, pose.squint * 0.45));
      return { ...pose };
    },
  };
}

/** Koppeling van de bestaande agenttoestand (rust/bezig/wacht/fout/…) naar een activiteit. */
export function activityFromMotion(motion: string | null | undefined): AvatarActivity {
  switch (motion) {
    case "rust": case "bezig": case "wacht": case "fout": case "voltooid": case "gepauzeerd":
    case "luistert": case "denkt": case "spreekt":
      return motion;
    default:
      return "neutraal";
  }
}
