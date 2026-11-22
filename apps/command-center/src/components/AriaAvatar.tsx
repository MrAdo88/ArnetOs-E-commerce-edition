// De avatar van ARIA (B108, B228): beweegt mee met de ECHTE toestand: luistert (microfoon aan), denkt
// (bezig met herkennen/antwoorden), spreekt (het antwoord wordt voorgelezen), en daarbuiten het echte
// werk dat ARIA heeft uitgezet (bezig, wacht op goedkeuring, klaar, fout). De mond volgt de gemeten
// geluidssterkte van de voorgelezen stem; zonder geluid blijft hij dicht.
// Drie weergaven: 2D (het vaste portret, dit onderdeel toont dan niets), 2.5D (het levende personage
// in haar kamer) en 3D (het personage uit de Avatar Collection).
import { lazy, Suspense, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useApp } from "../App";
import { getAvatarPreset } from "../lib/avatarCatalog";
import type { AvatarActivity } from "../lib/avatarAnimator";
import type { AgentState } from "../lib/agentState";
import type { Weergave } from "../lib/types";
import { Avatar3DView } from "./Avatar3DView";
import { Aria2D5View } from "./Aria2D5View";
import { currentViseme } from "../lib/viseme";
import type { VoiceState } from "./KittMeter";

const Aria3DModelView = lazy(() => import("./visual3d/Aria3DModelView"));

/** Gereseveerd avatar-id voor het echte 3D GLB-model van ARIA (public/aria3d/aria.glb). */
export const ARIA_3D_MODEL_ID = "aria_model";

export type AriaPresentatie = "2d" | "2.5d" | "3d";

/** Welke weergave geldt. 3D kan alleen met het 3D-model van ARIA of een gekozen personage; zonder keuze blijft alles zoals voorheen. */
export function ariaPresentatie(w: Pick<Weergave, "aria_weergave" | "aria_avatar">): AriaPresentatie {
  if (w.aria_weergave === "2d" || w.aria_weergave === "2.5d") return w.aria_weergave;
  if (w.aria_avatar === ARIA_3D_MODEL_ID) return "3d";
  return getAvatarPreset(w.aria_avatar) ? "3d" : "2d";
}

/**
 * Van de echte toestand naar wat de avatar doet. Het gesprek gaat voor (luisteren, denken, spreken);
 * daarbuiten telt het echte werk van ARIA. Onbekend of niet ingesteld = rust. Er is altijd precies
 * één toestand: een fout en een feestje kunnen dus nooit tegelijk lopen.
 */
export function ariaActivity(state: VoiceState, work: AgentState | null = null): AvatarActivity {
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
  }
  switch (work) {
    case "gepauzeerd":
      return "gepauzeerd";
    case "wacht":
      return "wacht";
    case "letop":
      return "fout";
    case "bezig":
      return "bezig";
    case "voltooid":
      return "voltooid";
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

/** De plek in de kop van de rechterbalk waar het 2.5D-personage het vaste portret vervangt. */
export const ARIA_STAGE_SLOT = "rail-aria-slot";

export function AriaAvatar({ state, levels, size = 168, work = null }: { state: VoiceState; levels: readonly number[]; size?: number; work?: AgentState | null }) {
  const { weergave } = useApp();
  const live = useRef({ state, levels });
  live.current = { state, levels };
  const mode = ariaPresentatie(weergave);
  const isAria3D = mode === "3d" && weergave.aria_avatar === ARIA_3D_MODEL_ID;
  const usesHeaderSlot = mode === "2.5d" || isAria3D;
  // 2.5D en het 3D-model van ARIA staan in de kop van de rechterbalk, op de plaats van het vaste portret
  // (zo blijven de stemmeter en de knoppen eronder op hun plek). Bestaat die plek niet, dan staat het
  // personage gewoon hier. De plek wordt gezocht binnen de EIGEN balk (er kunnen er twee bestaan: de vaste
  // balk en de uitklapbare), en opnieuw als die plek intussen vervangen is.
  const marker = useRef<HTMLSpanElement>(null);
  const [slot, setSlot] = useState<HTMLElement | null | undefined>(undefined);
  useEffect(() => {
    if (!usesHeaderSlot) {
      if (slot !== undefined) setSlot(undefined);
      return;
    }
    if (slot && slot.isConnected) return;
    const found = marker.current?.closest(".rail")?.querySelector<HTMLElement>("." + ARIA_STAGE_SLOT) ?? null;
    if (found !== slot) setSlot(found);
  });
  if (mode === "2d") return null;
  const preset = getAvatarPreset(weergave.aria_avatar);
  const activity = ariaActivity(state, work);
  const moving = weergave.avatar_motion && weergave.motion;
  const audioLevel = () => mouthLevel(live.current.state, live.current.levels);
  const audioViseme = () => (live.current.state === "spreekt" ? currentViseme() : null);
  const three = preset ? (
    <Avatar3DView avatarId={preset.id} custom={weergave.avatar_custom?.aria} size={size} status={activity} animated={moving} audioLevel={audioLevel} audioViseme={audioViseme} />
  ) : null;
  if (usesHeaderSlot) {
    if (slot === undefined) return <span ref={marker} hidden />; // de plek wordt nog opgezocht
    const view = (
      <div className="aria-avatar" data-activity={activity} data-presentatie={mode} data-model={isAria3D ? ARIA_3D_MODEL_ID : undefined}>
        {isAria3D ? (
          <Suspense fallback={null}>
            <Aria3DModelView
              status={activity}
              animated={moving}
              audioLevel={audioLevel}
              audioViseme={audioViseme}
              framing="portrait"
              interactive
              qualityChoice={weergave.visual_kwaliteit ?? "auto"}
              name={weergave.assistant_name || "ARIA"}
            />
          </Suspense>
        ) : (
          <Aria2D5View status={activity} animated={moving} audioLevel={audioLevel} audioViseme={audioViseme} width={slot ? 140 : 220} name={weergave.assistant_name || "ARIA"} />
        )}
      </div>
    );
    return (
      <>
        <span ref={marker} hidden />
        {slot ? createPortal(view, slot) : view}
      </>
    );
  }
  return (
    <div className="aria-avatar" data-activity={activity} data-presentatie={mode}>
      {three}
    </div>
  );
}
