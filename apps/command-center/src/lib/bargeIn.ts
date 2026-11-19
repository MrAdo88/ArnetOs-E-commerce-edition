// Onderbreken met je stem (B182). Terwijl ARIA spreekt luistert de microfoon mee (met de
// echo-onderdrukking van het systeem aan). Wat de microfoon dan hoort is meestal ARIA zelf (echo uit
// de luidsprekers). Deze detector leert hoeveel van ARIA's eigen geluid in de microfoon terugkomt
// ("koppeling") en onderbreekt pas als de microfoon duidelijk méér hoort dan die echo, een tijdje
// achter elkaar: dan praat er iemand doorheen. Puur rekenwerk, zodat het te testen is.

export interface BargeInDetector {
  /** Eén meting: microfoonniveau en afspeelniveau (0–1). `true` = onderbreken. */
  feed(mic: number, play: number, nowMs: number): boolean;
  reset(): void;
  /** Geleerde echo-koppeling (microfoon ÷ afspelen); voor de diagnose. */
  coupling(): number;
}

export interface BargeInOptions {
  /** Onder dit niveau is het geen spraak (zelfde orde als de wekwoord-knipper). */
  floor?: number;
  /** Zoveel keer harder dan de verwachte echo moet de microfoon zijn. */
  margin?: number;
  /** Zo lang achter elkaar (ms) voordat het telt; korte tikken en klappen tellen niet. */
  holdMs?: number;
  /** Korte dipjes binnen een woord (ms) breken het vasthouden niet af. */
  gapMs?: number;
  /** Eerste periode (ms) waarin alleen geleerd wordt, niet onderbroken. */
  learnMs?: number;
  /** Zo hoog kan de koppeling worden (luide luidsprekers vlak bij de microfoon). */
  maxCoupling?: number;
}

export function createBargeIn({ floor = 0.12, margin = 1.8, holdMs = 220, gapMs = 80, learnMs = 400, maxCoupling = 1.5 }: BargeInOptions = {}): BargeInDetector {
  let start = -1;
  let k = 0.3; // voorzichtige beginschatting
  let loudSince = -1;
  let lastLoud = -1;
  const ok = (v: number) => (Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 0);
  return {
    feed(micRaw, playRaw, now) {
      const mic = ok(micRaw);
      const play = ok(playRaw);
      if (start < 0) start = now;
      const learning = now - start < learnMs;
      // Leren: zolang ARIA hoorbaar speelt en er niet onderbroken wordt, is wat de microfoon hoort echo.
      if (play > 0.05) {
        const ratio = Math.min(maxCoupling, mic / play);
        if (learning) k = Math.max(k, ratio);
        else if (ratio < k * margin) k = k + (ratio - k) * (ratio > k ? 0.05 : 0.01);
      }
      if (learning) return false;
      const loud = mic >= floor && mic > k * play * margin;
      if (loud) {
        if (loudSince < 0 || now - lastLoud > gapMs) loudSince = now;
        lastLoud = now;
        return now - loudSince >= holdMs;
      }
      if (now - lastLoud > gapMs) loudSince = -1;
      return false;
    },
    reset() {
      start = -1;
      loudSince = -1;
      lastLoud = -1;
      k = 0.3;
    },
    coupling: () => k,
  };
}
