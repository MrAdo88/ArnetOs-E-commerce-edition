import { describe, expect, it } from "vitest";
import { voiceOrbBars } from "./VoiceOrb";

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
  it("clamps over-range input", () => {
    expect(voiceOrbBars([10, 0, 0])).toEqual(voiceOrbBars([1, 0, 0]));
  });
});
