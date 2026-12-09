// B466: proactieve actie-banners en snelfilters op Facturen, Offertes en Inkoop.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend, invoiceTotals } from "../lib/api";
import type { Invoice } from "../lib/types";

afterEach(() => cleanup());

function daysFromToday(delta: number): string {
  const d = new Date(Date.now() + delta * 86_400_000);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

describe("Actie-banners en snelfilters op geldschermen (B466)", () => {
  it("toont een waarschuwingsbanner en snelfilter voor te late inkoopfacturen bij Winkel → Inkoop", async () => {
    const backend = createMockBackend();
    const sup = await backend.relationCreate({
      kind: "leverancier",
      name: "Groothandel Maas",
      contact: "",
      email: "factuur@maas.nl",
      phone: "",
      address: "Havenweg 4",
      kvk: "",
      vat_id: "",
      iban: "NL20INGB0001234567",
      payment_days: 14,
      notes: "",
    });
    await backend.purchaseCreate({
      relation_id: sup.id,
      number: "GM-LATE",
      invoice_date: daysFromToday(-30),
      due_date: daysFromToday(-5),
      description: "Voorraad",
      lines: [{ description: "Dozen", category: "Inkoop", net_cents: 10000, vat_code: "hoog", vat_cents: null }],
    });
    await backend.purchaseCreate({
      relation_id: sup.id,
      number: "GM-OK",
      invoice_date: daysFromToday(0),
      due_date: daysFromToday(14),
      description: "Kantoor",
      lines: [{ description: "Papier", category: "Overige kosten", net_cents: 5000, vat_code: "hoog", vat_cents: null }],
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Winkel" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Inkoop" }));

    expect(await screen.findByText(/1 inkoopfactuur is te laat/)).toBeTruthy();
    const main = screen.getByRole("main");
    expect(within(main).getByText(/GM-LATE/)).toBeTruthy();
    expect(within(main).getByText(/GM-OK/)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen te late tonen" }));
    expect(within(main).getByText(/GM-LATE/)).toBeTruthy();
    expect(within(main).queryByText(/GM-OK/)).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle openstaande tonen" }));
    expect(within(main).getByText(/GM-OK/)).toBeTruthy();
  });

  it("toont een actie-banner en snelfilter voor geaccepteerde offertes bij Geld → Offertes en ruimt op na factureren", async () => {
    const backend = createMockBackend();
    const rel = await backend.relationCreate({
      kind: "klant",
      name: "Bakkerij Noord",
      contact: "Piet",
      email: "piet@bakkerijnoord.nl",
      phone: "",
      address: "Dorpstraat 2",
      kvk: "",
      vat_id: "",
      iban: "",
      payment_days: 14,
      notes: "",
    });
    await backend.quoteCreate({
      relation_id: rel.id,
      title: "Conceptklus",
      intro: "",
      valid_days: 30,
      lines: [{ description: "Advies", quantity: 1, unit_cents: 10000, vat_code: "hoog" }],
    });
    const acc = await backend.quoteCreate({
      relation_id: rel.id,
      title: "Nieuwe webshop",
      intro: "",
      valid_days: 30,
      lines: [{ description: "Ontwerp", quantity: 1, unit_cents: 50000, vat_code: "hoog" }],
    });
    await backend.quoteStatus(acc.id, "geaccepteerd");

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Geld" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Offertes" }));

    expect(await screen.findByText("1 offerte vraagt actie")).toBeTruthy();
    expect(screen.getByText(/1 geaccepteerd en klaar om te factureren/)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen actie nodig tonen" }));
    expect(screen.getByText("Nieuwe webshop")).toBeTruthy();
    expect(screen.queryByText("Conceptklus")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: `Factuur maken van ${acc.number}` }));
    expect(await screen.findByText(/Conceptfactuur voor Bakkerij Noord gemaakt/)).toBeTruthy();
    expect(screen.queryByText("1 offerte vraagt actie")).toBeNull();
    expect(screen.getByText("Conceptklus")).toBeTruthy();
  });

  it("toont een waarschuwingsbanner en snelfilter voor te late facturen bij Geld → Facturen", async () => {
    const base = createMockBackend();
    const fakeInvoices: Invoice[] = [
      {
        id: 1,
        number: "2026-0001",
        customer_name: "Klant Te Laat BV",
        customer_email: "factuur@telaat.nl",
        customer_address: "Straat 1",
        customer_vat_id: "",
        notes: "",
        issue_date: daysFromToday(-30),
        due_date: daysFromToday(-6),
        status: "verstuurd",
        sent_at: new Date().toISOString(),
        paid_at: null,
        reminders: 0,
        error: null,
        created_at: new Date().toISOString(),
        lines: [{ description: "Advies", quantity: 1, unit_cents: 10000, vat_code: "hoog" }],
        totals: invoiceTotals([{ description: "Advies", quantity: 1, unit_cents: 10000, vat_code: "hoog" }]),
      },
      {
        id: 2,
        number: null,
        customer_name: "Klant Concept",
        customer_email: "concept@voorbeeld.nl",
        customer_address: "Straat 2",
        customer_vat_id: "",
        notes: "",
        issue_date: null,
        due_date: null,
        status: "concept",
        sent_at: null,
        paid_at: null,
        reminders: 0,
        error: null,
        created_at: new Date().toISOString(),
        lines: [{ description: "Ontwerp", quantity: 1, unit_cents: 5000, vat_code: "hoog" }],
        totals: invoiceTotals([{ description: "Ontwerp", quantity: 1, unit_cents: 5000, vat_code: "hoog" }]),
      },
    ];
    const backend = {
      ...base,
      invoicesList: async () => fakeInvoices,
    };

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Geld" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Facturen" }));

    expect(await screen.findByText(/1 factuur is te laat/)).toBeTruthy();
    expect(screen.getByText("Klant Te Laat BV")).toBeTruthy();
    expect(screen.getByText("Klant Concept")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen te late facturen tonen" }));
    expect(screen.getByText("Klant Te Laat BV")).toBeTruthy();
    expect(screen.queryByText("Klant Concept")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle facturen tonen" }));
    expect(screen.getByText("Klant Concept")).toBeTruthy();
  });
});
