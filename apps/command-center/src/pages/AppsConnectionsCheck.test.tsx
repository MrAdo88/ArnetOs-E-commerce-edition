// B414 (vervolg B396): directe knop "Koppelingen nu controleren" op de Apps-pagina met vijf eerlijke standen.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Koppelingen nu controleren (B414)", () => {
  it("toont eerlijke standen incl. ontbrekende Meta-sleutel en werkende diensten zonder iets te versturen", async () => {
    const backend = createMockBackend();
    const cur = await backend.getSettings();
    await backend.saveSettings({ ...cur, meta_ad_account_id: "act_414" });
    await backend.setSecret("notion_token", "ntn_demo_secret");

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    // Open Koppelingen-scherm via het hoofdmenu (Gereedschap → Koppelingen).
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getAllByRole("button", { name: /^Gereedschap/ })[0]);
    fireEvent.click(within(menu).getByRole("button", { name: "Koppelingen" }));
    const region = within(await screen.findByRole("region", { name: "Koppelingen" }));
    fireEvent.click(region.getByRole("button", { name: "Koppelingen nu controleren" }));

    const result = within(await region.findByRole("region", { name: "Uitkomst koppelingscontrole" }));
    expect(result.getByText(/alleen gelezen, niets verstuurd of gewijzigd/)).toBeTruthy();
    expect(result.getByText("Meta Ads (Facebook en Instagram advertenties)")).toBeTruthy();
    expect(result.getByText("Werkt niet")).toBeTruthy();
    expect(result.getByText(/Meta-sleutel ontbreekt/)).toBeTruthy();
    expect(result.getByText("Notion")).toBeTruthy();
    expect(result.getAllByText("Werkt").length).toBeGreaterThanOrEqual(1);
  });
});
