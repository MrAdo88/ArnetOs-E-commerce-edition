// B499: proactieve actie-banners en 1-klik snelfilters op Automatiseringen en Goedkeuringen.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Automatiseringen en Goedkeuringen (B499)", () => {
  it("toont een statusbalk en snelfilter voor gepauzeerde automatiseringen bij Hulpjes → Automatiseringen", async () => {
    const backend = createMockBackend();
    await backend.automationCreate({
      title: "Actieve Briefing",
      instruction: "Maak ochtendbriefing",
      agent_id: "ceo",
      schedule: { kind: "werkdagen", time: "08:00", days: [1], day_of_month: 1, date: "" },
      timezone: "Europe/Amsterdam",
      catch_up: "een_keer",
      max_cost_cents: null,
      concept: { soort: "", aan: "", app: "" },
    });
    const paused = await backend.automationCreate({
      title: "Gepauzeerde Voorraadcheck",
      instruction: "Controleer voorraad",
      agent_id: "ceo",
      schedule: { kind: "dagelijks", time: "09:00", days: [1], day_of_month: 1, date: "" },
      timezone: "Europe/Amsterdam",
      catch_up: "een_keer",
      max_cost_cents: null,
      concept: { soort: "", aan: "", app: "" },
    });
    await backend.automationSetStatus(paused.id, "gepauzeerd");

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: /^Hulpjes/ }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Automatiseringen" }));

    const list = await screen.findByRole("list", { name: "Lijst automatiseringen" });
    expect(within(list).getByText("Actieve Briefing")).toBeTruthy();
    expect(within(list).getByText("Gepauzeerde Voorraadcheck")).toBeTruthy();
    expect(screen.getByText("1 gepauzeerd")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen gepauzeerd tonen (1)" }));
    expect(within(list).queryByText("Actieve Briefing")).toBeNull();
    expect(within(list).getByText("Gepauzeerde Voorraadcheck")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alle automatiseringen tonen" }));
    expect(within(list).getByText("Actieve Briefing")).toBeTruthy();
  });

  it("toont een geldbedrag-banner en snelfilter bij Hulpjes → Goedkeuringen", async () => {
    const backend = createMockBackend();
    // De demo-backend start met een wachtende goedkeuring met geldbedrag; voeg een mailvoorstel zonder bedrag toe.
    const s = await backend.getSettings();
    await backend.saveSettings({ ...s, youtube_client_id: "demo-client" });
    await backend.appsConnect("google");
    await backend.appsProposeMail("google", "klant@winkel.nl", "Vraag", "Hallo", null);

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: /^Hulpjes/ }));
    fireEvent.click(await within(menu).findByRole("button", { name: /Goedkeuringen/ }));

    expect(await screen.findByText(/wachtende goedkeuring.* met geldbedrag/)).toBeTruthy();
    const main = screen.getByRole("main");
    expect(within(main).getByText(/Mail versturen aan klant@winkel\.nl/)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Alleen met geldbedrag tonen/ }));
    expect(within(main).queryByText(/Mail versturen aan klant@winkel\.nl/)).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle wachtende tonen" }));
    expect(within(main).getByText(/Mail versturen aan klant@winkel\.nl/)).toBeTruthy();
  });
});
