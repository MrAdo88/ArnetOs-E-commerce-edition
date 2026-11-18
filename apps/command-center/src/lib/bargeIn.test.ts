import { describe, expect, it } from "vitest";
import { createBargeIn } from "./bargeIn";
import { sliceChunks } from "./voice";

/** Reeks metingen elke 10 ms; geeft het tijdstip van de eerste onderbreking (of null). */
function run(det: ReturnType<typeof createBargeIn>, from: number, ms: number, mic: number, play: number): number | null {
  for (let t = from; t < from + ms; t += 10) if (det.feed(mic, play, t)) return t;
  return null;
}

describe("Onderbreken met je stem: echo-detector (B181)", () => {
  it("echo van ARIA zelf (zelfs vrij luid) onderbreekt niet", () => {
    const det = createBargeIn();
    expect(run(det, 0, 3000, 0.6, 0.7)).toBeNull();
    expect(det.coupling()).toBeGreaterThan(0.8);
  });

  it("eerste 400 ms alleen leren, nooit onderbreken", () => {
    const det = createBargeIn();
    expect(run(det, 0, 390, 1, 0.1)).toBeNull();
  });

  it("doorheen praten (duidelijk harder dan de echo, >0,2 s) onderbreekt", () => {
    const det = createBargeIn();
    run(det, 0, 1000, 0.2, 0.7);
    const at = run(det, 1000, 1000, 0.95, 0.7);
    expect(at).not.toBeNull();
    expect(at! - 1000).toBeGreaterThanOrEqual(220);
    expect(at! - 1000).toBeLessThan(300);
  });

  it("een korte tik of klap telt niet", () => {
    const det = createBargeIn();
    run(det, 0, 1000, 0.2, 0.7);
    expect(run(det, 1000, 100, 0.95, 0.7)).toBeNull();
    expect(run(det, 1100, 500, 0.2, 0.7)).toBeNull();
  });

  it("in een stilte tussen zinnen telt gewone spraak boven de ondergrens; geruis niet", () => {
    const det = createBargeIn();
    run(det, 0, 1000, 0.2, 0.7);
    expect(run(det, 1000, 1000, 0.08, 0)).toBeNull();
    expect(run(det, 2000, 1000, 0.4, 0)).not.toBeNull();
  });

  it("ongeldige metingen tellen als stilte", () => {
    const det = createBargeIn();
    expect(run(det, 0, 2000, Number.NaN, Number.POSITIVE_INFINITY)).toBeNull();
  });
});

describe("Stuk uit een opname (B181)", () => {
  it("knipt over blokgrenzen heen", () => {
    const chunks = [new Float32Array([0, 1, 2]), new Float32Array([3, 4, 5]), new Float32Array([6, 7])];
    const out = sliceChunks(chunks, 2, 7).flatMap((c) => [...c]);
    expect(out).toEqual([2, 3, 4, 5, 6]);
    expect(sliceChunks(chunks, 10, 20)).toEqual([]);
  });
});
