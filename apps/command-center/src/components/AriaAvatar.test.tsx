import tauriConf from "../../src-tauri/tauri.conf.json";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { ARIA_3D_MODEL_ID, ariaActivity, ariaPresentatie, mouthLevel } from "./AriaAvatar";
import { pickClipForStatus } from "./visual3d/Aria3DModelView";
import { ariaWorkState } from "../lib/agentState";
import type { WorkItem } from "../lib/types";

afterEach(cleanup);

describe("avatar van ARIA (B108)", () => {
  it("volgt de echte stemtoestand en beweegt de mond alleen tijdens voorlezen", () => {
    expect(ariaActivity("luistert")).toBe("luistert");
    expect(ariaActivity("verwerkt")).toBe("denkt");
    expect(ariaActivity("spreekt")).toBe("spreekt");
    expect(ariaActivity("stil")).toBe("rust");
    expect(ariaActivity("niet_ingesteld")).toBe("rust");
    expect(ariaActivity("geen_microfoon")).toBe("fout");
    expect(mouthLevel("spreekt", [0.2, 0.7, 0.1])).toBe(0.7);
    expect(mouthLevel("spreekt", [NaN, Infinity, -1])).toBe(0);
    expect(mouthLevel("spreekt", [0, 0, 0])).toBe(0);
    // Microfoongeluid (luisteren) beweegt de mond van de avatar nooit.
    expect(mouthLevel("luistert", [0.9, 0.9, 0.9])).toBeNull();
    expect(mouthLevel("stil", [0.9, 0.9, 0.9])).toBeNull();
  });

  it("een bewaarde avatar verschijnt bij de stem; standaard het vaste portret; een ongeldige waarde wordt geweigerd", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    expect(rail.querySelector(".aria-avatar")).toBeNull(); // standaard: het vaste portret
    await backend.weergaveSave({ ...(await backend.weergaveGet()), aria_avatar: "../x" }).then(
      () => { throw new Error("ongeldige avatar bewaard"); },
      (e) => expect(String(e)).toMatch(/Onbekende avatar/),
    );
    cleanup();
    await backend.weergaveSave({ ...(await backend.weergaveGet()), aria_avatar: "maya" });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail2 = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    await waitFor(() => expect(rail2.querySelector(".aria-avatar")).not.toBeNull());
    expect(rail2.querySelector(".aria-avatar")!.getAttribute("data-activity")).toBe("rust");
    expect(within(rail2).getByRole("img", { name: /Maya/ })).toBeTruthy();
  });

  it("2D, 2.5D of 3D (B228): zonder keuze blijft alles zoals voorheen; 3D kan alleen met een personage", () => {
    expect(ariaPresentatie({ aria_weergave: "", aria_avatar: "" })).toBe("2d");
    expect(ariaPresentatie({ aria_weergave: "", aria_avatar: "maya" })).toBe("3d");
    expect(ariaPresentatie({ aria_avatar: "maya" })).toBe("3d");
    expect(ariaPresentatie({ aria_weergave: "2.5d", aria_avatar: "maya" })).toBe("2.5d");
    expect(ariaPresentatie({ aria_weergave: "2.5d", aria_avatar: "" })).toBe("2.5d");
    expect(ariaPresentatie({ aria_weergave: "2d", aria_avatar: "maya" })).toBe("2d");
    expect(ariaPresentatie({ aria_weergave: "3d", aria_avatar: "" })).toBe("2d");
    expect(ariaPresentatie({ aria_weergave: "3d", aria_avatar: "bestaat-niet" })).toBe("2d");
    expect(ariaPresentatie({ aria_weergave: "3d", aria_avatar: ARIA_3D_MODEL_ID })).toBe("3d");
    expect(ariaPresentatie({ aria_weergave: "", aria_avatar: ARIA_3D_MODEL_ID })).toBe("3d");
  });

  it("ARIA volgt haar echte werk; het gesprek gaat voor en er is altijd precies één toestand (B228)", () => {
    const now = Date.parse("2026-11-20T12:00:00Z");
    const item = (over: Partial<WorkItem>): WorkItem => ({ id: 1, parent_id: null, state: "RUNNING", created_by: "aria", agent_id: "marketing", updated_at: "2026-11-20T11:59:30Z", ...over }) as WorkItem;
    expect(ariaWorkState([], null, now)).toBe("rust");
    expect(ariaWorkState([item({})], null, now)).toBe("bezig");
    // Werk van iemand anders dan ARIA telt niet; oud vastgelopen werk ook niet.
    expect(ariaWorkState([item({ created_by: "planning" })], null, now)).toBe("rust");
    expect(ariaWorkState([item({ updated_at: "2026-11-20T11:00:00Z" })], null, now)).toBe("rust");
    expect(ariaWorkState([item({}), item({ id: 2, state: "APPROVAL_REQUIRED" })], null, now)).toBe("wacht");
    expect(ariaWorkState([item({ state: "FAILED" })], null, now)).toBe("letop");
    expect(ariaWorkState([item({ state: "FAILED", updated_at: "2026-11-20T11:50:00Z" })], null, now)).toBe("rust");
    expect(ariaWorkState([item({ state: "COMPLETED" })], null, now)).toBe("voltooid");
    expect(ariaWorkState([item({ state: "COMPLETED", updated_at: "2026-11-20T11:50:00Z" })], null, now)).toBe("rust");
    expect(ariaWorkState([item({})], { active: true } as never, now)).toBe("gepauzeerd");

    expect(ariaActivity("stil", "bezig")).toBe("bezig");
    expect(ariaActivity("stil", "wacht")).toBe("wacht");
    expect(ariaActivity("stil", "voltooid")).toBe("voltooid");
    expect(ariaActivity("stil", "letop")).toBe("fout");
    expect(ariaActivity("niet_ingesteld", "gepauzeerd")).toBe("gepauzeerd");
    // Het gesprek gaat voor het werk.
    expect(ariaActivity("luistert", "voltooid")).toBe("luistert");
    expect(ariaActivity("spreekt", "letop")).toBe("spreekt");
    expect(ariaActivity("geen_microfoon", "voltooid")).toBe("fout");
  });

  it("2.5D kiezen bij Instellingen bewaart de keuze en toont ARIA in de rechterbalk; een onbekende weergave wordt geweigerd", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    fireEvent.click(await screen.findByRole("button", { name: /^Algemeen/ }));
    const group = await screen.findByRole("group", { name: "Weergave van ARIA" });
    expect(within(group).getByRole("button", { name: /^2D/ }).getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(within(group).getByRole("button", { name: /^2\.5D/ }));
    await waitFor(async () => expect((await backend.weergaveGet()).aria_weergave).toBe("2.5d"));
    // Het voorbeeld met alle toestanden staat erbij; "Spreekt" is geen gewone voorbeeldknop (alleen met echt geluid).
    const preview = await screen.findByLabelText("Voorbeeld van ARIA in 2.5D");
    for (const name of ["Rust", "Luistert", "Denkt na", "Voert taak uit", "Klaar", "Wacht op jou", "Let op", "Blij", "Verward"]) expect(within(preview).getByRole("button", { name })).toBeTruthy();
    const rail = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    await waitFor(() => expect(rail.querySelector('.aria-avatar[data-presentatie="2.5d"]')).not.toBeNull());
    // 3D zonder gekozen personage: eerst een personage kiezen; de keuze verandert nog niet.
    fireEvent.click(within(group).getByRole("button", { name: /^3D/ }));
    expect(await screen.findByRole("dialog", { name: "Kies jouw ARNET-avatar" })).toBeTruthy();
    expect((await backend.weergaveGet()).aria_weergave).toBe("2.5d");
    fireEvent.click(screen.getByRole("button", { name: "Selecteer Maya" }));
    fireEvent.click(screen.getByRole("button", { name: "Keuze bewaren" }));
    await waitFor(async () => expect(await backend.weergaveGet()).toMatchObject({ aria_weergave: "3d", aria_avatar: "maya" }));
    await waitFor(() => expect(rail.querySelector('.aria-avatar[data-presentatie="3d"]')).not.toBeNull());
    // Terug naar 2D: het vaste portret, het personage blijft bewaard voor later.
    fireEvent.click(within(screen.getByRole("group", { name: "Weergave van ARIA" })).getByRole("button", { name: /^2D/ }));
    await waitFor(() => expect(rail.querySelector(".aria-avatar")).toBeNull());
    expect((await backend.weergaveGet()).aria_avatar).toBe("maya");
    await backend.weergaveSave({ ...(await backend.weergaveGet()), aria_weergave: "4d" as never }).then(
      () => { throw new Error("onbekende weergave bewaard"); },
      (e) => expect(String(e)).toMatch(/2D, 2\.5D of 3D/),
    );
  });

  it("2.5D staat in de kop van de EIGEN balk, ook als de vaste en de uitklapbare balk er tegelijk zijn (B228)", async () => {
    // In de echte app stond ARIA stil in de uitklapbare balk: ze kwam in de verborgen vaste balk terecht.
    const backend = createMockBackend();
    await backend.weergaveSave({ ...(await backend.weergaveGet()), aria_weergave: "2.5d" });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(screen.getByRole("button", { name: "Gesprek en agents openen" }));
    const rails = await waitFor(() => {
      const found = screen.getAllByRole("complementary", { name: "Agents, stem en gesprek" });
      expect(found).toHaveLength(2);
      return found;
    });
    for (const rail of rails) {
      await waitFor(() => expect(rail.querySelector('.rail-aria-slot .aria-avatar[data-presentatie="2.5d"]')).not.toBeNull());
      // Precies één ARIA per balk, en die staat in de kop van die balk zelf.
      expect(rail.querySelectorAll(".aria-avatar")).toHaveLength(1);
    }
    expect(rails[0].querySelector(".aria-avatar")).not.toBe(rails[1].querySelector(".aria-avatar"));
  });

  it("ARIA 3D-model (GLB) kiezen bij Instellingen bewaart de keuze en plaatst het 3D-model in de kop van de rechterbalk", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    fireEvent.click(await screen.findByRole("button", { name: /^Algemeen/ }));
    fireEvent.click(await screen.findByRole("button", { name: "ARIA 3D-model (GLB)" }));
    await waitFor(async () => expect(await backend.weergaveGet()).toMatchObject({ aria_weergave: "3d", aria_avatar: ARIA_3D_MODEL_ID }));
    expect(await screen.findByRole("region", { name: "Voorbeeld van ARIA in 3D" })).toBeTruthy();
    const rail = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    await waitFor(() => expect(rail.querySelector(`.rail-aria-slot .aria-avatar[data-model="${ARIA_3D_MODEL_ID}"]`)).not.toBeNull());
  });

  it("pickClipForStatus kiest de passende Meshy-animatie bij elke echte ARIA-toestand", () => {
    const clips = ["klaar_blij", "luisteren_oplettend", "nadenken", "praten", "rust_houding"];
    expect(pickClipForStatus("rust", clips)).toBe("rust_houding");
    expect(pickClipForStatus("luistert", clips)).toBe("luisteren_oplettend");
    expect(pickClipForStatus("denkt", clips)).toBe("nadenken");
    expect(pickClipForStatus("bezig", clips)).toBe("nadenken");
    expect(pickClipForStatus("spreekt", clips)).toBe("praten");
    expect(pickClipForStatus("voltooid", clips)).toBe("klaar_blij");
    expect(pickClipForStatus("wacht", clips)).toBe("rust_houding");
    expect(pickClipForStatus("rust", [])).toBeNull();
  });

  it("tauri.conf.json CSP laat eigen lokale GLB-bestanden en blob-texturen toe zonder extern internet", () => {
    const csp = String(tauriConf.app?.security?.csp ?? "");
    const parts = Object.fromEntries(
      csp.split(";").map((p) => p.trim()).filter(Boolean).map((p) => {
        const [k, ...rest] = p.split(/\s+/);
        return [k, rest.join(" ")];
      }),
    );
    expect(parts["connect-src"]).toContain("'self'");
    expect(parts["connect-src"]).toContain("blob:");
    expect(parts["connect-src"]).not.toMatch(/https?:\/\/(?!ipc\.localhost)|\*/);
    expect(parts["img-src"]).toContain("blob:");
  });
});
