// B568: hetzelfde instellingen-voorstel twee keer vragen geeft één kaart met Bevestigen, plus een korte regel
// dat het voorstel hierboven al klaarstaat (eerder: twee kaarten voor hetzelfde voorstel).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { herhaaldeVoorstellen } from "../lib/instellingenTekst";
import type { AriaResult } from "../lib/ariaActies";

afterEach(() => cleanup());

async function open(backend: ReturnType<typeof createMockBackend>) {
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
  const say = (t: string) => {
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: t } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
  };
  return { work, say };
}

const voorstel = (id: number) => ({ confirm: { kind: "instelling", id } }) as unknown as AriaResult;

describe("B568 één kaart per instellingen-voorstel", () => {
  it("herhaaldeVoorstellen: alleen een act die niets dan een al getoond voorstel bevat", () => {
    const m = herhaaldeVoorstellen([
      { id: 1, results: [voorstel(12)] },
      { id: 2, results: [voorstel(12)] },
      { id: 3, results: [voorstel(13)] },
      { id: 4, results: [voorstel(12), voorstel(14)] },
      { id: 5, results: null },
    ]);
    expect([...m.entries()]).toEqual([[2, 12]]);
  });

  it("twee keer dezelfde wijziging: één Bevestigen-knop en een regel dat het voorstel hierboven staat", async () => {
    const backend = createMockBackend();
    const { work, say } = await open(backend);
    say("wijzig instelling agent.shopify.recht.web.lezen naar aan");
    await waitFor(() => expect(work.getAllByRole("button", { name: "Bevestigen" })).toHaveLength(1), { timeout: 5000 });
    say("wijzig instelling agent.shopify.recht.web.lezen naar aan");
    await work.findByText(/staat hierboven al klaar/, undefined, { timeout: 5000 });
    expect(work.getAllByRole("button", { name: "Bevestigen" })).toHaveLength(1);
    expect(work.getAllByRole("button", { name: "Niet doen" })).toHaveLength(1);
    fireEvent.click(work.getByRole("button", { name: "Bevestigen" }));
    await waitFor(async () => expect((await backend.ariaInstellingenGeschiedenis("vandaag", "agent.shopify.recht.web.lezen"))[0]?.status).toBe("toegepast"), { timeout: 5000 });
  });
});
