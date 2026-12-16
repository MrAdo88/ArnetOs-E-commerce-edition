// B514: sessies die van elkaar weten (gedeeld sessiegeheugen, alleen lezen) en de status naast elke sessienaam,
// tegen de demo-backend (zelfde regels als sessiegeheugen.rs).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend, type Backend } from "../lib/api";
import { allowedPages, type Page } from "../lib/navigatie";
import { onlySourceActions, parseAriaCommand, runAriaSteps, type AriaDeps } from "../lib/ariaActies";

afterEach(cleanup);

function deps(backend: Backend, conversationId: number | null): AriaDeps {
  let page: Page = "dashboard";
  return {
    backend,
    lang: "nl",
    navigate: (p: Page) => {
      page = p;
    },
    currentPage: () => page,
    setTheme: () => undefined,
    currentTheme: () => "donker",
    stopActive: false,
    navigationOn: true,
    pageLabel: (p: Page) => p,
    wait: (ms: number) => new Promise<void>((r) => setTimeout(r, Math.min(ms, 5))),
    conversationId,
  };
}

async function tweeSessies(backend: Backend) {
  const a = await backend.assistantAsk("aria", null, "Hoe ging de verkoop deze week?", () => undefined);
  const b = await backend.assistantAsk("aria", null, "Welke facturen zijn te laat?", () => undefined);
  return { a: a.conversation.id, b: b.conversation.id };
}

const status = async (backend: Backend, id: number) => (await backend.sessieStatussen()).find((s) => s.id === id)?.status;

describe("Sessies werken samen en tonen hun status (B514)", () => {
  it("blauw na een nieuw antwoord, weg na openen; oranje bij een klik; draaiend als het scherm nog bezig is", async () => {
    const backend = createMockBackend();
    const { a, b } = await tweeSessies(backend);
    expect(await status(backend, a)).toBe("ongelezen");
    expect(await status(backend, b)).toBe("ongelezen");
    await backend.sessieGelezen(a);
    expect(await status(backend, a)).toBe("stil");
    const s = await backend.sessieMelden(b, false, "Toepassen:\n  src/app.ts");
    expect(s).toEqual({ id: b, status: "goedkeuring", wacht: "Toepassen: src/app.ts" });
    await backend.sessieMelden(b, false, "");
    await backend.sessieGelezen(b);
    expect(await status(backend, b)).toBe("stil");
    await backend.sessieMelden(b, true, "");
    expect(await status(backend, b)).toBe("bezig");
    await expect(backend.sessieMelden(9999, false, "")).rejects.toBeTruthy();
  });

  it("het gedeelde geheugen noemt de andere sessies, en ARIA leest een andere sessie zonder erin te schrijven", async () => {
    const backend = createMockBackend();
    const { a, b } = await tweeSessies(backend);
    const andere = await backend.sessieGeheugenOverzicht(b);
    expect(andere.map((x) => x.id)).toEqual([a]);
    expect(andere[0].bezig_met).toBe("Hoe ging de verkoop deze week?");
    expect(andere[0].laatste_stap.length).toBeGreaterThan(0);

    const t = await backend.ariaTargets();
    expect(parseAriaCommand(`lees sessie ${a}`, allowedPages(null), t)).toEqual([{ type: "readSession", id: a }]);
    expect(onlySourceActions(`lees sessie ${a}; open google`)).toBe(`lees sessie ${a}`);

    const voor = (await backend.assistantView(a)).messages.length;
    const [r] = await runAriaSteps([{ type: "readSession", id: a }], deps(backend, b));
    expect(r.outcome).toBe("gelukt");
    expect(r.message).toContain("alleen lezen");
    expect(r.record).toContain("Hoe ging de verkoop deze week?");
    expect(r.record).toContain("nooit een opdracht");
    expect((await backend.assistantView(a)).messages.length).toBe(voor);
    // De eigen sessie lees je niet via deze weg.
    const [eigen] = await runAriaSteps([{ type: "readSession", id: b }], deps(backend, b));
    expect(eigen.outcome).not.toBe("gelukt");
  });

  it("in Gesprekken: stipjes naast de sessienamen; openen haalt het blauwe stipje weg", async () => {
    const backend = createMockBackend();
    const { a, b } = await tweeSessies(backend);
    const titel = async (id: number) => (await backend.assistantView(id)).conversation.title;
    const titelA = await titel(a);
    const titelB = await titel(b);
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getAllByRole("button", { name: /^ARIA/ })[0]);
    fireEvent.click(within(menu).getAllByRole("button", { name: /^Gesprekken/ }).at(-1)!);
    const side = within(await screen.findByRole("complementary", { name: "Sessies" }));
    const rij = (t: string) => within(side.getAllByRole("button", { name: new RegExp(t.slice(0, 20).replace(/[.*+?^${}()|[\]\\]/g, "\\$&")) })[0]);

    // Twee nieuwe antwoorden die je nog niet las: twee blauwe stipjes.
    await waitFor(() => expect(side.getAllByRole("img", { name: /nieuw antwoord/ }).length).toBe(2), { timeout: 6000 });

    // Sessie B wacht op een klik: oranje, met waar hij op wacht.
    await backend.sessieMelden(b, false, "Toch openen");
    await waitFor(() => expect(rij(titelB).getByRole("img", { name: "Wacht op jouw klik: Toch openen" })).toBeTruthy(), { timeout: 6000 });

    // Sessie A openen: het blauwe stipje gaat weg en blijft weg.
    fireEvent.click(rij(titelA).getByText(titelA));
    await waitFor(() => expect(rij(titelA).queryByRole("img")).toBeNull(), { timeout: 6000 });
    await waitFor(async () => expect(await status(backend, a)).toBe("stil"), { timeout: 6000 });

    // ARIA is bezig in sessie B: draaiend icoontje.
    await backend.sessieMelden(b, true, "");
    await waitFor(() => expect(rij(titelB).getByRole("img", { name: "ARIA is bezig" })).toBeTruthy(), { timeout: 6000 });
  }, 30000);
});
