// B567: een schakelaar met een open voorstel toont "wacht op Bevestigen" en kan niet nog eens geklikt worden
// (eerder bleef hij op de echte waarde staan, leek er niets te gebeuren en klikte je opnieuw).
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { InstellingenTabel } from "./InstellingenTabel";
import type { InstellingenOverzicht } from "../lib/types";

afterEach(() => cleanup());

const overzicht = (wacht: { id: number; straks: string } | null = null): InstellingenOverzicht => ({
  onderwerp: "agent boekhouding",
  titel: "Instellingen van Boekhouding",
  rijen: [
    {
      sleutel: "agent.boekhouding.recht.web",
      label: "Rechten: Op internet zoeken en lezen",
      waarde: "geen",
      soort: "rechten",
      aan: null,
      keuzes: [],
      opties: [
        { sleutel: "agent.boekhouding.recht.web.lezen", label: "lezen", aan: false, wijzigbaar: true, uitleg: null, wacht },
        { sleutel: "agent.boekhouding.recht.web.schrijven", label: "maken en wijzigen", aan: false, wijzigbaar: true, uitleg: null, wacht: null },
      ],
      wijzigbaar: true,
      uitleg: null,
      wacht: null,
    },
    { sleutel: "weergave.text_size", label: "Tekstgrootte", waarde: "groot", soort: "keuze", aan: null, keuzes: ["normaal", "groot", "extra"], opties: [], wijzigbaar: true, uitleg: null, wacht: null },
  ],
});

describe("B567 InstellingenTabel", () => {
  it("na een klik: wacht op Bevestigen, en een tweede klik doet niets", async () => {
    const onVoorstel = vi.fn(async () => ({ id: 12, straks: "aan" }));
    render(<InstellingenTabel overzicht={overzicht()} onVoorstel={onVoorstel} onBekijk={() => {}} />);
    const lezen = screen.getByLabelText("Rechten: Op internet zoeken en lezen: lezen") as HTMLInputElement;
    fireEvent.click(lezen);
    expect(await screen.findByText(/wacht op Bevestigen \(#12: aan\)/)).toBeTruthy();
    expect(lezen.disabled).toBe(true);
    expect(lezen.checked).toBe(false);
    fireEvent.click(lezen);
    expect(onVoorstel).toHaveBeenCalledTimes(1);
    // Een andere schakelaar blijft gewoon bruikbaar.
    expect((screen.getByLabelText("Rechten: Op internet zoeken en lezen: maken en wijzigen") as HTMLInputElement).disabled).toBe(false);
  });

  it("geweigerd of al zo: geen wacht-label", async () => {
    const onVoorstel = vi.fn(async () => null);
    render(<InstellingenTabel overzicht={overzicht()} onVoorstel={onVoorstel} onBekijk={() => {}} />);
    const lezen = screen.getByLabelText("Rechten: Op internet zoeken en lezen: lezen") as HTMLInputElement;
    fireEvent.click(lezen);
    await waitFor(() => expect(onVoorstel).toHaveBeenCalledTimes(1));
    expect(screen.queryByText(/wacht op Bevestigen/)).toBeNull();
    expect(lezen.disabled).toBe(false);
  });

  it("een open voorstel uit ARNET (opnieuw geopende tabel) staat er meteen bij", () => {
    render(<InstellingenTabel overzicht={overzicht({ id: 7, straks: "aan" })} onVoorstel={vi.fn()} onBekijk={() => {}} />);
    expect(screen.getByText(/wacht op Bevestigen \(#7: aan\)/)).toBeTruthy();
    expect((screen.getByLabelText("Rechten: Op internet zoeken en lezen: lezen") as HTMLInputElement).disabled).toBe(true);
  });
});
