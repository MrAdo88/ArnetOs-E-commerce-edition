import { describe, expect, it } from "vitest";
import { eventRgb, NODE_ORDER, STATE_RGB, type NeuralEvent } from "../neural";
import { connected, CORE, nodePositions, pulseAt, pulsesFor, rgbToHex, webEdges } from "./neural3d";

const ev = (over: Partial<NeuralEvent>): NeuralEvent => ({ eventId: "x", timestamp: 1, sourceId: "planning", category: "agent", state: "active", message: "", ...over });

describe("3D Neural Web: vorm", () => {
  it("elk onderdeel heeft een eigen plek met echte diepte; ARIA boven de kern", () => {
    const pos = nodePositions();
    expect(Object.keys(pos).sort()).toEqual([...NODE_ORDER].sort());
    const all = Object.values(pos);
    for (let i = 0; i < all.length; i++) for (let j = i + 1; j < all.length; j++) expect(Math.hypot(all[i][0] - all[j][0], all[i][1] - all[j][1], all[i][2] - all[j][2])).toBeGreaterThan(1);
    // Diepte: de onderdelen liggen voor én achter de kern, en boven én onder.
    expect(Math.min(...all.map((p) => p[2]))).toBeLessThan(-2);
    expect(Math.max(...all.map((p) => p[2]))).toBeGreaterThan(2);
    expect(Math.min(...all.map((p) => p[1]))).toBeLessThan(0);
    expect(pos.aria[1]).toBeGreaterThan(2);
  });

  it("elk onderdeel hangt aan de kern en aan zijn buren; geen dubbele draden", () => {
    const edges = webEdges();
    for (const id of NODE_ORDER) expect(connected("core", id, edges)).toBe(true);
    const keys = edges.map(([a, b]) => [a, b].sort().join("-"));
    expect(new Set(keys).size).toBe(keys.length);
    expect(edges.length).toBeGreaterThan(NODE_ORDER.length * 1.8);
  });
});

describe("3D Neural Web: lichtsignalen alleen bij echte gebeurtenissen", () => {
  it("geen gebeurtenis, geen signaal; één signaal per gebeurtenis, met dezelfde kleur als het 2D-web", () => {
    expect(pulsesFor([], 0)).toEqual([]);
    const ps = pulsesFor([ev({ state: "active", targetId: "agents" }), ev({ eventId: "y", category: "model", sourceId: "router" })], 10);
    expect(ps).toHaveLength(2);
    expect(ps[0].rgb).toBe(eventRgb(ev({ state: "active", targetId: "agents" })));
    expect(ps[1].rgb).toBe(STATE_RGB.denkt);
    expect(ps[0].start).toBe(10);
  });

  it("langs een draad als die er is, anders via de kern; zonder doel naar de kern", () => {
    const [direct] = pulsesFor([ev({ sourceId: "aria", targetId: "agents" })], 0);
    expect(direct.route).toEqual(["aria", "agents"]);
    const [via] = pulsesFor([ev({ sourceId: "web", targetId: "studio" })], 0);
    expect(connected("web", "studio")).toBe(false);
    expect(via.route).toEqual(["web", "core", "studio"]);
    const [noTarget] = pulsesFor([ev({ sourceId: "agents", targetId: undefined })], 0);
    expect(noTarget.route).toEqual(["agents", "core"]);
  });

  it("het signaal loopt van bron naar doel en is daarna weg; klaar en fout lichten het doel op", () => {
    const pos = nodePositions();
    const [p] = pulsesFor([ev({ sourceId: "aria", targetId: "agents", state: "completed" })], 5);
    expect(p.flash).toBe("klaar");
    expect(pulseAt(p, 4.9, pos)).toBeNull();
    expect(pulseAt(p, 5, pos)).toEqual(pos.aria);
    const end = pulseAt(p, 5 + p.duration, pos)!;
    expect(Math.hypot(end[0] - pos.agents[0], end[1] - pos.agents[1], end[2] - pos.agents[2])).toBeLessThan(1e-6);
    expect(pulseAt(p, 5 + p.duration + 0.01, pos)).toBeNull();
    const [via] = pulsesFor([ev({ sourceId: "web", targetId: "studio", state: "error" })], 0);
    expect(via.flash).toBe("fout");
    const mid = pulseAt(via, via.duration / 2, pos)!;
    expect(Math.hypot(...mid.map((v, i) => v - CORE[i]))).toBeLessThan(0.5); // halverwege bij de kern
    expect(pulsesFor([ev({ state: "waiting" })], 0)[0].flash).toBeNull();
  });

  it("kleuren van tekst naar getal", () => {
    expect(rgbToHex("255,0,128")).toBe(0xff0080);
    expect(rgbToHex("x,300,-5")).toBe(0x00ff00);
  });
});
