import { lazy, Suspense, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type FormEvent, type ReactNode } from "react";
import { detectGpu } from "../lib/visual3d/capability";
import { resolveQuality } from "../lib/visual3d/quality";

// De 3D-weergave (B229) wordt pas geladen als iemand haar kiest: Three.js zit niet in de opstart.
const NeuralWeb3D = lazy(() => import("./visual3d/NeuralWeb3D"));
import {
  Bot,
  BookOpen,
  CalendarCheck,
  Compass,
  Database,
  Maximize2,
  Minus,
  Monitor,
  Palette,
  Plus,
  RotateCcw,
  Search,
  ShoppingCart,
  Sparkles,
  Target,
  Link2,
  Workflow,
  Wrench,
  X,
  type LucideIcon,
} from "lucide-react";
import { useApp } from "../App";
import { usePolled } from "../lib/hooks";
import { onAria, ariaSignal, type AriaSignal } from "../lib/ariaSignal";
import {
  agentViews,
  coreIntensity,
  deriveNodes,
  eventRgb,
  isLive,
  NeuralEngine,
  NODE_ORDER,
  STATE_ENERGY,
  STATE_RGB,
  STATE_WORD,
  STEP_LIVE_MS,
  timelineFor,
  type AgentView,
  type NeuralEvent,
  type NeuralSnapshot,
  type NodeId,
  type NodeState,
  type NodeView,
} from "../lib/neural";
import type { Page } from "../lib/navigatie";
import type { Agent, Approval, LogEntry, ShellLine, Task, WorkItem, WorkStep } from "../lib/types";
import { shellTime } from "../lib/liveShell";
import { useAiStatus } from "../pages/Dashboard";
import { workProgress, type AgentState } from "./AgentAvatar";

// Neuraal web (B157): het levende web op het dashboard. Elke kleur komt uit een echte
// toestand in de kern (zie lib/neural.ts); de tekening zelf verzint niets.

const ICONS: Record<NodeId, LucideIcon> = {
  aria: Sparkles,
  agents: Bot,
  kennis: BookOpen,
  tools: Wrench,
  integraties: Link2,
  n8n: Workflow,
  studio: Palette,
  ecommerce: ShoppingCart,
  router: Compass,
  geheugen: Database,
  computer: Monitor,
  planning: CalendarCheck,
  web: Search,
};

/** Waar een klik op een onderdeel naartoe gaat (bestaande schermen; niets dubbel bouwen). */
const OPEN: Record<NodeId, { label: string; page?: Page; focus?: string; rail?: boolean }> = {
  aria: { label: "Praat met ARIA", rail: true },
  agents: { label: "Opdrachten openen", page: "agents" },
  kennis: { label: "Kennis en leren openen", page: "learning" },
  tools: { label: "Werk en tools openen", page: "workspace" },
  integraties: { label: "Koppelingen openen", page: "apps" },
  n8n: { label: "n8n openen", page: "koppeling", focus: "n8n" },
  studio: { label: "Creative Studio openen", page: "creative" },
  ecommerce: { label: "Webshop openen", page: "webshop" },
  router: { label: "AI kiezen openen", page: "aiconnect" },
  geheugen: { label: "Geheugen openen", page: "settings", focus: "geheugen" },
  computer: { label: "Alle onderdelen openen", page: "launcher" },
  planning: { label: "Taken openen", page: "tasks" },
  web: { label: "Browser openen", page: "browser" },
};

const AGENT_NODE_STATE: Record<AgentState, NodeState> = {
  bezig: "bezig",
  wacht: "akkoord",
  letop: "fout",
  voltooid: "klaar",
  rust: "rust",
  gepauzeerd: "gepauzeerd",
};

const LIVE_STEP_ROOTS = 4;

// ---------------------------------------------------------------------------
// Gegevens: één set pollers voor het hele dashboard (ook Actieve Agents en Recente Activiteit).

export interface NeuralSources {
  snapshot: NeuralSnapshot;
  agents: Agent[] | null;
  work: WorkItem[] | null;
  tasks: Task[] | null;
  approvals: Approval[] | null;
  log: LogEntry[] | null;
  events: NeuralEvent[];
  /** Aanmelden voor nieuwe gebeurtenissen (lichtsignalen). */
  subscribe: (fn: (events: NeuralEvent[]) => void) => () => void;
  /** Kon een bron niet worden gelezen? (verbinding met de kern weg) */
  offline: boolean;
  /** Komen er echte seintjes van de databasewachter binnen (B166)? Anders alleen peilen. */
  direct: boolean;
}

/** Terugval-peiling: met de databasewachter (B166) werkt het web meteen bij; zonder die om de 15 s. */
const FALLBACK_MS = 15000;

export function useNeuralSources(shopLinked: boolean | null): NeuralSources {
  const { backend, stop } = useApp();
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), FALLBACK_MS);
  const work = usePolled(useCallback(() => backend.workList(), [backend]), FALLBACK_MS);
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), FALLBACK_MS);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 100), [backend]), FALLBACK_MS);
  const log = usePolled(useCallback(() => backend.readLog(20), [backend]), FALLBACK_MS);
  const memory = usePolled(useCallback(() => backend.memoryOverview(), [backend]), 30000);
  const creative = usePolled(useCallback(() => backend.creativeJobs(20), [backend]), FALLBACK_MS);
  const apps = usePolled(useCallback(() => backend.appsOverview(), [backend]), 60000);
  const secrets = usePolled(useCallback(() => backend.secretStatus(), [backend]), 60000);
  const tools = usePolled(useCallback(() => backend.workTools(), [backend]), 300000);
  const ai = useAiStatus();

  // Werkstappen alleen voor lopend hoofdwerk (begrensd), zodat tools echt oplichten.
  const liveKey = useMemo(() => {
    const now = Date.now();
    return (work.data ?? [])
      .filter((w) => w.parent_id === null && isLive(w, now))
      .slice(0, LIVE_STEP_ROOTS)
      .map((w) => w.id)
      .join(",");
  }, [work.data]);
  const loadSteps = useCallback(async () => {
    const ids = liveKey ? liveKey.split(",").map(Number) : [];
    const out: Record<number, WorkStep[]> = {};
    for (const id of ids) out[id] = await backend.workSteps(id);
    return out;
  }, [backend, liveKey]);
  const steps = usePolled(loadSteps, 10000);
  // Direct bijwerken bij een echte wijziging in de database (B166). Kort samenvoegen (150 ms) en na 1 s
  // nog één keer, voor een wijziging die binnenkwam terwijl een vorige aanvraag nog liep.
  const reloads = useRef<(() => unknown)[]>([]);
  reloads.current = [agents.reload, work.reload, tasks.reload, approvals.reload, log.reload, memory.reload, creative.reload, steps.reload];
  const [direct, setDirect] = useState(false);
  useEffect(() => {
    let first: ReturnType<typeof setTimeout> | undefined;
    let again: ReturnType<typeof setTimeout> | undefined;
    const run = () => {
      for (const r of reloads.current) void r();
    };
    const off = backend.onDataChange(() => {
      setDirect(true);
      if (first) return;
      first = setTimeout(() => {
        first = undefined;
        run();
        if (again) clearTimeout(again);
        again = setTimeout(run, 1000);
      }, 150);
    });
    return () => {
      off();
      if (first) clearTimeout(first);
      if (again) clearTimeout(again);
    };
  }, [backend]);
  const [voice, setVoice] = useState<AriaSignal>(ariaSignal());
  const mode = voice.mode;
  useEffect(() => onAria((s) => setVoice((prev) => (prev.mode === s.mode ? prev : s))), []);

  const snapshot = useMemo<NeuralSnapshot>(
    () => ({
      agents: agents.data,
      work: work.data,
      tasks: tasks.data,
      approvals: approvals.data,
      steps: steps.data,
      log: log.data,
      tools: tools.data,
      memory: memory.data,
      creative: creative.data,
      accounts: apps.data?.accounts ?? null,
      secrets: secrets.data,
      aiReady: ai.aiReady,
      aiNote: ai.aiNote,
      shopLinked,
      stop,
      voice: mode,
    }),
    [agents.data, work.data, tasks.data, approvals.data, steps.data, log.data, tools.data, memory.data, creative.data, apps.data, secrets.data, ai.aiReady, ai.aiNote, shopLinked, stop, mode],
  );

  const engine = useRef(new NeuralEngine());
  const listeners = useRef(new Set<(e: NeuralEvent[]) => void>());
  const [events, setEvents] = useState<NeuralEvent[]>([]);
  useEffect(() => {
    const fresh = engine.current.ingest(snapshot);
    if (fresh.length) {
      setEvents(engine.current.events);
      for (const l of listeners.current) l(fresh);
    }
  }, [snapshot]);
  const subscribe = useCallback((fn: (e: NeuralEvent[]) => void) => {
    listeners.current.add(fn);
    return () => {
      listeners.current.delete(fn);
    };
  }, []);

  const offline = !!(agents.error && work.error);
  return { snapshot, agents: agents.data, work: work.data, tasks: tasks.data, approvals: approvals.data, log: log.data, events, subscribe, offline, direct };
}

// ---------------------------------------------------------------------------
// Meetkunde

interface Layout {
  w: number;
  h: number;
  rx: number;
  ry: number;
}

function layoutFor(w: number, h: number): Layout {
  const ry = Math.max(80, h * 0.43);
  const rx = Math.max(100, Math.min(w * 0.43, ry * 2.2));
  return { w, h, rx, ry };
}

/** Hoe sterk de onderdelen boven- en onderaan uit elkaar gaan (het web is breder dan hoog). */
const SPREAD = 0.14;

function nodePos(i: number, n: number, l: Layout): [number, number] {
  const u = (i / n) * Math.PI * 2 - Math.PI / 2;
  // Boven- en onderaan liggen de labels naast elkaar en raken ze elkaar snel; aan de zijkanten liggen ze
  // onder elkaar en is er ruimte. Daarom daar iets meer hoek, hier iets minder (ARIA blijft bovenaan).
  const a = u - SPREAD * Math.sin(2 * u);
  return [Math.cos(a) * l.rx * 0.9, Math.sin(a) * l.ry * 0.9];
}

function satellitePos(base: [number, number], i: number, n: number): [number, number] {
  const len = Math.hypot(base[0], base[1]) || 1;
  const ux = base[0] / len;
  const uy = base[1] / len;
  const spread = Math.min(Math.PI * 0.9, 0.42 * Math.max(1, n - 1));
  const a = Math.atan2(uy, ux) + (n === 1 ? 0 : -spread / 2 + (spread * i) / (n - 1));
  // Satellieten liggen binnen het web (richting kern), zodat ze nooit buiten beeld vallen.
  const d = 92;
  return [base[0] - Math.cos(a) * d, base[1] - Math.sin(a) * d];
}

/** Voorbewerkte gloed per kleur: goedkoper dan shadowBlur in elke frame. */
const sprites = new Map<string, HTMLCanvasElement>();
function glow(rgb: string): HTMLCanvasElement | null {
  const hit = sprites.get(rgb);
  if (hit) return hit;
  if (typeof document === "undefined") return null;
  const c = document.createElement("canvas");
  c.width = c.height = 64;
  const g = c.getContext("2d");
  if (!g) return null;
  const gr = g.createRadialGradient(32, 32, 0, 32, 32, 32);
  gr.addColorStop(0, `rgba(255,255,255,0.95)`);
  gr.addColorStop(0.18, `rgba(${rgb},0.9)`);
  gr.addColorStop(0.5, `rgba(${rgb},0.25)`);
  gr.addColorStop(1, `rgba(${rgb},0)`);
  g.fillStyle = gr;
  g.fillRect(0, 0, 64, 64);
  sprites.set(rgb, c);
  return c;
}

/** Het vaste web (ringen, spaken, kruisdraden): één keer tekenen per formaat. */
function drawStaticWeb(l: Layout, dpr: number): HTMLCanvasElement | null {
  const c = document.createElement("canvas");
  const pad = 40;
  c.width = Math.ceil((l.rx * 2 + pad * 2) * dpr);
  c.height = Math.ceil((l.ry * 2 + pad * 2) * dpr);
  const g = c.getContext("2d");
  if (!g) return null;
  g.scale(dpr, dpr);
  g.translate(l.rx + pad, l.ry + pad);
  let seed = 11;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const SP = 28;
  const RINGS = [0.16, 0.3, 0.45, 0.6, 0.76, 0.93];
  const tone = (a: number) => ((Math.sin(a) + 1) / 2 < 0.5 ? "56,189,248" : "192,90,255");
  const pts = RINGS.map((r, ri) =>
    Array.from({ length: SP }, (_, k) => {
      const a = (k / SP) * Math.PI * 2 - Math.PI / 2 + (ri % 2) * 0.03;
      const wob = 1 + (rnd() - 0.5) * 0.05;
      return [Math.cos(a) * l.rx * r * wob, Math.sin(a) * l.ry * r * wob] as [number, number];
    }),
  );
  g.globalCompositeOperation = "lighter";
  for (let k = 0; k < SP; k++) {
    const a = (k / SP) * Math.PI * 2;
    g.strokeStyle = `rgba(${tone(a)},0.2)`;
    g.lineWidth = 0.8;
    g.beginPath();
    g.moveTo(0, 0);
    for (const ring of pts) g.lineTo(ring[k][0], ring[k][1]);
    g.stroke();
  }
  pts.forEach((ring, ri) => {
    for (let k = 0; k < SP; k++) {
      const a = ring[k];
      const b = ring[(k + 1) % SP];
      const mx = (a[0] + b[0]) / 2;
      const my = (a[1] + b[1]) / 2;
      g.strokeStyle = `rgba(${tone((k / SP) * Math.PI * 2)},${0.16 + ri * 0.03})`;
      g.lineWidth = 0.7;
      g.beginPath();
      g.moveTo(a[0], a[1]);
      g.quadraticCurveTo(mx * 0.9, my * 0.9, b[0], b[1]);
      g.stroke();
    }
  });
  for (let i = 0; i < 280; i++) {
    const ri = Math.floor(rnd() * (RINGS.length - 1));
    const k = Math.floor(rnd() * SP);
    const d = rnd() < 0.5 ? 1 : -1;
    const a = pts[ri][k];
    const b = pts[ri + 1][(k + d + SP) % SP];
    g.strokeStyle = `rgba(${tone((k / SP) * 6.28)},0.07)`;
    g.lineWidth = 0.6;
    g.beginPath();
    g.moveTo(a[0], a[1]);
    g.lineTo(b[0], b[1]);
    g.stroke();
  }
  pts.forEach((ring) =>
    ring.forEach((p, k) => {
      if (rnd() < 0.45) return;
      const sp = glow(tone((k / SP) * 6.28));
      if (sp) g.drawImage(sp, p[0] - 6, p[1] - 6, 12, 12);
    }),
  );
  return c;
}

interface Pulse {
  from: NodeId | "core";
  to: NodeId | "core" | null;
  rgb: string;
  start: number;
  dur: number;
}

// ---------------------------------------------------------------------------
// De tekening

interface StageProps {
  nodes: NodeView[];
  agents: AgentView[];
  intensity: number;
  big: boolean;
  selected: NodeId | "brain" | null;
  onSelect: (id: NodeId | "brain" | null) => void;
  expanded: boolean;
  subscribe: NeuralSources["subscribe"];
  focusRef: React.MutableRefObject<(() => void) | null>;
  resetRef: React.MutableRefObject<(() => void) | null>;
  zoomRef: React.MutableRefObject<((f: number) => void) | null>;
  summary: string;
  /** Verborgen achter de vergrote weergave: niet tekenen. */
  paused: boolean;
}

function reducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function Stage({ nodes, agents, intensity, big, selected, onSelect, expanded, subscribe, focusRef, resetRef, zoomRef, summary, paused }: StageProps) {
  const host = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const bgCanvas = useRef<HTMLCanvasElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  const [cam, setCam] = useState({ x: 0, y: 0, z: 1 });
  const [noCanvas, setNoCanvas] = useState(false);
  const camRef = useRef(cam);
  camRef.current = cam;
  const live = useRef({ nodes, agents, intensity, expanded });
  live.current = { nodes, agents, intensity, expanded };
  const pulses = useRef<Pulse[]>([]);
  const kick = useRef<() => void>(() => undefined);

  // Formaat volgen.
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const measure = () => setSize({ w: el.clientWidth, h: el.clientHeight });
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const layout = useMemo(() => layoutFor(size.w || 600, size.h || 400), [size.w, size.h]);
  const positions = useMemo(() => {
    const m = new Map<NodeId, [number, number]>();
    NODE_ORDER.forEach((id, i) => m.set(id, nodePos(i, NODE_ORDER.length, layout)));
    return m;
  }, [layout]);
  const shownAgents = expanded ? agents.slice(0, 10) : [];
  const coreSize = Math.min(layout.rx, layout.ry) * 0.17 * 2;
  const posRef = useRef(positions);
  posRef.current = positions;

  // Echte gebeurtenissen → lichtsignalen.
  useEffect(
    () =>
      subscribe((events) => {
        const now = performance.now();
        for (const e of events) {
          const rgb = eventRgb(e);
          pulses.current.push({ from: e.sourceId, to: e.targetId ?? null, rgb, start: now, dur: e.targetId ? 1500 : 1100 });
        }
        pulses.current = pulses.current.slice(-40);
        kick.current();
      }),
    [subscribe],
  );

  // Camera-acties voor de knoppen.
  useEffect(() => {
    resetRef.current = () => setCam({ x: 0, y: 0, z: 1 });
    zoomRef.current = (f: number) => setCam((c) => ({ ...c, z: Math.max(0.6, Math.min(2.6, c.z * f)) }));
    focusRef.current = () => {
      const busiest = [...live.current.nodes].filter((n) => n.id !== "aria").sort((a, b) => STATE_ENERGY[b.state] - STATE_ENERGY[a.state])[0];
      if (!busiest || STATE_ENERGY[busiest.state] < 0.3) {
        setCam({ x: 0, y: 0, z: 1 });
        return;
      }
      const p = posRef.current.get(busiest.id)!;
      const z = 1.5;
      setCam({ x: -p[0] * z * 0.7, y: -p[1] * z * 0.7, z });
      onSelect(busiest.id);
    };
  }, [focusRef, resetRef, zoomRef, onSelect]);

  // Tekenlus: alleen draaien als het web zichtbaar is; rust = lagere beeldsnelheid.
  useEffect(() => {
    const cv = canvas.current;
    if (!cv || size.w === 0 || paused) return;
    const ctx = cv.getContext("2d");
    if (!ctx) {
      setNoCanvas(true);
      return;
    }
    // Begint scherp (Retina/schaling); een traag apparaat zakt vanzelf naar 1×.
    let dpr = Math.min(2, window.devicePixelRatio || 1);
    const fit = () => {
      cv.width = Math.round(size.w * dpr);
      cv.height = Math.round(size.h * dpr);
    };
    fit();
    const still = reducedMotion();
    let raf = 0;
    let last = 0;
    let quality = 1;
    let avg = 16;
    let visible = true;
    let stopped = false;

    const draw = (t: number) => {
      const { nodes: ns, agents: ag, intensity: inten, expanded: exp } = live.current;
      const c = camRef.current;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, size.w, size.h);
      ctx.translate(size.w / 2 + c.x, size.h / 2 + c.y);
      ctx.scale(c.z, c.z);
      ctx.globalCompositeOperation = "lighter";
      const time = still ? 0 : t / 1000;
      const pos = posRef.current;
      // Verbindingen kern ↔ onderdeel, met stromende deeltjes bij echte activiteit.
      for (const n of ns) {
        const p = pos.get(n.id);
        if (!p) continue;
        const rgb = STATE_RGB[n.state];
        const e = STATE_ENERGY[n.state];
        const grad = ctx.createLinearGradient(0, 0, p[0], p[1]);
        grad.addColorStop(0, `rgba(${rgb},${0.15 + e * 0.65})`);
        grad.addColorStop(1, `rgba(${rgb},${0.08 + e * 0.35})`);
        ctx.strokeStyle = grad;
        ctx.lineWidth = 0.8 + e * 1.8;
        ctx.beginPath();
        ctx.moveTo(0, 0);
        ctx.lineTo(p[0], p[1]);
        ctx.stroke();
        if (e >= 0.3 && !still) {
          const sp = glow(rgb);
          const count = Math.max(1, Math.round(e * 7 * quality));
          const speed = n.state === "zoekt" ? 0.9 : n.state === "denkt" ? 0.55 : 0.4;
          // Klaar = terug naar de kern, anders van de kern naar het onderdeel.
          const back = n.state === "klaar";
          for (let k = 0; k < count; k++) {
            let f = (time * speed + k / count) % 1;
            if (back) f = 1 - f;
            const x = p[0] * f;
            const y = p[1] * f;
            const s = 5 + (k % 3 === 0 ? 5 : 0);
            if (sp) ctx.drawImage(sp, x - s, y - s, s * 2, s * 2);
          }
        }
        // Gloed rond het onderdeel; "spreekt" volgt het echte geluidsniveau van ARIA.
        let halo = 26 + e * 34;
        if (n.id === "aria" && (n.state === "spreekt" || n.state === "luistert")) halo += ariaSignal().level * 40;
        if (!still && e > 0.3) halo *= 1 + 0.08 * Math.sin(time * (n.state === "zoekt" ? 9 : n.state === "denkt" ? 5 : 3));
        const sp = glow(rgb);
        if (sp && e > 0) {
          ctx.globalAlpha = 0.35 + e * 0.5;
          ctx.drawImage(sp, p[0] - halo, p[1] - halo, halo * 2, halo * 2);
          ctx.globalAlpha = 1;
        }
      }
      // Agents als satellieten van het Agents-onderdeel.
      if (exp) {
        const base = pos.get("agents");
        if (base) {
          const list = ag.slice(0, 10);
          list.forEach((a, i) => {
            const q = satellitePos(base, i, list.length);
            const st = AGENT_NODE_STATE[a.state];
            const rgb = STATE_RGB[st];
            ctx.strokeStyle = `rgba(${rgb},${0.2 + STATE_ENERGY[st] * 0.6})`;
            ctx.lineWidth = 1 + STATE_ENERGY[st];
            ctx.beginPath();
            ctx.moveTo(base[0], base[1]);
            ctx.lineTo(q[0], q[1]);
            ctx.stroke();
            const sp = glow(rgb);
            const r = 14 + STATE_ENERGY[st] * 16 * (still ? 1 : 1 + 0.1 * Math.sin(time * 3 + i));
            if (sp) ctx.drawImage(sp, q[0] - r, q[1] - r, r * 2, r * 2);
          });
        }
      }
      // Lichtsignalen tussen onderdelen (alleen uit echte gebeurtenissen).
      const now = performance.now();
      pulses.current = pulses.current.filter((pl) => now - pl.start < pl.dur);
      for (const pl of pulses.current) {
        const f = still ? 1 : (now - pl.start) / pl.dur;
        const a = pl.from === "core" ? ([0, 0] as [number, number]) : pos.get(pl.from);
        const sp = glow(pl.rgb);
        if (!a || !sp) continue;
        if (pl.to === null) {
          const r = 20 + f * 60;
          ctx.globalAlpha = 1 - f;
          ctx.drawImage(sp, a[0] - r, a[1] - r, r * 2, r * 2);
          ctx.globalAlpha = 1;
          continue;
        }
        const b = pl.to === "core" ? ([0, 0] as [number, number]) : pos.get(pl.to);
        if (!b) continue;
        // Gebogen baan langs de kern: het signaal "reist door het brein".
        const qx = (a[0] + b[0]) * 0.18;
        const qy = (a[1] + b[1]) * 0.18;
        const x = (1 - f) ** 2 * a[0] + 2 * (1 - f) * f * qx + f * f * b[0];
        const y = (1 - f) ** 2 * a[1] + 2 * (1 - f) * f * qy + f * f * b[1];
        ctx.strokeStyle = `rgba(${pl.rgb},${0.5 * (1 - f)})`;
        ctx.lineWidth = 1.6;
        ctx.setLineDash([2, 6]);
        ctx.beginPath();
        ctx.moveTo(a[0], a[1]);
        ctx.quadraticCurveTo(qx, qy, b[0], b[1]);
        ctx.stroke();
        ctx.setLineDash([]);
        ctx.drawImage(sp, x - 16, y - 16, 32, 32);
      }
      // De kern: ademt rustig, feller bij meer echte activiteit.
      const core = Math.min(layout.rx, layout.ry) * 0.17;
      const breathe = still ? 1 : 1 + 0.06 * Math.sin(time * (1.2 + inten * 2.5));
      const coreGlow = glow("129,140,248");
      if (coreGlow) {
        ctx.globalAlpha = 0.35 + inten * 0.6;
        const r = core * (2.2 + inten * 1.4) * breathe;
        ctx.drawImage(coreGlow, -r, -r, r * 2, r * 2);
        ctx.globalAlpha = 1;
      }
      ctx.globalCompositeOperation = "source-over";
      ctx.fillStyle = "#0a0f2a";
      ctx.beginPath();
      ctx.arc(0, 0, core, 0, Math.PI * 2);
      ctx.fill();
      const ring = ctx.createLinearGradient(-core, 0, core, 0);
      ring.addColorStop(0, "#22d3ee");
      ring.addColorStop(0.5, "#818cf8");
      ring.addColorStop(1, "#e879f9");
      ctx.strokeStyle = ring;
      ctx.lineWidth = 3;
      ctx.beginPath();
      ctx.arc(0, 0, core, 0, Math.PI * 2);
      ctx.stroke();
      ctx.lineWidth = 1;
      ctx.globalAlpha = 0.55;
      const spin = still ? 0 : time * (0.3 + inten);
      ctx.beginPath();
      ctx.arc(0, 0, core * 1.18, spin, spin + 2.4);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(0, 0, core * 1.18, spin + Math.PI, spin + Math.PI + 2.2);
      ctx.stroke();
      ctx.globalAlpha = 1;
      // ARNET-logo (A).
      const L = core * 0.42;
      ctx.fillStyle = "#22d3ee";
      ctx.beginPath();
      ctx.moveTo(0, -core * 0.62);
      ctx.lineTo(L, -core * 0.02);
      ctx.lineTo(L * 0.55, -core * 0.02);
      ctx.lineTo(0, -core * 0.4);
      ctx.lineTo(-L * 0.55, -core * 0.02);
      ctx.lineTo(-L, -core * 0.02);
      ctx.closePath();
      ctx.fill();
    };

    // Beeldsnelheid volgt de echte drukte: signalen 60, druk 40, actief 24, rust 12 beelden per seconde.
    const gap = () => {
      if (pulses.current.length > 0) return 0;
      const top = Math.max(0, ...live.current.nodes.map((n) => STATE_ENERGY[n.state]));
      return top >= 0.8 ? 1000 / 40 : top >= 0.3 ? 1000 / 24 : 1000 / 12;
    };
    const loop = (t: number) => {
      raf = 0;
      if (stopped || !visible || document.hidden) return;
      // Rust: ±24 beelden per seconde is genoeg; druk: zo vloeiend als het apparaat kan.
      const minGap = gap();
      if (t - last >= minGap) {
        const t0 = performance.now();
        draw(t);
        const spent = performance.now() - t0;
        avg = avg * 0.92 + spent * 0.08;
        // Aanpassende kwaliteit: trage apparaten krijgen minder deeltjes.
        if (avg > 10 && quality > 0.3) quality -= 0.05;
        else if (avg < 5 && quality < 1) quality += 0.01;
        if (avg > 12 && dpr > 1) {
          dpr = 1;
          fit();
        }
        last = t;
      }
      raf = requestAnimationFrame(loop);
    };
    const start = () => {
      if (still) {
        draw(0);
        return;
      }
      if (!raf && !stopped && visible && !document.hidden) raf = requestAnimationFrame(loop);
    };
    kick.current = start;
    const onVis = () => start();
    document.addEventListener("visibilitychange", onVis);
    let io: IntersectionObserver | null = null;
    if (typeof IntersectionObserver !== "undefined" && host.current) {
      io = new IntersectionObserver((entries) => {
        visible = entries.some((e) => e.isIntersecting);
        start();
      });
      io.observe(host.current);
    }
    start();
    return () => {
      stopped = true;
      if (raf) cancelAnimationFrame(raf);
      document.removeEventListener("visibilitychange", onVis);
      io?.disconnect();
      kick.current = () => undefined;
    };
  }, [size.w, size.h, layout, paused]);

  // Het vaste web op een eigen laag: alleen opnieuw bij een ander formaat of camerastand.
  const staticWeb = useMemo(() => (size.w && typeof document !== "undefined" ? { layout, dpr: Math.min(2, window.devicePixelRatio || 1) } : null), [layout, size.w]);
  const webBitmap = useRef<HTMLCanvasElement | null>(null);
  useEffect(() => {
    webBitmap.current = staticWeb && !paused ? drawStaticWeb(staticWeb.layout, staticWeb.dpr) : null;
  }, [staticWeb, paused]);
  useEffect(() => {
    const cv = bgCanvas.current;
    const web = webBitmap.current;
    if (!cv || !web || !size.w || paused) return;
    const ctx = cv.getContext("2d");
    if (!ctx) return;
    const dpr = staticWeb?.dpr ?? 1;
    if (cv.width !== Math.round(size.w * dpr)) cv.width = Math.round(size.w * dpr);
    if (cv.height !== Math.round(size.h * dpr)) cv.height = Math.round(size.h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, size.w, size.h);
    ctx.translate(size.w / 2 + cam.x, size.h / 2 + cam.y);
    ctx.scale(cam.z, cam.z);
    ctx.drawImage(web, -layout.rx - 40, -layout.ry - 40, layout.rx * 2 + 80, layout.ry * 2 + 80);
  }, [cam, size.w, size.h, layout, staticWeb, paused]);

  // Bij stilstaande weergave (minder beweging) na elke verandering opnieuw tekenen.
  useEffect(() => {
    kick.current();
  }, [nodes, agents, intensity, expanded, cam]);

  // Zoomen en verschuiven met muis, touchpad en aanraking.
  const drag = useRef<{ x: number; y: number; cx: number; cy: number } | null>(null);
  const touches = useRef(new Map<number, { x: number; y: number }>());
  const pinch = useRef<number | null>(null);
  const onWheel = (e: React.WheelEvent) => {
    const f = Math.exp(-e.deltaY * 0.0015);
    const rect = host.current?.getBoundingClientRect();
    setCam((c) => {
      const z = Math.max(0.6, Math.min(2.6, c.z * f));
      if (!rect) return { ...c, z };
      // Zoom rond de muis.
      const mx = e.clientX - rect.left - rect.width / 2 - c.x;
      const my = e.clientY - rect.top - rect.height / 2 - c.y;
      return { x: c.x - mx * (z / c.z - 1), y: c.y - my * (z / c.z - 1), z };
    });
  };
  const onDown = (e: React.PointerEvent) => {
    if ((e.target as HTMLElement).closest("button")) return;
    touches.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    if (touches.current.size === 2) {
      const [a, b] = [...touches.current.values()];
      pinch.current = Math.hypot(a.x - b.x, a.y - b.y);
      drag.current = null;
    } else drag.current = { x: e.clientX, y: e.clientY, cx: camRef.current.x, cy: camRef.current.y };
  };
  const onMove = (e: React.PointerEvent) => {
    if (!touches.current.has(e.pointerId)) return;
    touches.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (touches.current.size === 2 && pinch.current) {
      const [a, b] = [...touches.current.values()];
      const d = Math.hypot(a.x - b.x, a.y - b.y);
      const f = d / pinch.current;
      pinch.current = d;
      setCam((c) => ({ ...c, z: Math.max(0.6, Math.min(2.6, c.z * f)) }));
    } else if (drag.current) {
      const d = drag.current;
      setCam((c) => ({ ...c, x: d.cx + e.clientX - d.x, y: d.cy + e.clientY - d.y }));
    }
  };
  const onUp = (e: React.PointerEvent) => {
    touches.current.delete(e.pointerId);
    if (touches.current.size < 2) pinch.current = null;
    if (touches.current.size === 0) drag.current = null;
  };

  return (
    <div
      className={`nw-stage${noCanvas ? " no-canvas" : ""}${size.w > 0 && size.w < 900 ? " compact" : ""}`}
      ref={host}
      onWheel={onWheel}
      onPointerDown={onDown}
      onPointerMove={onMove}
      onPointerUp={onUp}
      onPointerCancel={onUp}
      onClick={(e) => {
        if (e.target === e.currentTarget || (e.target as HTMLElement).tagName === "CANVAS") onSelect(null);
      }}
    >
      <canvas ref={bgCanvas} aria-hidden />
      <canvas ref={canvas} aria-hidden data-testid="neural-canvas" />
      <div className="nw-layer" style={{ transform: `translate(${cam.x}px, ${cam.y}px) scale(${cam.z})`, ["--inv" as string]: 1 / cam.z }}>
        <button
          className={`nw-core${selected === "brain" ? " sel" : ""}`}
          onClick={() => onSelect("brain")}
          aria-label={`ARNET Brain: ${summary}`}
          // Even groot als de getekende kern (die meeschaalt met zoomen); de tekst staat eronder, niet over het logo.
          style={{ width: coreSize * cam.z, height: coreSize * cam.z }}
        >
          <b>ARNET Brain</b>
          <span>{summary}</span>
        </button>
        {nodes.map((n) => {
          const p = positions.get(n.id)!;
          const Icon = ICONS[n.id];
          return (
            <button
              key={n.id}
              className={`nw-n s-${n.state}${selected === n.id ? " sel" : ""}`}
              style={{ left: p[0], top: p[1], ["--c" as string]: STATE_RGB[n.state] }}
              onClick={() => onSelect(selected === n.id ? null : n.id)}
              aria-label={`${n.title}: ${n.label}`}
              aria-pressed={selected === n.id}
              data-state={n.state}
              data-node={n.id}
            >
              <span className="nw-ic">
                <Icon size={big ? 15 : 13} aria-hidden />
              </span>
              <span className="nw-t">
                <b>{n.title}</b>
                <span>
                  <i />
                  {n.label}
                  {n.progress !== null && ` · ${n.progress}%`}
                </span>
              </span>
            </button>
          );
        })}
        {shownAgents.map((a, i) => {
          const q = satellitePos(positions.get("agents")!, i, shownAgents.length);
          const st = AGENT_NODE_STATE[a.state];
          return (
            <span key={a.id} className={`nw-sat s-${st}`} style={{ left: q[0], top: q[1], ["--c" as string]: STATE_RGB[st] }} title={a.task ?? STATE_WORD[st]} data-agent={a.id}>
              {a.name}
            </span>
          );
        })}
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Panelen rondom

function timeOf(iso: string | number | null): string {
  if (iso === null) return "";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? "" : d.toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" });
}

const PILL: Record<AgentState, [string, NodeState]> = {
  bezig: ["Werkt", "bezig"],
  wacht: ["Wacht", "akkoord"],
  letop: ["Let op", "fout"],
  voltooid: ["Klaar", "klaar"],
  rust: ["Rust", "rust"],
  gepauzeerd: ["Gepauzeerd", "gepauzeerd"],
};

function Side({ src, agents, big }: { src: NeuralSources; agents: AgentView[]; big: boolean }) {
  const now = Date.now();
  const active = agents.filter((a) => a.state !== "rust");
  const roots = (src.work ?? []).filter((w) => w.parent_id === null && isLive(w, now));
  const steps = Object.entries(src.snapshot.steps ?? {})
    .flatMap(([root, list]) => list.map((s) => ({ ...s, root: Number(root) })))
    .filter((s) => s.kind === "gereedschap" || s.kind === "fout")
    .sort((a, b) => b.at.localeCompare(a.at))
    .slice(0, 3);
  const pill = (state: NodeState, text: string) => (
    <em className={`nw-pill s-${state}`} style={{ ["--c" as string]: STATE_RGB[state] }}>
      {text}
    </em>
  );
  return (
    <aside className="nw-side" aria-label="Wat er nu gebeurt">
      <div className="nw-box">
        <h4>
          Actieve agents <span>{src.agents ? `${active.length} / ${agents.length}` : "–"}</span>
        </h4>
        {src.agents === null && <p className="nw-none">Laden…</p>}
        {src.agents && active.length === 0 && <p className="nw-none">Alle agents rusten.</p>}
        {active.slice(0, big ? 8 : 4).map((a) => (
          <div className="nw-row" key={a.id}>
            <span className="nw-dot" style={{ background: `rgb(${STATE_RGB[PILL[a.state][1]]})` }} />
            <span className="nw-name">{a.name}</span>
            {pill(PILL[a.state][1], PILL[a.state][0])}
          </div>
        ))}
      </div>
      <div className="nw-box">
        <h4>
          Lopende taken <span>{src.work ? roots.length : "–"}</span>
        </h4>
        {src.work && roots.length === 0 && <p className="nw-none">Geen lopend werk.</p>}
        {roots.slice(0, big ? 5 : 3).map((w) => {
          const pct = workProgress(w, src.work ?? []);
          return (
            <div key={w.id} className="nw-task">
              <span className="nw-name">{w.title}</span>
              <div className={`nw-bar${pct === null ? " unknown" : ""}`} role="progressbar" aria-label={w.title} aria-valuenow={pct ?? undefined} aria-valuemin={0} aria-valuemax={100}>
                <b style={pct === null ? undefined : { width: `${pct}%` }} />
              </div>
              <small>
                {w.agent_name} · {pct === null ? "voortgang onbekend" : `${pct}% van de deelstappen`}
              </small>
            </div>
          );
        })}
      </div>
      <div className="nw-box">
        <h4>Tools nu</h4>
        {steps.length === 0 && <p className="nw-none">Er draait nu geen tool.</p>}
        {steps.map((s) => {
          const fresh = Date.now() - Date.parse(s.at) < STEP_LIVE_MS;
          const st: NodeState = !s.ok || s.kind === "fout" ? "fout" : fresh ? "tool" : "klaar";
          return (
            <div className="nw-row" key={`${s.root}:${s.id}`}>
              <span className="nw-dot" style={{ background: `rgb(${STATE_RGB[st]})` }} />
              <span className="nw-name" title={s.output}>
                {s.tool ?? s.kind}
              </span>
              {pill(st, st === "fout" ? "mislukt" : st === "tool" ? "loopt" : "klaar")}
            </div>
          );
        })}
      </div>
    </aside>
  );
}

function Timeline({ src }: { src: NeuralSources }) {
  const tl = timelineFor(src.work, src.snapshot.steps);
  const ICON: Record<string, string> = { invoer: "💬", aria: "✨", agent: "🤖", tool: "🔧", resultaat: "🏁" };
  return (
    <div className="nw-tl" aria-label="Live verloop">
      <span className="nw-tl-lab">Live verloop:</span>
      {!tl && <span className="nw-none">Nog geen taak uitgevoerd.</span>}
      {tl?.map((s, i) => (
        <span key={s.kind} className="nw-tl-item">
          {i > 0 && (
            <span className="nw-tl-ar" aria-hidden>
              →
            </span>
          )}
          <span className={`nw-tl-st t-${s.state}`} data-step={s.kind}>
            <span aria-hidden>{ICON[s.kind]}</span> {s.label}
            {s.at && s.kind === "invoer" ? ` ${timeOf(s.at)}` : ""}
          </span>
        </span>
      ))}
    </div>
  );
}

function Detail({ id, nodes, agents, events, expanded, setExpanded, onClose, onLeave, summary }: { onLeave?: () => void; id: NodeId | "brain"; nodes: NodeView[]; agents: AgentView[]; events: NeuralEvent[]; expanded: boolean; setExpanded: (v: boolean) => void; onClose: () => void; summary: string }) {
  const { navigate, openRail, allPages, setRailAgent } = useApp();
  // B297: een knop die naar een pagina of naar ARIA gaat, sluit eerst de vergrote weergave. Die ligt over
  // de hele app heen: zonder sluiten opende de pagina erachter en leek het alsof de knop niets deed.
  const go = (action: () => void) => {
    onLeave?.();
    action();
  };
  if (id === "brain") {
    const busy = nodes.filter((n) => STATE_ENERGY[n.state] >= 0.3);
    return (
      <div className="nw-detail" role="dialog" aria-label="ARNET Brain">
        <button className="nw-x" onClick={onClose} aria-label="Sluiten">
          <X size={14} />
        </button>
        <h5>ARNET Brain</h5>
        <p>{summary}</p>
        <p className="nw-sub">Het midden verbindt alle onderdelen. Hoe meer er echt gebeurt, hoe feller het gloeit.</p>
        {busy.map((n) => (
          <div className="nw-k" key={n.id}>
            <span>{n.title}</span>
            <b>{n.label}</b>
          </div>
        ))}
      </div>
    );
  }
  const n = nodes.find((x) => x.id === id);
  if (!n) return null;
  const open = OPEN[id];
  const recentEvents = events.filter((e) => e.sourceId === id || e.targetId === id).slice(-5).reverse();
  const canOpen = open.rail || (open.page && allPages.includes(open.page));
  return (
    <div className="nw-detail" role="dialog" aria-label={n.title} style={{ ["--c" as string]: STATE_RGB[n.state] }}>
      <button className="nw-x" onClick={onClose} aria-label="Sluiten">
        <X size={14} />
      </button>
      <h5>{n.title}</h5>
      <span className="nw-dstate">
        ● {STATE_WORD[n.state]} — {n.label}
      </span>
      <p className="nw-sub">{n.role}</p>
      <div className="nw-k">
        <span>Actieve taak</span>
        <b>{n.task ?? "Geen"}</b>
      </div>
      {n.progress !== null && (
        <div className="nw-k">
          <span>Voortgang</span>
          <b>{n.progress}%</b>
        </div>
      )}
      {n.agents.length > 0 && (
        <div className="nw-k">
          <span>Agents</span>
          <b>{n.agents.join(", ")}</b>
        </div>
      )}
      {n.tools.length > 0 && (
        <div className="nw-k">
          <span>Tools</span>
          <b>{n.tools.join(", ")}</b>
        </div>
      )}
      {n.problems.filter(Boolean).length > 0 && (
        <div className="nw-problems">
          {n.problems.filter(Boolean).slice(0, 3).map((p, i) => (
            <p key={i}>⚠ {p}</p>
          ))}
        </div>
      )}
      <div className="nw-ev">
        <b>Recente gebeurtenissen</b>
        {recentEvents.length === 0 && <p className="nw-none">Nog niets gezien sinds je het dashboard opende.</p>}
        {recentEvents.map((e) => (
          <p key={e.eventId}>
            <time>{timeOf(e.timestamp)}</time> {e.message}
          </p>
        ))}
      </div>
      <div className="nw-acts">
        {canOpen && (
          <button
            className="btn"
            onClick={() =>
              go(() => {
                if (open.rail) {
                  setRailAgent("aria");
                  openRail("aria");
                } else if (open.page) navigate(open.page, open.focus ?? null);
              })
            }
          >
            {open.label}
          </button>
        )}
        {id === "agents" && agents.length > 0 && (
          <button className="btn ghost" onClick={() => setExpanded(!expanded)} aria-pressed={expanded}>
            {expanded ? "Agents inklappen" : "Agents uitklappen"}
          </button>
        )}
        {n.state === "akkoord" && allPages.includes("approvals") && (
          <button className="btn ghost" onClick={() => go(() => navigate("approvals"))}>
            Naar goedkeuringen
          </button>
        )}
      </div>
    </div>
  );
}

const LEGEND: [NodeState, string][] = [
  ["actief", "Actief"],
  ["bezig", "Bezig"],
  ["zoekt", "Zoekt"],
  ["denkt", "Denkt"],
  ["tool", "Tool"],
  ["sync", "Sync"],
  ["akkoord", "Akkoord nodig"],
  ["klaar", "Klaar"],
  ["fout", "Fout"],
  ["uit", "Niet gekoppeld"],
];

function Panel({ src, shell, big, onExpand, onClose, paused = false, widgets, top, compact = false }: { src: NeuralSources; shell: ShellFeed; big: boolean; onExpand?: () => void; onClose?: () => void; paused?: boolean; widgets?: ReactNode; top?: ReactNode; compact?: boolean }) {
  const [tick, setTick] = useState(0);
  // Elke 15 s opnieuw afleiden: "klaar" en "fout" verlopen vanzelf, ook zonder nieuwe gegevens.
  useEffect(() => {
    const t = setInterval(() => setTick((x) => x + 1), 15000);
    return () => clearInterval(t);
  }, []);
  const nodes = useMemo(() => deriveNodes(src.snapshot), [src.snapshot, tick]); // eslint-disable-line react-hooks/exhaustive-deps
  const agents = useMemo(() => agentViews(src.snapshot, Date.now()), [src.snapshot, tick]); // eslint-disable-line react-hooks/exhaustive-deps
  const intensity = coreIntensity(nodes);
  const [selected, setSelected] = useState<NodeId | "brain" | null>(null);
  const [expanded, setExpanded] = useState(false);
  const focusRef = useRef<(() => void) | null>(null);
  const resetRef = useRef<(() => void) | null>(null);
  const zoomRef = useRef<((f: number) => void) | null>(null);
  const working = agents.filter((a) => a.state === "bezig").length;
  const summary =
    src.agents === null
      ? "Laden…"
      : src.snapshot.stop?.active
        ? "Noodstop actief"
        : working
          ? `${working} ${working === 1 ? "agent" : "agents"} actief`
          : nodes.some((n) => STATE_ENERGY[n.state] >= 0.7)
            ? "Bezig"
            : nodes.some((n) => n.state === "akkoord")
              ? "Wacht op jou"
              : "Rustig";
  const select = useCallback((id: NodeId | "brain" | null) => setSelected(id), []);
  // 3D (B229): alleen in de vergrote weergave en alleen met WebGL2. Het dashboard zelf blijft 2D.
  const { weergave } = useApp();
  const [view3d, setView3d] = useState(false);
  const [note3d, setNote3d] = useState<string | null>(null);
  const gpu = useMemo(() => (big ? detectGpu() : null), [big]);
  const quality = gpu ? resolveQuality(weergave.visual_kwaliteit, gpu) : null;
  const show3d = big && view3d && quality !== null;
  const detail = selected ? <Detail id={selected} nodes={nodes} agents={agents} events={src.events} expanded={expanded} setExpanded={setExpanded} onClose={() => setSelected(null)} onLeave={big ? onClose : undefined} summary={summary} /> : null;

  return (
    <section className={`nw${big ? " big" : ""}${top && !big ? " with-top" : ""}${compact && !big ? " compact" : ""}`} aria-label="ARNET Brain · Neuraal web" data-testid={big ? "neural-web-big" : "neural-web"}>
      {top && !big && <div className="nw-top">{top}</div>}
      <div className="nw-head">
        <div>
          <h3>{compact && !big ? "ARNET Brain" : "ARNET Brain · Neuraal web"}</h3>
          {!(compact && !big) && <small>Wat ARNET nu echt doet: elk lampje is een echte gebeurtenis</small>}
        </div>
        <span
          className={`nw-live${src.offline ? " off" : ""}`}
          data-direct={src.direct ? "ja" : "nee"}
          title={src.direct ? "Direct: ARNET seint elke wijziging meteen" : "Ververst om de 15 seconden tot het eerste seintje binnenkomt"}
        >
          <i />
          {/* "Actueel" en niet "Live": dit gaat over het overzicht van wat ARNET doet, niet over de AI (die kan offline zijn). */}
          {src.offline ? "Geen verbinding" : "Actueel"}
        </span>
        <div className="nw-btns">
          {big && (
            <span className="nw-view" role="group" aria-label="Weergave van het web">
              <button aria-pressed={!show3d} onClick={() => setView3d(false)}>
                2D
              </button>
              <button
                aria-pressed={show3d}
                disabled={quality === null}
                title={quality === null ? gpu?.reason ?? "3D is hier niet beschikbaar" : "Draaien, kantelen en zoomen; klik een onderdeel aan"}
                onClick={() => {
                  setNote3d(null);
                  setView3d(true);
                }}
              >
                3D
              </button>
            </span>
          )}
          {!(compact && !big) && (<>
          <button onClick={() => focusRef.current?.()} title="Volg de drukste taak">
            <Target size={13} aria-hidden /> Volg taak
          </button>
          <button onClick={() => zoomRef.current?.(1.2)} aria-label="Inzoomen">
            <Plus size={13} />
          </button>
          <button onClick={() => zoomRef.current?.(1 / 1.2)} aria-label="Uitzoomen">
            <Minus size={13} />
          </button>
          <button onClick={() => resetRef.current?.()} title="Beeld herstellen">
            <RotateCcw size={13} aria-hidden /> Reset
          </button>
          </>)}
          {onExpand && (
            <button onClick={onExpand}>
              <Maximize2 size={13} aria-hidden /> Vergroten
            </button>
          )}
          {onClose && (
            <button onClick={onClose} aria-label="Vergrote weergave sluiten">
              <X size={13} aria-hidden /> Sluiten
            </button>
          )}
        </div>
      </div>
      {widgets && !big && <div className="nw-widgets">{widgets}</div>}
      <div className="nw-body">
        {!(compact && !big) && <Side src={src} agents={agents} big={big} />}
        {!(compact && !big) && <LiveShell shell={shell} />}
        <div className="nw-center">
          {note3d && big && <p className="nw-3d-note" role="status">{note3d}</p>}
          {show3d ? (
            <Suspense fallback={<p className="nw-3d-note">3D laden…</p>}>
              <NeuralWeb3D
                nodes={nodes}
                subscribe={src.subscribe}
                selected={selected}
                onSelect={select}
                quality={quality}
                adaptive={(weergave.visual_kwaliteit ?? "auto") === "auto"}
                motion={weergave.motion && !reducedMotion()}
                focusRef={focusRef}
                resetRef={resetRef}
                zoomRef={zoomRef}
                summary={summary}
                onFail={(reason) => {
                  setView3d(false);
                  setNote3d(reason);
                }}
              />
            </Suspense>
          ) : (
          <Stage
            nodes={nodes}
            agents={agents}
            intensity={intensity}
            big={big}
            selected={selected}
            onSelect={select}
            expanded={expanded}
            subscribe={src.subscribe}
            focusRef={focusRef}
            resetRef={resetRef}
            zoomRef={zoomRef}
            summary={summary}
            paused={paused}
          />
          )}
          {big && (
            <div className="nw-legend" aria-label="Kleuren">
              {LEGEND.map(([s, t]) => (
                <span key={s}>
                  <i style={{ background: `rgb(${STATE_RGB[s]})` }} />
                  {t}
                </span>
              ))}
            </div>
          )}
          {selected && !big && detail}
        </div>
        {/* Vergroot: details in een eigen kolom, zodat ze geen onderdelen van het web bedekken. */}
        {selected && big && <div className="nw-dcol">{detail}</div>}
      </div>
      <Timeline src={src} />
    </section>
  );
}

/** Live Shell (B159): wat de kern teruggeeft; `error` = laatste ophaalpoging mislukt. */
interface ShellFeed {
  lines: ShellLine[] | null;
  error: string | null;
}

/** Hoeveel regels de shell ophaalt en vasthoudt (de kern begrenst ook zelf). */
export const SHELL_LINES = 200;

/**
 * Live Shell (B159): alleen-lezen uitvoer van ARNET OS, linksonder in het web. Geen knoppen, niets
 * uit te voeren; alleen scrollen om eerdere regels te lezen. De tekst komt al afgeschermd uit de kern
 * en wordt als gewone tekst getoond (nooit als HTML). Staat de gebruiker onderaan, dan schuift de
 * nieuwste regel mee in beeld; scrolt hij omhoog, dan blijft de plek staan.
 */
/** Max. aantal eigen opdrachten dat de shell als echo onthoudt (alleen in dit scherm, niet bewaard). */
const SHELL_MINE = 5;

function LiveShell({ shell }: { shell: ShellFeed }) {
  const { askAria } = useApp();
  const [draft, setDraft] = useState("");
  // Eigen opdrachten direct tonen; wat ARIA daarna echt doet, komt via de kern in de regels (actielogboek).
  const [mine, setMine] = useState<{ key: string; at: string; text: string }[]>([]);
  const submit = (e: FormEvent) => {
    e.preventDefault();
    const t = draft.trim();
    if (!t) return;
    askAria(t);
    setDraft("");
    atEnd.current = true;
    const at = new Date().toISOString();
    setMine((m) => [...m, { key: `mine-${at}-${m.length}`, at, text: `› ${t}  (naar ARIA)` }].slice(-SHELL_MINE));
  };
  const ref = useRef<HTMLDivElement>(null);
  const atEnd = useRef(true);
  const onScroll = () => {
    const el = ref.current;
    if (el) atEnd.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
  };
  useLayoutEffect(() => {
    const el = ref.current;
    if (el && atEnd.current) el.scrollTop = el.scrollHeight;
  }, [shell.lines, mine]);
  const { lines, error } = shell;
  // Eigen opdrachten op tijd tussen de echte regels (stabiel: bij gelijke tijd blijft de volgorde).
  const rows =
    lines === null
      ? null
      : [...lines.map((l) => ({ ...l, mine: false })), ...mine.map((m) => ({ ...m, mine: true }))]
          .map((r, i) => ({ r, i, t: Date.parse(r.at) || 0 }))
          .sort((a, b) => a.t - b.t || a.i - b.i)
          .map((x) => x.r);
  const last = rows && rows.length ? rows.length - 1 : -1;
  return (
    <div className="nw-shell">
      <div className="nw-shell-hd" aria-hidden="true">
        <i className={error ? "off" : undefined} />
        {error ? "ARNET OS · GEEN VERBINDING" : "ARNET OS · LIVE"}
      </div>
      <div className="nw-shell-rows" ref={ref} onScroll={onScroll} role="log" aria-live="polite" aria-label="Live Shell: wat ARNET OS nu doet" tabIndex={0}>
        {lines === null ? (
          <p className="nw-shell-note">{error ? "Geen verbinding met de kern." : "Laden…"}</p>
        ) : rows === null || rows.length === 0 ? (
          <p className="nw-shell-note">Nog geen activiteit.</p>
        ) : (
          rows.map((l, i) => (
            <div className={`nw-shell-l${l.mine ? " mine" : ""}`} key={l.key}>
              <span className="nw-shell-t">{shellTime(l.at)}</span>
              <span className="nw-shell-x">
                {l.text}
                {i === last && <span className="nw-shell-cur" aria-hidden="true" />}
              </span>
            </div>
          ))
        )}
      </div>
      <form className="nw-shell-in" onSubmit={submit}>
        <span aria-hidden="true">›</span>
        <input
          aria-label="Opdracht aan ARNET (gaat naar ARIA)"
          placeholder="Geef ARNET een opdracht…"
          value={draft}
          maxLength={500}
          onChange={(e) => setDraft(e.target.value)}
        />
      </form>
    </div>
  );
}

/** Het neurale web in het dashboard, met een vergrote weergave. */
export function NeuralWeb({ src, children, top, compact = false }: { src: NeuralSources; children?: ReactNode; top?: ReactNode; compact?: boolean }) {
  const { backend } = useApp();
  const feed = usePolled(useCallback(() => backend.liveShell(SHELL_LINES), [backend]), 3000);
  const shell: ShellFeed = { lines: feed.data, error: feed.error };
  const [big, setBig] = useState(false);
  const closeRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!big) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setBig(false);
    };
    window.addEventListener("keydown", onKey);
    closeRef.current?.querySelector<HTMLButtonElement>("button[aria-label='Vergrote weergave sluiten']")?.focus();
    return () => window.removeEventListener("keydown", onKey);
  }, [big]);
  return (
    <>
      <Panel src={src} shell={shell} big={false} onExpand={() => setBig(true)} paused={big} widgets={children} top={top} compact={compact} />
      {big && (
        <div className="nw-overlay" role="dialog" aria-modal="true" aria-label="Neuraal web, vergroot" ref={closeRef} onClick={(e) => e.target === e.currentTarget && setBig(false)}>
          <Panel src={src} shell={shell} big onClose={() => setBig(false)} />
        </div>
      )}
    </>
  );
}

