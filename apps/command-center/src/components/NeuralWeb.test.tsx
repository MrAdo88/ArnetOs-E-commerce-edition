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
    // Geen werk = geen verzonnen activiteit.
    expect(within(web).getByText("Nog geen taak uitgevoerd.")).toBeTruthy();
    expect(within(web).queryByText(/%/)).toBeNull();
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
    fireEvent.click(within(detail).getByRole("button", { name: "Agents openen" }));
    expect(await screen.findByRole("heading", { level: 1, name: /Agents/ })).toBeTruthy();
  });

  it("echt werk: wachtrij → afgerond, met het verloop eronder", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const web = await screen.findByTestId("neural-web");
    await waitFor(() => expect(nodeState(web, "planning")).toBe("rust"));
    const agents = await backend.listAgents();
    await backend.workCreate({ agent_id: agents[0].id, title: "Productteksten schrijven", description: "Schrijf drie teksten", required_outputs: "", acceptance_criteria: "", priority: 2 });
    await waitFor(() => expect(nodeState(web, "planning")).toBe("wacht"), { timeout: 12000 });
    const tl = within(web).getByLabelText("Live verloop");
    expect(tl.textContent).toMatch(/Resultaat \(nog niet\)/);
    expect(within(web).getByRole("progressbar", { name: "Productteksten schrijven" }).getAttribute("aria-valuenow")).toBeNull();
    await backend.workRunNow();
    await waitFor(() => expect(nodeState(web, "planning")).toBe("klaar"), { timeout: 12000 });
    expect(within(web).getByLabelText("Live verloop").textContent).toMatch(/Klaar/);
  }, 30000);

  it("seintje bij een databasewijziging: het web werkt binnen enkele seconden bij, niet pas na de peiling (B161)", async () => {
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

describe("Live Shell in het neurale web (B159)", () => {
  const shell = () => screen.findByRole("log", { name: /Live Shell/ });

  it("toont alleen echte uitvoer, zonder knoppen; nieuwe gebeurtenissen verschijnen vanzelf", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const log = await shell();
    // Demo heeft één echte gebeurtenis: een goedkeuring die wacht.
    await waitFor(() => expect(log.textContent).toMatch(/Akkoord gevraagd door Marketing/));
    // Alleen-lezen: niets om op te klikken of in te typen.
    const box = log.closest(".nw-shell") as HTMLElement;
    expect(within(box).queryAllByRole("button")).toHaveLength(0);
    expect(within(box).queryAllByRole("textbox")).toHaveLength(0);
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

  it("geen verbinding met de kern = dat zeggen, geen verzonnen regels", async () => {
    const backend = createMockBackend();
    backend.liveShell = () => Promise.reject(new Error("kern weg"));
    render(<App backend={backend} />);
    const log = await shell();
    await waitFor(() => expect(log.textContent).toMatch(/Geen verbinding met de kern/));
  });
});
