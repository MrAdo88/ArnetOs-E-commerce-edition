/**
 * Animatieclips en lipsync voor 3D-avatars (GLB): welke clip bij welke echte toestand hoort, vloeiend
 * overgaan tussen clips, eenmalige gebaren (groeten, wijzen) en mondvormen op tijd (visemes).
 *
 * Alles hier is rekenwerk zonder scherm, zodat het te testen is. Er wordt niets verzonnen: de clip
 * volgt de echte toestand die de app doorgeeft, en de mond volgt echte spraaktijden of echt geluid.
 */
import type { AvatarActivity } from "./avatarAnimator";

/** Eén spoor: de beweging van één bot (verplaatsen, draaien of schalen) in de tijd. */
export interface ClipTrack {
  joint: number;
  path: "t" | "r" | "s";
  times: Float32Array;
  values: Float32Array;
  step: boolean;
}

export interface GlbClip {
  name: string;
  duration: number;
  tracks: ClipTrack[];
}

/** Wat de clips van een model nodig hebben: per bot de rusthouding (t3, q4, s3). */
export interface ClipRig {
  rest: Float32Array;
  clips: readonly GlbClip[];
}

/** Getallen per bot in een houding: 3 verplaatsing, 4 draaiing (quaternion), 3 schaal. */
export const POSE_STRIDE = 10;
const OFFSET = { t: 0, r: 3, s: 7 } as const;
const WIDTH = { t: 3, r: 4, s: 3 } as const;

/** Overgangstijd tussen twee clips (seconden). */
export const CLIP_FADE = 0.35;

function normalizeQuat(out: Float32Array, at: number) {
  const len = Math.hypot(out[at], out[at + 1], out[at + 2], out[at + 3]);
  if (len > 1e-8 && Number.isFinite(len)) { out[at] /= len; out[at + 1] /= len; out[at + 2] /= len; out[at + 3] /= len; }
  else { out[at] = 0; out[at + 1] = 0; out[at + 2] = 0; out[at + 3] = 1; }
}

/** Zet de houding van een clip op tijdstip `time` in `out` (begint bij de rusthouding). */
export function sampleClip(rig: ClipRig, clip: GlbClip, time: number, loop: boolean, out: Float32Array): Float32Array {
  out.set(rig.rest);
  const d = clip.duration;
  let t = Number.isFinite(time) ? Math.max(0, time) : 0;
  if (d > 0) t = loop ? t % d : Math.min(t, d); else t = 0;
  for (const track of clip.tracks) {
    const n = track.times.length, w = WIDTH[track.path], at = track.joint * POSE_STRIDE + OFFSET[track.path];
    if (n === 0 || at + w > out.length) continue;
    // Laatste sleutel op of vóór t (binair zoeken).
    let lo = 0, hi = n - 1;
    while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (track.times[mid] <= t) lo = mid; else hi = mid - 1; }
    const next = Math.min(lo + 1, n - 1);
    const span = track.times[next] - track.times[lo];
    const f = track.step || span <= 0 || t <= track.times[lo] ? 0 : Math.min(1, (t - track.times[lo]) / span);
    const a = lo * w, b = next * w;
    if (track.path === "r") {
      // Kortste weg tussen twee draaiingen.
      let dot = 0;
      for (let i = 0; i < 4; i++) dot += track.values[a + i] * track.values[b + i];
      const sign = dot < 0 ? -1 : 1;
      for (let i = 0; i < 4; i++) out[at + i] = track.values[a + i] * (1 - f) + track.values[b + i] * f * sign;
      normalizeQuat(out, at);
    } else {
      for (let i = 0; i < w; i++) out[at + i] = track.values[a + i] * (1 - f) + track.values[b + i] * f;
    }
  }
  return out;
}

/** Mengt twee houdingen: 0 = helemaal `a`, 1 = helemaal `b`. */
export function blendPoses(a: Float32Array, b: Float32Array, weight: number, out: Float32Array): Float32Array {
  const w = Number.isFinite(weight) ? Math.max(0, Math.min(1, weight)) : 1;
  for (let k = 0; k + POSE_STRIDE <= out.length; k += POSE_STRIDE) {
    for (let i = 0; i < 3; i++) out[k + i] = a[k + i] * (1 - w) + b[k + i] * w;
    let dot = 0;
    for (let i = 3; i < 7; i++) dot += a[k + i] * b[k + i];
    const sign = dot < 0 ? -1 : 1;
    for (let i = 3; i < 7; i++) out[k + i] = a[k + i] * (1 - w) + b[k + i] * w * sign;
    normalizeQuat(out, k + 3);
    for (let i = 7; i < 10; i++) out[k + i] = a[k + i] * (1 - w) + b[k + i] * w;
  }
  return out;
}

// ---------------------------------------------------------------- toestand → clip
/** Eenmalige gebaren. Alleen afspelen als de app er echt om vraagt (bijv. ARIA wijst iets aan). */
export type AvatarGesture = "groet" | "wijs_links" | "wijs_rechts" | "wijs_omhoog";

/** Een gebaar met een volgnummer: een nieuw nummer speelt hetzelfde gebaar opnieuw af. */
export interface GestureRequest {
  name: AvatarGesture;
  id: number;
}

const key = (name: string) => name.toLowerCase().replace(/[^a-z0-9]/g, "");

/** Clipnamen per toestand, in volgorde van voorkeur (hoofdletters, spaties en streepjes tellen niet). */
const ACTIVITY_CLIPS: Record<AvatarActivity, readonly string[]> = {
  rust: ["idle"],
  neutraal: ["idle"],
  gepauzeerd: ["idle"],
  wacht: ["waiting", "listening", "idle"],
  luistert: ["listening", "idle"],
  denkt: ["thinking", "idle"],
  spreekt: ["speaking", "talking", "idle"],
  bezig: ["working", "thinking", "idle"],
  voltooid: ["happy", "success", "idle"],
  fout: ["confused", "error", "idle"],
};

const GESTURE_CLIPS: Record<AvatarGesture, readonly string[]> = {
  groet: ["greeting", "wave"],
  wijs_links: ["pointleft"],
  wijs_rechts: ["pointright"],
  wijs_omhoog: ["pointup"],
};

function find(clips: readonly GlbClip[], names: readonly string[]): GlbClip | null {
  for (const name of names) {
    const hit = clips.find((c) => key(c.name) === name);
    if (hit) return hit;
  }
  return null;
}

/** De clip voor deze toestand, of null als het model er geen heeft (dan blijft de rusthouding). */
export function clipForActivity(clips: readonly GlbClip[], activity: AvatarActivity): GlbClip | null {
  return find(clips, ACTIVITY_CLIPS[activity] ?? ACTIVITY_CLIPS.rust);
}

export function clipForGesture(clips: readonly GlbClip[], gesture: AvatarGesture): GlbClip | null {
  return find(clips, GESTURE_CLIPS[gesture] ?? []);
}

export interface ClipController {
  /**
   * Houding van alle botten voor dit moment, of null als het model geen clips heeft.
   * `moving` false = stilstaand eerste beeld van de clip (minder beweging).
   */
  step: (activity: AvatarActivity, now: number, gesture?: GestureRequest | null, moving?: boolean) => Float32Array | null;
  /** Naam van de clip die nu speelt (voor tests en controle). */
  current: () => string | null;
}

/**
 * Speelt de clip die bij de toestand hoort en gaat vloeiend over bij een wissel. Bij snelle wissels
 * begint de overgang steeds vanaf de houding van dat moment: er is nooit een wachtrij die kan groeien.
 */
export function createClipController(rig: ClipRig): ClipController {
  const size = rig.rest.length;
  const from = new Float32Array(rig.rest), target = new Float32Array(size), out = new Float32Array(rig.rest);
  let clip: GlbClip | null = null, loop = true, startedAt = 0, fadeAt = -Infinity, started = false;
  let gestureId: number | null = null, gestureClip: GlbClip | null = null, gestureEnd = -Infinity;

  return {
    current: () => clip?.name ?? null,
    step(activity, now, gesture, moving = true) {
      if (rig.clips.length === 0) return null;
      const t = Number.isFinite(now) ? now : 0;
      if (gesture && gesture.id !== gestureId) {
        gestureId = gesture.id;
        gestureClip = clipForGesture(rig.clips, gesture.name);
        gestureEnd = gestureClip ? t + gestureClip.duration : -Infinity;
      }
      const inGesture = gestureClip !== null && t < gestureEnd && moving;
      const wanted = inGesture ? gestureClip : clipForActivity(rig.clips, activity);
      if (!moving) {
        clip = wanted; loop = true; startedAt = t; fadeAt = -Infinity; started = true;
        if (wanted) sampleClip(rig, wanted, 0, true, out); else out.set(rig.rest);
        return out;
      }
      if (!started || wanted !== clip) {
        // Overgang vanaf de houding van nu (het eerste beeld begint zonder overgang).
        from.set(out);
        fadeAt = started ? t : -Infinity;
        clip = wanted; loop = !inGesture; startedAt = t; started = true;
      }
      if (clip) sampleClip(rig, clip, t - startedAt, loop, target); else target.set(rig.rest);
      const w = (t - fadeAt) / CLIP_FADE;
      if (w >= 1) out.set(target);
      else blendPoses(from, target, w * w * (3 - 2 * w), out);
      return out;
    },
  };
}

// ---------------------------------------------------------------- lipsync op tijd (visemes)
/** Mondvormen die elk 3D-model moet hebben (shape keys viseme_A/E/O/U/M). */
export type Viseme = "A" | "E" | "O" | "U" | "M";
export type VisemeWeights = Partial<Record<"viseme_A" | "viseme_E" | "viseme_O" | "viseme_U" | "viseme_M", number>>;

/** Eén moment in de spraak: vanaf `time` (seconden) deze mondvorm; "rust" = mond dicht. */
export interface VisemeCue {
  time: number;
  viseme: Viseme | "rust";
  weight?: number;
}

const MAX_CUES = 5000;
const VISEME_FADE = 0.07;

/**
 * Maakt van getimede mondvormen (van een spraakmotor) een functie die op elk tijdstip de gewichten
 * geeft. Vóór de eerste en na de laatste aanwijzing is de mond dicht. Overgangen duren 70 ms.
 */
export function visemeTrack(cues: readonly VisemeCue[], end?: number): (time: number) => VisemeWeights {
  const list = cues
    .filter((c) => Number.isFinite(c.time) && c.time >= 0)
    .slice(0, MAX_CUES)
    .map((c) => ({ time: c.time, viseme: c.viseme, weight: Math.max(0, Math.min(1, Number.isFinite(c.weight ?? 1) ? (c.weight ?? 1) : 1)) }))
    .sort((a, b) => a.time - b.time);
  const stop = end !== undefined && Number.isFinite(end) ? end : list.length ? list[list.length - 1].time + 0.25 : 0;
  const weightsOf = (i: number): VisemeWeights => {
    const c = list[i];
    return !c || c.viseme === "rust" ? {} : { ["viseme_" + c.viseme]: c.weight };
  };
  return (time) => {
    if (!Number.isFinite(time) || list.length === 0 || time < list[0].time || time >= stop) return {};
    let lo = 0, hi = list.length - 1;
    while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (list[mid].time <= time) lo = mid; else hi = mid - 1; }
    const now = weightsOf(lo), before = weightsOf(lo - 1);
    const f = Math.min(1, (time - list[lo].time) / VISEME_FADE);
    const out: Record<string, number> = {};
    if (f < 1) for (const k of Object.keys(before)) out[k] = (before as Record<string, number>)[k] * (1 - f);
    for (const k of Object.keys(now)) out[k] = (out[k] ?? 0) + (now as Record<string, number>)[k] * f;
    return out as VisemeWeights;
  };
}
