import { useEffect, useRef, useState } from "react";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { meshesForAvatar, type Avatar3DMotion } from "../lib/avatar3dScene";
import { createAvatarRenderer } from "../lib/avatar3dRenderer";
import { AvatarPortrait } from "./AvatarPortrait";

export interface Avatar3DViewProps {
  avatarId: string;
  size?: number;
  status?: Avatar3DMotion;
  animated?: boolean;
}

/** Alleen de preview of een groot agentportret gebruikt WebGL; de 26 miniaturen blijven 2D. */
export function Avatar3DView({ avatarId, size = 200, status = "rust", animated = true }: Avatar3DViewProps) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [fallback, setFallback] = useState(false);
  const state = useRef({ status, animated });
  state.current = { status, animated };
  const preset = getAvatarPreset(avatarId);

  useEffect(() => {
    setFallback(false);
    const el = canvas.current;
    if (!el || !preset) return;

    const meshes = meshesForAvatar(avatarId);
    const renderer = createAvatarRenderer(el, meshes, size);
    if (!renderer) { setFallback(true); return; }
    const engine = renderer; // TS-narrowing ook binnen de requestAnimationFrame-callback.

    let disposed = false, visible = true, frame = 0, last = -Infinity;
    let previousState = "", previousMoving: boolean | null = null;
    let motionReduced = typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true;
    const query = window.matchMedia?.("(prefers-reduced-motion: reduce)");
    const reduce = () => { motionReduced = query?.matches ?? false; };
    query?.addEventListener?.("change", reduce);

    const observer = typeof IntersectionObserver === "undefined"
      ? null
      : new IntersectionObserver(([entry]) => { visible = entry?.isIntersecting ?? false; });
    observer?.observe(el);
    const contextLost = (event: Event) => {
      event.preventDefault();
      disposed = true;
      cancelAnimationFrame(frame);
      setFallback(true);
    };
    el.addEventListener("webglcontextlost", contextLost);

    // Eerste frame direct; latere frames maximaal 30 fps en alleen als het venster zichtbaar is.
    engine.render(state.current.status, 0, false);
    const start = performance.now();
    function tick(timestamp: number) {
      if (disposed) return;
      if (visible && !document.hidden) {
        const moving = state.current.animated && !motionReduced;
        const changed = state.current.status !== previousState || moving !== previousMoving;
        if (changed || (moving && timestamp - last >= 1000 / 30)) {
          engine.render(state.current.status, (timestamp - start) / 1000, moving);
          previousState = state.current.status;
          previousMoving = moving;
          last = timestamp;
        }
      }
      frame = requestAnimationFrame(tick);
    }
    frame = requestAnimationFrame(tick);
    return () => {
      disposed = true;
      cancelAnimationFrame(frame);
      observer?.disconnect();
      query?.removeEventListener?.("change", reduce);
      el.removeEventListener("webglcontextlost", contextLost);
      engine.dispose();
    };
  }, [avatarId, preset, size]);

  if (!preset) return null;
  if (fallback) return <AvatarPortrait avatarId={avatarId} size={size} />;

  return (
    <canvas
      ref={canvas}
      className="avatar-3d-canvas"
      style={{ width: size, height: size, maxWidth: "100%" }}
      role="img"
      aria-label={"3D-avatar " + preset.name + ", " + (status === "bezig" ? "werkt" : status === "wacht" ? "wacht op goedkeuring" : "preview")}
    />
  );
}
