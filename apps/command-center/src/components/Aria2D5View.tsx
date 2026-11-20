// ARIA 2.5D (B228): het levende personage in haar vaste kamer. Dit onderdeel is alleen het venster;
// het tekenen en de tekenlus zitten in lib/aria2d5. Er is geen React-render per beeld: de toestand
// wordt per beeld uit een verwijzing gelezen en de meetcijfers worden rechtstreeks in de pagina gezet.
import { useEffect, useRef, useState, type ReactNode } from "react";
import type { AvatarActivity } from "../lib/avatarAnimator";
import type { Viseme } from "../lib/viseme";
import type { AriaGesture } from "../lib/aria2d5/animationController";
import type { AriaExpression } from "../lib/aria2d5/facialExpressions";
import { activeRenderLoops } from "../lib/aria2d5/performanceMonitor";
import type { QualityLevel } from "../lib/aria2d5/qualityManager";
import { createAriaStage, type AriaStage } from "../lib/aria2d5/stage";
import { ariaAssetUrl, loadAriaImages } from "../lib/aria2d5/assetLoader";
import { RIG_H, RIG_W } from "../lib/aria2d5/rigData";

export interface Aria2D5ViewProps {
  /** De echte toestand van ARIA. */
  status: AvatarActivity;
  animated?: boolean;
  /** Echte geluidssterkte van de voorgelezen stem (0–1) of null; alleen hiermee beweegt de mond. */
  audioLevel?: () => number | null;
  audioViseme?: () => Viseme | null;
  /** Breedte in beeldpunten; de hoogte volgt de verhouding van de masterafbeelding. Past zich aan als er minder ruimte is. */
  width?: number;
  /** Alleen voor het voorbeeld bij Instellingen. */
  gesture?: AriaGesture | null;
  expression?: AriaExpression | null;
  /** Toon de gemeten beelden per seconde in de hoek. */
  meter?: boolean;
  name?: string;
  /** Wat er komt te staan als de browser niet kan tekenen; standaard het stilstaande beeld van ARIA. */
  fallback?: ReactNode;
  /** Vaste kwaliteit (voor tests). */
  quality?: QualityLevel;
}

const LABEL: Record<string, string> = {
  rust: "in rust", bezig: "voert een taak uit", wacht: "wacht op jouw goedkeuring", luistert: "luistert", denkt: "denkt na", spreekt: "spreekt", voltooid: "is klaar", fout: "vraagt aandacht", gepauzeerd: "gepauzeerd", neutraal: "voorbeeld",
};
const QUALITY_TEXT: Record<QualityLevel, string> = { hoog: "hoge kwaliteit", midden: "gewone kwaliteit", laag: "zuinige stand" };

/** Verhouding breedte : hoogte van de masterafbeelding. */
export const ARIA_2D5_RATIO = RIG_W / RIG_H;

export function Aria2D5View({ status, animated = true, audioLevel, audioViseme, width = 296, gesture = null, expression = null, meter = false, name = "ARIA", fallback, quality }: Aria2D5ViewProps) {
  const host = useRef<HTMLDivElement>(null);
  const background = useRef<HTMLCanvasElement>(null);
  const foreground = useRef<HTMLCanvasElement>(null);
  const readout = useRef<HTMLSpanElement>(null);
  const stage = useRef<AriaStage | null>(null);
  const [failed, setFailed] = useState(false);
  const live = useRef({ status, animated, audioLevel, audioViseme, gesture, expression });
  live.current = { status, animated, audioLevel, audioViseme, gesture, expression };

  useEffect(() => {
    const el = host.current, bg = background.current, fg = foreground.current;
    if (!el || !bg || !fg) return;
    let cancelled = false, made: AriaStage | null = null;
    void loadAriaImages().then(async (images) => {
      if (cancelled) return;
      made = await createAriaStage(el, bg, fg, images, {
      quality,
      onFail: () => setFailed(true),
      input: () => {
        const now = live.current;
        return { activity: now.status, moving: now.animated, audio: now.audioLevel?.() ?? null, viseme: now.audioViseme?.() ?? null, gesture: now.gesture, expression: now.expression };
      },
      onStats: (stats, level, running) => {
        // Rechtstreeks in de pagina: geen React-render voor een meetcijfer.
        el.dataset.quality = level;
        el.dataset.running = running ? "ja" : "nee";
        el.dataset.fps = stats.samples ? stats.fps.toFixed(1) : "";
        el.dataset.frameMs = stats.samples ? stats.frameMs.toFixed(2) : "";
        el.dataset.p95Ms = stats.samples ? stats.p95Ms.toFixed(2) : "";
        el.dataset.drawMs = stats.samples ? stats.drawMs.toFixed(2) : "";
        el.dataset.longFrames = String(stats.longFrames);
        el.dataset.memoryMb = stats.memoryMb === null ? "" : stats.memoryMb.toFixed(1);
        el.dataset.loops = String(activeRenderLoops());
        if (readout.current) {
          readout.current.textContent = !running ? "Staat stil" : stats.samples ? `Gemeten: ${Math.round(stats.fps)} beelden per seconde · ${QUALITY_TEXT[level]}` : "Meten…";
        }
      },
    });
      if (cancelled) {
        made?.dispose();
        made = null;
        return;
      }
      if (!made) {
        setFailed(true);
        return;
      }
      stage.current = made;
      el.dataset.staticDraws = String(made.staticDraws());
      el.dataset.uploads = String(made.uploads());
    }, () => {
      if (!cancelled) setFailed(true);
    });
    return () => {
      cancelled = true;
      made?.dispose();
      stage.current = null;
    };
  }, [quality]);

  // Een andere toestand of beweging aan/uit: het podium beslist zelf of de lus moet lopen.
  useEffect(() => {
    stage.current?.wake();
    if (host.current && stage.current) {
      host.current.dataset.staticDraws = String(stage.current.staticDraws());
      host.current.dataset.uploads = String(stage.current.uploads());
    }
  }, [status, animated, gesture, expression]);

  const label = `${name}, ${LABEL[status] ?? "voorbeeld"}`;
  if (failed) {
    return <>{fallback !== undefined ? fallback : <img className="aria-2d5 aria-2d5-still" style={{ width, maxWidth: "100%" }} src={ariaAssetUrl("stil")} alt={label} draggable={false} />}</>;
  }
  return (
    <div ref={host} className="aria-2d5" style={{ width, maxWidth: "100%" }} role="img" aria-label={label} data-status={status}>
      <canvas ref={background} className="aria-2d5-layer" data-layer="vast" aria-hidden />
      <canvas ref={foreground} className="aria-2d5-layer" data-layer="levend" aria-hidden />
      {meter && <span ref={readout} className="aria-2d5-meter" aria-live="off">Meten…</span>}
    </div>
  );
}
