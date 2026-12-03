import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";

describe("Meldingen-scherm (B398: proactieve briefings & belangrijke signalen)", () => {
  it("toont actuele briefing, stille uren en knoppen voor signaalcontrole en versturen", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    fireEvent.click(screen.getByRole("button", { name: "Meldingen" }));

    expect(await screen.findByRole("heading", { name: /Proactieve briefing & signalen/ })).toBeTruthy();
    expect(screen.getByText(/Stille uren:/)).toBeTruthy();
    expect(screen.getByText(/Dit is de stand van je bedrijf volgens de agents/)).toBeTruthy();

    // Signalen nu controleren
    fireEvent.click(screen.getByRole("button", { name: "Signalen nu controleren" }));
    const checkStatus = await screen.findByRole("status");
    expect(checkStatus.textContent).toMatch(/nieuwe signalen gevonden/);

    // Briefing vernieuwen
    fireEvent.click(screen.getByRole("button", { name: "Briefing vernieuwen" }));
    await waitFor(() => expect(screen.getByRole("status").textContent).toMatch(/Briefing vernieuwd/));

    // Briefing nu sturen
    fireEvent.click(screen.getByRole("button", { name: "Briefing nu sturen" }));
    await waitFor(() => expect(screen.getByRole("status").textContent).toMatch(/Briefing verstuurd/));
  });
});
