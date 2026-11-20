// ARNET Visual Engine 3D (B229) — het gedeelde 3D-tekenvlak. Elke 3D-weergave in ARNET gebruikt dit
// onderdeel, zodat alle regels op één plek staan:
// - tekenen alleen als er iets verandert of echt beweegt (anders staat de grafische kaart stil);
// - niet tekenen als het vlak niet zichtbaar is of het venster verborgen;
// - Eco tekent hoogstens 30 beelden per seconde;
// - automatische kwaliteit op de gemeten beeldsnelheid (Balanced ⇄ Eco; Ultra alleen als je die kiest);
// - echte meting (beelden per seconde, 95%-grens, rekentijd per beeld) in data-attributen;
// - raakt de grafische kaart het tekenvlak kwijt, dan meldt het onderdeel dat (de aanroeper valt terug op 2D).
import { Canvas, useFrame, type RootState } from "@react-three/fiber";
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import type * as THREE from "three";
import { createPerformanceMonitor, loopStarted, loopStopped } from "../../lib/aria2d5/performanceMonitor";
import { tooSlow } from "../../lib/aria2d5/qualityManager";
import { PROFILES, type QualityProfile, type VisualQuality } from "../../lib/visual3d/quality";

const QUALITY_NAME: Record<VisualQuality, string> = { eco: "Eco", balanced: "Balanced", ultra: "Ultra" };

export interface Engine {
  /** Iets is veranderd: teken één keer opnieuw. */
  invalidate: () => void;
  /** Dit onderdeel beweegt echt (bijv. een lichtsignaal onderweg): blijf tekenen zolang `on` waar is. */
  setMoving: (key: string, on: boolean) => void;
  /** Mag er bewogen worden (avataranimaties aan en geen "minder beweging" van het systeem)? */
  motion: boolean;
  profile: QualityProfile;
  quality: VisualQuality;
}

const EngineContext = createContext<Engine | null>(null);

export function useEngine(): Engine {
  const e = useContext(EngineContext);
  if (!e) throw new Error("useEngine buiten Visual3DCanvas");
  return e;
}

export interface Visual3DCanvasProps {
  /** De stand die geldt (uit Instellingen, of automatisch gekozen). */
  quality: VisualQuality;
  /** Automatisch: de engine mag zelf tussen Balanced en Eco wisselen op de gemeten snelheid. */
  adaptive: boolean;
  motion: boolean;
  camera: { position: [number, number, number]; fov: number };
  label: string;
  className?: string;
  /** De grafische kaart kan niet (meer) tekenen. */
  onFail: (reason: string) => void;
  /** Toon de gemeten beeldsnelheid in de hoek. */
  meter?: boolean;
  children: ReactNode;
}

function Meter({ host, monitor, lastDraw, onReport }: { host: React.RefObject<HTMLDivElement | null>; monitor: ReturnType<typeof createPerformanceMonitor>; lastDraw: React.MutableRefObject<number>; onReport: () => void }) {
  const lastReport = useRef(0);
  useFrame(() => {
    const now = performance.now();
    monitor.frame(now, lastDraw.current);
    if (now - lastReport.current >= 1000) {
      lastReport.current = now;
      const s = monitor.stats(), el = host.current;
      if (el) {
        el.dataset.fps = s.samples ? s.fps.toFixed(1) : "";
        el.dataset.p95Ms = s.samples ? s.p95Ms.toFixed(2) : "";
        el.dataset.drawMs = s.samples ? s.drawMs.toFixed(2) : "";
        el.dataset.longFrames = String(s.longFrames);
      }
      onReport();
    }
  });
  return null;
}

export function Visual3DCanvas({ quality, adaptive, motion, camera, label, className, onFail, meter = false, children }: Visual3DCanvasProps) {
  const host = useRef<HTMLDivElement>(null);
  const readout = useRef<HTMLSpanElement>(null);
  const [level, setLevel] = useState<VisualQuality>(quality);
  useEffect(() => setLevel(quality), [quality]);
  const profile = PROFILES[level];
  const r3f = useRef<RootState | null>(null);
  const dirty = useRef(true);
  const moving = useRef(new Set<string>());
  const loop = useRef<{ wake: () => void } | null>(null);
  const monitor = useMemo(() => createPerformanceMonitor(), []);
  const lastDraw = useRef(0);
  const adapt = useRef({ slow: 0, healthy: 0, need: 12 });
  const failRef = useRef(onFail);
  failRef.current = onFail;

  const engine = useMemo<Engine>(
    () => ({
      invalidate: () => {
        dirty.current = true;
        loop.current?.wake();
      },
      setMoving: (key, on) => {
        if (on) moving.current.add(key);
        else moving.current.delete(key);
        loop.current?.wake();
      },
      motion,
      profile,
      quality: level,
    }),
    [motion, profile, level],
  );

  // De eigen tekenlus: vraagt Fiber alleen om een beeld als dat echt nodig is.
  useEffect(() => {
    const el = host.current;
    let visible = true, raf = 0, last = -Infinity, running = false;
    const shouldRun = () => visible && !document.hidden;
    const tick = (now: number) => {
      raf = 0;
      if (!shouldRun()) return stop();
      const want = dirty.current || moving.current.size > 0;
      if (!want) return stop();
      const cap = PROFILES[level].maxFps;
      if (!cap || now - last >= 1000 / cap - 3) {
        last = now;
        dirty.current = false;
        r3f.current?.invalidate();
      }
      raf = requestAnimationFrame(tick);
    };
    const start = () => {
      if (!running) {
        running = true;
        loopStarted();
        monitor.resume();
      }
      if (!raf) raf = requestAnimationFrame(tick);
    };
    function stop() {
      if (raf) cancelAnimationFrame(raf);
      raf = 0;
      if (running) {
        running = false;
        loopStopped();
        if (el) el.dataset.running = "nee";
        if (readout.current) readout.current.textContent = `Staat stil: tekent alleen bij verandering · ${QUALITY_NAME[level]}`;
      }
    }
    loop.current = {
      wake: () => {
        if (shouldRun() && (dirty.current || moving.current.size > 0)) {
          start();
          if (el) el.dataset.running = "ja";
        }
      },
    };
    const io = typeof IntersectionObserver === "undefined" || !el ? null : new IntersectionObserver(([e]) => {
      visible = e?.isIntersecting ?? false;
      if (visible) {
        dirty.current = true;
        loop.current?.wake();
      } else stop();
    });
    if (el) io?.observe(el);
    const onVis = () => (document.hidden ? stop() : (dirty.current = true, loop.current?.wake()));
    document.addEventListener("visibilitychange", onVis);
    dirty.current = true;
    loop.current.wake();
    return () => {
      stop();
      io?.disconnect();
      document.removeEventListener("visibilitychange", onVis);
      loop.current = null;
    };
  }, [level, monitor]);

  const report = useCallback(() => {
    const el = host.current;
    if (el) {
      el.dataset.quality = level;
      el.dataset.moving = [...moving.current].join(" ");
      const s = monitor.stats();
      if (readout.current) readout.current.textContent = s.samples ? `Gemeten: ${Math.round(s.fps)} beelden per seconde · ${QUALITY_NAME[level]}` : "Meten…";
      el.dataset.calls = String(r3f.current?.gl.info.render.calls ?? "");
      el.dataset.geometries = String(r3f.current?.gl.info.memory.geometries ?? "");
      el.dataset.textures = String(r3f.current?.gl.info.memory.textures ?? "");
    }
    if (!adaptive) return;
    const s = monitor.stats();
    const a = adapt.current;
    const asLevel = level === "eco" ? "laag" : "midden";
    if (level !== "eco" && tooSlow(asLevel, s)) {
      a.healthy = 0;
      if (++a.slow >= 2) {
        a.slow = 0;
        a.need = Math.min(240, a.need * 2);
        monitor.reset();
        setLevel("eco");
      }
      return;
    }
    a.slow = 0;
    if (level === "eco" && s.samples >= 20 && s.drawMs < (1000 / 30) * 0.25) {
      if (++a.healthy >= a.need) {
        a.healthy = 0;
        monitor.reset();
        setLevel("balanced");
      }
    } else a.healthy = 0;
  }, [adaptive, level, monitor]);

  const created = useCallback((state: RootState) => {
    r3f.current = state;
    const gl = state.gl as THREE.WebGLRenderer;
    // Rekentijd per beeld meten (alleen de processorkant; de grafische kaart werkt daarna nog even door).
    const render = gl.render.bind(gl);
    gl.render = (scene, cam) => {
      const t = performance.now();
      render(scene, cam);
      lastDraw.current = performance.now() - t;
    };
    gl.domElement.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      failRef.current("De grafische kaart heeft het 3D-tekenvlak losgelaten. De gewone weergave is terug.");
    });
    dirty.current = true;
    loop.current?.wake();
  }, []);

  return (
    <div ref={host} className={`v3d${className ? ` ${className}` : ""}`} role="img" aria-label={label} data-quality={level}>
      <Canvas
        frameloop="demand"
        dpr={Math.min(typeof window === "undefined" ? 1 : window.devicePixelRatio || 1, profile.dprMax)}
        gl={{ antialias: profile.antialias, alpha: true, powerPreference: profile.powerPreference }}
        shadows={profile.shadows}
        camera={{ position: camera.position, fov: camera.fov, near: 0.1, far: 100 }}
        onCreated={created}
      >
        <EngineContext.Provider value={engine}>
          <Meter host={host} monitor={monitor} lastDraw={lastDraw} onReport={report} />
          {children}
        </EngineContext.Provider>
      </Canvas>
      {meter && <span ref={readout} className="v3d-meter" aria-live="off">Meten…</span>}
    </div>
  );
}
