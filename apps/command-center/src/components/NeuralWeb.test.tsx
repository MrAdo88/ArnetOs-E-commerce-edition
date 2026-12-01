import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { publishAria } from "../lib/ariaSignal";

afterEach(() => {
  cleanup();
  publishAria({ mode: "stil", level: 0 });
});

const nodeState = (web: HTMLElement, id: string) => web.querySelector<HTMLElement>(`[data-node="${id}"]`)?.dataset.state;
/** B263: het web staat compact in de rechterbalk; lijsten, verloop en Live Shell staan in de vergrote weergave. */
const openBig = async () => {
  const web = await screen.findByTestId("neural-web");
  fireEvent.click(within(web).getByRole("button", { name: /Vergroten/ }));
  return screen.findByTestId("neural-web-big");
};

describe("Knoppen in de vergrote weergave (B297)", () => {
  it("een knop die naar een pagina gaat, sluit de vergrote weergave zodat je de pagina ziet", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    for (const [node, button, heading] of [
      ["geheugen", "Geheugen openen", "Instellingen"],
      ["kennis", "Kennis en leren openen", "Kennis en leren"],
    ] as const) {
      const big = await openBig();
      fireEvent.click(big.querySelector<HTMLElement>(`[data-node="${node}"]`)!);
      fireEvent.click(await within(big).findByRole("button", { name: button }));
      // De pagina is geopend én de vergrote weergave ligt er niet meer overheen.
      expect(await screen.findByRole("heading", { level: 1, name: heading })).toBeTruthy();
      expect(screen.queryByTestId("neural-web-big")).toBeNull();
    }
    // "Naar goedkeuringen" bij een onderdeel dat op akkoord wacht.
    const big = await openBig();
    const waiting = big.querySelector<HTMLElement>('[data-node][data-state="akkoord"]');
    expect(waiting, "de demo heeft een onderdeel dat op akkoord wacht").toBeTruthy();
    fireEvent.click(waiting!);
    fireEvent.click(await within(big).findByRole("button", { name: "Naar goedkeuringen" }));
    expect(await screen.findByRole("heading", { level: 1, name: "Goedkeuringen" })).toBeTruthy();
    expect(screen.queryByTestId("neural-web-big")).toBeNull();
  });
});

describe("Neuraal web op het dashboard (B157)", () => {
  it("staat in het bestaande dashboard; de rest van het dashboard en de rechterbalk blijven", async () => {
    render(<App backend={createMockBackend()} />);
    const web = await screen.findByTestId("neural-web");
    expect(web.querySelectorAll("[data-node]")).toHaveLength(13);
    // Bestaande onderdelen blijven staan.
    for (const name of ["Kerncijfers", "Omzetontwikkeling", "Mijn Taken", "Actieve Agents", "Recente Activiteit"]) expect(screen.getByRole("region", { name })).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Agents, stem en gesprek" })).toBeTruthy();
    // Niet gekoppeld = niet gekoppeld (demo heeft geen n8n-sleutel).
    await waitFor(() => expect(nodeState(web, "n8n")).toBe("uit"));
    // Geen werk = geen verzonnen activiteit (lijsten staan in de vergrote weergave).
    const big = await openBig();
    expect(within(big).getByText("Nog geen taak uitgevoerd.")).toBeTruthy();
    expect(within(big).queryByText(/%/)).toBeNull();
  });

  it("klikken toont details en opent het bestaande scherm; vergroten en Escape werken", async () => {
    render(<App backend={createMockBackend()} />);
    const web = await screen.findByTestId("neural-web");
    fireEvent.click(await within(web).findByRole("button", { name: /^Agents:/ }));
    const detail = within(web).getByRole("dialog", { name: "Agents" });
    expect(detail.textContent).toMatch(/Recente gebeurtenissen/);
    fireEvent.click(within(detail).getByRole("button", { name: "Agents uitklappen" }));
    await waitFor(() => expect(web.querySelectorAll("[data-agent]").length).toBeGreaterThan(0));
    // Vergroten en weer sluiten met Escape.
    fireEvent.click(within(web).getByRole("button", { name: /Vergroten/ }));
    expect(await screen.findByTestId("neural-web-big")).toBeTruthy();
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByTestId("neural-web-big")).toBeNull());
    // Doorklikken gebruikt de bestaande navigatie.
    fireEvent.click(within(detail).getByRole("button", { name: "Opdrachten openen" }));
    expect(await screen.findByRole("heading", { level: 1, name: /Opdrachten en instellingen/ })).toBeTruthy();
  });

  it("echt werk: wachtrij → afgerond, met het verloop eronder", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const web = await screen.findByTestId("neural-web");
    await waitFor(() => expect(nodeState(web, "planning")).toBe("rust"));
    const agents = await backend.listAgents();
    await backend.workCreate({ agent_id: agents[0].id, title: "Productteksten schrijven", description: "Schrijf drie teksten", required_outputs: "", acceptance_criteria: "", priority: 2 });
    await waitFor(() => expect(nodeState(web, "planning")).toBe("wacht"), { timeout: 12000 });
    const big = await openBig();
    await waitFor(() => expect(within(big).getByLabelText("Live verloop").textContent).toMatch(/Resultaat \(nog niet\)/), { timeout: 12000 });
    expect(within(big).getByRole("progressbar", { name: "Productteksten schrijven" }).getAttribute("aria-valuenow")).toBeNull();
    await backend.workRunNow();
    await waitFor(() => expect(nodeState(big, "planning")).toBe("klaar"), { timeout: 12000 });
    await waitFor(() => expect(within(big).getByLabelText("Live verloop").textContent).toMatch(/Klaar/), { timeout: 12000 });
  }, 30000);

  it("seintje bij een databasewijziging: het web werkt binnen enkele seconden bij, niet pas na de peiling (B166)", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const web = await screen.findByTestId("neural-web");
    await waitFor(() => expect(nodeState(web, "planning")).toBe("rust"));
    expect(web.querySelector(".nw-live")?.getAttribute("data-direct")).toBe("nee");
    const agents = await backend.listAgents();
    const t0 = Date.now();
    await backend.workCreate({ agent_id: agents[0].id, title: "Snel zichtbaar", description: "Test", required_outputs: "", acceptance_criteria: "", priority: 2 });
    // De terugval-peiling is 15 s; binnen 4 s kan dus alleen het seintje het hebben gedaan.
    await waitFor(() => expect(nodeState(web, "planning")).toBe("wacht"), { timeout: 4000 });
    expect(Date.now() - t0).toBeLessThan(4000);
    expect(web.querySelector(".nw-live")?.getAttribute("data-direct")).toBe("ja");
  });

  it("ARIA-node volgt de echte stemtoestand", async () => {
    render(<App backend={createMockBackend()} />);
    const web = await screen.findByTestId("neural-web");
    await waitFor(() => expect(web.querySelector("[data-node='aria']")).toBeTruthy());
    publishAria({ mode: "luistert", level: 0.4 });
    await waitFor(() => expect(nodeState(web, "aria")).toBe("luistert"));
    publishAria({ mode: "stil", level: 0 });
    await waitFor(() => expect(nodeState(web, "aria")).not.toBe("luistert"));
  });
});

describe("Dashboard: werkplek bovenaan, web in de rechterbalk (B263)", () => {
  it("begroeting, de werkplek-chat en de 8 snelkoppelingen staan bovenaan, vóór de cijfers; het web staat in de rechterbalk", async () => {
    render(<App backend={createMockBackend()} />);
    const ws = await screen.findByRole("region", { name: "Werkplek met ARIA" });
    expect(within(ws).getByRole("heading", { level: 1, name: /^Goede(morgen|middag|navond|nacht)/ })).toBeTruthy();
    expect(within(ws).getByLabelText(/^Bericht aan/)).toBeTruthy();
    const tiles = within(ws).getByRole("navigation", { name: "Apps" });
    expect(within(tiles).getAllByRole("button")).toHaveLength(8);
    expect(within(tiles).getByRole("button", { name: "Meer Apps" })).toBeTruthy();
    const kpis = screen.getByRole("region", { name: "Kerncijfers" });
    expect(ws.compareDocumentPosition(kpis) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const rail = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    expect(within(rail).getByTestId("neural-web")).toBeTruthy();
    // Op het dashboard staat er geen tweede chat in de rechterbalk.
    expect(within(rail).queryByLabelText(/^Bericht aan/)).toBeNull();
  });

  it("volledige ARNET Browser staat direct onder de werkplek", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const ws = await screen.findByRole("region", { name: "Werkplek met ARIA" });
    const region = screen.getByRole("region", { name: "ARNET Browser" });
    expect(ws.compareDocumentPosition(region) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const kpis = screen.getByRole("region", { name: "Kerncijfers" });
    expect(region.compareDocumentPosition(kpis) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(screen.getAllByRole("region", { name: "ARNET Browser" })).toHaveLength(1);
    const block = within(region);
    expect(block.getByRole("region", { name: "AI-assistent" })).toBeTruthy();
    fireEvent.click(block.getByRole("button", { name: "ChatGPT" }));
    expect(await block.findByRole("tab", { name: /chatgpt\.com/ })).toBeTruthy();
  });
});

describe("Live Shell in het neurale web (B159, invoer B163)", () => {
  const shell = async () => within(await openBig()).findByRole("log", { name: /Live Shell/ });

  it("toont alleen echte uitvoer, zonder knoppen; nieuwe gebeurtenissen verschijnen vanzelf", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const log = await shell();
    // Demo heeft één echte gebeurtenis: een goedkeuring die wacht.
    await waitFor(() => expect(log.textContent).toMatch(/Akkoord gevraagd door Marketing/));
    // Geen knoppen; sinds B163 precies één invoerregel (naar ARIA, geen terminal).
    const box = log.closest(".nw-shell") as HTMLElement;
    expect(within(box).queryAllByRole("button")).toHaveLength(0);
    expect(within(box).getAllByRole("textbox")).toHaveLength(1);
    // Nieuwe echte gebeurtenis (noodstop met een geheim in de reden) verschijnt zonder verversen, afgeschermd.
    await backend.setEmergencyStop(true, "token: abcdefgh12345678 van klant@winkel.nl");
    await waitFor(() => expect(log.textContent).toMatch(/Noodstop geactiveerd/), { timeout: 8000 });
    expect(log.textContent).not.toMatch(/abcdefgh12345678|klant@winkel\.nl/);
    expect(log.textContent).toMatch(/••••/);
    await backend.setEmergencyStop(false, "");
  }, 15000);

  it("werk van een agent komt erin met zijn stand", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const log = await shell();
    const agents = await backend.listAgents();
    await backend.workCreate({ agent_id: agents[0].id, title: "Productteksten schrijven", description: "Schrijf drie teksten", required_outputs: "", acceptance_criteria: "", priority: 2 });
    await waitFor(() => expect(log.textContent).toMatch(/Werk #\d+ .*: in de wachtrij — Productteksten schrijven/), { timeout: 8000 });
  }, 15000);

  it("B163: een opdracht in de shell gaat naar ARIA, met dezelfde regels als de chat", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const log = await shell();
    const box = log.closest(".nw-shell") as HTMLElement;
    const input = within(box).getByRole("textbox", { name: /Opdracht aan ARNET/ });
    // Navigeren: ARIA voert uit, het resultaat staat in het gesprek.
    fireEvent.change(input, { target: { value: "ga naar Facturen" } });
    fireEvent.submit(input.closest("form")!);
    expect((input as HTMLInputElement).value).toBe("");
    await waitFor(() => expect(log.textContent).toMatch(/› ga naar Facturen\s+\(naar ARIA\)/));
    // B263: op het dashboard gaat de opdracht naar de werkplek-chat; ARIA opent Facturen.
    expect(await screen.findByRole("heading", { level: 1, name: "Facturen" })).toBeTruthy();
  });

  it("B163: via de shell gelden dezelfde toestemmingen (programma start pas na Toestaan)", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const box = (await shell()).closest(".nw-shell") as HTMLElement;
    const input = within(box).getByRole("textbox", { name: /Opdracht aan ARNET/ });
    fireEvent.change(input, { target: { value: "open Blender" } });
    fireEvent.submit(input.closest("form")!);
    const ws = screen.getByRole("region", { name: "Werkplek met ARIA" });
    const card = await within(ws).findByRole("status", { name: "ARIA voert uit" });
    expect(await within(card).findByRole("button", { name: "Toestaan en Blender openen" })).toBeTruthy();
    expect(within(card).queryByText(/Blender is gestart/)).toBeNull();
  });

  it("geen verbinding met de kern = dat zeggen, geen verzonnen regels", async () => {
    const backend = createMockBackend();
    backend.liveShell = () => Promise.reject(new Error("kern weg"));
    render(<App backend={backend} />);
    const log = await shell();
    await waitFor(() => expect(log.textContent).toMatch(/Geen verbinding met de kern/));
  });
});
