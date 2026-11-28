// B380/B381: ARIA en de eigen broncode: zoeken met meer woorden, een stuk lezen, één automatische vervolgbeurt
// (hooguit 3 per vraag) en een codevoorstel dat pas na "Toepassen" iets doet.
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { aboutSourceCode, parseAriaCommand, runAriaSteps, type AriaDeps } from "../lib/ariaActies";
import { allowedPages } from "../lib/navigatie";
import { matches } from "./SettingsHome";
import type { AssistantView } from "../lib/types";

afterEach(() => cleanup());

const PAGES_ALL = allowedPages(null);

describe("ARIA en de eigen broncode (B380)", () => {
  it("zoeken op 'broncode' bij Instellingen vindt het blok ARIA-acties", () => {
    expect(matches("aria", "broncode")).toBe(true);
    expect(matches("aria", "source code")).toBe(true);
    expect(matches("aria", "github")).toBe(true);
  });

  it("de router: een stuk lezen met regels, en 'zoek naar bugs' in de code als het gesprek daarover gaat", async () => {
    const backend = createMockBackend();
    const t = await backend.ariaTargets();
    expect(parseAriaCommand("lees arnetos bestand crates/arnet-core/src/runtime.rs regels 10-40", PAGES_ALL, t)).toEqual([
      { type: "arnetSourceRead", path: "crates/arnet-core/src/runtime.rs", from: 10, to: 40 },
    ]);
    const code = { files: [], openWith: null, codeTopic: true };
    expect(parseAriaCommand("zoek naar bugs", PAGES_ALL, t, code)).toEqual([{ type: "arnetSourceSearch", query: "bugs" }]);
    // Zonder broncode in het gesprek: gewoon bestanden zoeken, zoals altijd.
    expect(parseAriaCommand("zoek naar bugs", PAGES_ALL, t)?.[0].type).toBe("search");
    // Een vraag over de code gaat naar de AI (niet naar bestanden zoeken in je mappen).
    expect(parseAriaCommand("Zoek in je broncode waar de noodstop wordt gecontroleerd", PAGES_ALL, t, code)).toBeNull();
    expect(parseAriaCommand("zoek in arnetos code naar noodstop", PAGES_ALL, t, code)).toEqual([{ type: "arnetSourceSearch", query: "noodstop" }]);
    // Op internet blijft op internet.
    expect(parseAriaCommand("zoek op internet naar bugs", PAGES_ALL, t, code)?.[0].type).not.toBe("arnetSourceSearch");
    expect(aboutSourceCode(["Kun je je eigen broncode lezen?"])).toBe(true);
    expect(aboutSourceCode(["Wat is het weer?"])).toBe(false);
    // De demo-backend volgt de kern: een stuk met regelnummers, en zoeken op losse woorden.
    const d: AriaDeps = {
      backend,
      lang: "nl",
      navigate: () => undefined,
      currentPage: () => "dashboard",
      setTheme: () => undefined,
      currentTheme: () => "donker",
      stopActive: false,
      navigationOn: true,
      pageLabel: (p) => p,
      wait: (ms: number) => new Promise<void>((r) => setTimeout(r, Math.min(ms, 5))),
    };
    const [read] = await runAriaSteps([{ type: "arnetSourceRead", path: "a/b.rs", from: 5, to: 6 }], d);
    expect(read.message).toContain("a/b.rs, regels 5-6 van 40:\n5: // demo-regel 5\n6: // demo-regel 6");
    const [hits] = await runAriaSteps([{ type: "arnetSourceSearch", query: "microfoon knop avatar" }], d);
    expect(hits.message.startsWith("Gezocht op de woorden: microfoon, knop, avatar")).toBe(true);
  });

  it("zoeken en lezen op verzoek van de AI geeft één vervolgbeurt per uitkomst, hooguit 3 per vraag", async () => {
    const backend = createMockBackend();
    const real = backend.assistantAsk.bind(backend);
    const search = vi.spyOn(backend, "ariaArnetSourceSearch");
    const read = vi.spyOn(backend, "ariaArnetSourceRead");
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      // Elke beurt vraagt de AI weer een zoekopdracht: de interface moet na 3 vervolgbeurten stoppen.
      return { ...v, action: args[2] === "/vervolg" ? "zoek in arnetos code naar guard" : "zoek in arnetos code naar noodstop; lees arnetos bestand crates/arnet-core/src/runtime.rs regels 1-20" } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Zoek in je broncode waar de noodstop wordt gecontroleerd" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    await waitFor(() => expect(search).toHaveBeenCalledWith("noodstop"), { timeout: 5000 });
    expect(read).toHaveBeenCalledWith("crates/arnet-core/src/runtime.rs", 1, 20);
    await waitFor(() => expect(ask.mock.calls.filter((c) => c[2] === "/vervolg").length).toBe(3), { timeout: 8000 });
    await new Promise((r) => setTimeout(r, 300));
    expect(ask.mock.calls.filter((c) => c[2] === "/vervolg").length).toBe(3);
    // De vervolgbeurt zet geen bericht van de gebruiker in het gesprek.
    const convId = ask.mock.calls[1][1]!;
    const v = await backend.assistantView(convId);
    expect(v.messages.filter((m) => m.role === "gebruiker" && !m.content.startsWith("zoek in arnetos")).map((m) => m.content)).toEqual(["Zoek in je broncode waar de noodstop wordt gecontroleerd"]);
  }, 20000);

  it("een codevoorstel toont de diff met Toepassen en Niet doen; Niet doen schrijft niets", async () => {
    const backend = createMockBackend();
    const s = await backend.getSettings();
    await backend.patchSettings({ revision: s.revision ?? "", aria_beheren: true });
    const real = backend.assistantAsk.bind(backend);
    const edit = vi.spyOn(backend, "ariaArnetSourceEdit");
    vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      return { ...v, code_wijziging: { bestand: "apps/command-center/src/i18n/nl.ts", oud: "Helpers", nieuw: "Agents", reden: "Naam in het menu" } } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "verander naam helpers naar Agents" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    const notNow = await work.findByRole("button", { name: "Niet doen" }, { timeout: 5000 });
    expect(work.getByRole("button", { name: "Toepassen" })).toBeTruthy();
    expect(edit).toHaveBeenCalledWith("apps/command-center/src/i18n/nl.ts", "Helpers", "Agents", "Naam in het menu", false);
    expect(work.getAllByText(/pas na opnieuw bouwen/).length).toBeGreaterThan(0);
    fireEvent.click(notNow);
    expect(await work.findByText("Niet toegepast: er is niets veranderd.")).toBeTruthy();
    expect(work.queryByRole("button", { name: "Toepassen" })).toBeNull();
    expect(edit.mock.calls.some((c) => c[4] === true)).toBe(false);
  });
});
