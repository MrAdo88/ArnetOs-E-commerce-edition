import { describe, expect, it } from "vitest";
import { SentenceStream, splitSentences } from "./sentences";
import * as metrics from "./voiceMetrics";
import { currentTurn, done, interrupt, isLive, newTurn, onSpeech, say, type SpeechEvent } from "./ariaSpeech";

describe("zinnen voor de stem (B165)", () => {
  it("knipt op zinseinde, niet op afkortingen of getallen", () => {
    expect(splitSentences("Hallo. Dit kost 3.5 euro, bijv. bij bol.com! Klaar?")).toEqual(["Hallo.", "Dit kost 3.5 euro, bijv. bij bol.com!", "Klaar?"]);
    expect(splitSentences("- punt een\n- punt twee")).toEqual(["- punt een", "- punt twee"]);
    expect(splitSentences("1. Eerst dit.")).toEqual(["1. Eerst dit."]);
  });

  it("geeft elke zin één keer, ook als de gestreamde tekst groeit, en vult aan het eind aan", () => {
    const s = new SentenceStream();
    expect(s.push("De omzet steeg.")).toEqual(["De omzet steeg."]);
    expect(s.push("De omzet steeg.")).toEqual([]);
    expect(s.push("De omzet steeg. Vooral op maandag.")).toEqual(["Vooral op maandag."]);
    // Eindantwoord met een extra zin; de al gezegde (ook met andere hoofdletters) niet opnieuw.
    expect(s.finish("de omzet steeg. Vooral op maandag. Wil je de details?")).toEqual(["Wil je de details?"]);
    expect(s.count).toBe(3);
  });
});

describe("spraakkanaal met beurten (B165)", () => {
  it("na onderbreken wordt niets meer van die beurt uitgesproken, een nieuwe beurt wel", () => {
    const seen: SpeechEvent[] = [];
    const off = onSpeech((e) => seen.push(e));
    const a = newTurn();
    say(a, "Eerste zin.");
    interrupt();
    say(a, "Te laat binnen.");
    done(a);
    expect(isLive(a)).toBe(false);
    const b = newTurn();
    expect(currentTurn()).toBe(b);
    say(b, "Nieuwe vraag.");
    done(b);
    off();
    expect(seen.map((e) => (e.kind === "zin" ? e.text : e.kind))).toEqual(["Eerste zin.", "stop", "Nieuwe vraag.", "klaar"]);
  });
});

describe("stemdiagnose (B165)", () => {
  it("meet elke stap één keer, rekent totaal en p50/p95, en telt onderbreken en fouten", () => {
    metrics.clearVoiceMetrics();
    for (const [i, ms] of [1200, 1500, 900, 4000].entries()) {
      const base = 10_000 * (i + 1);
      metrics.beginTurn({ stt: "small · blijvend geladen", ai: "ollama" }, base);
      metrics.mark("sttStart", base + 10);
      metrics.mark("sttKlaar", base + 400);
      metrics.mark("sttKlaar", base + 9999); // tweede keer telt niet
      metrics.mark("vraagStart", base + 410);
      metrics.mark("eersteTekst", base + 600);
      metrics.mark("eersteZin", base + 700);
      metrics.mark("ttsStart", base + 700);
      metrics.mark("ttsKlaar", base + ms - 100);
      metrics.mark("eersteGeluid", base + ms);
    }
    const turns = metrics.voiceTurns();
    expect(turns).toHaveLength(4);
    const seg = metrics.segments(turns[0]);
    expect(seg.find((x) => x.key === "stt")).toMatchObject({ ms: 390 });
    expect(seg.find((x) => x.key === "aiZin")).toMatchObject({ ms: 290 });
    expect(metrics.total(turns[0])).toBe(1200);
    const sum = metrics.summarize(turns);
    expect(sum).toMatchObject({ count: 4, min: 900, max: 4000, errors: 0 });
    expect(sum.p50).toBe(1350);
    expect(sum.p95).toBeCloseTo(3625);
    // Onderbroken en mislukt.
    metrics.beginTurn({}, 1);
    metrics.interrupted(12.4);
    metrics.beginTurn({}, 2);
    metrics.fail("Ik heb niets verstaan");
    const after = metrics.summarize(metrics.voiceTurns());
    expect(after).toMatchObject({ count: 4, errors: 1, interrupted: 1 });
    expect(metrics.voiceTurns().at(-2)?.stopMs).toBe(12);
    // Zonder lopende vraag doet mark niets (getypte vragen tellen niet).
    metrics.clearVoiceMetrics();
    metrics.mark("vraagStart", 5);
    expect(metrics.voiceTurns()).toHaveLength(0);
  });
});
