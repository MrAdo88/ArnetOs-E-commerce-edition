import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { PAGES } from "../lib/navigatie";

afterEach(cleanup);

async function openCashflowTab() {
  const backend = createMockBackend();
  // Professionele modus aanzetten zodat Apps → Financiën direct zichtbaar is
  await backend.saveSettings({ ...(await backend.getSettings()), simple_view: false });
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  // Navigeer naar Geld → Financiën
  const geldBtn = screen.getByRole("button", { name: /^Geld$/i });
  fireEvent.click(geldBtn);
  const [finBtn] = await screen.findAllByRole("button", { name: /^Financiën$/i });
  fireEvent.click(finBtn);
  const tab = await screen.findByRole("tab", { name: /Cashflow & Liquiditeit/i });
  fireEvent.click(tab);
  await screen.findByRole("region", { name: /Cashflow en Liquiditeitsradar/i });
  return backend;
}

describe("Financiën: Cashflow & Liquiditeitsradar", () => {
  it("heeft cashflow-zoekwoorden in de navigatie en toont eerlijk onbekend saldo zonder afschrift", async () => {
    expect(PAGES.finance.keywords).toContain("cashflow");
    expect(PAGES.finance.keywords).toContain("runway");

    await openCashflowTab();
    expect(screen.getByText("Onbekend")).toBeTruthy();
    expect(screen.getByText(/Geen bankafschrift ingelezen/i)).toBeTruthy();
    expect(screen.getByText(/Nog geen banksaldo bekend/i)).toBeTruthy();
  }, 15000);

  it("beheert vaste lasten (toevoegen, pauzeren, verwijderen) en rekent de Wat-als simulator door", async () => {
    const backend = await openCashflowTab();

    // Vaste last toevoegen
    fireEvent.change(screen.getByLabelText("Omschrijving vaste post"), { target: { value: "Hetzner Server" } });
    fireEvent.change(screen.getByLabelText("Bedrag vaste post"), { target: { value: "49,00" } });
    fireEvent.change(screen.getByLabelText("Dag van de maand"), { target: { value: "10" } });
    fireEvent.click(screen.getByRole("button", { name: /Vaste post toevoegen/i }));

    expect(await screen.findByText("Hetzner Server")).toBeTruthy();
    expect(await screen.findByText(/49,00\/mnd/)).toBeTruthy();

    // Horizon wisselen naar 90 dagen
    fireEvent.click(screen.getByRole("button", { name: "90 dagen" }));
    expect(await screen.findByText(/Cashflow per week \(komende 90 dagen\)/)).toBeTruthy();

    // Wat-als Scenario Simulator
    fireEvent.change(screen.getByLabelText("Extra maandelijkse kosten"), { target: { value: "300" } });
    fireEvent.change(screen.getByLabelText("Eenmalige investering"), { target: { value: "500" } });
    fireEvent.click(screen.getByRole("button", { name: /Scenario doorrekenen/i }));

    expect(await screen.findByText(/Over 90 dagen verandert je verwachte netto cashflow/i)).toBeTruthy();

    // Pauzeren en verwijderen
    fireEvent.click(screen.getByRole("button", { name: "Pauzeer Hetzner Server" }));
    expect(await screen.findByText("Gepauzeerd")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Verwijder Hetzner Server" }));
    await waitFor(() => expect(screen.queryByText("Hetzner Server")).toBeNull());

    // Actielogboek bevat de wijzigingen
    const logs = await backend.readLog(20);
    expect(logs.some((l) => l.action === "Terugkerende post toegevoegd")).toBe(true);
    expect(logs.some((l) => l.action === "Terugkerende post verwijderd")).toBe(true);
  }, 15000);
});
