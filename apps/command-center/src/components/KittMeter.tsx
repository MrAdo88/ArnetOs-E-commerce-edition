/**
 * ARNET Voice (B82, fase B): precies drie VERTICALE kolommen van losse LED-blokjes,
 * drie even hoge kolommen, horizontaal gespiegeld vanuit het midden (B84, zoals het voorbeeld van
 * de founder). Zoals bij KITT branden de buitenste twee altijd even ver en de middelste het verst;
 * het midden is het felst, naar de uiteinden donkerder rood. De blokjes gaan alleen aan op echt geluid (`levels`, 0–1 per kolom): zonder geluid
 * staan ze uit, er is geen nep-beweging. Puur CSS (geen animatielus), dus zuinig; bij "minder
 * beweging" verandert alleen de stand, zonder overgang.
 */
export const KITT_SEGMENTS: [number, number, number] = [10, 10, 10];

export type VoiceState = "niet_ingesteld" | "stil" | "luistert" | "verwerkt" | "spreekt" | "geen_toestemming" | "geen_microfoon";

export const VOICE_STATE_TEXT: Record<VoiceState, string> = {
  niet_ingesteld: "Spraak nog niet beschikbaar",
  stil: "Stil · microfoon uit",
  luistert: "Luistert",
  verwerkt: "Verwerkt…",
  spreekt: "Spreekt",
  geen_toestemming: "Geen toestemming voor de microfoon",
  geen_microfoon: "Geen microfoon gevonden",
};

/** Deel van de middelste kolom dat de buitenste kolommen tonen (KITT: zijkanten korter). */
export const KITT_SIDE = 0.7;

/**
 * Aantal brandende blokjes per kolom (B84). Eén geluidssterkte (de luidste band, 0–1) bepaalt alles:
 * de middelste kolom brandt het verst, de twee buitenste altijd precies even ver en altijd minder.
 * Geen geluid (0, NaN of negatief) = alles uit.
 */
export function litSegments(levels: [number, number, number]): [number, number, number] {
  const v = Math.max(0, Math.min(1, Math.max(...levels.map((l) => (Number.isFinite(l) ? l : 0)))));
  const mid = Math.floor(v * KITT_SEGMENTS[1]);
  if (mid === 0) return [0, 0, 0];
  const side = Math.min(KITT_SEGMENTS[0], mid - 1, Math.floor(v * KITT_SEGMENTS[0] * KITT_SIDE));
  return [Math.max(0, side), mid, Math.max(0, side)];
}

export function KittMeter({ levels = [0, 0, 0], label }: { levels?: [number, number, number]; label: string }) {
  const lit = litSegments(levels);
  // Horizontale spiegeling (B84, variant A): vanuit de middellijn even ver omhoog als omlaag.
  const half = (n: number, c: number, dir: "up" | "down") => (
    <div className={`kitt-half ${dir}`}>
      {Array.from({ length: n }, (_, i) => (
        <span key={i} className={`kitt-seg${i < lit[c] ? " lit" : ""}`} style={{ ["--d" as string]: (i / (n - 1)).toFixed(2) }} />
      ))}
    </div>
  );
  return (
    <div className="kitt-house" role="img" aria-label={label}>
      {KITT_SEGMENTS.map((n, c) => (
        <div key={c} className="kitt-col" data-lit={lit[c]}>
          {half(n, c, "up")}
          {half(n, c, "down")}
        </div>
      ))}
    </div>
  );
}
