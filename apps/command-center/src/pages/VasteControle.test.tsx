import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import type { Approval } from "../lib/types";

// B520 (ARIA-feedback ronde 3, ARIA's nummer 2): ARNET kijkt een mailconcept zelf na voordat het bij jou komt.
// Op de kaart staat wat opvalt; nakijken blokkeert niets, goedkeuren of afwijzen blijft bij de gebruiker.

async function openGoedkeuringen() {
  await screen.findByText("Systeemstatus");
  const sluit = screen.queryByRole("button", { name: "Startscherm sluiten" });
  if (sluit) fireEvent.click(sluit);
  const menu = within(document.querySelector("nav") as HTMLElement);
  const knop = () => menu.queryAllByRole("button", { name: /^Goedkeuringen/ });
  if (knop().length === 0) fireEvent.click(menu.getByRole("button", { name: /^Hulpjes/ }));
  fireEvent.click((await waitFor(() => {
    const b = knop();
    if (b.length === 0) throw new Error("Goedkeuringen niet in het menu");
    return b;
  }))[0]);
}

describe("Vaste controle van eigen werk (B520)", () => {
  beforeEach(() => {
    cleanup();
    localStorage.clear();
    sessionStorage.clear();
  });

  it("toont wat ARNET opviel en laat goedkeuren gewoon toe", async () => {
    const backend = createMockBackend();
    const echt = await backend.listApprovals(null, 100);
    const basis = { ...echt[0], agent_id: "assistent", agent_name: "Assistent", kind: "actie" as const, amount_cents: null, platform: null, platform_label: null, status: "wacht" as const, demo: false };
    const metPunten: Approval = {
      ...basis,
      id: 9101,
      title: "Mail versturen aan ander@voorbeeld.nl",
      detail: 'Van ik@bedrijf.nl aan ander@voorbeeld.nl: "Herinnering" — Factuur 2026-014 …',
      controle: {
        let_op: 2,
        punten: [
          { ok: true, tekst: "Begint met een aanhef" },
          { ok: false, tekst: "Factuur 2026-014 is al betaald (1-12-2026)" },
          { ok: false, tekst: "Noemt een bijlage (\"bijlage\"), maar deze mail gaat zonder bijlage weg" },
        ],
      },
    };
    const inOrde: Approval = {
      ...basis,
      id: 9102,
      title: "Mail versturen aan klant@voorbeeld.nl",
      detail: 'Van ik@bedrijf.nl aan klant@voorbeeld.nl: "Je bestelling" — Beste Sanne, …',
      controle: { let_op: 0, punten: [{ ok: true, tekst: "Begint met een aanhef" }, { ok: true, tekst: "Sluit af met een groet" }] },
    };
    backend.listApprovals = async () => [metPunten, inOrde, ...echt];
    render(<App backend={backend} />);
    await openGoedkeuringen();

    await screen.findByText("2 punten om op te letten", undefined, { timeout: 15000 });
    const blokken = screen.getAllByRole("region", { name: "Vaste controle door ARNET" });
    expect(blokken).toHaveLength(2);
    const eerste = within(blokken[0]);
    expect(eerste.getByText("Factuur 2026-014 is al betaald (1-12-2026)")).toBeTruthy();
    expect(eerste.getByText(/zonder bijlage weg/)).toBeTruthy();
    expect(eerste.getByText("1 punt in orde")).toBeTruthy();
    const tweede = within(blokken[1]);
    expect(tweede.getByText("Alles in orde")).toBeTruthy();
    expect(tweede.getByText("2 punten in orde")).toBeTruthy();

    // Nakijken blokkeert niets: de knoppen bij een kaart met punten werken gewoon.
    const kaart = blokken[0].closest(".approval") as HTMLElement;
    expect((within(kaart).getByRole("button", { name: /Goedkeuren/ }) as HTMLButtonElement).disabled).toBe(false);
    // Kaarten zonder controle (geen mail) tonen geen blok.
    expect(screen.getAllByRole("region", { name: "Vaste controle door ARNET" })).toHaveLength(2);
  });
});
