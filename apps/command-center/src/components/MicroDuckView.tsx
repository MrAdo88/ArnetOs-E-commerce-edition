import { useEffect, useRef, useState } from "react";
import type { AvatarMotion } from "../lib/avatars";
import { duckClipFor, duckMoves, microDuckUrl } from "../lib/microduck/microducks";
import { attachMicroDuck, type DuckViewHandle } from "../lib/microduck/stage";

export interface MicroDuckViewProps {
  agentId: string;
  size: number;
  motion: AvatarMotion;
  /** Bewegen toegestaan (instelling Avataranimaties, minder beweging). */
  animated: boolean;
  phase: number;
  /** Laden of tekenen mislukt: de avatar valt terug op de reservefiguur. */
  onError: () => void;
}

/** Live 3D-MicroDuck van een agent; de animatieclip volgt de echte toestand. */
export function MicroDuckView({ agentId, size, motion, animated, phase, onError }: MicroDuckViewProps) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const handle = useRef<DuckViewHandle | null>(null);
  const failed = useRef(onError);
  failed.current = onError;
  const [ready, setReady] = useState(false);
  const plan = duckClipFor(motion);
  const moving = duckMoves(motion, animated);
  const live = useRef({ size, plan, moving });
  live.current = { size, plan, moving };

  useEffect(() => {
    const el = canvas.current;
    if (!el) return;
    let h: DuckViewHandle;
    try {
      h = attachMicroDuck({
        agentId,
        url: microDuckUrl(agentId),
        canvas: el,
        phase,
        ...live.current,
        onReady: () => setReady(true),
        onError: () => failed.current(),
      });
    } catch {
      failed.current();
      return;
    }
    handle.current = h;
    let io: IntersectionObserver | null = null;
    if (typeof IntersectionObserver !== "undefined") {
      io = new IntersectionObserver((entries) => {
        for (const e of entries) h.setVisible(e.isIntersecting);
      });
      io.observe(el);
    }
    return () => {
      io?.disconnect();
      h.dispose();
      handle.current = null;
    };
  }, [agentId, phase]);

  useEffect(() => {
    handle.current?.update({ size, plan, moving });
    // plan is afgeleid van motion; alleen de clipnaam telt
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [size, plan.clip, moving]);

  return <canvas ref={canvas} className="microduck" data-ready={ready ? "ja" : "nee"} width={1} height={1} aria-hidden />;
}
