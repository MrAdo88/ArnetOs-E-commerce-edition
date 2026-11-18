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

/** Zo lang stil = klaar met praten (B167: was 900 ms; een pauze na "Hey ARIA" vangt de 8 s-stand op). */
export const WAKE_SILENCE_MS = 600;

export function createSegmenter({ threshold = 0.08, silenceMs = WAKE_SILENCE_MS, minSpeechMs = 250, maxMs = 8000 } = {}): Segmenter {
  let speaking = false;
  let startedAt = 0;
  let lastLoud = 0;
  return {
    feed(level, now) {
      const loud = Number.isFinite(level) && level >= threshold;
      if (!speaking) {
        if (loud) {
          speaking = true;
          startedAt = now;
          lastLoud = now;
          return "start";
        }
        return null;
      }
      if (loud) lastLoud = now;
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
    },
  };
}
