// B431 (ARNET-modellen fase 5 vervolg): proactieve meldingen, briefing-vermelding,
// waarschuwingsbanner en snelfilter voor verlopen regels (> 90 dagen niet nagekeken).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

function daysAgo(days: number): string {
  const d = new Date(Date.now() - days * 86_400_000);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

describe("Verlopen regels — meldingen, briefing en Geheugen-filter (B431)", () => {
  it("toont banner + filter in Geheugen, meldt in Meldingen en CEO-briefing, en wist waarschuwing na nakijken", async () => {
    const backend = createMockBackend();
    await backend.memoryAdd({
      agent_id: "marketing",
      kind: "feit",
      project: "",
      title: "Doelgroep winkel",
      content: "Sporters tussen 25 en 45 jaar",
      source: "intern",
      checked_at: null,
    });
    const staleDate = daysAgo(110);
    await backend.memoryAdd({
      agent_id: null,
      kind: "feit",
      project: "",
      title: "Wettelijke bedenktijd",
      content: "14 dagen bij verkoop op afstand",
      source: "https://www.acm.nl/nl/verkoop-aan-consumenten/klantenservice/bedenktijd",
      checked_at: staleDate,
    });

    // 1. Briefing en meldingen melden de verlopen regel.
    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).toContain("Verlopen regels");
    expect(briefing.text).toContain("Wettelijke bedenktijd");

    const check = await backend.notificationsCheckNow();
    expect(check.collected).toBeGreaterThanOrEqual(1);
    const notifs = await backend.listNotifications(20);
    const regelNotif = notifs.find((n) => n.kind === "regel");
    expect(regelNotif).toBeTruthy();
    expect(regelNotif!.text).toContain("Wettelijke bedenktijd");
    expect(regelNotif!.text).toContain(staleDate);

    // 2. Meldingen-scherm toont soort "Regel" bij de melding.
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Meldingen" }));
    expect(await screen.findByText("Regel")).toBeTruthy();
    expect(screen.getAllByText(/Regel verlopen — Wettelijke bedenktijd/).length).toBeGreaterThanOrEqual(1);

    // 3. Geheugen-scherm toont waarschuwingsbanner en snelfilter.
    fireEvent.click(within(menu).getByRole("button", { name: /^Hulpjes/ }));
    fireEvent.click(await within(menu).findByRole("button", { name: /^Opdrachten en instellingen/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Instellingen Marketing" }));
    const panel = within(await screen.findByRole("region", { name: "Instellingen Marketing" }));
    fireEvent.click(await panel.findByRole("tab", { name: "Geheugen" }));

    const banner = await panel.findByRole("status", { name: "Verlopen regels" });
    expect(within(banner).getByText("1 goedgekeurde regel is verlopen")).toBeTruthy();
    expect(panel.getByText("Doelgroep winkel")).toBeTruthy();

    // Snelfilter verbergt gewone kennis en toont alleen verlopen regels.
    fireEvent.click(within(banner).getByRole("button", { name: "Alleen verlopen regels tonen" }));
    expect(panel.queryByText("Doelgroep winkel")).toBeNull();
    expect(panel.getByText("Wettelijke bedenktijd")).toBeTruthy();

    // Na "Bron nagekeken, klopt nog" verdwijnt de banner en is alle kennis weer zichtbaar.
    fireEvent.click(panel.getByRole("button", { name: "Bron nagekeken, klopt nog" }));
    await waitFor(() => expect(panel.queryByRole("status", { name: "Verlopen regels" })).toBeNull());
    expect(panel.getByText("Doelgroep winkel")).toBeTruthy();
  });
});
