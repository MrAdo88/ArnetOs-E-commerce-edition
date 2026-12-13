// B479: proactieve actie-banners en 1-klik snelfilters op Klantenservice en Bank.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import type { SupportMessage } from "../lib/types";

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Klantenservice en Bank (B479)", () => {
  it("toont een actie-banner en snelfilter voor onzekere en open klantvragen bij Winkel → Klantenservice", async () => {
    const base = createMockBackend();
    const fakeMessages: SupportMessage[] = [
      {
        id: 1,
        from_addr: "sara@klant.nl",
        from_name: "Sara",
        subject: "Pakket kwijt #1042",
        received_at: "2026-12-10T09:00:00Z",
        body: "Waar is mijn pakket?",
        category: "Klacht",
        order_ref: "#1042",
        status: "onzeker",
        draft: "We zoeken het uit.",
        draft_source: "sjabloon",
        replied_at: null,
        error: "Time-out bij versturen",
      },
      {
        id: 2,
        from_addr: "piet@klant.nl",
        from_name: "Piet",
        subject: "Maatadvies jas",
        received_at: "2026-12-11T10:00:00Z",
        body: "Welke maat?",
        category: "Productvraag",
        order_ref: null,
        status: "concept",
        draft: "Maat M valt normaal.",
        draft_source: "sjabloon",
        replied_at: null,
        error: null,
      },
      {
        id: 3,
        from_addr: "klaas@klant.nl",
        from_name: "Klaas",
        subject: "Bedankt voor de snelle levering",
        received_at: "2026-12-09T12:00:00Z",
        body: "Super!",
        category: "Overig",
        order_ref: null,
        status: "beantwoord",
        draft: "Graag gedaan!",
        draft_source: "gebruiker",
        replied_at: "2026-12-09T12:30:00Z",
        error: null,
      },
    ];
    const backend = {
      ...base,
      supportList: async () => fakeMessages,
    };

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Winkel" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Klantenservice" }));

    expect(await screen.findByText("2 klantvragen vragen aandacht")).toBeTruthy();
    expect(screen.getByText(/1 met onzekere verzending/)).toBeTruthy();
    expect(screen.getByText(/1 wachtend op controle/)).toBeTruthy();
    const main = screen.getByRole("main");
    expect(within(main).getByText("Bedankt voor de snelle levering")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen actie nodig tonen" }));
    expect(within(main).getByText("Pakket kwijt #1042")).toBeTruthy();
    expect(within(main).getByText("Maatadvies jas")).toBeTruthy();
    expect(within(main).queryByText("Bedankt voor de snelle levering")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle klantvragen tonen" }));
    expect(within(main).getByText("Bedankt voor de snelle levering")).toBeTruthy();
  });

  it("toont een actie-banner en 1-klik bij/af-snelfilters op Geld → Bank", async () => {
    const backend = createMockBackend();
    const csv =
      `"Datum";"Naam / Omschrijving";"Rekening";"Tegenrekening";"Code";"Af Bij";"Bedrag (EUR)";"Mutatiesoort";"Mededelingen";"Saldo na mutatie";"Tag"\n` +
      `"20261210";"Klant Zomer BV";"NL69INGB0123456789";"NL02RABO0123456789";"OV";"Bij";"242,00";"Overschrijving";"Betaling factuur";"2.242,00";""\n` +
      `"20261211";"KPN Zakelijk";"NL69INGB0123456789";"NL25ABNA0123456789";"IC";"Af";"45,00";"Incasso";"Internet december";"2.197,00";""\n`;
    await backend.bankImport(btoa(csv));

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Geld" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Bank" }));

    expect(await screen.findByText("2 bankmutaties nog niet verwerkt (1 bij · 1 af)")).toBeTruthy();
    const main = screen.getByRole("main");
    expect(within(main).getByText("Klant Zomer BV")).toBeTruthy();
    expect(within(main).getByText("KPN Zakelijk")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen bij tonen (1)" }));
    expect(within(main).getByText("Klant Zomer BV")).toBeTruthy();
    expect(within(main).queryByText("KPN Zakelijk")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alleen af tonen (1)" }));
    expect(within(main).getByText("KPN Zakelijk")).toBeTruthy();
    expect(within(main).queryByText("Klant Zomer BV")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle openstaande tonen" }));
    expect(within(main).getByText("Klant Zomer BV")).toBeTruthy();
    expect(within(main).getByText("KPN Zakelijk")).toBeTruthy();
  });
});
