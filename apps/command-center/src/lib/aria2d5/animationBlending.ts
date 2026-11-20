// ARIA 2.5D — rekenhulpen voor vloeiende overgangen (B228).
// Alles hier is tijdgebaseerd: dezelfde beweging op 30, 60 of 120 beelden per seconde.

export const clamp = (v: number, lo: number, hi: number) => (Number.isFinite(v) ? Math.max(lo, Math.min(hi, v)) : lo);
export const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export function smoothstep(a: number, b: number, x: number): number {
  const t = clamp((x - a) / (b - a || 1), 0, 1);
  return t * t * (3 - 2 * t);
}

/** Na een pauze (venster verborgen) nooit een sprong: een stap telt hoogstens 0,1 seconde. */
export const MAX_DT = 0.1;

export function safeDt(previous: number | null, now: number, first = 1 / 60): number {
  if (previous === null || !Number.isFinite(now) || !Number.isFinite(previous)) return first;
  return clamp(now - previous, 0, MAX_DT);
}

/** Schuift `current` naar `target`; `rate` per seconde. Onafhankelijk van de beeldsnelheid. */
export function approach(current: number, target: number, rate: number, dt: number): number {
  return current + (target - current) * (1 - Math.exp(-rate * dt));
}

export interface Spring {
  x: number;
  v: number;
}

/**
 * Gedempte veer naar `target`. `zeta` 1 = zonder doorschieten, lager = lichte nazwaai (haar, hand).
 * In kleine deelstappen gerekend, zodat de uitkomst bij elke beeldsnelheid vrijwel gelijk en stabiel is.
 */
export function springStep(s: Spring, target: number, stiffness: number, zeta: number, dt: number): void {
  const damping = 2 * Math.sqrt(stiffness) * zeta;
  let left = clamp(dt, 0, MAX_DT);
  while (left > 1e-6) {
    const h = Math.min(left, 1 / 240);
    s.v += (stiffness * (target - s.x) - damping * s.v) * h;
    s.x += s.v * h;
    left -= h;
  }
  if (!Number.isFinite(s.x) || !Number.isFinite(s.v)) {
    s.x = target;
    s.v = 0;
  }
}
