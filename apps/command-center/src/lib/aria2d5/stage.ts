// ARIA 2.5D — het podium: twee doeken, één tekenlus (B228).
// - Het vaste doek (de achtergrond) wordt één keer getekend per grootte en daarna met rust gelaten.
// - Het levende doek (ARIA) wordt per beeld opnieuw getekend via requestAnimationFrame, met de echte
//   tijd tussen twee beelden: op 120 Hz beweegt ARIA even snel als op 60 Hz.
// - De lus stopt echt als de avatar niet zichtbaar is, het venster verborgen is, of beweging uit staat.

import { seedFor } from "../avatarAnimator";
import { createAriaController, type ControllerInput } from "./animationController";
import type { AriaImages } from "./assetLoader";
import type { AriaRenderer } from "./pixiRenderer";
import { createPerformanceMonitor, loopStarted, loopStopped, type PerfStats } from "./performanceMonitor";
import { createQualityManager, QUALITY, type QualityLevel } from "./qualityManager";
import { RIG_H, RIG_W } from "./rigData";

export interface StageOptions {
  /** De echte toestand op dit moment; wordt elk beeld opgevraagd (geen React-render per beeld). */
  input: () => ControllerInput;
  /** Ongeveer één keer per seconde: de gemeten cijfers. */
  onStats?: (stats: PerfStats, quality: QualityLevel, running: boolean) => void;
  /** Vaste kwaliteit (voor tests); anders automatisch. */
  quality?: QualityLevel;
  /** De grafische kaart is het tekenvlak definitief kwijt: toon het stilstaande beeld. */
  onFail?: () => void;
}

export interface AriaStage {
  /** Iets is veranderd (toestand, beweging aan/uit): teken opnieuw en start of stop de lus. */
  wake: () => void;
  stats: () => PerfStats;
  quality: () => QualityLevel;
  /** Hoe vaak de vaste achtergrond getekend is (hoort alleen te stijgen bij een andere grootte of kwaliteit). */
  staticDraws: () => number;
  /** Hoe vaak de afbeeldingen naar de grafische kaart zijn gestuurd. */
  uploads: () => number;
  running: () => boolean;
  dispose: () => void;
}

/** Geeft null als de browser niet kan tekenen; de aanroeper toont dan het stilstaande beeld. */
export async function createAriaStage(host: HTMLElement, background: HTMLCanvasElement, foreground: HTMLCanvasElement, images: AriaImages, options: StageOptions): Promise<AriaStage | null> {
  let bg: CanvasRenderingContext2D | null = null;
  try {
    bg = background.getContext("2d");
  } catch {
    return null;
  }
  // PixiJS pas laden als ARIA 2.5D echt getoond wordt (B231).
  const { createRenderer } = await import("./pixiRenderer");
  let renderer: AriaRenderer | null = await createRenderer(foreground, images);
  if (!bg || !renderer) return null;
  const back = bg;

  const controller = createAriaController(seedFor("aria-2d5"));
  const monitor = createPerformanceMonitor();
  const manager = createQualityManager(options.quality ?? "hoog");
  const origin = performance.now();
  let disposed = false, visible = true, lost = false, looping = false;
  let frame = 0, lastDrawn = -Infinity, lastReport = 0, staticCount = 0;
  let pixelW = 0, pixelH = 0;
  const query = typeof window !== "undefined" ? window.matchMedia?.("(prefers-reduced-motion: reduce)") : undefined;
  let reduced = query?.matches === true;

  const settings = () => QUALITY[manager.level()];
  const wantsMotion = () => options.input().moving && !reduced;

  /** Past de doeken aan op de echte grootte op het scherm en tekent de achtergrond (alleen dan) opnieuw. */
  function layout(force = false) {
    if (!renderer) return;
    const width = host.clientWidth || host.getBoundingClientRect().width || 300;
    const dpr = Math.min(window.devicePixelRatio || 1, settings().maxDpr);
    const w = Math.max(1, Math.round(width * dpr)), h = Math.max(1, Math.round((width * dpr * RIG_H) / RIG_W));
    if (!force && w === pixelW && h === pixelH) return;
    pixelW = w;
    pixelH = h;
    for (const el of [background, foreground]) {
      el.width = w;
      el.height = h;
    }
    back.imageSmoothingQuality = "high";
    back.drawImage(images.achtergrond, 0, 0, w, h);
    staticCount++;
    renderer.setGrid(settings().grid[0], settings().grid[1]);
    renderer.resize(w, h);
  }

  function draw(timestamp: number) {
    if (!renderer) return;
    const input = options.input();
    const pose = controller.step({ ...input, moving: input.moving && !reduced }, (timestamp - origin) / 1000);
    renderer.draw(pose);
  }

  function report(timestamp: number) {
    lastReport = timestamp;
    if (looping && !options.quality && manager.observe(monitor.stats())) {
      // Andere kwaliteit: andere scherpte, dus de achtergrond één keer opnieuw; de meting begint schoon.
      layout(true);
      monitor.reset();
    }
    options.onStats?.(monitor.stats(), manager.level(), looping);
  }

  function tick(timestamp: number) {
    if (!looping) return;
    frame = requestAnimationFrame(tick);
    const cap = settings().fpsCap;
    // Bij een doel van 30: sla tussenliggende schermverversingen over (met een kleine marge).
    if (cap && timestamp - lastDrawn < 1000 / cap - 3) return;
    const started = performance.now();
    draw(timestamp);
    monitor.frame(timestamp, performance.now() - started);
    lastDrawn = timestamp;
    if (timestamp - lastReport >= 1000) report(timestamp);
  }

  function start() {
    if (looping || disposed) return;
    looping = true;
    loopStarted();
    monitor.resume();
    lastDrawn = -Infinity;
    frame = requestAnimationFrame(tick);
  }

  function stop() {
    if (!looping) return;
    looping = false;
    loopStopped();
    cancelAnimationFrame(frame);
  }

  /** Bepaalt of de lus moet lopen; een stilstaand beeld wordt één keer getekend. */
  function wake() {
    if (disposed || lost) return;
    layout();
    const shown = visible && !document.hidden;
    if (shown && wantsMotion()) start();
    else {
      stop();
      if (shown) draw(performance.now());
      options.onStats?.(monitor.stats(), manager.level(), false);
    }
  }

  const observer = typeof IntersectionObserver === "undefined" ? null : new IntersectionObserver(([entry]) => {
    visible = entry?.isIntersecting ?? false;
    wake();
  });
  observer?.observe(host);
  const resizer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(() => {
    if (disposed || lost) return;
    layout();
    if (!looping && visible && !document.hidden) draw(performance.now());
  });
  resizer?.observe(host);
  const onVisibility = () => wake();
  document.addEventListener("visibilitychange", onVisibility);
  const onReduce = () => {
    reduced = query?.matches ?? false;
    wake();
  };
  query?.addEventListener?.("change", onReduce);
  // Raakt de grafische kaart het tekenvlak kwijt, dan stopt de lus; komt het terug, dan worden de
  // afbeeldingen opnieuw gestuurd en gaat alles verder. Lukt dat niet: het stilstaande beeld.
  const onLost = (event: Event) => {
    event.preventDefault();
    lost = true;
    stop();
    options.onStats?.(monitor.stats(), manager.level(), false);
  };
  const onRestored = async () => {
    renderer?.dispose();
    renderer = await createRenderer(foreground, images);
    if (disposed) {
      renderer?.dispose();
      renderer = null;
      return;
    }
    if (!renderer) {
      options.onFail?.();
      return;
    }
    lost = false;
    layout(true);
    wake();
  };
  foreground.addEventListener("webglcontextlost", onLost);
  foreground.addEventListener("webglcontextrestored", onRestored);

  layout(true);
  draw(performance.now());
  wake();

  return {
    wake,
    stats: () => monitor.stats(),
    quality: () => manager.level(),
    staticDraws: () => staticCount,
    uploads: () => renderer?.uploads() ?? 0,
    running: () => looping,
    dispose() {
      if (disposed) return;
      stop();
      disposed = true;
      observer?.disconnect();
      resizer?.disconnect();
      document.removeEventListener("visibilitychange", onVisibility);
      query?.removeEventListener?.("change", onReduce);
      foreground.removeEventListener("webglcontextlost", onLost);
      foreground.removeEventListener("webglcontextrestored", onRestored);
      renderer?.dispose();
      renderer = null;
      background.width = background.height = 0;
    },
  };
}
