// Meeschrijvende spraakherkenning (B183). Whisper herkent pas als het hele stuk geluid er is. Om
// niet na het loslaten alles in één keer te hoeven herkennen, knippen we de opname bij een
// natuurlijke pauze (adem, komma) en laten we dat stuk al herkennen terwijl je doorpraat. Na het
// loslaten hoeft alleen het laatste stukje nog. Lukt een stuk niet, dan valt alles terug op de
// gewone herkenning van de hele opname: liever iets later dan een half verstane vraag.

export interface PauseCutter {
  /** Eén meting (niveau 0–1, tijd in ms sinds het begin van de opname). Geeft het knippunt (ms) of null. */
  feed(level: number, atMs: number): number | null;
}

export function createPauseCutter({ threshold = 0.08, pauseMs = 350, minSegMs = 1500 } = {}): PauseCutter {
  let segStart = 0;
  let spoke = false;
  let quietSince = -1;
  return {
    feed(level, at) {
      const loud = Number.isFinite(level) && level >= threshold;
      if (loud) {
        spoke = true;
        quietSince = -1;
        return null;
      }
      if (quietSince < 0) quietSince = at;
      // Knippen midden in een pauze, na genoeg gesproken tekst in dit stuk.
      if (spoke && at - quietSince >= pauseMs && quietSince - segStart >= minSegMs) {
        const cut = quietSince + pauseMs / 2;
        segStart = cut;
        spoke = false;
        return cut;
      }
      return null;
    },
  };
}

/** Zelfde grens als de kern (spraak.rs SILENT_PEAK). */
const QUIET = 400;

/** Hardste sample van een WAV (16 bit, kop van 44 bytes). */
export function wavPeak(wav: Uint8Array): number {
  const n = Math.floor((wav.length - 44) / 2);
  if (n <= 0) return 0;
  const dv = new DataView(wav.buffer, wav.byteOffset + 44, n * 2);
  let peak = 0;
  for (let i = 0; i < n; i++) peak = Math.max(peak, Math.abs(dv.getInt16(i * 2, true)));
  return peak;
}

export interface LiveTranscriber {
  /** Stuk tot `atSec` laten herkennen (op de achtergrond). */
  cut(atSec: number): void;
  /** Aantal stukken dat al onderweg of klaar is. */
  parts(): number;
  /** Tekst van de klare stukken tot nu toe (voor de voorlopige weergave). */
  sofar(): string;
  /**
   * Alles afronden: wacht op de stukken en herkent het laatste stukje. Geeft null als er niets geknipt
   * is of een stuk mislukte (dan de hele opname gewoon herkennen).
   */
  finish(): Promise<string | null>;
}

export function createLiveTranscriber(
  transcribe: (wav: Uint8Array) => Promise<string>,
  slice: (fromSec: number, toSec?: number) => Uint8Array,
  onText: (sofar: string) => void = () => undefined,
): LiveTranscriber {
  let last = 0;
  const texts: (string | null | undefined)[] = [];
  const jobs: Promise<void>[] = [];
  const sofar = () => texts.filter((t): t is string => typeof t === "string" && !!t.trim()).map((t) => t.trim()).join(" ");
  return {
    cut(at) {
      if (at <= last + 0.3) return;
      const i = texts.length;
      texts.push(undefined);
      const wav = slice(last, at);
      last = at;
      jobs.push(
        transcribe(wav).then(
          (t) => {
            texts[i] = t;
            onText(sofar());
          },
          () => {
            texts[i] = null;
          },
        ),
      );
    },
    parts: () => texts.length,
    sofar,
    async finish() {
      if (texts.length === 0) return null;
      const tail = slice(last);
      await Promise.all(jobs);
      if (texts.some((t) => t === null)) return null;
      let end = "";
      try {
        end = await transcribe(tail);
      } catch {
        // Laatste stukje zonder spraak (alleen stilte na de laatste pauze) is geen fout; wel geluid
        // en toch mislukt: dan de hele opname opnieuw, zodat er geen woorden wegvallen.
        if (wavPeak(tail) >= QUIET) return null;
      }
      return [sofar(), end.trim()].filter(Boolean).join(" ");
    },
  };
}
