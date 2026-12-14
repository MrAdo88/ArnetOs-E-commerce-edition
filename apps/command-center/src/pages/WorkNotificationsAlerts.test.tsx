// Proactieve actie-banners en 1-klik snelfilters op Werkstromen en Meldingen.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import type { Notification, WorkItem } from "../lib/types";

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Werkstromen en Meldingen", () => {
  it("toont een actie-banner en 1-klik snelfilters voor aandachtspunten en actieve werkstromen", async () => {
    const base = createMockBackend();
    const mk = (id: number, title: string, state: WorkItem["state"]): WorkItem => ({
      id,
      parent_id: null,
      root_id: id,
      agent_id: "ceo",
      agent_name: "CEO-agent",
      task_id: null,
      title,
      description: title,
      required_outputs: "",
      acceptance_criteria: "",
      state,
      depends_on: [],
      permissions: null,
      priority: 2,
      attempts: 0,
      max_attempts: 3,
      steps_used: 1,
      result: null,
      evidence: [],
      next_action: "",
      approval_id: null,
      created_by: "gebruiker",
      created_at: "2026-12-14T08:00:00Z",
      updated_at: "2026-12-14T08:01:00Z",
    });
    const items: WorkItem[] = [
      mk(1, "Geblokkeerde voorraadcheck", "BLOCKED"),
      mk(2, "Factuur goedkeuring nodig", "APPROVAL_REQUIRED"),
      mk(3, "Lopende marktanalyse", "RUNNING"),
      mk(4, "Afgeronde samenvatting", "COMPLETED"),
    ];
    const backend = { ...base, workList: async () => items, workStalled: async () => [] };

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: /^Hulpjes/ }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Opdrachten en instellingen" }));

    const table = await screen.findByRole("table", { name: "Lijst werkstromen" });
    expect(within(table).getByText("Geblokkeerde voorraadcheck")).toBeTruthy();
    expect(within(table).getByText("Afgeronde samenvatting")).toBeTruthy();

    const banner = screen.getByRole("note", { name: "Status werkstromen" });
    expect(banner.textContent).toContain("1 wacht op goedkeuring");
    expect(banner.textContent).toContain("1 geblokkeerd");
    expect(banner.textContent).toContain("1 actief");

    fireEvent.click(within(banner).getByRole("button", { name: "Alleen aandachtspunten tonen (2)" }));
    expect(within(table).getByText("Geblokkeerde voorraadcheck")).toBeTruthy();
    expect(within(table).getByText("Factuur goedkeuring nodig")).toBeTruthy();
    expect(within(table).queryByText("Lopende marktanalyse")).toBeNull();
    expect(within(table).queryByText("Afgeronde samenvatting")).toBeNull();

    fireEvent.click(within(banner).getByRole("button", { name: "Alleen actief tonen (1)" }));
    expect(within(table).getByText("Lopende marktanalyse")).toBeTruthy();
    expect(within(table).queryByText("Geblokkeerde voorraadcheck")).toBeNull();

    fireEvent.click(within(banner).getByRole("button", { name: "Alle werkstromen tonen" }));
    expect(within(table).getByText("Afgeronde samenvatting")).toBeTruthy();
  });

  it("toont een waarschuwingsbanner en 1-klik snelfilters voor mislukte en wachtende meldingen", async () => {
    const base = createMockBackend();
    const notifications: Notification[] = [
      {
        id: 1,
        kind: "werk",
        text: "WhatsApp-bezorging van briefing mislukt",
        status: "mislukt",
        attempts: 3,
        channels: "whatsapp",
        error: "Geen verbinding met CallMeBot",
        created_at: "2026-12-14T08:00:00Z",
        sent_at: null,
      },
      {
        id: 2,
        kind: "offerte",
        text: "Offerte #12 is verlopen",
        status: "wacht",
        attempts: 0,
        channels: "bureaublad",
        error: null,
        created_at: "2026-12-14T08:05:00Z",
        sent_at: null,
      },
      {
        id: 3,
        kind: "briefing",
        text: "Ochtendbriefing bezorgd",
        status: "verstuurd",
        attempts: 1,
        channels: "bureaublad",
        error: null,
        created_at: "2026-12-14T07:00:00Z",
        sent_at: "2026-12-14T07:00:05Z",
      },
    ];
    const backend = { ...base, listNotifications: async () => notifications };

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Meldingen" }));

    const table = await screen.findByRole("table", { name: "Lijst meldingen" });
    expect(within(table).getByText("Ochtendbriefing bezorgd")).toBeTruthy();

    const banner = screen.getByRole("note", { name: "Status meldingen" });
    expect(banner.textContent).toContain("1 mislukt");
    expect(banner.textContent).toContain("1 wachtend");

    fireEvent.click(within(banner).getByRole("button", { name: "Alleen mislukt tonen (1)" }));
    expect(within(table).getByText("WhatsApp-bezorging van briefing mislukt")).toBeTruthy();
    expect(within(table).queryByText("Offerte #12 is verlopen")).toBeNull();
    expect(within(table).queryByText("Ochtendbriefing bezorgd")).toBeNull();

    fireEvent.click(within(banner).getByRole("button", { name: "Alleen wachtend tonen (1)" }));
    expect(within(table).getByText("Offerte #12 is verlopen")).toBeTruthy();
    expect(within(table).queryByText("WhatsApp-bezorging van briefing mislukt")).toBeNull();

    fireEvent.click(within(banner).getByRole("button", { name: "Alle meldingen tonen" }));
    expect(within(table).getByText("Ochtendbriefing bezorgd")).toBeTruthy();
  });
});
