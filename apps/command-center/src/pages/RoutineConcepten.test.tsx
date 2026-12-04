import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import type { Approval } from "../lib/types";

// B408 (ARIA-feedback, "routines voor voorbereidend werk"): een automatisering kan haar resultaat als mail
// klaarzetten bij Goedkeuringen. Daar staan die kaarten gebundeld; versturen gebeurt alleen na goedkeuren.

/** Naar een pagina in het menu, ook als die onder een ingeklapte groep staat. */
async function openPagina(label: string) {
  await screen.findByText("Systeemstatus");
  // Het startscherm ("Welkom in ARNET") is een modaal venster; eerst sluiten, zoals een gebruiker doet.
  const sluit = screen.queryByRole("button", { name: "Startscherm sluiten" });
  if (sluit) fireEvent.click(sluit);
  // Alleen in het hoofdmenu zoeken: elders (rechterbalk, live-strook) staan ook knoppen met "Goedkeuringen".
  const menu = within(document.querySelector("nav") as HTMLElement);
  const direct = () => menu.queryAllByRole("button", { name: new RegExp(`^${label}`) });
  if (direct().length === 0) fireEvent.click(menu.getByRole("button", { name: /^Hulpjes/ }));
  fireEvent.click((await waitFor(() => {
    const b = direct();
    if (b.length === 0) throw new Error(`${label} niet in het menu`);
    return b;
  }))[0]);
}

describe("Concepten als routine (B408)", () => {
  // Menustand en startscherm worden in de browseropslag onthouden; elke test begint schoon.
  beforeEach(() => {
    cleanup();
    localStorage.clear();
    sessionStorage.clear();
  });

  it("automatisering met mailconcept: keuze, ontvanger en controle in het formulier", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await openPagina("Automatiseringen");
    fireEvent.click(await screen.findByRole("button", { name: "Nieuwe automatisering" }));
    const form = within(await screen.findByRole("form", { name: "Nieuwe automatisering" }));
    fireEvent.change(form.getByLabelText("Naam automatisering"), { target: { value: "Herinnering open facturen" } });
    fireEvent.change(form.getByLabelText("Opdracht automatisering"), { target: { value: "Schrijf een herinneringsmail over openstaande facturen." } });

    // Standaard: bewaren bij Taken, zoals voorheen.
    expect((form.getByLabelText("Bewaren bij Taken") as HTMLInputElement).checked).toBe(true);
    expect(form.queryByLabelText("Concept mail aan")).toBeNull();

    // Mailconcept kiezen: zonder adres kan opslaan niet.
    fireEvent.click(form.getByLabelText("Als mail klaarzetten bij Goedkeuringen"));
    expect(form.getByText(/Er gaat niets\s+vanzelf weg/)).toBeTruthy();
    const opslaan = form.getByRole("button", { name: "Automatisering maken" }) as HTMLButtonElement;
    expect(opslaan.disabled).toBe(true);

    // Ongeldig adres: eerlijke fout van de controle.
    fireEvent.change(form.getByLabelText("Concept mail aan"), { target: { value: "geen-adres" } });
    expect(opslaan.disabled).toBe(false);
    fireEvent.click(opslaan);
    expect(await screen.findByText(/geldig e-mailadres/)).toBeTruthy();

    // Geldig adres en Outlook: opgeslagen met de keuze.
    fireEvent.change(form.getByLabelText("Concept mail aan"), { target: { value: "klant@voorbeeld.nl" } });
    fireEvent.change(form.getByLabelText("Concept mail via"), { target: { value: "microsoft" } });
    fireEvent.click(opslaan);
    await screen.findByText(/Automatisering gemaakt: Herinnering open facturen/);
    const [a] = await backend.automationsList();
    expect(a.concept).toEqual({ soort: "mail", aan: "klant@voorbeeld.nl", app: "microsoft" });
  });

  it("Goedkeuringen bundelt concepten van routines apart; elke mail wordt apart goedgekeurd", async () => {
    const backend = createMockBackend();
    const echt = await backend.listApprovals(null, 100);
    const concept: Approval = {
      ...echt[0],
      id: 9001,
      agent_id: "finance",
      agent_name: "Finance",
      kind: "actie",
      title: 'Concept van routine "Herinnering open facturen": mail aan klant@voorbeeld.nl',
      detail: 'Van ik@bedrijf.nl aan klant@voorbeeld.nl: "Herinnering factuur 2026-014" — Beste klant, …',
      amount_cents: null,
      platform: null,
      platform_label: null,
      status: "wacht",
      demo: false,
    };
    backend.listApprovals = async () => [concept, ...echt];
    render(<App backend={backend} />);
    await openPagina("Goedkeuringen");

    // Eerst op de (goedkope) koptekst wachten; een rolzoektocht over deze grote pagina is traag.
    await screen.findByText("Concepten van routines (1)", undefined, { timeout: 15000 });
    const bundel = within(screen.getByRole("region", { name: "Concepten van routines" }));
    expect(bundel.getByRole("heading", { name: "Concepten van routines (1)" })).toBeTruthy();
    expect(bundel.getByText(/Herinnering open facturen/)).toBeTruthy();
    expect(bundel.getByText(/Er is nog niets verstuurd/)).toBeTruthy();
    // Geen "alles goedkeuren": per kaart een eigen knop.
    expect(bundel.getAllByRole("button", { name: /Goedkeuren/ })).toHaveLength(1);
    expect(screen.queryByRole("button", { name: /Alles goedkeuren/ })).toBeNull();
    // De gewone kaarten staan er niet in.
    for (const a of echt.filter((x) => x.status === "wacht")) expect(bundel.queryByText(a.title)).toBeNull();
  });
});
