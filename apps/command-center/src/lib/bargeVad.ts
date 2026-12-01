// Vangnetten voor onderbreken op spraakdetectie (B377). Puur rekenwerk, zodat het te testen is.
//
// De spraakdetectie (arnet-vad in de kern) kan ARIA's eigen echo voor spraak houden, vooral vlak na het begin van
// het afspelen, als de echo-onderdrukking van de webweergave nog moet "inregelen". Daarom:
// - in de eerste 0,5 s na het begin van het afspelen telt "spraak" niet;
// - pas na twee stukken "spraak" achter elkaar (±0,2 s) onderbreekt de spraakdetectie;
// - laat ARIA zich in een sessie twee keer binnen 1,5 s na het begin door de spraakdetectie onderbreken, dan gaat
//   de spraakdetectie voor de rest van de sessie uit (waarschijnlijk hoort ze ARIA zelf); de niveaudetector blijft;
// - op Linux (WebKitGTK) staat ze uit zolang niet gemeten is dat de echo-onderdrukking daar werkt.

export const VAD_GUARD_MS = 500;
export const VAD_NEED = 2;
export const VAD_EARLY_MS = 1500;
export const VAD_EARLY_LIMIT = 2;

export interface VadGate {
  /** Antwoord van de detectie voor één stuk; `sinceStartMs` = tijd sinds het begin van het afspelen. `true` = onderbreken. */
  feed(speech: boolean, sinceStartMs: number): boolean;
}

export function createVadGate({ guardMs = VAD_GUARD_MS, need = VAD_NEED }: { guardMs?: number; need?: number } = {}): VadGate {
  let run = 0;
  return {
    feed(speech, sinceStartMs) {
      if (!speech || sinceStartMs < guardMs) {
        run = 0;
        return false;
      }
      run++;
      return run >= need;
    },
  };
}

let early = 0;
let off = false;

/** Onderbreking vastleggen; telt alleen als de spraakdetectie hem opmerkte, vlak na het begin van het afspelen. */
export function noteBargeInterrupt(via: "spraakdetectie" | "geluidsniveau", sinceStartMs: number) {
  if (via !== "spraakdetectie" || sinceStartMs >= VAD_EARLY_MS) return;
  early++;
  if (early >= VAD_EARLY_LIMIT) off = true;
}

/** Spraakdetectie uit voor de rest van deze sessie (zelflerend vangnet). */
export function vadSessionOff(): boolean {
  return off;
}

/** Alleen voor tests: een nieuwe sessie. */
export function resetVadSession() {
  early = 0;
  off = false;
}

/** Reden om de spraakdetectie op dit systeem uit te laten, of `null`. */
export function vadPlatformBlock(ua: string): string | null {
  // WebKitGTK: "(X11; Linux x86_64)" e.d.; Android telt niet (daar draait ARNET Desktop niet).
  if (/\bLinux\b/.test(ua) && !/Android/.test(ua)) return "spraakdetectie uit op Linux: echo-onderdrukking niet bevestigd";
  return null;
}

let queue: Promise<unknown> = Promise.resolve();
/**
 * Alle oproepen naar de spraakdetectie op volgorde: de kern heeft één hulpprogramma, dus een late STOP van het vorige
 * antwoord mag niet ná de BEGIN van het volgende aankomen.
 */
export function serialBarge<T>(call: () => Promise<T>): Promise<T> {
  const next = queue.then(call, call);
  queue = next.catch(() => undefined);
  return next;
}
