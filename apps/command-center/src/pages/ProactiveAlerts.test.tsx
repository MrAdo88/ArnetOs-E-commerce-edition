// B458: proactieve meldingen voor geaccepteerde/verlopen offertes en soortlabel "Offerte" in Meldingen.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Proactieve meldingen voor offertes (B458)", () => {
  it("verzamelt eenmalig een Offerte-melding voor een geaccepteerde nog niet gefactureerde offerte en toont label Offerte", async () => {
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
    const q = await backend.quoteCreate({
      relation_id: rel.id,
      title: "Nieuwe webshop",
      intro: "",
      valid_days: 30,
      lines: [{ description: "Ontwerp", quantity: 1, unit_cents: 50000, vat_code: "hoog" }],
    });
    await backend.quoteStatus(q.id, "geaccepteerd");

    const first = await backend.notificationsCheckNow();
    expect(first.collected).toBeGreaterThanOrEqual(1);
    const second = await backend.notificationsCheckNow();
    expect(second.collected).toBe(0);

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Meldingen" }));
    expect(await screen.findByText("Offerte")).toBeTruthy();
    expect(screen.getAllByText(new RegExp(`Offerte geaccepteerd — ${q.number}`)).length).toBeGreaterThanOrEqual(1);
  });

  it("B461: verzamelt eenmalig een Inkoop-melding voor een te late inkoopfactuur en toont label Inkoop", async () => {
    const backend = createMockBackend();
    const sup = await backend.relationCreate({
      kind: "leverancier",
      name: "Groothandel Maas",
      contact: "Karel",
      email: "factuur@maas.nl",
      phone: "",
      address: "Havenweg 4",
      kvk: "",
      vat_id: "",
      iban: "NL20INGB0001234567",
      payment_days: 14,
      notes: "",
    });
    const oldInv = new Date(Date.now() - 30 * 86_400_000).toISOString().slice(0, 10);
    const oldDue = new Date(Date.now() - 5 * 86_400_000).toISOString().slice(0, 10);
    await backend.purchaseCreate({
      relation_id: sup.id,
      number: "GM-901",
      invoice_date: oldInv,
      due_date: oldDue,
      description: "Voorraad",
      lines: [{ description: "Dozen", category: "Inkoop", net_cents: 10000, vat_code: "hoog", vat_cents: null }],
    });

    const first = await backend.notificationsCheckNow();
    expect(first.collected).toBeGreaterThanOrEqual(1);
    const second = await backend.notificationsCheckNow();
    expect(second.collected).toBe(0);

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Meldingen" }));
    expect(await screen.findByText("Inkoop")).toBeTruthy();
    expect(screen.getAllByText(/Inkoopfactuur te laat — Groothandel Maas \(GM-901/).length).toBeGreaterThanOrEqual(1);
  });
});
