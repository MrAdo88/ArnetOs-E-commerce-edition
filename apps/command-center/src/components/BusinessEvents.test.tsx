// Vanzelf na een gebeurtenis (B348): standaard uit, aanzetten met daglimiet, specialist zichtbaar.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Vanzelf na een gebeurtenis (B348)", () => {
  it("staat uit en gaat aan met een eerlijke melding", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click((await screen.findAllByRole("button", { name: /^Taken/ }))[0]);
    const card = within(await screen.findByRole("region", { name: "Vanzelf na een gebeurtenis" }));
    const factuur = within(card.getByRole("listitem", { name: "Gebeurtenis Factuur betaald" }));
    expect(factuur.getByText("uit")).toBeTruthy();
    fireEvent.change(factuur.getByLabelText("Hooguit per dag: Factuur betaald"), { target: { value: "0" } });
    fireEvent.click(factuur.getByRole("button", { name: "Factuur betaald aanzetten" }));
    expect(await card.findByText("Hooguit 1 tot 10 keer per dag")).toBeTruthy();
    fireEvent.change(factuur.getByLabelText("Hooguit per dag: Factuur betaald"), { target: { value: "2" } });
    fireEvent.click(factuur.getByRole("button", { name: "Factuur betaald aanzetten" }));
    expect(await card.findByText(/Factuur betaald: aan\. Vanaf nu/)).toBeTruthy();
    expect(factuur.getByText("aan (hooguit 2 per dag)")).toBeTruthy();
    expect((await backend.eventKinds()).find((k) => k.kind === "factuur_betaald")?.enabled).toBe(true);
    expect(factuur.getByText("specialist: Facturatie")).toBeTruthy();
    // Alleen de daglimiet wijzigen: het startmoment blijft staan.
    const start = (await backend.eventKinds()).find((k) => k.kind === "factuur_betaald")?.updated_at;
    fireEvent.change(factuur.getByLabelText("Hooguit per dag: Factuur betaald"), { target: { value: "4" } });
    fireEvent.click(factuur.getByRole("button", { name: "Daglimiet opslaan" }));
    expect(await card.findByText("Factuur betaald: daglimiet 4 bewaard.")).toBeTruthy();
    expect((await backend.eventKinds()).find((k) => k.kind === "factuur_betaald")?.updated_at).toBe(start);
  });

  it("B401: toont de 3 extra gebeurtenissen (standaard uit) en het overzicht 'Dit deed ARNET vandaag zelf' met pauzeknop", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click((await screen.findAllByRole("button", { name: /^Taken/ }))[0]);
    const card = within(await screen.findByRole("region", { name: "Vanzelf na een gebeurtenis" }));
    for (const label of ["Factuur te laat", "Product uitverkocht", "Bestelling geannuleerd"]) {
      const row = within(card.getByRole("listitem", { name: `Gebeurtenis ${label}` }));
      expect(row.getByText("uit")).toBeTruthy();
    }
    const selfCard = within(await screen.findByRole("region", { name: "Dit deed ARNET vandaag zelf" }));
    expect(selfCard.getByText(/Vandaag niets zelfstandig uitgevoerd/)).toBeTruthy();
    fireEvent.click(selfCard.getByRole("button", { name: "Routines pauzeren" }));
    expect(await card.findByText("Automatische winkelroutines staan nu op pauze.")).toBeTruthy();
    expect(await selfCard.findByRole("button", { name: "Routines hervatten" })).toBeTruthy();

    // Ook in de chat: "wat deed je zelf vandaag?" zonder AI-aanroep.
    const v = await backend.assistantAsk("aria", null, "Wat deed je zelf vandaag?");
    expect(v.messages.at(-1)?.content).toContain("voerde ARNET niets zelfstandig uit");
    expect(v.messages.at(-1)?.content).toContain("op pauze");
  });
});
