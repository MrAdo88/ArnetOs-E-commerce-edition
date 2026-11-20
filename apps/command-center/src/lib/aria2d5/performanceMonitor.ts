// ARIA 2.5D — echte prestatiemeting. Er wordt niets mooier voorgesteld: de cijfers komen uit de
// tijdstempels van de beelden die werkelijk getekend zijn.

export interface PerfStats {
  /** Werkelijk getekende beelden per seconde (0 = nog geen meting). */
  fps: number;
  /** Gemiddelde tijd tussen twee beelden, in milliseconden. */
  frameMs: number;
  /** 95% van de beelden kwam binnen deze tijd. */
  p95Ms: number;
  /** Gemiddelde rekentijd van het tekenen zelf, in milliseconden. */
  drawMs: number;
  /** Aantal keer dat een beeld langer dan 50 ms op zich liet wachten (zichtbare hapering). */
  longFrames: number;
  /** Aantal gemeten beelden in dit venster. */
  samples: number;
  /** Geheugen van de pagina in MB, alleen waar de browser dat betrouwbaar geeft (Chromium); anders null. */
  memoryMb: number | null;
}

export const EMPTY_STATS: PerfStats = { fps: 0, frameMs: 0, p95Ms: 0, drawMs: 0, longFrames: 0, samples: 0, memoryMb: null };

const WINDOW = 240;
const LONG_MS = 50;

export interface PerformanceMonitor {
  /** Meld een getekend beeld: tijdstempel (ms) en hoe lang het tekenen duurde (ms). */
  frame: (timestamp: number, drawMs: number) => void;
  /** Na een pauze: de tijd ertussen telt niet als trage beelden. */
  resume: () => void;
  stats: () => PerfStats;
  reset: () => void;
}

export function createPerformanceMonitor(): PerformanceMonitor {
  const intervals = new Float64Array(WINDOW);
  const draws = new Float64Array(WINDOW);
  let count = 0, cursor = 0, last: number | null = null, long = 0;
  return {
    frame(timestamp, drawMs) {
      if (last !== null && timestamp > last) {
        const d = timestamp - last;
        intervals[cursor] = d;
        draws[cursor] = Number.isFinite(drawMs) ? Math.max(0, drawMs) : 0;
        cursor = (cursor + 1) % WINDOW;
        count = Math.min(WINDOW, count + 1);
        if (d > LONG_MS) long++;
      }
      last = timestamp;
    },
    resume() {
      last = null;
    },
    reset() {
      count = cursor = long = 0;
      last = null;
    },
    stats() {
      if (count === 0) return { ...EMPTY_STATS, longFrames: long, memoryMb: memoryMb() };
      let sum = 0, drawSum = 0;
      const sorted = new Float64Array(count);
      for (let i = 0; i < count; i++) {
        sum += intervals[i];
        drawSum += draws[i];
        sorted[i] = intervals[i];
      }
      sorted.sort();
      const frameMs = sum / count;
      return {
        fps: 1000 / frameMs,
        frameMs,
        p95Ms: sorted[Math.min(count - 1, Math.floor(count * 0.95))],
        drawMs: drawSum / count,
        longFrames: long,
        samples: count,
        memoryMb: memoryMb(),
      };
    },
  };
}

function memoryMb(): number | null {
  const m = (globalThis.performance as (Performance & { memory?: { usedJSHeapSize?: number } }) | undefined)?.memory?.usedJSHeapSize;
  return typeof m === "number" && Number.isFinite(m) && m > 0 ? m / 1048576 : null;
}

// Hoeveel tekenlussen er nu lopen (één per zichtbare 2.5D-avatar; 0 als niets zichtbaar is).
let loops = 0;
export function loopStarted() {
  loops++;
}
export function loopStopped() {
  loops = Math.max(0, loops - 1);
}
export function activeRenderLoops(): number {
  return loops;
}
