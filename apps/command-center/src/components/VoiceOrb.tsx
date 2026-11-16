import { useId } from "react";
import { Mic } from "lucide-react";
import "./VoiceOrb.css";

export type VoiceOrbMode = "idle" | "listening" | "processing" | "speaking";
type AudioLevels = readonly [number, number, number];

const BAR_COUNT = 64;

/** Convert the three real microphone/playback bands into stable radial amplitudes.
 * Invalid values are silent; there is no simulated sound or animation timer.
 */
export function voiceOrbBars(levels: AudioLevels, signalActive = true): number[] {
  const clean = signalActive ? levels.map((value) => Number.isFinite(value) ? Math.max(0, Math.min(1, value)) : 0) : [0, 0, 0];
  const peak = Math.max(...clean);
  return Array.from({ length: BAR_COUNT }, (_, index) => {
    const variation = 0.48 + 0.52 * Math.pow(Math.sin((index / BAR_COUNT) * Math.PI * 4 + 0.45), 2);
    const local = clean[index % 3];
    return Math.min(1, (peak * 0.58 + local * 0.42) * variation);
  });
}

/** Concept B: accessible, responsive, purple/blue sound-reactive halo.
 * Presentation only: never starts the microphone, alters the audio stream or records data.
 */
/** The audio halo follows measured intensity; no fabricated animation. */
export function voiceOrbWavePath(bars: readonly number[]): string {
  if (bars.length === 0) return "";
  const points = bars.map((value, index) => {
    const angle = (index / bars.length) * Math.PI * 2 - Math.PI / 2;
    const radius = 82 + Math.max(0, Math.min(1, Number.isFinite(value) ? value : 0)) * 10;
    return `${(120 + Math.cos(angle) * radius).toFixed(2)} ${(120 + Math.sin(angle) * radius).toFixed(2)}`;
  });
  return `M ${points.join(" L ")} Z`;
}

export function VoiceOrb({
  levels = [0, 0, 0],
  label,
  mode = "idle",
  signalActive = true,
}: {
  levels?: AudioLevels;
  label: string;
  mode?: VoiceOrbMode;
  /** Ignore stale microphone/playback levels when input is stopped. */
  signalActive?: boolean;
}) {
  const id = useId().replace(/:/g, "");
  const bars = voiceOrbBars(levels, signalActive);
  const energy = Math.max(...bars);

  return (
    <div className={"voice-orb voice-orb--" + mode} role="img" aria-label={label} data-audio-active={energy > 0}>
      <svg className="voice-orb-art" viewBox="0 0 240 240" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id={id + "-edge"} x1="0" x2="1" y1="0" y2="1">
            <stop offset="0" stopColor="#50d6ff" />
            <stop offset="0.46" stopColor="#7d69ff" />
            <stop offset="0.82" stopColor="#cb6dff" />
            <stop offset="1" stopColor="#56caff" />
          </linearGradient>
          <radialGradient id={id + "-core"} cx="42%" cy="35%" r="72%">
            <stop offset="0" stopColor="#866bff" />
            <stop offset="0.44" stopColor="#4732ad" />
            <stop offset="0.8" stopColor="#18123b" />
            <stop offset="1" stopColor="#090d23" />
          </radialGradient>
          <linearGradient id={id + "-ribbon"} x1="0" x2="1" y1="0" y2="1">
            <stop offset="0" stopColor="#8be3ff" stopOpacity="0.78" />
            <stop offset="0.48" stopColor="#b98bff" stopOpacity="0.82" />
            <stop offset="1" stopColor="#4d80ff" stopOpacity="0.18" />
          </linearGradient>
        </defs>
        <circle cx="120" cy="120" r="101" fill="none" stroke="#8577f9" strokeWidth="0.7" strokeOpacity="0.14" />
        <circle cx="120" cy="120" r="89" fill="none" stroke="#9a8cff" strokeWidth="0.8" strokeOpacity="0.27" strokeDasharray="1.3 6.3" />
        <g stroke={"url(#" + id + "-edge)"} strokeLinecap="round">
          {bars.map((amplitude, index) => (
            <line
              key={index}
              x1="120"
              y1="29"
              x2="120"
              y2={25 - amplitude * 24}
              transform={"rotate(" + ((index * 360) / BAR_COUNT) + " 120 120)"}
              strokeWidth={1.6 + amplitude * 0.7}
              opacity={amplitude > 0 ? 0.35 + amplitude * 0.65 : 0.16}
            />
          ))}
        </g>
        <path className="voice-orb-halo" d={voiceOrbWavePath(bars)} fill="none" stroke={"url(#" + id + "-edge)"} strokeWidth={3 + energy * 3} strokeLinejoin="round" />
        <circle cx="120" cy="120" r="74" fill="#0c0d24" fillOpacity="0.62" />
        <circle className="voice-orb-core" cx="120" cy="120" r="65" fill={"url(#" + id + "-core)"} />
        <path d="M58 133 C78 102 95 153 119 137 C139 123 158 93 183 110 C176 147 161 173 131 180 C101 185 70 163 58 133Z" fill={"url(#" + id + "-ribbon)"} opacity={0.54 + energy * 0.36} />
        <path d="M62 147 C91 167 111 118 135 133 C153 144 163 156 178 139" fill="none" stroke="#a990ff" strokeWidth="2.3" strokeOpacity="0.58" strokeLinecap="round" />
        <circle cx="120" cy="120" r="67" fill="none" stroke={"url(#" + id + "-edge)"} strokeWidth="0.8" strokeOpacity="0.66" />
      </svg>
      <Mic size={30} strokeWidth={1.8} className="voice-orb-symbol" aria-hidden="true" />
    </div>
  );
}
