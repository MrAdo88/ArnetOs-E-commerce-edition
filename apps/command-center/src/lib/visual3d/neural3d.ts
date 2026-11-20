// ARNET Brain 3D Neural Web (B229) — de vorm van het web en de lichtsignalen, zonder tekenwerk.
// Alles wat beweegt, komt uit dezelfde echte gegevens als het 2D-web (lib/neural.ts): de toestand per
// onderdeel en de gebeurtenissen van de kern. Er beweegt niets "voor de sier": zonder gebeurtenis geen
// lichtsignaal, zonder echt werk geen ademende node.

import { eventRgb, NODE_ORDER, type NeuralEvent, type NodeId } from "../neural";

export type Vec3 = readonly [number, number, number];
export type WebPoint = NodeId | "core";

/** Plek van elk onderdeel. ARIA boven de kern; de rest in twee schuine ringen (diepte, als een web). */
export function nodePositions(): Record<NodeId, Vec3> {
  const out = {} as Record<NodeId, Vec3>;
  const ring = NODE_ORDER.filter((id) => id !== "aria");
  out.aria = [0, 2.9, 0.3];
  ring.forEach((id, i) => {
    const a = (i / ring.length) * Math.PI * 2 + Math.PI / ring.length;
    const outer = i % 2 === 0;
    const r = outer ? 3.6 : 2.8;
    const y = (outer ? 0.55 : -0.75) + 0.5 * Math.sin(a * 2);
    out[id] = [Math.sin(a) * r, y, Math.cos(a) * r];
  });
  return out;
}

export const CORE: Vec3 = [0, 0, 0];

/** Draden van het web: van de kern naar elk onderdeel, langs de ring, en schuin over (web-structuur). */
export function webEdges(): [WebPoint, WebPoint][] {
  const ring = NODE_ORDER.filter((id) => id !== "aria");
  const edges: [WebPoint, WebPoint][] = NODE_ORDER.map((id) => ["core", id]);
  ring.forEach((id, i) => {
    edges.push([id, ring[(i + 1) % ring.length]]);
    if (i % 2 === 0) edges.push([id, ring[(i + 2) % ring.length]]);
  });
  edges.push(["aria", "agents"], ["aria", "planning"], ["aria", "router"]);
  return edges;
}

export function pointOf(p: WebPoint, pos: Record<NodeId, Vec3>): Vec3 {
  return p === "core" ? CORE : pos[p];
}

/** Bestaat er een draad tussen a en b? */
export function connected(a: WebPoint, b: WebPoint, edges: [WebPoint, WebPoint][] = webEdges()): boolean {
  return edges.some(([x, y]) => (x === a && y === b) || (x === b && y === a));
}

export interface Pulse3D {
  /** De route langs de draden: direct, of via de kern als er geen draad is. */
  route: WebPoint[];
  rgb: string;
  /** Start en duur in seconden. */
  start: number;
  duration: number;
  /** Bij een afgeronde of mislukte taak licht het doel even op. */
  flash: "klaar" | "fout" | null;
}

/** Eén lichtsignaal per echte gebeurtenis; niets erbij verzonnen. */
export function pulsesFor(events: NeuralEvent[], now: number, edges: [WebPoint, WebPoint][] = webEdges()): Pulse3D[] {
  return events.map((e) => {
    const from: WebPoint = e.sourceId;
    const to: WebPoint = e.targetId ?? "core";
    const route: WebPoint[] = from === to ? [from, "core"] : connected(from, to, edges) || to === "core" ? [from, to] : [from, "core", to];
    return {
      route,
      rgb: eventRgb(e),
      start: now,
      duration: 0.75 * (route.length - 1) + 0.4,
      flash: e.state === "completed" ? "klaar" : e.state === "error" ? "fout" : null,
    };
  });
}

/** Waar een lichtsignaal is op tijdstip t (null = afgelopen of nog niet begonnen). Vloeiend versnellen en afremmen. */
export function pulseAt(p: Pulse3D, t: number, pos: Record<NodeId, Vec3>): Vec3 | null {
  const u = (t - p.start) / p.duration;
  if (!(u >= 0) || u > 1 + 1e-9) return null;
  const eased = u * u * (3 - 2 * u);
  const segs = p.route.length - 1;
  const f = Math.min(segs - 1e-9, eased * segs);
  const i = Math.floor(f), k = f - i;
  const a = pointOf(p.route[i], pos), b = pointOf(p.route[i + 1], pos);
  return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
}

export function rgbToHex(rgb: string): number {
  const [r, g, b] = rgb.split(",").map((v) => Math.max(0, Math.min(255, Number(v) || 0)));
  return (r << 16) | (g << 8) | b;
}
