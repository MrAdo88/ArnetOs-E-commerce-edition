import { describe, expect, it } from "vitest";
import { createLiveTranscriber, createPauseCutter, wavPeak } from "./liveStt";
import { encodeWav16k } from "./voice";

function feed(c: ReturnType<typeof createPauseCutter>, from: number, ms: number, level: number): number[] {
  const cuts: number[] = [];
  for (let t = from; t < from + ms; t += 20) {
    const x = c.feed(level, t);
    if (x !== null) cuts.push(x);
  }
  return cuts;
}

describe("Meeschrijvende herkenning: knippen bij een pauze (B183)", () => {
  it("knipt midden in een pauze na genoeg spraak; korte stukken en korte stiltes niet", () => {
    const c = createPauseCutter();
    expect(feed(c, 0, 1000, 0.5)).toEqual([]);
    expect(feed(c, 1000, 200, 0)).toEqual([]); // te kort stuk spraak (1 s) en te korte stilte
    expect(feed(c, 1200, 800, 0.5)).toEqual([]);
    const cuts = feed(c, 2000, 500, 0);
    expect(cuts).toEqual([2175]);
    // Na het knippen telt een nieuw stuk pas weer na 1,5 s spraak.
    expect(feed(c, 2500, 500, 0.5)).toEqual([]);
    expect(feed(c, 3000, 500, 0)).toEqual([]);
  });

  it("alleen stilte wordt nooit geknipt", () => {
    const c = createPauseCutter();
    expect(feed(c, 0, 5000, 0)).toEqual([]);
  });
});

describe("Meeschrijvende herkenning: stukken samenvoegen (B183)", () => {
  const wav = (v: number, n = 16000) => encodeWav16k([new Float32Array(n).fill(v)], 16000);

  it("stukken + laatste stukje = de hele zin, in de goede volgorde", async () => {
    const said = ["Maak een factuur", "voor Jansen", "van tweehonderd euro"];
    let i = 0;
    const seen: string[] = [];
    const tr = createLiveTranscriber(async () => said[i++], () => wav(0.3), (s) => seen.push(s));
    tr.cut(2);
    tr.cut(4);
    expect(tr.parts()).toBe(2);
    expect(await tr.finish()).toBe("Maak een factuur voor Jansen van tweehonderd euro");
    expect(seen.at(-1)).toBe("Maak een factuur voor Jansen");
  });

  it("niets geknipt = gewone herkenning (null)", async () => {
    const tr = createLiveTranscriber(async () => "x", () => wav(0.3));
    expect(await tr.finish()).toBeNull();
  });

  it("een mislukt stuk = terugvallen op de hele opname", async () => {
    let i = 0;
    const tr = createLiveTranscriber(async () => (i++ === 0 ? Promise.reject("weg") : "b"), () => wav(0.3));
    tr.cut(2);
    expect(await tr.finish()).toBeNull();
  });

  it("laatste stukje alleen stilte is geen fout; laatste stukje met geluid dat mislukt wel", async () => {
    let i = 0;
    const stil = createLiveTranscriber(async () => (i++ === 0 ? "Hallo ARIA" : Promise.reject("niets verstaan")), (_f, to) => (to === undefined ? wav(0) : wav(0.3)));
    stil.cut(2);
    expect(await stil.finish()).toBe("Hallo ARIA");
    let j = 0;
    const luid = createLiveTranscriber(async () => (j++ === 0 ? "Hallo ARIA" : Promise.reject("weg")), () => wav(0.3));
    luid.cut(2);
    expect(await luid.finish()).toBeNull();
  });

  it("wavPeak leest de hardste sample", () => {
    expect(wavPeak(wav(0))).toBe(0);
    expect(wavPeak(wav(0.5))).toBeGreaterThan(16000);
    expect(wavPeak(new Uint8Array(10))).toBe(0);
  });
});
