// "Onthoud dat …" in de chat (B345): ARIA bewaart het meteen als gedeelde kennis, zonder AI.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend, onthoudVerzoek } from "../lib/mock";

afterEach(() => cleanup());

describe("Onthoud dat (B345)", () => {
  it("alleen aan het begin van het bericht", () => {
    expect(onthoudVerzoek("Onthoud: de winkel heet Zonnig.")).toBe("de winkel heet Zonnig");
    expect(onthoudVerzoek("Ik vergeet steeds te onthouden dat het dinsdag is")).toBeNull();
  });

  it("bewaart het in het geheugen en zegt waar je het terugvindt", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(await rail.findByLabelText(/^Bericht aan/), { target: { value: "Onthoud dat mijn winkel Zonnig heet." } });
    fireEvent.click(rail.getByRole("button", { name: "Bericht versturen" }));
    expect(await rail.findByText(/Genoteerd in mijn geheugen/, {}, { timeout: 4000 })).toBeTruthy();
    const kennis = await backend.memoryList(null);
    expect(kennis.some((m) => m.agent_id === null && m.content === "Onthoud dat mijn winkel Zonnig heet." && m.approved)).toBe(true);
  });
});
