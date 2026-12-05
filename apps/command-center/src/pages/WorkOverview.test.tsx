import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { createMockBackend } from "../lib/api";
import type { WorkOverview } from "../lib/types";
import { formatOverviewCost, formatSpan, OverviewView, stappenNotitie, StepsView } from "./WorkPanel";

afterEach(cleanup);

const nieuw = { agent_id: "marketing", title: "Drie posts bedenken", description: "Drie posts bedenken", required_outputs: "", acceptance_criteria: "", priority: 2 };

const basis: WorkOverview = {
  id: 1, titel: "x", status: "COMPLETED", afgerond: true, opdrachten: 1, gestart: "", bijgewerkt: "", doorlooptijd_s: 0,
  werktijd_ms: 0, input_tokens: 0, output_tokens: 0, kosten_millicents: 0, modellen: [], stappen: 0, mislukte_stappen: 0,
};

describe("Brain Core fase 5: overzicht per opdracht", () => {
  it("toont tijd, kosten en stappen van de hele opdracht", async () => {
    const backend = createMockBackend();
    const w = await backend.workCreate(nieuw);
    await backend.workRunNow();
    render(<OverviewView backend={backend} id={w.id} />);
    const box = await screen.findByRole("region", { name: `Overzicht van opdracht ${w.id}` });
    await waitFor(() => expect(box.textContent).toContain("Overzicht van de hele opdracht"));
    for (const kop of ["Doorlooptijd", "Werktijd", "Kosten", "Stappen", "AI-modellen"]) expect(box.textContent).toContain(kop);
    expect(box.textContent).toContain("1 opdracht");
  });

  it("een onbekende opdracht zegt dat eerlijk", async () => {
    render(<OverviewView backend={createMockBackend()} id={999} />);
    expect((await screen.findByRole("alert")).textContent).toContain("999");
  });

  it("onbekende kosten blijven onbekend, nooit € 0", () => {
    expect(formatOverviewCost({ ...basis, kosten_millicents: null, input_tokens: 10 })).toBe("onbekend");
    expect(formatOverviewCost({ ...basis, kosten_millicents: 0, input_tokens: 10 })).toBe("€ 0,00 (lokaal)");
    expect(formatOverviewCost({ ...basis, kosten_millicents: 0 })).toBe("€ 0,00");
    expect(formatOverviewCost({ ...basis, kosten_millicents: 1_230 })).toBe("€ 0,0123");
  });

  it("het aantal stappen telt zichtbaar de hoofdopdracht en alle deeltaken samen", () => {
    expect(stappenNotitie({ ...basis, stappen: 3 })).toBe("niets mislukt · 1 opdracht");
    expect(stappenNotitie({ ...basis, opdrachten: 2, stappen: 1, mislukte_stappen: 1 })).toBe("1 mislukt · samen over 2 opdrachten (hoofdopdracht + 1 deeltaak)");
    expect(stappenNotitie({ ...basis, opdrachten: 4, stappen: 9 })).toBe("niets mislukt · samen over 4 opdrachten (hoofdopdracht + 3 deeltaken)");
  });

  it("de stappenlijst zegt dat hij alleen over deze opdracht zelf gaat", async () => {
    const backend = createMockBackend();
    const w = await backend.workCreate(nieuw);
    render(<StepsView backend={backend} id={w.id} deeltaken={1} />);
    expect(await screen.findByText(`Stappen van #${w.id} zelf`)).toBeTruthy();
    expect((await screen.findByText(/zelf heeft nog geen stappen gezet/)).textContent).toContain("het werk gebeurt in de deeltaak");
    cleanup();
    render(<StepsView backend={backend} id={w.id} />);
    expect((await screen.findByText(/heeft nog geen stappen gezet/)).textContent).toBe(`#${w.id} heeft nog geen stappen gezet.`);
  });

  it("doorlooptijd in gewone taal", () => {
    expect(formatSpan(null)).toBe("onbekend");
    expect(formatSpan(40)).toBe("40 s");
    expect(formatSpan(12 * 60)).toBe("12 min");
    expect(formatSpan(3 * 3600 + 5 * 60)).toBe("3 u 5 min");
    expect(formatSpan(26 * 3600)).toBe("1 dag 2 u");
    expect(formatSpan(50 * 3600)).toBe("2 dagen 2 u");
  });
});
