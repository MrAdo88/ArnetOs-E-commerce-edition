// B284: "Wat ARIA voor je heeft" in de rechterbalk: kaarten met echte uitkomsten, bladeren met pijltjes.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { skyOf } from "./AriaOutput";
import type { AriaWeather } from "../lib/types";

afterEach(() => cleanup());

const wx = (omschrijving: string, regenkans: number | null = 10): AriaWeather => ({ plaats: "Utrecht", land: "NL", dag: 0, datum: "2026-11-24", temp_nu: 9, temp_min: 6, temp_max: 11, regenkans, omschrijving, bron: "Open-Meteo", bron_url: "https://open-meteo.com", opgehaald: "2026-11-24T10:00:00Z" });

describe("ARIA-uitvoer in de balk (B284)", () => {
  it("kiest het weerbeeld uit de echte omschrijving", () => {
    expect(skyOf(wx("helder"))).toBe("zon");
    expect(skyOf(wx("bewolkt"))).toBe("wolk");
    expect(skyOf(wx("lichte regen"))).toBe("regen");
    expect(skyOf(wx("bewolkt", 80))).toBe("regen");
    expect(skyOf(wx("onweersbuien"))).toBe("onweer");
    expect(skyOf(wx("sneeuw"))).toBe("sneeuw");
  });

  it("vervangt Mijn AI Team; het weer verschijnt als kaart en je bladert met de pijltjes", async () => {
    render(<App backend={createMockBackend()} />);
    await screen.findByText("Systeemstatus");
    const out = within(await screen.findByRole("region", { name: "Wat ARIA voor je heeft" }));
    expect(screen.queryByRole("region", { name: "Actieve agents" })).toBeNull();
    // Zonder uitkomsten: alleen het kladblok.
    expect(out.getAllByRole("tab")).toHaveLength(1);
    expect(out.getByRole("button", { name: "Vorige kaart" }).hasAttribute("disabled")).toBe(true);

    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "wat is het weer in Amsterdam" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    // Het weer staat vooraan, met de echte plaats en de bron.
    await waitFor(() => expect(out.getAllByRole("tab")).toHaveLength(2), { timeout: 5000 });
    const first = out.getAllByRole("group")[0];
    expect(first.getAttribute("aria-label")).toMatch(/^Weer in .* \(1 van 2\)$/);
    expect(within(first).getByText(/Bron: Open-Meteo/)).toBeTruthy();
    expect(out.getAllByRole("tab")[0].getAttribute("aria-selected")).toBe("true");
    // Bladeren: naar het kladblok en terug. Komt er tijdens het klikken nog iets nieuws binnen (het antwoord van
    // ARIA), dan springt de kaart bewust terug naar het nieuwste; daarom klikken en controleren we samen tot het
    // vaststaat (op een trage testmachine faalde dit anders soms).
    await waitFor(() => {
      if (out.getAllByRole("tab")[1].getAttribute("aria-selected") !== "true") fireEvent.click(out.getByRole("button", { name: "Volgende kaart" }));
      expect(out.getAllByRole("tab")[1].getAttribute("aria-selected")).toBe("true");
    });
    expect(out.getByRole("button", { name: "Volgende kaart" }).hasAttribute("disabled")).toBe(true);
    fireEvent.click(out.getByRole("button", { name: "Vorige kaart" }));
    expect(out.getAllByRole("tab")[0].getAttribute("aria-selected")).toBe("true");
  });
});
