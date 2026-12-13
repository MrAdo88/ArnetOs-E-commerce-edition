// B486: proactieve actie-banners en 1-klik snelfilters op Dropshipping en Uren.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Dropshipping en Uren (B486)", () => {
  it("toont een actie-banner en snelfilters voor urgente bestellingen en producten met aandachtspunt bij Winkel → Dropshipping", async () => {
    const backend = createMockBackend();
    const s = await backend.getSettings();
    await backend.saveSettings({ ...s, shopify_shop: "testwinkel.myshopify.com" });
    await backend.shopifySyncNow();
    // Product 2 volledig en winstgevend maken zodat alleen product 1 een aandachtspunt heeft.
    await backend.financeSetCost("2", 1000);
    await backend.dropshipSetSupplier("2", {
      supplier: "EU Voorraad",
      url: "https://voorbeeld.nl/mat",
      shipping_cents: 200,
      lead_days: 3,
    });
    // Product 1 met verliesmarge.
    await backend.financeSetCost("1", 1900);
    await backend.dropshipSetSupplier("1", {
      supplier: "AliExpress",
      url: "https://aliexpress.com/item/1",
      shipping_cents: 250,
      lead_days: 7,
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Winkel" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Dropshipping" }));

    expect(await screen.findByText("Dropshipping vraagt aandacht")).toBeTruthy();
    expect(screen.getByText(/1 bestelling te laat of stil/)).toBeTruthy();
    expect(screen.getByText(/1 product met aandachtspunt/)).toBeTruthy();

    const main = screen.getByRole("main");
    expect(within(main).getByText("Yogamat Pro")).toBeTruthy();
    expect(within(main).getAllByText("Bamboe telefoonhoes").length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole("button", { name: "Alleen producten met aandachtspunt tonen (1)" }));
    expect(within(main).queryByText("Yogamat Pro")).toBeNull();
    expect(within(main).getAllByText("Bamboe telefoonhoes").length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole("button", { name: "Alle producten tonen" }));
    expect(within(main).getByText("Yogamat Pro")).toBeTruthy();
  });

  it("toont een 1-klik snelfilter voor nog te factureren uren bij Geld → Uren", async () => {
    const backend = createMockBackend();
    const today = new Date().toISOString().slice(0, 10);
    await backend.hoursAdd({
      day: today,
      client: "Molen Studio",
      project: "Webshop",
      description: "Declarabel werk",
      minutes: 120,
      rate_cents: 8500,
    });
    await backend.hoursAdd({
      day: today,
      client: "Intern Beheer",
      project: "Admin",
      description: "Niet declarabel",
      minutes: 60,
      rate_cents: 0,
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Geld" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Uren" }));

    const main = screen.getByRole("main");
    expect(await within(main).findByText("Declarabel werk")).toBeTruthy();
    expect(within(main).getByText("Niet declarabel")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen nog te factureren tonen (1)" }));
    expect(within(main).getByText("Declarabel werk")).toBeTruthy();
    expect(within(main).queryByText("Niet declarabel")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle uren tonen" }));
    expect(within(main).getByText("Niet declarabel")).toBeTruthy();
  });
});
