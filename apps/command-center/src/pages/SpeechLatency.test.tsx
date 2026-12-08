import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { groupOf } from "../lib/navigatie";
import * as voiceMetrics from "../lib/voiceMetrics";

describe("B433: spraakketen-latency in de kern bewaren en tonen", () => {
  afterEach(() => {
    cleanup();
    voiceMetrics.setCoreReporter(null);
    voiceMetrics.clearVoiceMetrics();
  });

  it("bewaart spraakstappen met P50/P95, weigert onbekende stappen en meldt voltooide spraakbeurten", async () => {
    const backend = createMockBackend();
    expect(await backend.speechLatency()).toEqual([]);

    await expect(backend.recordSpeechTiming("spraak.bestaat_niet", 120, true)).rejects.toThrow(/Onbekende spraakstap/);

    for (const ms of [320, 410, 500, 1200]) {
      await backend.recordSpeechTiming("spraak.luisteren", ms, true);
    }
    await backend.recordSpeechTiming("spraak.luisteren", 2500, false);

    // Koppeling met voiceMetrics: zodra eersteGeluid is bereikt wordt spraak.keten gemeld (alleen ms, nooit tekst).
    const reported: [string, number, boolean][] = [];
    voiceMetrics.setCoreReporter((step, ms, ok) => {
      reported.push([step, ms, ok]);
      void backend.recordSpeechTiming(step, ms, ok);
    });
    const turnId = voiceMetrics.beginTurn({}, 1000);
    voiceMetrics.mark("eersteGeluid", 2850, turnId);
    expect(reported).toEqual([["spraak.keten", 1850, true]]);

    const rows = await backend.speechLatency();
    const stt = rows.find((r) => r.tool === "spraak.luisteren");
    const keten = rows.find((r) => r.tool === "spraak.keten");
    expect(stt).toEqual({ tool: "spraak.luisteren", count: 5, p50_ms: 500, p95_ms: 2500, failed: 1 });
    expect(keten).toEqual({ tool: "spraak.keten", count: 1, p50_ms: 1850, p95_ms: 1850, failed: 0 });
    expect(await backend.toolLatency()).toEqual([]);
  });

  it("toont de spraakketen-snelheid met duidelijke Nederlandse labels in AI kiezen → Verbruik en activiteit", async () => {
    const backend = createMockBackend();
    await backend.recordSpeechTiming("spraak.luisteren", 420, true);
    await backend.recordSpeechTiming("spraak.voorlezen", 1300, true);
    await backend.recordSpeechTiming("spraak.keten", 2400, false);

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    const gLabel = groupOf("aiconnect").label;
    const groupBtn = within(menu).getByRole("button", { name: new RegExp(`^${gLabel}`) });
    if (groupBtn.getAttribute("aria-expanded") !== "true") fireEvent.click(groupBtn);
    fireEvent.click(within(menu).getByRole("button", { name: /^AI kiezen/ }));

    const region = await screen.findByRole("region", { name: "Snelheid van de spraakketen" });
    expect(await within(region).findByText("Spraakherkenning (luisteren)")).toBeTruthy();
    expect(within(region).getByText("Stem (voorlezen)")).toBeTruthy();
    expect(within(region).getByText("Volledige spraakbeurt")).toBeTruthy();
    expect(region.textContent).toContain("420 ms");
    expect(region.textContent).toContain("1,3 s");
    expect(region.textContent).toContain("2,4 s");
  });
});
