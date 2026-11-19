// De avatar van ARIA (B108): een personage uit de Avatar Collection dat meebeweegt met de ECHTE
// toestand van de stem: luistert (microfoon aan), denkt (bezig met herkennen/antwoorden) en spreekt
// (het antwoord wordt voorgelezen). De mond volgt de gemeten geluidssterkte van de voorgelezen stem;
// zonder geluid blijft hij dicht.
import { useRef } from "react";
import { useApp } from "../App";
import { getAvatarPreset } from "../lib/avatarCatalog";
import type { AvatarActivity } from "../lib/avatarAnimator";
import { Avatar3DView } from "./Avatar3DView";
import { currentViseme } from "../lib/viseme";
import type { VoiceState } from "./KittMeter";

/** Van de echte stemtoestand naar wat de avatar doet. Onbekend of niet ingesteld = rust. */
export function ariaActivity(state: VoiceState): AvatarActivity {
  switch (state) {
    case "luistert":
      return "luistert";
    case "verwerkt":
      return "denkt";
    case "spreekt":
      return "spreekt";
    case "geen_toestemming":
    case "geen_microfoon":
      return "fout";
    default:
      return "rust";
  }
}

/** Geluidssterkte voor de mond: alleen tijdens het voorlezen, en alleen echte, eindige waarden. */
export function mouthLevel(state: VoiceState, levels: readonly number[]): number | null {
  if (state !== "spreekt") return null;
  const v = Math.max(0, ...levels.map((l) => (Number.isFinite(l) ? l : 0)));
  return Math.min(1, v);
}

export function AriaAvatar({ state, levels, size = 168 }: { state: VoiceState; levels: readonly number[]; size?: number }) {
  const { weergave } = useApp();
  const live = useRef({ state, levels });
  live.current = { state, levels };
  const preset = getAvatarPreset(weergave.aria_avatar);
  if (!preset) return null;
  return (
    <div className="aria-avatar" data-activity={ariaActivity(state)}>
      <Avatar3DView
        avatarId={preset.id}
        custom={weergave.avatar_custom?.aria}
        size={size}
        status={ariaActivity(state)}
        animated={weergave.avatar_motion && weergave.motion}
        audioLevel={() => mouthLevel(live.current.state, live.current.levels)}
        audioViseme={() => (live.current.state === "spreekt" ? currentViseme() : null)}
      />
    </div>
  );
}
