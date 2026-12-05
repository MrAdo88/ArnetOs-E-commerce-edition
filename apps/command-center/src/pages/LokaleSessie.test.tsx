// B418: lokale sessies: een sessie met ARIA in een werkmap, tegen de demo-backend (zelfde regels als werkmap.rs).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend, type Backend } from "../lib/api";
import { allowedPages, type Page } from "../lib/navigatie";
import { confirmAction, onlySourceActions, parseAriaCommand, runAriaSteps, undoCodeEdit, type AriaDeps, type AriaStep } from "../lib/ariaActies";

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
    conversationId: () => conversationId,
  };
}

async function backendMetRechten() {
  const backend = createMockBackend();
  const s = await backend.getSettings();
  await backend.patchSettings({ revision: s.revision ?? "", aria_lezen: true, aria_beheren: true });
  return backend;
}

describe("Lokale sessies (B418)", () => {
  it("de kern-opdrachtzinnen voor de werkmap worden stappen, ook in een vervolgstap", async () => {
    const t = await createMockBackend().ariaTargets();
    const p = (s: string) => parseAriaCommand(s, allowedPages(null), t);
    expect(p("bekijk werkmap")).toEqual([{ type: "werkmapList", sub: "" }]);
    expect(p("bekijk werkmap src")).toEqual([{ type: "werkmapList", sub: "src" }]);
    expect(p("lees werkmap bestand src/Mijn pagina.html regels 1-40")).toEqual([{ type: "werkmapRead", path: "src/Mijn pagina.html", from: 1, to: 40 }]);
    expect(p("zoek in werkmap naar header kleur")).toEqual([{ type: "werkmapSearch", query: "header kleur" }]);
    expect(onlySourceActions("bekijk werkmap; open google; lees werkmap bestand a.txt regels 1-5")).toBe("bekijk werkmap; lees werkmap bestand a.txt regels 1-5");
  });

  it("maken pas na Toepassen, daarna lezen/zoeken/bekijken in de werkmap en ongedaan maken in dezelfde map", async () => {
    const backend = await backendMetRechten();
    const v = await backend.assistantNewLocal(null, "Mijn site");
    const id = v.conversation.id;
    expect(v.conversation.werkmap).toMatch(/ARNET Werk\/Mijn site$/);
    expect(v.conversation.title).toBe("Lokaal: Mijn site");

    // Voorstel: alleen de diff, er staat nog niets in de map.
    const edit: AriaStep = { type: "arnetSourceEdit", path: "index.html", oldText: "", newText: "<h1>Hoi</h1>\n<p>Welkom</p>", reason: "Startpagina", werkmap: id };
    const [voorstel] = await runAriaSteps([edit], deps(backend, id));
    expect(voorstel.outcome).toBe("onbekend");
    expect(voorstel.message).toContain("in je werkmap te maken");
    expect(voorstel.confirm).toMatchObject({ kind: "arnetEdit", werkmap: id });
    expect(await backend.werkmapBekijken(id, "")).toBe("De werkmap is nog leeg.");

    // Toepassen: geschreven, met back-up die bij deze sessie hoort.
    const res = await confirmAction(backend, voorstel.confirm!);
    expect(res.ok).toBe(true);
    expect(res.codeBackupId).toMatch(new RegExp(`^werkmap:${id}:`));

    // ARIA leest, zoekt en bekijkt in de werkmap van deze sessie.
    const [lijst, lees, zoek] = await runAriaSteps(
      [
        { type: "werkmapList", sub: "" },
        { type: "werkmapRead", path: "index.html", from: 1, to: 10 },
        { type: "werkmapSearch", query: "welkom" },
      ],
      deps(backend, id),
    );
    expect(lijst.message).toContain("index.html");
    expect(lees.message).toContain("2: <p>Welkom</p>");
    expect(zoek.message).toContain("index.html:2:");

    // Ongedaan maken: het nieuwe bestand is weer weg.
    expect((await undoCodeEdit(backend, res.codeBackupId!)).ok).toBe(true);
    expect(await backend.werkmapBekijken(id, "")).toBe("De werkmap is nog leeg.");

    // Zonder sessie (of zonder werkmap) gebeurt er niets.
    const [zonder] = await runAriaSteps([{ type: "werkmapList", sub: "" }], deps(backend, null));
    expect(zonder.outcome).toBe("mislukt");
    await expect(backend.werkmapLezen(id, "../buiten.txt", 1, 5)).rejects.toMatch(/binnen de werkmap/);
  });

  it("wijzigen in de werkmap mag alleen als ARIA mag wijzigen", async () => {
    const backend = createMockBackend();
    const v = await backend.assistantNewLocal(null, "Proef");
    await expect(backend.werkmapWijzigen(v.conversation.id, "a.txt", null, "x", "test", true)).rejects.toBeTruthy();
  });

  it("in Gesprekken: lokale sessie starten met een nieuwe map; de map staat bovenaan en in de lijst", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getAllByRole("button", { name: /^ARIA/ })[0]);
    fireEvent.click(within(menu).getAllByRole("button", { name: /^Gesprekken/ }).at(-1)!);
    const side = within(await screen.findByRole("complementary", { name: "Sessies" }));
    fireEvent.click(side.getByRole("button", { name: /Lokale sessie/ }));
    const panel = within(side.getByRole("group", { name: "Lokale sessie starten" }));
    expect(await panel.findByText(/Nieuwe mappen komen in .*ARNET Werk/)).toBeTruthy();
    fireEvent.change(panel.getByLabelText("Naam van de nieuwe map"), { target: { value: "Mijn website" } });
    fireEvent.click(panel.getByRole("button", { name: "Map maken" }));
    const main = within(screen.getByRole("region", { name: "Gesprek" }));
    expect(await main.findByRole("button", { name: /Werkmap openen: .*Mijn website/ })).toBeTruthy();
    await waitFor(() => expect(side.getAllByRole("button", { name: /Lokaal: Mijn website/ }).length).toBeGreaterThan(0));
    expect(side.getAllByLabelText("Lokale sessie").length).toBeGreaterThan(0);
    const convs = await backend.assistantSearch(null, "", false);
    expect(convs.find((c) => c.title === "Lokaal: Mijn website")?.werkmap).toMatch(/Mijn website$/);
  }, 20000);
});
