// ARIA Computer Control, fase B (B127): "Hey ARIA" handsfree.
//
// Alles lokaal: de microfoon luistert alleen als jij "Hey ARIA" aanzet (knop, elke keer opnieuw; niet
// bewaard), stukjes spraak worden op deze computer met Whisper omgezet, en alleen een zin die met
// "Hey ARIA" begint (of de zin direct daarna) wordt een opdracht. Geluid wordt nergens bewaard.
// Na 10 minuten zonder opdracht gaat het luisteren vanzelf uit.

/** Zo lang mag "Hey ARIA" aan blijven zonder opdracht. */
export const WAKE_IDLE_MS = 10 * 60 * 1000;
/** Na alleen "Hey ARIA" wacht ARIA zo lang op de opdracht. */
export const WAKE_ARMED_MS = 8000;

const norm = (s: string) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .replace(/[^\p{L}\p{N}' ]/gu, " ")
    .replace(/\s+/g, " ")
    .trim();

// Whisper schrijft "ARIA" soms anders ("Aria", "Area", "Arya", "Ariah").
const NAME = "(?:aria|arya|ariah|area|aira)";
const WAKE = new RegExp(`^(?:(?:hey|hee|he|hi|hoi|hallo|ok|oke|okay)\\s+)${NAME}\\b\\s*(.*)$`);

/** Begint de zin met "Hey ARIA"? Geeft de rest (de opdracht), of null als het geen wekwoord is. */
export function parseWake(text: string): { rest: string } | null {
  const m = norm(text).match(WAKE);
  return m ? { rest: m[1].trim() } : null;
}

/**
 * Spraak in stukjes knippen op basis van het geluidsniveau (0–1): "start" als er gesproken wordt,
 * "end" na een korte stilte of als het te lang duurt. Puur rekenwerk, zodat het te testen is.
 */
export interface Segmenter {
  feed(level: number, nowMs: number): "start" | "end" | null;
  reset(): void;
}

/** Zo lang stil = klaar met praten (B177: was 900 ms; een pauze na "Hey ARIA" vangt de 8 s-stand op). */
export const WAKE_SILENCE_MS = 600;

/** Instellingen van `createSegmenter`. */
export interface SegmenterOptions {
  threshold?: number;
  silenceMs?: number;
  minSpeechMs?: number;
  maxMs?: number;
  /**
   * Alleen de stem van de spreker volgen, niet het achtergrondgeluid (gesprek met ARIA; founder 22-11).
   * De grens past zich dan aan: (1) aan het constante geluid in de ruimte (ventilator, zacht gepraat op tv),
   * (2) aan het hardste achtergrondgeluid van de laatste seconden (spreken begint pas bij iets dat duidelijk
   * harder is), en (3) aan je eigen stem (wat veel zachter is dan jij, telt als stilte, zodat je vraag
   * afgaat zodra jij stopt, ook als de tv doorpraat). Het is geen stemherkenning: iemand die even hard en
   * even dichtbij praat als jij, hoort ARIA nog steeds.
   */
  focus?: boolean;
}

/** Venster (ms) waarover het achtergrondgeluid wordt geschat. */
const FOCUS_WINDOW_MS = 2000;
/** Zo lang (ms) doet een geluid er nog niet toe als "achtergrond": een stem zwelt in die tijd aan. */
const FOCUS_ONSET_MS = 250;
/** Achtergrondpieken tellen alleen uit de laatste seconde: wie meteen begint te praten, wordt snel gehoord. */
const FOCUS_BACKDROP_MS = 1000;
/** Wat zo hard is, telt altijd als de spreker (dichtbij de microfoon), wat de achtergrond ook deed. */
const FOCUS_ALWAYS = 0.5;
/** Eerste moment na het openen van de microfoon: de achtergrond is nog onbekend, alleen duidelijk hard geluid telt. */
const FOCUS_LEARN_MS = 400;
/** Tijdens praten telt alles onder dit deel van je eigen stem als stilte. */
const FOCUS_VOICE_PART = 0.4;

export function createSegmenter({ threshold = 0.08, silenceMs = WAKE_SILENCE_MS, minSpeechMs = 250, maxMs = 8000, focus = false }: SegmenterOptions = {}): Segmenter {
  let speaking = false;
  let startedAt = 0;
  let lastLoud = 0;
  // Alleen bij `focus`: recente niveaus (tijd, niveau) en het hardste van deze vraag.
  let recent: [number, number][] = [];
  let voicePeak = 0;
  let firstAt: number | null = null;
  /** Grens waarboven geluid als "de spreker" telt. Zonder `focus`: de vaste grens. */
  const limit = (level: number, now: number): number => {
    if (!focus) return threshold;
    if (firstAt === null) firstAt = now;
    recent.push([now, level]);
    while (recent.length > 1 && now - recent[0][0] > FOCUS_WINDOW_MS) recent.shift();
    // Het zachtste moment van de laatste seconden = het constante geluid in de ruimte (ook tijdens praten:
    // tussen woorden zakt het niveau terug naar de ruimte).
    let floor = Infinity;
    let backdrop = 0;
    for (const [t, l] of recent) {
      if (l < floor) floor = l;
      // Het hardste van vóór de laatste kwart seconde = wat de achtergrond af en toe haalt.
      if (!speaking && now - t >= FOCUS_ONSET_MS && now - t <= FOCUS_BACKDROP_MS && l > backdrop) backdrop = l;
    }
    if (speaking) {
      // Tijdens praten: wat ruim onder je eigen stem blijft, is stilte.
      return Math.max(threshold, Math.min(FOCUS_ALWAYS, floor * 1.6 + 0.03), voicePeak * FOCUS_VOICE_PART);
    }
    if (now - firstAt < FOCUS_LEARN_MS) return FOCUS_ALWAYS;
    // Beginnen: duidelijk harder dan de ruimte én dan wat de achtergrond net nog haalde.
    return Math.max(threshold, Math.min(FOCUS_ALWAYS, Math.max(floor * 2 + 0.04, backdrop * 1.4)));
  };
  return {
    feed(level, now) {
      const valid = Number.isFinite(level);
      const loud = valid && level >= limit(valid ? level : 0, now);
      if (!speaking) {
        if (loud) {
          speaking = true;
          startedAt = now;
          lastLoud = now;
          voicePeak = level;
          return "start";
        }
        return null;
      }
      // Eén harde uitschieter (kuch, klap) bepaalt niet de rest van de vraag: de piek zakt langzaam terug.
      voicePeak *= 0.997;
      if (loud) {
        lastLoud = now;
        if (level > voicePeak) voicePeak = level;
      }
      const long = now - startedAt >= maxMs;
      const quiet = now - lastLoud >= silenceMs && lastLoud - startedAt >= minSpeechMs;
      if (long || quiet) {
        speaking = false;
        return "end";
      }
      // Alleen een tik (korter dan minSpeechMs) gevolgd door stilte: opnieuw beginnen zonder "end".
      if (now - lastLoud >= silenceMs) {
        speaking = false;
      }
      return null;
    },
    reset() {
      speaking = false;
      recent = [];
      voicePeak = 0;
      firstAt = null;
    },
  };
}
