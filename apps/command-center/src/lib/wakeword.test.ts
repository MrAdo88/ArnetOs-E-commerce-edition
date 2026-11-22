// Fase B (B127): "Hey ARIA" herkennen en spraak in stukjes knippen. Puur rekenwerk; de echte
// microfoon wordt in App.test.tsx nagebootst.
import { describe, expect, it } from "vitest";
import { createSegmenter, parseWake } from "./wakeword";
import { ariaAnnounce } from "./ariaActies";

describe("Hey ARIA (B127)", () => {
  it("herkent het wekwoord, ook zoals Whisper het soms schrijft, en geeft de opdracht erna", () => {
    expect(parseWake("Hey ARIA, open Blender.")).toEqual({ rest: "open blender" });
    expect(parseWake("hé Aria open Downloads")).toEqual({ rest: "open downloads" });
    expect(parseWake("Hoi Area, wat hebben mijn agents vandaag gedaan?")).toEqual({ rest: "wat hebben mijn agents vandaag gedaan" });
    expect(parseWake("Hey Aria.")).toEqual({ rest: "" });
    expect(parseWake("OK Arya zoek de nieuwste glb")).toEqual({ rest: "zoek de nieuwste glb" });
    // Geen wekwoord: niets doen (ook niet als "aria" ergens midden in de zin staat).
    expect(parseWake("open Blender")).toBeNull();
    expect(parseWake("ik zei tegen maria hey")).toBeNull();
    expect(parseWake("hey arianne kom je eten")).toBeNull();
  });

  it("knipt spraak: start bij geluid, einde na stilte, een tik telt niet, te lang wordt afgekapt", () => {
    const seg = createSegmenter({ threshold: 0.1, silenceMs: 900, minSpeechMs: 250, maxMs: 8000 });
    expect(seg.feed(0.01, 0)).toBeNull();
    expect(seg.feed(0.5, 100)).toBe("start");
    expect(seg.feed(0.4, 600)).toBeNull();
    expect(seg.feed(0.02, 1000)).toBeNull();
    expect(seg.feed(0.02, 1600)).toBe("end");
    // Een tik van 50 ms en dan stilte: geen "end", gewoon weer wachten.
    expect(seg.feed(0.5, 3000)).toBe("start");
    expect(seg.feed(0.01, 3050)).toBeNull();
    expect(seg.feed(0.01, 4000)).toBeNull();
    expect(seg.feed(0.5, 5000)).toBe("start");
    // Doorpraten wordt na maxMs afgekapt.
    expect(seg.feed(0.5, 9000)).toBeNull();
    expect(seg.feed(0.5, 13001)).toBe("end");
    expect(seg.feed(Number.NaN, 14000)).toBeNull();
  });

  it("ARIA zegt eerst kort wat hij gaat doen", () => {
    expect(ariaAnnounce([{ type: "program", id: "linux:blender", name: "Blender" }], "nl")).toBe("Ik open Blender.");
    expect(ariaAnnounce([{ type: "program", id: "linux:blender", name: "Blender" }], "en")).toBe("Opening Blender.");
    expect(ariaAnnounce([{ type: "delegate", agent: "marketing", agentName: "Marketing", task: "posts" }, { type: "today" }], "nl")).toBe("Ik geef de opdracht aan Marketing. Daarna nog 1 stap(pen).");
    expect(ariaAnnounce([], "nl")).toBe("");
  });
  describe("alleen de stem van de spreker volgen (focus)", () => {
    /** Voert niveaus om de 50 ms en geeft de gebeurtenissen met hun tijdstip terug. */
    const run = (seg: ReturnType<typeof createSegmenter>, levels: number[], from = 0) => {
      const out: [string, number][] = [];
      levels.forEach((l, i) => {
        const ev = seg.feed(l, from + i * 50);
        if (ev) out.push([ev, from + i * 50]);
      });
      return out;
    };
    const rep = (n: number, f: (i: number) => number) => Array.from({ length: n }, (_, i) => f(i));
    /** Praten: lettergrepen op `loud` met korte dips naar het geluid van de ruimte. */
    const talk = (n: number, loud: number, room: number) => rep(n, (i) => (i % 5 === 4 ? room : loud));
    const opts = { silenceMs: 1200, maxMs: 30000 };

    it("stille kamer: werkt als altijd (begin bij praten, klaar na de stilte)", () => {
      const ev = run(createSegmenter({ ...opts, focus: true }), [...rep(10, () => 0.01), ...talk(30, 0.6, 0.01), ...rep(40, () => 0.01)]);
      expect(ev.map((e) => e[0])).toEqual(["start", "end"]);
      expect(ev[0][1]).toBe(500);
    });

    it("ventilator of constant geluid: houdt de vraag niet open en start niets", () => {
      const noise = 0.2;
      const levels = [...rep(60, () => noise), ...talk(40, 0.7, noise), ...rep(60, () => noise)];
      // Zonder focus (de oude, vaste grens): het geluid telt meteen als praten en er komt geen stilte.
      const old = run(createSegmenter(opts), levels);
      expect(old[0]).toEqual(["start", 0]);
      expect(old.some((e) => e[0] === "end")).toBe(false);
      // Met focus: niets tijdens alleen het geluid, begin bij de stem, klaar kort nadat de stem stopt.
      const ev = run(createSegmenter({ ...opts, focus: true }), levels);
      expect(ev.map((e) => e[0])).toEqual(["start", "end"]);
      expect(ev[0][1]).toBeGreaterThanOrEqual(3000);
      expect(ev[1][1]).toBeLessThanOrEqual(5000 + 1200 + 300);
    });

    it("tv of muziek zachter dan jij: je vraag gaat af als jij stopt, ook als de tv doorpraat", () => {
      const tv = (i: number) => 0.1 + 0.15 * Math.abs(Math.sin(i * 1.3)); // schommelt tussen 0,10 en 0,25
      const levels = [...rep(40, tv), ...rep(40, (i) => (i % 5 === 4 ? tv(i) : 0.8)), ...rep(60, tv)];
      expect(run(createSegmenter(opts), levels).some((e) => e[0] === "end")).toBe(false);
      const ev = run(createSegmenter({ ...opts, focus: true }), levels);
      expect(ev.map((e) => e[0])).toEqual(["start", "end"]);
      expect(ev[0][1]).toBeGreaterThanOrEqual(2000);
      expect(ev[1][1]).toBeLessThanOrEqual(4000 + 1200 + 300);
    });

    it("alleen de tv, niemand praat: er begint geen vraag", () => {
      const tv = (i: number) => 0.1 + 0.15 * Math.abs(Math.sin(i * 1.3));
      expect(run(createSegmenter({ ...opts, focus: true }), rep(200, tv))).toEqual([]);
    });

    it("meteen praten als de microfoon opengaat wordt gehoord", () => {
      const ev = run(createSegmenter({ ...opts, focus: true }), [...talk(20, 0.7, 0.02), ...rep(40, () => 0.02)]);
      expect(ev.map((e) => e[0])).toEqual(["start", "end"]);
      expect(ev[0][1]).toBeLessThanOrEqual(300);
    });

    it("een kuch aan het begin kapt de rest van de zin niet af", () => {
      const levels = [...rep(10, () => 0.02), 1, 1, ...talk(60, 0.55, 0.02), ...rep(40, () => 0.02)];
      const ev = run(createSegmenter({ ...opts, focus: true }), levels);
      expect(ev.map((e) => e[0])).toEqual(["start", "end"]);
      expect(ev[1][1]).toBeGreaterThanOrEqual(3600 + 1200 - 300);
    });
  });
});
