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
});
