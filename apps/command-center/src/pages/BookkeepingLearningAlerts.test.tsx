// Proactieve actie-banners en 1-klik snelfilters op Boekhouding en Kennis en leren.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Boekhouding en Kennis en leren", () => {
  it("toont een btw-controlebanner en 1-klik snelfilters bij Geld → Boekhouding", async () => {
    const backend = createMockBackend();
    const today = new Date().toISOString().slice(0, 10);
    await backend.bookkeepingAdd({
      day: today,
      kind: "uitgave",
      description: "PostNL verzendlabels",
      gross_cents: 12100,
      vat_code: "hoog",
      category: "Verzendkosten",
    });
    await backend.bookkeepingAdd({
      day: today,
      kind: "uitgave",
      description: "Buitenlandse software zonder btw-code",
      gross_cents: 4900,
      vat_code: "geen",
      category: "Software",
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Geld" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Boekhouding" }));

    const table = await screen.findByRole("table", { name: "Lijst boekingen" });
    expect(within(table).getByText("PostNL verzendlabels")).toBeTruthy();
    expect(within(table).getByText("Buitenlandse software zonder btw-code")).toBeTruthy();

    const banner = screen.getByRole("note", { name: "Boekingen met btw- of valuta-aandacht" });
    expect(banner.textContent).toContain("extra btw-controle");
    expect(banner.textContent).toContain("zonder/onbekende btw");

    fireEvent.click(within(banner).getByRole("button", { name: /Alleen controle nodig tonen/ }));
    expect(within(table).getByText("Buitenlandse software zonder btw-code")).toBeTruthy();
    expect(within(table).queryByText("PostNL verzendlabels")).toBeNull();

    fireEvent.click(within(banner).getByRole("button", { name: "Alle boekingen tonen" }));
    expect(within(table).getByText("PostNL verzendlabels")).toBeTruthy();
  });

  it("toont een actie-banner bij Hulpjes → Kennis en leren en filtert niet-geanalyseerde bronnen", async () => {
    const backend = createMockBackend();
    const s1 = await backend.learnAdd({
      kind: "tekst",
      title: "Gids Retourbeleid",
      text: "Klanten mogen binnen 30 dagen retourneren met het retourformulier.",
      file: "",
      url: "",
      scope: "organisatie",
      agents: [],
    });
    await backend.learnAnalyze(s1.id);
    await backend.learnAdd({
      kind: "tekst",
      title: "Nieuwe Verzendnotitie",
      text: "Pakketten boven 50 euro worden gratis verzonden via PostNL.",
      file: "",
      url: "",
      scope: "organisatie",
      agents: [],
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: /^Hulpjes/ }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Kennis en leren" }));

    const banner = await screen.findByRole("note", { name: "Status kennis en leren" });
    expect(banner.textContent).toContain("op jouw goedkeuring");
    expect(banner.textContent).toContain("1 bron nog niet geanalyseerd");

    fireEvent.click(within(banner).getByRole("button", { name: "Niet-geanalyseerde bronnen bekijken (1)" }));
    const list = await screen.findByRole("list", { name: "Lijst kennisbronnen" });
    expect(within(list).getByText(/Nieuwe Verzendnotitie/)).toBeTruthy();
    expect(within(list).queryByText(/Gids Retourbeleid/)).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Alle bronnen tonen" }));
    expect(within(list).getByText(/Gids Retourbeleid/)).toBeTruthy();

    fireEvent.click(within(banner).getByRole("button", { name: /Wachtende lessen openen/ }));
    expect(await screen.findByRole("heading", { name: /Wacht op jou/ })).toBeTruthy();
  });
});
