// B488: proactieve actie-banners en 1-klik snelfilters op Webshop-voorraad en Contentkalender.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Webshop en Contentkalender (B488)", () => {
  it("toont een waarschuwingsbanner en snelfilter voor bijna uitverkochte producten bij Winkel → Webshop", async () => {
    const backend = createMockBackend();
    const s = await backend.getSettings();
    await backend.saveSettings({ ...s, shopify_shop: "testwinkel.myshopify.com" });
    await backend.shopifySyncNow();

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Winkel" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Webshop" }));

    expect(await screen.findByText("1 product is bijna uitverkocht")).toBeTruthy();
    const main = screen.getByRole("main");
    expect(within(main).getByText("Yogamat Pro")).toBeTruthy();
    expect(within(main).getAllByText(/Bamboe telefoonhoes/).length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole("button", { name: "Alleen bijna uitverkocht tonen (1)" }));
    expect(within(main).queryByText("Yogamat Pro")).toBeNull();
    expect(within(main).getAllByText(/Bamboe telefoonhoes/).length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole("button", { name: "Alle producten tonen" }));
    expect(within(main).getByText("Yogamat Pro")).toBeTruthy();
  });

  it("toont een open-concepten-banner en snelfilter op de Contentkalender bij Klanten en reclame → Marketing", async () => {
    const backend = createMockBackend();
    const today = new Date().toISOString().slice(0, 10);
    const created = await backend.contentMake(today, "winteractie", "vaste klanten", ["instagram"]);
    // Maandag op 'gebruikt' zetten zodat 6 open concepten en 1 gebruikte post in de week staan.
    await backend.contentStatus(created[0].id, "gebruikt");

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Klanten en reclame" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Marketing" }));

    expect(await screen.findByText("6 open conceptposts in deze week")).toBeTruthy();
    const region = screen.getByRole("region", { name: "Kalender Instagram" });
    expect(within(region).getByRole("group", { name: "Post Instagram maandag" })).toBeTruthy();
    expect(within(region).getByRole("group", { name: "Post Instagram dinsdag" })).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen open concepten tonen (6)" }));
    expect(within(region).queryByRole("group", { name: "Post Instagram maandag" })).toBeNull();
    expect(within(region).getByRole("group", { name: "Post Instagram dinsdag" })).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alle posts tonen" }));
    expect(within(region).getByRole("group", { name: "Post Instagram maandag" })).toBeTruthy();
  });
});
