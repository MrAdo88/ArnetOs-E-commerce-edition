// B307: een ARIA-handeling komt met de uitkomst in het gesprek, zodat een vervolgvraag die meekrijgt.
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { ariaRecordText, type AriaResult } from "../lib/ariaActies";

afterEach(() => cleanup());

describe("Handelingen in het gespreksgeheugen (B307)", () => {
  it("de opdracht en de uitkomst staan in hetzelfde gesprek als de vervolgvraag, en niet dubbel in beeld", async () => {
    const backend = createMockBackend();
    const record = vi.spyOn(backend, "assistantRecordAction");
    const ask = vi.spyOn(backend, "assistantAsk");
    const { unmount } = render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    const say = (t: string) => {
      fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: t } });
      fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    };
    say("wat kun je");
    await waitFor(() => expect(record).toHaveBeenCalledTimes(1), { timeout: 5000 });
    const [agent, convId, command, outcome] = record.mock.calls[0];
    expect(agent).toBe("aria");
    expect(convId).toBeNull();
    expect(command).toBe("wat kun je");
    expect(outcome.length).toBeGreaterThan(0);
    const view = await record.mock.results[0].value;
    // Kaart en bewaard bericht niet allebei: de opdracht staat één keer in beeld.
    await waitFor(() => expect(work.getAllByText("wat kun je")).toHaveLength(1));

    say("En wat betekent het eerste punt?");
    await waitFor(() => expect(ask).toHaveBeenCalled(), { timeout: 5000 });
    expect(ask.mock.calls[0][1]).toBe(view.conversation.id);
    const after = await backend.assistantView(view.conversation.id);
    expect(after.messages.map((m) => m.content).slice(0, 2)).toEqual(["wat kun je", outcome]);

    // Na herladen staat de opdracht als gewoon bericht in het gesprek.
    unmount();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const again = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    expect(await again.findByText("wat kun je", undefined, { timeout: 5000 })).toBeTruthy();
  });

  it("de tekst voor het gesprek bevat de echte treffers, links en bestanden", () => {
    const results: AriaResult[] = [
      { step: { type: "readPage" }, outcome: "gelukt", message: "Pagina: Fietsen", links: [{ text: "Racefietsen", url: "https://voorbeeld.nl/race" }] },
      { step: { type: "search", query: "factuur" }, outcome: "gelukt", message: "2 bestanden gevonden", files: [{ name: "factuur-jansen.pdf", path: "/x/factuur-jansen.pdf", folder: "Documenten", modified: null }] },
    ] as AriaResult[];
    const text = ariaRecordText(results);
    expect(text).toContain("1. Racefietsen (https://voorbeeld.nl/race)");
    expect(text).toContain("1. factuur-jansen.pdf (Documenten)");
    expect(ariaRecordText([{ ...results[0], message: "Zie https://voorbeeld.nl/race" }])).not.toContain("1. Racefietsen");
    expect(ariaRecordText([{ step: results[0].step, outcome: "gelukt", message: "x".repeat(5000) }]).length).toBeLessThanOrEqual(3001);
  });
});
