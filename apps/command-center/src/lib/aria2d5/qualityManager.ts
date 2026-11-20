// ARIA 2.5D — automatische kwaliteit. Haalt de computer het doel (60 beelden per seconde) niet, dan
// gaat eerst de scherpte en de fijnheid van het net omlaag en pas daarna de beeldsnelheid (30). De teller zelf wordt
// nooit bijgesteld: die blijft de echte meting.

import type { PerfStats } from "./performanceMonitor";

export type QualityLevel = "hoog" | "midden" | "laag";

export interface QualitySettings {
  /** Hoogste aantal schermpunten per CSS-punt. */
  maxDpr: number;
  /** Doel in beelden per seconde; 0 = zo snel als het scherm ververst. */
  fpsCap: number;
  /** Fijnheid van het net over de afbeelding (kolommen, rijen). */
  grid: readonly [number, number];
}

export const QUALITY: Record<QualityLevel, QualitySettings> = {
  hoog: { maxDpr: 2, fpsCap: 0, grid: [66, 100] },
  midden: { maxDpr: 1, fpsCap: 0, grid: [48, 74] },
  laag: { maxDpr: 1, fpsCap: 30, grid: [36, 56] },
};

const ORDER: QualityLevel[] = ["hoog", "midden", "laag"];
const MIN_SAMPLES = 20;

/** Is dit meetvenster te traag voor het niveau? Het doel is 60 (bij "laag": 30). */
export function tooSlow(level: QualityLevel, s: PerfStats): boolean {
  if (s.samples < MIN_SAMPLES) return false;
  const goal = QUALITY[level].fpsCap || 60;
  return s.fps < goal * 0.8 || s.p95Ms > (1000 / goal) * 2.2;
}

export interface QualityManager {
  level: () => QualityLevel;
  /** Eén meetvenster (±1 seconde). Geeft het nieuwe niveau terug als er gewisseld is, anders null. */
  observe: (s: PerfStats) => QualityLevel | null;
}

/**
 * Twee trage vensters achter elkaar = één stap omlaag. Twaalf ruime vensters achter elkaar (tekenen
 * kost weinig) = één stap terug omhoog. Na elke stap omlaag duurt het twee keer zo lang voor de
 * volgende poging omhoog (hoogstens vier minuten): zo herstelt de kwaliteit na een drukke periode,
 * zonder heen en weer te blijven springen op een computer die het echt niet haalt.
 * De eerste drie vensters na het starten tellen niet mee (het laden van de pagina is geen maatstaf).
 */
export function createQualityManager(start: QualityLevel = "hoog"): QualityManager {
  let level = start, slow = 0, healthy = 0, need = 12, seen = 0;
  return {
    level: () => level,
    observe(s) {
      if (s.samples < MIN_SAMPLES || ++seen <= 3) return null;
      const index = ORDER.indexOf(level);
      if (tooSlow(level, s)) {
        healthy = 0;
        if (++slow >= 2 && index < ORDER.length - 1) {
          slow = 0;
          need = Math.min(240, need * 2);
          level = ORDER[index + 1];
          return level;
        }
        return null;
      }
      slow = 0;
      const goal = QUALITY[level].fpsCap || 60;
      if (s.drawMs < (1000 / goal) * 0.25) healthy++;
      else healthy = 0;
      if (healthy >= need && index > 0) {
        healthy = 0;
        level = ORDER[index - 1];
        return level;
      }
      return null;
    },
  };
}
