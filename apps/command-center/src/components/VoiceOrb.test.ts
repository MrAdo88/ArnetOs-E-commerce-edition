import { describe, expect, it } from "vitest";
import { voiceOrbBars, voiceOrbMode, voiceOrbStatusText, voiceOrbWavePath } from "./VoiceOrb";

describe("Concept B audio orb", () => {
  it("stays silent without real audio", () => {
    expect(voiceOrbBars([0, 0, 0])).toEqual(Array(64).fill(0));
  });
  it("ignores nonfinite and negative input", () => {
    expect(voiceOrbBars([Number.NaN, -1, Infinity])).toEqual(Array(64).fill(0));
  });
  it("reacts to real audio without exceeding the allowed range", () => {
    const bars = voiceOrbBars([0.4, 0.8, 0.2]);
    expect(bars).toHaveLength(64);
    expect(Math.max(...bars)).toBeGreaterThan(0.4);
    expect(bars.every((v) => Number.isFinite(v) && v >= 0 && v <= 1)).toBe(true);
  });
  it("does not display leftover microphone samples after recording stops", () => {
    expect(voiceOrbBars([0.9, 0.7, 0.5], false)).toEqual(Array(64).fill(0));
  });
  it("clamps over-range input", () => {
    expect(voiceOrbBars([10, 0, 0])).toEqual(voiceOrbBars([1, 0, 0]));
  });
  it("changes halo geometry only when measured audio levels change", () => {
    const silence = voiceOrbWavePath(voiceOrbBars([0, 0, 0]));
    const speaking = voiceOrbWavePath(voiceOrbBars([0.7, 0.5, 0.9]));
    expect(speaking).not.toBe(silence);
    expect(voiceOrbWavePath(voiceOrbBars([0, 0, 0]))).toBe(silence);
  });
  it("renders a closed smooth halo instead of a jagged line polygon", () => {
    const path = voiceOrbWavePath(voiceOrbBars([0.6, 0.4, 0.8]));
    expect(path.startsWith("M ")).toBe(true);
    expect(path).toContain(" C ");
    expect(path.endsWith(" Z")).toBe(true);
    expect(path).not.toContain("NaN");
  });
  it("supports empty or very short halo data", () => {
    expect(voiceOrbWavePath([])).toBe("");
    expect(voiceOrbWavePath([0])).toMatch(/^M .* Z$/);
    expect(voiceOrbWavePath([0, 1])).toContain(" L ");
  });
  it("prioritizes speaking when wake listening remains armed", () => {
    expect(voiceOrbMode("spreekt", true)).toBe("speaking");
    expect(voiceOrbMode("verwerkt", true)).toBe("processing");
    expect(voiceOrbMode("stil", true)).toBe("listening");
    expect(voiceOrbMode("luistert", false)).toBe("listening");
    expect(voiceOrbMode("verwerkt", false)).toBe("processing");
    expect(voiceOrbMode("geen_microfoon", false)).toBe("idle");
  });
  it("never reports microphone off when Hey ARIA is armed", () => {
    expect(voiceOrbStatusText("stil", true)).toContain("Hey ARIA");
    expect(voiceOrbStatusText("luistert", true)).toContain("Hey ARIA");
    expect(voiceOrbStatusText("stil", false)).toContain("microfoon uit");
    expect(voiceOrbStatusText("spreekt", true)).toBe("Spreekt");
    expect(voiceOrbStatusText("verwerkt", true)).toBe("Verwerkt…");
  });
  it("keeps halo geometry finite for invalid input", () => {
    const path = voiceOrbWavePath([Number.NaN, Infinity, -1, 2]);
    expect(path).not.toContain("NaN");
    expect(path).not.toContain("Infinity");
    expect(path.endsWith("Z")).toBe(true);
  });
});
