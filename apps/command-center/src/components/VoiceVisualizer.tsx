import { useId } from "react";
import type { VoiceState } from "./KittMeter";

/** Aantal staven aan elke kant van het midden. */
const HALF = 24;

/**
 * Hoogte (0–1) van elke staaf, links en rechts gespiegeld vanuit het midden (B263). Drie echte geluidsbanden
 * (laag, midden, hoog; 0–1) worden over de staven verdeeld: het midden volgt de lage tonen, naar buiten toe de
 * hogere, met een zachte omhullende zodat het midden het hoogst is. Geen geluid (0, NaN, negatief) = alles 0:
 * er is nooit nep-beweging.
 */
export function waveHeights(levels: [number, number, number]): number[] {
  const l = levels.map((x) => (Number.isFinite(x) ? Math.max(0, Math.min(1, x)) : 0));
  if (l.every((x) => x === 0)) return Array(HALF).fill(0);
  return Array.from({ length: HALF }, (_, i) => {
    const t = i / (HALF - 1); // 0 = midden, 1 = buitenkant
    const band = t < 0.5 ? l[0] + (l[1] - l[0]) * (t / 0.5) : l[1] + (l[2] - l[1]) * ((t - 0.5) / 0.5);
    const envelope = 1 - 0.65 * t * t;
    // Kleine, vaste variatie tussen buren (geen toeval): de golf ziet er levend uit, maar blijft het echte geluid.
    const ripple = 0.82 + 0.18 * Math.abs(Math.sin(i * 1.7));
    return Math.min(1, band * envelope * ripple * 1.25);
  });
}

/**
 * Stem-visualizer in de huisstijl (B263, vervangt de rode KITT-balken): een gespiegelde golf van dunne staven
 * met een gloed in limegroen (luisteren) of paars (ARIA spreekt). Stil = een rustige gloeiende lijn.
 * Puur SVG/CSS, zuinig; bij "minder beweging" alleen de stand, zonder overgang.
 */
export function VoiceVisualizer({ levels = [0, 0, 0], label, state }: { levels?: [number, number, number]; label: string; state?: VoiceState }) {
  const gid = `vviz-${useId().replace(/:/g, "")}`;
  const h = waveHeights(levels);
  const quiet = h.every((x) => x === 0);
  const mode = state === "spreekt" ? "speak" : state === "luistert" ? "listen" : state === "verwerkt" ? "think" : "idle";
  const W = 300;
  const H = 72;
  const step = W / (HALF * 2 + 1);
  const bar = step * 0.5;
  const mid = W / 2;
  return (
    <div className={`vviz ${mode}${quiet ? " quiet" : ""}`} role="img" aria-label={label}>
      <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" aria-hidden>
        <defs>
          <linearGradient id={gid} gradientUnits="userSpaceOnUse" x1="0" x2={W} y1="0" y2="0">
            <stop offset="0" className="vviz-stop-edge" />
            <stop offset="0.5" className="vviz-stop-mid" />
            <stop offset="1" className="vviz-stop-edge" />
          </linearGradient>
        </defs>
        <line x1="8" x2={W - 8} y1={H / 2} y2={H / 2} className="vviz-base" stroke={`url(#${gid})`} />
        {h.flatMap((v, i) => {
          const bh = Math.max(2, v * (H - 8));
          const y = (H - bh) / 2;
          return [
            <rect key={`r${i}`} x={mid + (i + 0.5) * step - bar / 2} y={y} width={bar} height={bh} rx={bar / 2} className="vviz-bar" fill={`url(#${gid})`} />,
            <rect key={`l${i}`} x={mid - (i + 0.5) * step - bar / 2} y={y} width={bar} height={bh} rx={bar / 2} className="vviz-bar" fill={`url(#${gid})`} />,
          ];
        })}
      </svg>
    </div>
  );
}
