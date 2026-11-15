import { useEffect, useRef, useState } from "react";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { buildAvatarMeshes, type Avatar3DMotion } from "../lib/avatar3dScene";
import type { AvatarCustom } from "../lib/types";
import { createAvatarRenderer } from "../lib/avatar3dRenderer";
import { customizedPreset, lookUniforms } from "../lib/avatarLooks";
import { activityFromMotion, createAnimator, REST_POSE, seedFor, type AvatarActivity } from "../lib/avatarAnimator";
import { chooseQuality, createLivingAvatarRenderer } from "../lib/avatarSdfRenderer";
import { createGlbAvatarRenderer, glbAvatarFile, loadGlbModel, type GlbFraming } from "../lib/avatarGlb";
import { createClipController, type GestureRequest, type VisemeWeights } from "../lib/avatarClips";
import { AvatarPortrait } from "./AvatarPortrait";

export interface Avatar3DViewProps {
  avatarId: string;
  size?: number;
  /** Echte toestand van de agent of van ARIA (ook "luistert", "denkt", "spreekt"). */
  status?: Avatar3DMotion | AvatarActivity;
  animated?: boolean;
  /**
   * Echte geluidssterkte van de stem (0–1), of null als er niets gemeten wordt. Alleen hiermee
   * beweegt de mond; zonder geluid blijft hij dicht.
   */
  audioLevel?: () => number | null;
  /** Eigen keuzes uit de aanpas-studio, bovenop het personage. */
  custom?: AvatarCustom | null;
  /**
   * Alleen voor 3D-modellen: getimede mondvormen van een spraakmotor (echte lipsync), of null als
   * die er niet zijn. Dan volgt de mond de geluidssterkte.
   */
  visemes?: () => VisemeWeights | null;
  /** Alleen voor 3D-modellen met clips: een eenmalig gebaar (groeten, wijzen). Nieuw `id` = opnieuw. */
  gesture?: GestureRequest | null;
  /** Alleen voor 3D-modellen: buste (standaard) of het hele lichaam in beeld. */
  framing?: GlbFraming;
}

type Mode = "model" | "levend" | "eenvoudig" | "plaatje";

const LABEL: Record<string, string> = {
  bezig: "werkt", wacht: "wacht op goedkeuring", luistert: "luistert", denkt: "denkt na", spreekt: "spreekt", voltooid: "is klaar", fout: "vraagt aandacht",
};

/**
 * Alleen de preview of een groot portret gebruikt WebGL; miniaturen blijven 2D.
 * Volgorde: (0) een echt 3D-model (GLB uit Blender) als het personage er een heeft en niets is
 * aangepast; lukt laden of tekenen niet, dan (1) de levende avatar (knipperen, kijken, uitdrukkingen,
 * mond); (2) is de computer daar te traag voor, dan de eenvoudige 3D-buste; (3) zonder WebGL2 het
 * getekende plaatje.
 */
export function Avatar3DView({ avatarId, size = 200, status = "rust", animated = true, audioLevel, custom, visemes, gesture, framing = "buste" }: Avatar3DViewProps) {
  // Als tekst, zodat een nieuw object met dezelfde keuzes de tekenroutine niet opnieuw opbouwt.
  const customKey = custom ? JSON.stringify(custom) : "";
  const canvas = useRef<HTMLCanvasElement>(null);
  const modelFile = glbAvatarFile(avatarId, custom);
  const firstMode: Mode = modelFile ? "model" : "levend";
  const [mode, setMode] = useState<Mode>(firstMode);
  const state = useRef({ status, animated, audioLevel, visemes, gesture });
  state.current = { status, animated, audioLevel, visemes, gesture };
  const preset = getAvatarPreset(avatarId);

  useEffect(() => {
    setMode(firstMode);
  }, [avatarId, size, firstMode]);

  useEffect(() => {
    const el = canvas.current;
    if (!el || !preset || mode === "plaatje") return;

    let disposed = false, visible = true, frame = 0, last = -Infinity;
    const query = typeof window !== "undefined" ? window.matchMedia?.("(prefers-reduced-motion: reduce)") : undefined;
    let motionReduced = query?.matches === true;
    const reduce = () => { motionReduced = query?.matches ?? false; };
    query?.addEventListener?.("change", reduce);
    const observer = typeof IntersectionObserver === "undefined" ? null : new IntersectionObserver(([entry]) => { visible = entry?.isIntersecting ?? false; });
    observer?.observe(el);
    const contextLost = (event: Event) => {
      event.preventDefault();
      disposed = true;
      cancelAnimationFrame(frame);
      setMode("plaatje");
    };
    el.addEventListener("webglcontextlost", contextLost);
    const cleanup: (() => void)[] = [
      () => observer?.disconnect(),
      () => query?.removeEventListener?.("change", reduce),
      () => el.removeEventListener("webglcontextlost", contextLost),
    ];
    const start = performance.now();
    let draw: (seconds: number, moving: boolean) => void = () => {};
    let fps = 30;
    let loopNow = true;

    if (mode === "model") {
      // Kent deze omgeving WebGL2 niet eens, dan niet laden maar meteen door naar de getekende avatar.
      // (Werkt WebGL2 wel maar niet op deze kaart, dan geeft de tekenroutine straks null.)
      if (!modelFile || typeof WebGL2RenderingContext === "undefined") { setMode("levend"); cleanup.forEach((f) => f()); return; }
      loopNow = false;
      loadGlbModel(import.meta.env.BASE_URL + modelFile).then((model) => {
        if (disposed) return;
        const real = createGlbAvatarRenderer(el, model, size, framing);
        if (!real) { setMode("levend"); return; }
        cleanup.push(() => real.dispose());
        const animator = createAnimator(seedFor(avatarId));
        // Lichaam: de clip die bij de echte toestand hoort (als het model clips heeft).
        const clips = createClipController(model);
        draw = (seconds, moving) => {
          const level = state.current.audioLevel?.() ?? null;
          const activity = activityFromMotion(state.current.status);
          real.render(animator.step(activity, seconds, level, moving), {
            locals: clips.step(activity, seconds, state.current.gesture, moving),
            visemes: state.current.visemes?.() ?? null,
          });
        };
        // Pas tekenen als de textures er zijn: een model zonder zijn kleuren tonen we niet.
        return real.ready.then(() => { if (!disposed) begin(); });
      }).catch((e: unknown) => {
        if (typeof console !== "undefined") console.warn("ARNET-avatar: 3D-model laden mislukt", e);
        if (!disposed) setMode("levend");
      });
    } else if (mode === "levend") {
      const look = lookUniforms(avatarId, customKey ? (JSON.parse(customKey) as AvatarCustom) : null);
      const living = look ? createLivingAvatarRenderer(el, look, size) : null;
      if (!living) { setMode("eenvoudig"); cleanup.forEach((f) => f()); return; }
      // Echte meting op deze computer: te traag = lagere kwaliteit, veel te traag = eenvoudige buste.
      let verdict = chooseQuality(living.measure(REST_POSE));
      if (verdict === "laag") {
        living.setQuality("laag");
        if (chooseQuality(living.measure(REST_POSE)) === "te_traag") verdict = "te_traag";
      }
      if (verdict === "te_traag") {
        living.dispose();
        cleanup.forEach((f) => f());
        // Deze canvas wordt vervangen: geef de grafische kaart meteen vrij.
        el.getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext();
        setMode("eenvoudig");
        return;
      }
      fps = verdict === "laag" ? 20 : 30;
      const animator = createAnimator(seedFor(avatarId));
      draw = (seconds, moving) => {
        const level = state.current.audioLevel?.() ?? null;
        living.render(animator.step(activityFromMotion(state.current.status), seconds, level, moving));
      };
      cleanup.push(() => living.dispose());
    } else {
      const simple = createAvatarRenderer(el, buildAvatarMeshes(customizedPreset(preset, customKey ? (JSON.parse(customKey) as AvatarCustom) : null)), size);
      if (!simple) { setMode("plaatje"); cleanup.forEach((f) => f()); return; }
      const known: Avatar3DMotion[] = ["rust", "bezig", "wacht", "fout", "voltooid", "gepauzeerd", "neutraal"];
      draw = (seconds, moving) => {
        const s = state.current.status;
        simple.render((known as string[]).includes(s) ? (s as Avatar3DMotion) : "rust", seconds, moving);
      };
      cleanup.push(() => simple.dispose());
    }

    // Eerste beeld direct; daarna alleen tekenen als het zichtbaar is, en stil = één beeld.
    let previousState = "", previousMoving: boolean | null = null;
    function begin() {
      draw(0, false);
      frame = requestAnimationFrame(tick);
    }
    function tick(timestamp: number) {
      if (disposed) return;
      if (visible && !document.hidden) {
        const moving = state.current.animated && !motionReduced;
        const stateKey = state.current.status + "|" + (state.current.gesture?.id ?? "");
        const changed = stateKey !== previousState || moving !== previousMoving;
        if (changed || (moving && timestamp - last >= 1000 / fps)) {
          draw((timestamp - start) / 1000, moving);
          previousState = stateKey;
          previousMoving = moving;
          last = timestamp;
        }
      }
      frame = requestAnimationFrame(tick);
    }
    if (loopNow) begin();
    return () => {
      disposed = true;
      cancelAnimationFrame(frame);
      cleanup.forEach((f) => f());
    };
  }, [avatarId, preset, size, mode, customKey, modelFile, framing]);

  if (!preset) return null;
  if (mode === "plaatje") return <AvatarPortrait avatarId={avatarId} size={size} custom={custom} />;

  return (
    <canvas
      // Een nieuwe canvas per weergave: een WebGL-context kan niet van soort wisselen.
      key={mode}
      ref={canvas}
      className="avatar-3d-canvas"
      data-avatar-mode={mode}
      style={{ width: size, height: size, maxWidth: "100%" }}
      role="img"
      aria-label={"3D-avatar " + preset.name + ", " + (LABEL[status] ?? "preview")}
    />
  );
}
