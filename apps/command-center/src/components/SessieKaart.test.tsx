// Neural FastPath fase 2: een sessie opnieuw openen (test B) en na een herstart van de app (test J).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend, type Backend } from "../lib/api";
import { contextUitSessie, sessieUitContext } from "./SessieKaart";

afterEach(() => cleanup());

const start = async (backend: Backend) => {
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
  return {
    work,
    zeg: (t: string) => {
      fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: t } });
      fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    },
  };
};
const metSessie = async (aan: boolean) => {
  const b = createMockBackend();
  const s = await b.getSettings();
  await b.patchSettings({ revision: s.revision ?? "", fastpath_sessie: aan });
  return b;
};
const bestand = { name: "offerte.pdf", path: "C:/map/offerte.pdf", folder: "Documenten", modified: 1 };

describe("Sessiegeheugen (FastPath fase 2)", () => {
  it("bewaart alleen gevonden bestanden en links, nooit een goedkeuring, formulier of opdracht", () => {
    const uit = sessieUitContext({
      files: [bestand], openWith: { id: "x", name: "X" }, usedPath: bestand.path, work: 12, form: { label: "Betaling", form: 1 },
      approvals: [{ id: 1 } as never], links: [{ text: "Goed", url: "https://example.com" }, { text: "Fout", url: "file:///c:/x" }],
    });
    expect(uit).toEqual({ bestanden: [bestand], links: [{ text: "Goed", url: "https://example.com" }], gebruikt: bestand.path });
    const terug = contextUitSessie(uit)!;
    expect(terug.last).toBe(0);
    expect(terug.approvals ?? terug.form ?? terug.work ?? null).toBeNull();
    expect(contextUitSessie({ bestanden: [], links: [], gebruikt: null })).toBeNull();
  });

  it("na een herstart toont de sessie waar we waren en werkt 'open het' nog", async () => {
    const b = await metSessie(true);
    const v = await b.assistantAsk("aria", null, "We kiezen blauw als kleur", () => undefined);
    await b.sessieVerwijzingen(v.conversation.id, { bestanden: [bestand], links: [], gebruikt: null });
    const geopend: string[] = [];
    const { work, zeg } = await start({ ...b, ariaOpenFile: async (...a) => { geopend.push(a[0]); return b.ariaOpenFile(...a); } });
    // Na een herstart kies je de sessie in de lijst.
    fireEvent.click((await work.findAllByText(/We kiezen blauw/))[0]);
    const kaart = await work.findByRole("group", { name: "Waar we waren" }, { timeout: 5000 });
    expect(kaart.textContent).toContain("We kiezen blauw als kleur");
    expect(kaart.textContent).toContain("offerte.pdf");
    zeg("open het");
    await waitFor(() => expect(geopend).toEqual([bestand.path]), { timeout: 5000 });
  });

  it("staat het uit, dan is er geen overzicht en wordt er niets bewaard", async () => {
    const b = await metSessie(false);
    const v = await b.assistantAsk("aria", null, "We kiezen blauw als kleur", () => undefined);
    await b.sessieVerwijzingen(v.conversation.id, { bestanden: [bestand], links: [], gebruikt: null });
    const { work } = await start(b);
    fireEvent.click((await work.findAllByText(/We kiezen blauw/))[0]);
    await waitFor(() => expect(work.getAllByText(/We kiezen blauw/).length).toBeGreaterThan(1), { timeout: 5000 });
    expect(await b.sessieOverzicht(v.conversation.id)).toBeNull();
    expect(work.queryByRole("group", { name: "Waar we waren" })).toBeNull();
  });
});
