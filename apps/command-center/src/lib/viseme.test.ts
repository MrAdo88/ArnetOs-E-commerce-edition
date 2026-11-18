import { describe, expect, it } from "vitest";
import { targetPose } from "./avatarAnimator";
import { CLOSED, visemeFromFeatures, visemeFromSpectrum, type VisemeKind } from "./viseme";
// Echte spectra (zoals AnalyserNode ze geeft, 48 kHz, 512 punten, tot 8,4 kHz) van Piper-stem Ronnie
// die "ie", "oe", "aa" en "sss" zegt (B181; zie docs/ARIA-STEM.md §10).
import ronnie from "./testdata/viseme-ronnie.json";

describe("Mondvorm uit de klankkleur (B181)", () => {
  it("kenmerken → vorm", () => {
    expect(visemeFromFeatures(650, 0.03).kind).toBe("O");
    expect(visemeFromFeatures(1000, 0.01).kind).toBe("A");
    expect(visemeFromFeatures(1000, 0.1).kind).toBe("E");
    expect(visemeFromFeatures(1700, 0.4).kind).toBe("S");
    expect(visemeFromFeatures(Number.NaN, 0)).toEqual(CLOSED);
  });

  it("stilte geeft geen vorm", () => {
    expect(visemeFromSpectrum(new Uint8Array(256), 48000, 512)).toBeNull();
    expect(visemeFromSpectrum(new Uint8Array(256).fill(100), 48000, 512)).toBeNull();
  });

  it("echte stem Ronnie: per klank vaker de goede vorm dan een andere", () => {
    const want: Record<string, VisemeKind> = { Ie: "E", Oe: "O", Aa: "A", Ss: "S" };
    for (const [name, frames] of Object.entries(ronnie as Record<string, number[][]>)) {
      const counts: Record<string, number> = {};
      for (const f of frames) {
        const k = visemeFromSpectrum(f, 48000, 512)?.kind ?? "geen";
        counts[k] = (counts[k] ?? 0) + 1;
      }
      const best = Object.entries(counts).sort((a, b) => b[1] - a[1])[0][0];
      expect(best, `${name}: ${JSON.stringify(counts)}`).toBe(want[name]);
    }
  });

  it("de avatar gebruikt de mondvorm alleen tijdens spreken en alleen met geluid", () => {
    const o = visemeFromFeatures(650, 0.03);
    expect(targetPose("spreekt", 1, 0.7, 0, o).mouthWide).toBeLessThan(0.75);
    expect(targetPose("spreekt", 1, 0, 0, o).mouthOpen).toBe(0);
    expect(targetPose("luistert", 1, 0.7, 0, o).mouthOpen).toBe(0);
    // Zonder klankkleur: alleen open/dicht, geen verzonnen vormwisseling.
    expect(targetPose("spreekt", 1, 0.5, 0, null).mouthWide).toBe(1);
    expect(targetPose("spreekt", 2.3, 0.5, 0, null).mouthWide).toBe(1);
  });
});
