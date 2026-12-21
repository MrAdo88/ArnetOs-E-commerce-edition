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

  it("B571: zoeken en lezen in broncode op verzoek van de AI geeft hooguit 6 vervolgbeurten per vraag", async () => {
    const backend = createMockBackend();
    const real = backend.assistantAsk.bind(backend);
    const search = vi.spyOn(backend, "ariaArnetSourceSearch");
    const read = vi.spyOn(backend, "ariaArnetSourceRead");
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      // Elke beurt vraagt de AI weer een zoekopdracht: de interface moet na 6 vervolgbeurten stoppen (MAX_AUTO_CODE).
      return { ...v, action: args[2] === "/vervolg" ? "zoek in arnetos code naar guard" : "zoek in arnetos code naar noodstop; lees arnetos bestand crates/arnet-core/src/runtime.rs regels 1-20" } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Zoek in je broncode waar de noodstop wordt gecontroleerd" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    await waitFor(() => expect(search).toHaveBeenCalledWith("noodstop"), { timeout: 5000 });
    expect(read).toHaveBeenCalledWith("crates/arnet-core/src/runtime.rs", 1, 20);
    await waitFor(() => expect(ask.mock.calls.filter((c) => c[2] === "/vervolg").length).toBe(6), { timeout: 12000 });
    await new Promise((r) => setTimeout(r, 300));
    expect(ask.mock.calls.filter((c) => c[2] === "/vervolg").length).toBe(6);
    // De vervolgbeurt zet geen bericht van de gebruiker in het gesprek.
    const convId = ask.mock.calls[1][1]!;
    const v = await backend.assistantView(convId);
    expect(v.messages.filter((m) => m.role === "gebruiker" && !m.content.startsWith("zoek in arnetos")).map((m) => m.content)).toEqual(["Zoek in je broncode waar de noodstop wordt gecontroleerd"]);
  }, 25000);

  it("B535: na onderzoek op internet mag ARIA doorzetten: hooguit 5 vervolgbeurten per vraag", async () => {
    const backend = createMockBackend();
    const real = backend.assistantAsk.bind(backend);
    let n = 0;
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      // Elke beurt een nieuwe zoekvraag (andere aanpak): de interface stopt na 5 vervolgbeurten.
      return { ...v, action: `zoek bronnen op internet over hoogste berg europa ${++n}` } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Wat is de hoogste berg van Europa?" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    await waitFor(() => expect(ask.mock.calls.filter((c) => c[2] === "/vervolg").length).toBe(5), { timeout: 15000 });
    await new Promise((r) => setTimeout(r, 300));
    expect(ask.mock.calls.filter((c) => c[2] === "/vervolg").length).toBe(5);
  }, 30000);

  it("een codevoorstel toont de diff met Toepassen en Niet doen; Niet doen schrijft niets", async () => {
    const backend = createMockBackend();
    const s = await backend.getSettings();
    await backend.patchSettings({ revision: s.revision ?? "", aria_beheren: true });
    const real = backend.assistantAsk.bind(backend);
    const edit = vi.spyOn(backend, "ariaArnetSourceEdit");
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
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
    // Review B385: "Niet doen" geeft geen automatische vervolgstap.
    await new Promise((r) => setTimeout(r, 300));
    expect(ask.mock.calls.filter((c) => c[2] === "/vervolg")).toHaveLength(0);
  });

  it("Toepassen schrijft pas na de klik, één keer, en de volledige diff is uitklapbaar", async () => {
    const backend = createMockBackend();
    const s = await backend.getSettings();
    await backend.patchSettings({ revision: s.revision ?? "", aria_beheren: true });
    const real = backend.assistantAsk.bind(backend);
    const edit = vi.spyOn(backend, "ariaArnetSourceEdit");
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      if (args[2] === "/vervolg") return v;
      return { ...v, code_wijziging: { bestand: "apps/command-center/src/i18n/nl.ts", oud: "Hulpjes", nieuw: "Agents", reden: "Naam in het menu" } } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "verander de naam Hulpjes in het menu naar Agents" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    const apply = await work.findByRole("button", { name: "Toepassen" }, { timeout: 5000 });
    expect(work.getByText("Volledige diff")).toBeTruthy();
    expect(edit.mock.calls.filter((c) => c[4] === true)).toHaveLength(0);
    fireEvent.click(apply);
    await waitFor(() => expect(edit.mock.calls.filter((c) => c[4] === true)).toHaveLength(1));
    expect(edit.mock.calls.find((c) => c[4] === true)!.slice(0, 4)).toEqual(["apps/command-center/src/i18n/nl.ts", "Hulpjes", "Agents", "Naam in het menu"]);
    expect(work.queryByRole("button", { name: "Toepassen" })).toBeNull();
    // B385: na Toepassen gaat ARIA één stap verder met de uitkomst (bijv. de tests voorstellen).
    await waitFor(() => expect(ask.mock.calls.filter((c) => c[2] === "/vervolg")).toHaveLength(1), { timeout: 5000 });
  });

  it("B385: ARIA vraagt zelf de tests; pas na Bevestigen draaien ze, en daarna gaat ARIA verder met de uitslag", async () => {
    const backend = createMockBackend();
    const s = await backend.getSettings();
    await backend.patchSettings({ revision: s.revision ?? "", aria_beheren: true });
    const real = backend.assistantAsk.bind(backend);
    const tests = vi.spyOn(backend, "ariaArnetSourceTest").mockResolvedValue("npm test: MISLUKT (code 1)\n32 failed");
    const record = vi.spyOn(backend, "assistantRecordAction");
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      return { ...v, action: args[2] === "/vervolg" ? undefined : "test arnetos ui" } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Test of de uitklapknop in de broncode werkt" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    const ok = await work.findByRole("button", { name: "Bevestigen" }, { timeout: 5000 });
    await new Promise((r) => setTimeout(r, 200));
    expect(tests).not.toHaveBeenCalled();
    expect(ask.mock.calls.filter((c) => c[2] === "/vervolg")).toHaveLength(0);
    fireEvent.click(ok);
    await waitFor(() => expect(tests).toHaveBeenCalledWith("ui"));
    await waitFor(() => expect(record.mock.calls.some((c) => c[2] === "Tests laten draaien (ui)" && String(c[3]).includes("MISLUKT"))).toBe(true));
    await waitFor(() => expect(ask.mock.calls.filter((c) => c[2] === "/vervolg")).toHaveLength(1), { timeout: 5000 });
  }, 15000);

  it("geen vervolgstap op de oude vraag als er intussen een nieuwe vraag is", async () => {
    const backend = createMockBackend();
    const realAsk = backend.assistantAsk.bind(backend);
    const realRecord = backend.assistantRecordAction.bind(backend);
    let release: () => void = () => {};
    const gate = new Promise<void>((r) => (release = r));
    vi.spyOn(backend, "assistantRecordAction").mockImplementation(async (...args) => {
      await gate;
      return realRecord(...args);
    });
    let first = true;
    const ask = vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await realAsk(...args);
      const action = first && args[2] !== "/vervolg" ? "zoek in arnetos code naar noodstop" : null;
      first = false;
      return { ...v, action } as AssistantView;
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    const say = (t: string) => {
      fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: t } });
      fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    };
    say("Kun je in je broncode de noodstop vinden?");
    await waitFor(() => expect(ask).toHaveBeenCalledTimes(1), { timeout: 5000 });
    await new Promise((r) => setTimeout(r, 200));
    say("Hoe gaat het met de verkoop?");
    await new Promise((r) => setTimeout(r, 100));
    release();
    await waitFor(() => expect(ask.mock.calls.length).toBeGreaterThanOrEqual(2), { timeout: 5000 });
    await new Promise((r) => setTimeout(r, 800));
    expect(ask.mock.calls.filter((c) => c[2] === "/vervolg")).toHaveLength(0);
  }, 15000);

  it("de demo-backend volgt de kern bij /vervolg: alleen na een uitkomst, hooguit 3 (6 bij code), niet bij de noodstop", async () => {
    const backend = createMockBackend();
    // Gewone vraag (geen broncode): hooguit 3.
    const vDoc = await backend.assistantAsk("aria", null, "Vat mijn offerte samen", undefined, []);
    for (let i = 0; i < 3; i++) {
      await backend.assistantRecordAction("aria", vDoc.conversation.id, null, `uitkomst ${i}`);
      await backend.assistantAsk("aria", vDoc.conversation.id, "/vervolg", undefined, []);
    }
    await backend.assistantRecordAction("aria", vDoc.conversation.id, null, "nog een uitkomst");
    await expect(backend.assistantAsk("aria", vDoc.conversation.id, "/vervolg", undefined, [])).rejects.toContain("automatische stappen");

    // Broncode-vraag (B571): hooguit 6, en na een klik op Toepassen weer precies 6.
    const v = await backend.assistantAsk("aria", null, "Zoek in je broncode naar guard", undefined, []);
    const id = v.conversation.id;
    await expect(backend.assistantAsk("aria", id, "/vervolg", undefined, [])).rejects.toContain("geen nieuwe uitkomst");
    for (let i = 0; i < 6; i++) {
      await backend.assistantRecordAction("aria", id, null, `uitkomst ${i}`);
      await backend.assistantAsk("aria", id, "/vervolg", undefined, []);
    }
    await backend.assistantRecordAction("aria", id, null, "nog een uitkomst");
    await expect(backend.assistantAsk("aria", id, "/vervolg", undefined, [])).rejects.toContain("automatische stappen");
    const user = (await backend.assistantView(id)).messages.filter((m) => m.role === "gebruiker");
    expect(user.map((m) => m.content)).toEqual(["Zoek in je broncode naar guard"]);
    // B385/B571: na een klik (Toepassen) weer precies 6 stappen.
    await backend.assistantRecordAction("aria", id, "Toepassen: apps/command-center/src/a.tsx", "ArnetOS-bestand bijgewerkt");
    for (let i = 0; i < 6; i++) {
      await backend.assistantAsk("aria", id, "/vervolg", undefined, []);
      await backend.assistantRecordAction("aria", id, null, `uitkomst na klik ${i}`);
    }
    await expect(backend.assistantAsk("aria", id, "/vervolg", undefined, [])).rejects.toContain("automatische stappen");
    await backend.setEmergencyStop(true, "test");
    await expect(backend.assistantAsk("aria", id, "/vervolg", undefined, [])).rejects.toContain("Noodstop");
  });

  it("een handeling van de AI (bestand zoeken) wordt geen broncode-zoekopdracht", async () => {
    const backend = createMockBackend();
    const real = backend.assistantAsk.bind(backend);
    const src = vi.spyOn(backend, "ariaArnetSourceSearch");
    vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => ({ ...(await real(...args)), action: "zoek bugs" }) as AssistantView);
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Kun je je eigen broncode lezen?" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    await waitFor(() => expect(work.getAllByText(/bugs/).length).toBeGreaterThan(0), { timeout: 5000 });
    await new Promise((r) => setTimeout(r, 300));
    expect(src).not.toHaveBeenCalled();
  });
});
