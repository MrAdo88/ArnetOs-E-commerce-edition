// Mondvorm uit het echte geluid (B181). De voorgelezen stem gaat door een frequentie-analyse
// (dezelfde AnalyserNode als de KITT-meter). Twee kenmerken bepalen de vorm:
// - het zwaartepunt van 200–3500 Hz: laag bij ronde klinkers ("oe", "oo"), hoger bij "aa", "ie";
// - de sisverhouding (4–8 kHz tegenover 200–3500 Hz): hoog bij "s", "f", "z", wat hoger bij "ie".
// Dit is klankkleur, geen echte herkenning van klanken. Gemeten met Piper-stemmen (docs/ARIA-STEM.md):
// met de stem Ronnie meestal de goede vorm, met andere stemmen minder vaak. De mond gaat alleen
// open op echt geluid; zonder geluid blijft hij dicht (geen nep-lipsync).

export type VisemeKind = "dicht" | "A" | "E" | "O" | "S";

export interface Viseme {
  kind: VisemeKind;
  /** Breedte (1 = normaal, <1 rond, >1 breed). */
  wide: number;
  /** Hoe ver open ten opzichte van de geluidssterkte (0–1). */
  open: number;
}

export const CLOSED: Viseme = { kind: "dicht", wide: 1, open: 0 };

const SHAPES: Record<Exclude<VisemeKind, "dicht">, Viseme> = {
  A: { kind: "A", wide: 1.02, open: 1 },
  E: { kind: "E", wide: 1.32, open: 0.6 },
  O: { kind: "O", wide: 0.68, open: 0.8 },
  S: { kind: "S", wide: 1.15, open: 0.22 },
};

/** Grenzen, afgesteld op echte Piper-spraak (stem Ronnie; zie docs/ARIA-STEM.md §10). */
export const SIBILANT = 0.25;
export const FRONT = 0.05;
export const ROUND_HZ = 760;

/** Vorm uit twee kenmerken (puur, voor de tests). */
export function visemeFromFeatures(centroidHz: number, sibilance: number): Viseme {
  if (!Number.isFinite(centroidHz) || !Number.isFinite(sibilance)) return CLOSED;
  if (sibilance >= SIBILANT) return SHAPES.S;
  if (centroidHz < ROUND_HZ) return SHAPES.O;
  if (sibilance >= FRONT) return SHAPES.E;
  return SHAPES.A;
}

/**
 * Vorm uit de bytes van AnalyserNode.getByteFrequencyData (standaard -100…-30 dB). `null` als er
 * (bijna) niets klinkt.
 */
export function visemeFromSpectrum(data: ArrayLike<number>, sampleRate: number, fftSize: number, minDb = -100, maxDb = -30): Viseme | null {
  const hz = sampleRate / fftSize;
  let vSum = 0;
  let vWeighted = 0;
  let sSum = 0;
  let loudest = 0;
  for (let i = 1; i < data.length; i++) {
    const b = data[i];
    if (b > loudest) loudest = b;
    const f = i * hz;
    // Terug van bytes (dB) naar lineaire sterkte.
    const amp = 10 ** (((b / 255) * (maxDb - minDb) + minDb) / 20);
    if (f >= 200 && f <= 3500) {
      vSum += amp;
      vWeighted += amp * f;
    } else if (f >= 4000 && f <= 8000) sSum += amp;
  }
  // Onder ±-41 dB in de hardste band klinkt er niets dat de moeite waard is.
  if (loudest < 150 || vSum <= 0) return null;
  return visemeFromFeatures(vWeighted / vSum, sSum / vSum);
}

// Wat er nu klinkt, gedeeld tussen het afspelen (voice.ts, pcmPlayer.ts) en de avatar.
let current: Viseme | null = null;
export function setViseme(v: Viseme | null) {
  current = v;
}
export function currentViseme(): Viseme | null {
  return current;
}
