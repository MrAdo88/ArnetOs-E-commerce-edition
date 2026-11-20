// ARIA 2.5D — het podium: twee doeken, één tekenlus (B227).
// - Het vaste doek (kamer) wordt één keer getekend per grootte en daarna met rust gelaten.
// - Het levende doek (ARIA, bladeren, gloed) wordt per beeld opnieuw getekend via requestAnimationFrame,
//   met de echte tijd tussen twee beelden: op 120 Hz beweegt ARIA even snel als op 60 Hz.
// - De lus stopt echt als de avatar niet zichtbaar is, het venster verborgen is, of beweging uit staat.

import { seedFor } from "../avatarAnimator";
import { createAriaController, type ControllerInput } from "./animationController";
import { createPerformanceMonitor, loopStarted, loopStopped, type PerfStats } from "./performanceMonitor";
import { createQualityManager, QUALITY, type QualityLevel } from "./qualityManager";
import { drawCharacter } from "./rig";
import { drawDynamicEnvironment, drawStaticEnvironment, drawStatusGlow, SCENE_H, SCENE_W } from "./scene";

export interface StageOptions {
  /** De echte toestand op dit moment; wordt elk beeld opgevraagd (geen React-render per beeld). */
  input: () => ControllerInput;
  /** Ongeveer één keer per seconde: de gemeten cijfers. */
  onStats?: (stats: PerfStats, quality: QualityLevel, running: boolean) => void;
  /** Bij het verschijnen één keer zwaaien. */
  greet?: boolean;
  /** Vaste kwaliteit (voor tests); anders automatisch. */
  quality?: QualityLevel;
}

export interface AriaStage {
  /** Iets is veranderd (toestand, beweging aan/uit): teken opnieuw en start of stop de lus. */
  wake: () => void;
  stats: () => PerfStats;
  quality: () => QualityLevel;
  /** Hoe vaak het vaste doek getekend is (hoort alleen te stijgen bij een andere grootte of kwaliteit). */
  staticDraws: () => number;
  running: () => boolean;
  dispose: () => void;
}

/** Geeft null als de browser geen tekenvlak kan geven; de aanroeper toont dan het stilstaande portret. */
export function createAriaStage(host: HTMLElement, background: HTMLCanvasElement, foreground: HTMLCanvasElement, options: StageOptions): AriaStage | null {
  let bg: CanvasRenderingContext2D | null = null, fg: CanvasRenderingContext2D | null = null;
  try {
    bg = background.getContext("2d");
    fg = foreground.getContext("2d");
  } catch {
    return null;
  }
  if (!bg || !fg) return null;
  const back = bg, front = fg;

  const controller = createAriaController(seedFor("aria-2d5"));
  const monitor = createPerformanceMonitor();
  const manager = createQualityManager(options.quality ?? "hoog");
  const origin = performance.now();
  let disposed = false, visible = true, lost = false, looping = false;
  let frame = 0, lastDrawn = -Infinity, lastReport = 0, staticCount = 0;
  let scale = 0, cssWidth = 0;
  const query = typeof window !== "undefined" ? window.matchMedia?.("(prefers-reduced-motion: reduce)") : undefined;
  let reduced = query?.matches === true;
  if (options.greet) controller.greet();

  const settings = () => QUALITY[manager.level()];
  const wantsMotion = () => options.input().moving && !reduced;

  /** Past de doeken aan op de echte grootte op het scherm en tekent de kamer (alleen dan) opnieuw. */
  function layout(force = false) {
    const width = host.clientWidth || host.getBoundingClientRect().width || SCENE_W;
    const dpr = Math.min(window.devicePixelRatio || 1, settings().maxDpr);
    const next = (width * dpr) / SCENE_W;
    if (!force && Math.abs(next - scale) < 0.01 && width === cssWidth) return;
    scale = next;
    cssWidth = width;
    const w = Math.max(1, Math.round(SCENE_W * scale)), h = Math.max(1, Math.round(SCENE_H * scale));
    for (const el of [background, foreground]) {
      el.width = w;
      el.height = h;
    }
    back.setTransform(scale, 0, 0, scale, 0, 0);
    drawStaticEnvironment(back, settings().effects);
    staticCount++;
  }

  function draw(timestamp: number) {
    const input = options.input();
    const moving = input.moving && !reduced;
    const t = (timestamp - origin) / 1000;
    const pose = controller.step({ ...input, moving }, t);
    front.setTransform(1, 0, 0, 1, 0, 0);
    front.clearRect(0, 0, foreground.width, foreground.height);
    front.setTransform(scale, 0, 0, scale, 0, 0);
    drawDynamicEnvironment(front, pose.leaf, pose.highlight, t);
    drawCharacter(front, pose, settings().effects);
    drawStatusGlow(front, pose.face.glow);
  }

  function report(timestamp: number) {
    lastReport = timestamp;
    const stats = monitor.stats();
    if (looping && !options.quality && manager.observe(stats)) {
      // Andere kwaliteit: andere scherpte, dus de kamer één keer opnieuw; de meting begint schoon.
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
  // Raakt de browser het tekenvlak kwijt (zeldzaam), dan stopt de lus; komt het terug, dan begint alles schoon.
  const onLost = (event: Event) => {
    event.preventDefault();
    lost = true;
    stop();
  };
  const onRestored = () => {
    lost = false;
    scale = 0;
    wake();
  };
  for (const el of [background, foreground]) {
    el.addEventListener("contextlost", onLost);
    el.addEventListener("contextrestored", onRestored);
  }

  layout(true);
  draw(performance.now());
  wake();

  return {
    wake,
    stats: () => monitor.stats(),
    quality: () => manager.level(),
    staticDraws: () => staticCount,
    running: () => looping,
    dispose() {
      if (disposed) return;
      stop();
      disposed = true;
      observer?.disconnect();
      resizer?.disconnect();
      document.removeEventListener("visibilitychange", onVisibility);
      query?.removeEventListener?.("change", onReduce);
      for (const el of [background, foreground]) {
        el.removeEventListener("contextlost", onLost);
        el.removeEventListener("contextrestored", onRestored);
        // Geheugen van de doeken meteen vrijgeven.
        el.width = el.height = 0;
      }
    },
  };
}
