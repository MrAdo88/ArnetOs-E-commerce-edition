import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { PAGES } from "../lib/navigatie";

afterEach(cleanup);

describe("Als-Dan Bedrijfsregels en Klant-RFM Radar", () => {
  it("Automatiseringen → Als-Dan Regels: sjabloon activeren, evalueren, pauzeren en verwijderen", async () => {
    expect(PAGES.automations.keywords).toContain("trigger");
    const backend = createMockBackend();
    await backend.saveSettings({ ...(await backend.getSettings()), simple_view: false });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    fireEvent.click(screen.getByRole("button", { name: /^Hulpjes/i }));
    const [autoBtn] = await screen.findAllByRole("button", { name: /^Automatiseringen$/i });
    fireEvent.click(autoBtn);
    fireEvent.click(await screen.findByRole("tab", { name: /Als-Dan Regels/i }));
    await screen.findByRole("region", { name: /Als-Dan Bedrijfsregels/i });

    // 1-klik sjabloon activeren
    fireEvent.click(screen.getByRole("button", { name: /Factuur > 7 dagen te laat/i }));
    expect(await screen.findByText("Vervallen factuur opvolgen")).toBeTruthy();

    // Handmatige evaluatie draaien
    fireEvent.click(screen.getByRole("button", { name: /Regels nu controleren/i }));
    expect(await screen.findByText(/1 regel\(s\) gecontroleerd/i)).toBeTruthy();

    // Pauzeren en verwijderen
    fireEvent.click(screen.getByRole("button", { name: "Pauzeer regel Vervallen factuur opvolgen" }));
    expect(await screen.findByText("Gepauzeerd")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Verwijder regel Vervallen factuur opvolgen" }));
    await waitFor(() => expect(screen.queryByText("Vervallen factuur opvolgen")).toBeNull());
  }, 15000);

  it("Relaties → Klant-RFM Radar: toont klantsegmenten en zet veilig Win-Back/opvolgvoorstel klaar", async () => {
    expect(PAGES.relations.keywords).toContain("rfm");
    const backend = createMockBackend();
    await backend.saveSettings({
      ...(await backend.getSettings()),
      simple_view: false,
      company_name: "ARNET Test",
      company_address: "Teststraat 1",
      company_email: "test@arnet.nl",
      company_iban: "NL91ABNA0417164300",
      company_kvk: "12345678",
      company_vat_id: "NL123456789B01",
      smtp_host: "smtp.arnet.nl",
      smtp_username: "test@arnet.nl",
    });
    await backend.setSecret("smtp_password", "geheim");
    // Maak en betaal een echte factuur zodat de RFM-radar een echte klant analyseert
    const inv = await backend.invoiceCreate({
      customer_name: "Bakkerij De Zon",
      customer_email: "info@dezon.nl",
      customer_address: "Markt 5",
      notes: "",
      lines: [{ description: "Webshop pakket", quantity: 1, unit_cents: 150_000, vat_code: "hoog" }],
    });
    const ap = await backend.invoiceRequestSend(inv.id);
    await backend.decideApproval(ap.id, true);
    await backend.invoiceMarkPaid(inv.id);

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    fireEvent.click(screen.getByRole("button", { name: /^Klanten en reclame$/i }));
    fireEvent.click(await screen.findByRole("tab", { name: /Klant-RFM & Win-Back Radar/i }));
    await screen.findByRole("region", { name: /Klant-RFM en Win-Back Radar/i });

    expect(await screen.findByText("Bakkerij De Zon")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /Opvolging voorstellen/i }));
    expect(await screen.findByText(/staat klaar bij Goedkeuringen/i)).toBeTruthy();
  }, 15000);
});
