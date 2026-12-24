import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";

afterEach(cleanup);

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

  it("B575: vouwt teksten langer dan 500 tekens in een uitklapbaar venster en toont geen losse **-sterretjes", async () => {
    const langTekst =
      "**Dagelijkse briefing – 21 december 2026**\n\n" +
      "Er wachten 10 opdrachten op jouw input, waaronder twee productafbeeldingen voor de Creative Director. ".repeat(7);
    const kortTekst = "**Korte melding:** 1 factuur wacht op goedkeuring.";
    expect(langTekst.length).toBeGreaterThan(500);
    expect(kortTekst.length).toBeLessThanOrEqual(500);

    const base = createMockBackend();
    const backend = {
      ...base,
      latestBriefing: async () => ({
        day: "2026-12-21",
        text: langTekst,
        source: "ai:anthropic",
        created_at: "2026-12-21T00:32:00Z",
      }),
      listNotifications: async () => [
        {
          id: 1,
          kind: "briefing",
          text: langTekst,
          status: "wacht" as const,
          attempts: 0,
          channels: null,
          error: null,
          created_at: "2026-12-21T00:32:00Z",
          sent_at: null,
        },
        {
          id: 2,
          kind: "goedkeuring",
          text: kortTekst,
          status: "verstuurd" as const,
          attempts: 1,
          channels: "bureaublad",
          error: null,
          created_at: "2026-12-21T00:35:00Z",
          sent_at: "2026-12-21T00:35:01Z",
        },
      ],
    };

    const { container } = render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(screen.getByRole("button", { name: "Meldingen" }));
    await screen.findByRole("heading", { name: /Proactieve briefing & signalen/ });

    // Beide lange teksten (>500 tekens: briefingkaart + tabelrij) staan ingeklapt in een uitklapbaar venster.
    const folds = container.querySelectorAll("details.fold-text");
    expect(folds.length).toBe(2);
    folds.forEach((d) => expect((d as HTMLDetailsElement).open).toBe(false));
    expect(screen.getAllByText(/Volledige tekst openen/).length).toBe(2);

    // Korte melding (<=500 tekens) staat direct zichtbaar, met echte <strong> zonder losse **-tekens.
    expect(screen.getByText(/1 factuur wacht op goedkeuring/)).toBeTruthy();
    expect(container.textContent).not.toContain("**Dagelijkse briefing");
    expect(container.textContent).not.toContain("**Korte melding:");
  });
});
