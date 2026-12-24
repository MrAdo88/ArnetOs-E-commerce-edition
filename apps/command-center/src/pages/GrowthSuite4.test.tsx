import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { PAGES } from "../lib/navigatie";

afterEach(cleanup);

describe("4 nieuwe groei- & automatiseringsfuncties", () => {
  it("Marketing → Concurrentie-radar: toevoegen, checken en tegenvoorstel naar Goedkeuringen", async () => {
    expect(PAGES.marketing.keywords).toContain("concurrent");
    const backend = createMockBackend();
    await backend.saveSettings({ ...(await backend.getSettings()), simple_view: false });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    fireEvent.click(screen.getByRole("button", { name: /^Klanten en reclame/i }));
    const [mktBtn] = await screen.findAllByRole("button", { name: /^Marketing$/i });
    fireEvent.click(mktBtn);
    fireEvent.click(await screen.findByRole("tab", { name: /Concurrentie-radar/i }));

    fireEvent.change(screen.getByPlaceholderText(/Bol\.com/i), { target: { value: "Concurrent Shop A" } });
    fireEvent.change(screen.getByPlaceholderText(/https:\/\/concurrent\.nl/i), { target: { value: "https://shop-a.nl/yogamat" } });
    fireEvent.change(screen.getByPlaceholderText(/34,95/i), { target: { value: "34,95" } });
    fireEvent.click(screen.getByRole("button", { name: /Concurrent toevoegen/i }));

    expect(await screen.findByText("Concurrent Shop A")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Nu checken/i }));
    await waitFor(() => expect(screen.getByText(/gecontroleerd/i)).toBeTruthy());

    fireEvent.click(screen.getByRole("button", { name: /Voorstel/i }));
    await waitFor(() => expect(screen.getByText(/klaargezet bij Goedkeuringen/i)).toBeTruthy());
  }, 15000);

  it("Facturen → Herinneringen-keten & Abonnementen (Retainers): keten tonen en conceptfactuur aanmaken", async () => {
    expect(PAGES.invoices.keywords).toContain("herinneringen");
    expect(PAGES.invoices.keywords).toContain("retainer");
    const backend = createMockBackend();
    await backend.saveSettings({ ...(await backend.getSettings()), simple_view: false });
    const cust = await backend.relationCreate({
      kind: "klant",
      name: "Retainer Klant BV",
      contact: "Piet",
      email: "piet@retainer.nl",
      phone: "",
      address: "Hoofdstraat 1",
      kvk: "",
      vat_id: "",
      iban: "",
      payment_days: 14,
      notes: "",
    });
    expect(cust.id).toBeGreaterThan(0);

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    fireEvent.click(screen.getByRole("button", { name: /^Geld/i }));
    const [invBtn] = await screen.findAllByRole("button", { name: /^Facturen$/i });
    fireEvent.click(invBtn);

    fireEvent.click(await screen.findByRole("tab", { name: /Herinneringen-keten/i }));
    expect(await screen.findByText(/Geen vervallen onbetaalde facturen/i)).toBeTruthy();

    fireEvent.click(screen.getByRole("tab", { name: /Abonnementen/i }));
    fireEvent.change(await screen.findByPlaceholderText(/Maandelijks onderhoud/i), { target: { value: "Support abonnement" } });
    fireEvent.change(screen.getByPlaceholderText(/500,00/i), { target: { value: "500,00" } });
    fireEvent.click(screen.getByRole("button", { name: /Abonnement opslaan/i }));

    expect(await screen.findByText("Support abonnement")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /Nu concept maken/i }));
    await waitFor(() => expect(screen.getByText(/Conceptfactuur #/i)).toBeTruthy());

    const invoices = await backend.invoicesList();
    expect(invoices.some((i) => i.customer_name === "Retainer Klant BV" && i.status === "concept")).toBe(true);
  }, 15000);

  it("Financiën → CEO-Scorecard: toont 5 pijlers eerlijk en zet weekmelding klaar", async () => {
    expect(PAGES.finance.keywords).toContain("scorecard");
    const backend = createMockBackend();
    await backend.saveSettings({ ...(await backend.getSettings()), simple_view: false });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    fireEvent.click(screen.getByRole("button", { name: /^Geld/i }));
    const [finBtn] = await screen.findAllByRole("button", { name: /^Financiën$/i });
    fireEvent.click(finBtn);

    fireEvent.click(await screen.findByRole("tab", { name: /CEO-Scorecard/i }));
    expect(await screen.findByText(/De 5 pijlers/i)).toBeTruthy();
    expect(screen.getByText(/Liquiditeit & Cashflow/i)).toBeTruthy();
    expect(screen.getByText(/Debiteuren & Betalingen/i)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Klaarzetten als weekmelding/i }));
    await waitFor(() => expect(screen.getByText(/klaargezet bij Meldingen/i)).toBeTruthy());
  }, 15000);
});
