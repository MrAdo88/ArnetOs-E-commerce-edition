/**
 * ARNET Voice (B82, fase B): precies drie VERTICALE kolommen van losse LED-blokjes, de middelste
 * iets hoger, horizontaal gespiegeld rond een middellijn (B84). De blokjes gaan alleen aan op echt geluid (`levels`, 0–1 per kolom): zonder geluid
 * staan ze uit, er is geen nep-beweging. Puur CSS (geen animatielus), dus zuinig; bij "minder
 * beweging" verandert alleen de stand, zonder overgang.
 */
export const KITT_SEGMENTS: [number, number, number] = [15, 18, 15];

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

/** Aantal brandende blokjes per kolom bij een geluidsniveau 0–1 (afgerond naar beneden; 0 = alles uit). */
export function litSegments(levels: [number, number, number]): [number, number, number] {
  return levels.map((l, i) => Math.max(0, Math.min(KITT_SEGMENTS[i], Math.floor((Number.isFinite(l) ? l : 0) * KITT_SEGMENTS[i])))) as [number, number, number];
}

export function KittMeter({ levels = [0, 0, 0], label }: { levels?: [number, number, number]; label: string }) {
  const lit = litSegments(levels);
  // Horizontale spiegeling (B84, variant A): vanuit de middellijn even ver omhoog als omlaag.
  const half = (n: number, c: number, dir: "up" | "down") => (
    <div className={`kitt-half ${dir}`}>
      {Array.from({ length: n }, (_, i) => (
        <span key={i} className={`kitt-seg${i < lit[c] ? " lit" : ""}`} />
      ))}
    </div>
  );
  return (
    <div className="kitt-house" role="img" aria-label={label}>
      {KITT_SEGMENTS.map((n, c) => (
        <div key={c} className="kitt-col" data-lit={lit[c]}>
          {half(n, c, "up")}
          <span className="kitt-mid" aria-hidden />
          {half(n, c, "down")}
        </div>
      ))}
    </div>
  );
}
