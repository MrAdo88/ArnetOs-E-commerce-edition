// Microfoon in het invoervak (B277): bedient hetzelfde gesprek als de balk (één spraakfunctie).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Microfoon in de chat (B277)", () => {
  it("staat rechts in het invoervak en opent het spreken met ARIA in de balk", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    const mic = await work.findByRole("button", { name: "Praten met ARIA" });
    expect(mic.getAttribute("aria-pressed")).toBe("false");
    fireEvent.click(mic);
    // Spraak is in de demo nog niet ingesteld: dan gaat het instelpaneel in de balk open, niets doet alsof.
    expect((await screen.findByRole("button", { name: "Spraak instellen" })).getAttribute("aria-expanded")).toBe("true");
  });
});
