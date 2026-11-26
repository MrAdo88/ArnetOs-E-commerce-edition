import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../../App";
import { createMockBackend } from "../../lib/api";

beforeEach(() => sessionStorage.clear());
afterEach(cleanup);

describe("Studio-werkplek (B256)", () => {
  it("het startscherm verschijnt één keer per start, met echte activiteit en snelle acties", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const hub = await screen.findByRole("dialog", { name: "Welkom in ARNET" });
    // Snelle acties en agents uit de echte lijst.
    expect(within(hub).getByRole("button", { name: /Nieuwe opdracht aan ARIA/ })).toBeTruthy();
    const agents = await backend.listAgents();
    await waitFor(() => expect(within(hub).getByRole("button", { name: agents[0].name })).toBeTruthy());
    // Activiteit uit de Live Shell van de kern (niets verzonnen).
    const lines = await backend.liveShell(30);
    if (lines.length) await waitFor(() => expect(within(hub).getByText(lines[lines.length - 1].text)).toBeTruthy());
    expect(within(hub).getByText("Nieuw in ARNET")).toBeTruthy();
    fireEvent.click(within(hub).getByRole("button", { name: "Naar de studio" }));
    expect(screen.queryByRole("dialog", { name: "Welkom in ARNET" })).toBeNull();
    // Nog een keer renderen in dezelfde start: niet opnieuw.
    cleanup();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    expect(screen.queryByRole("dialog", { name: "Welkom in ARNET" })).toBeNull();
  });

  it("opnieuw openen via de titelbalk; 'Niet meer tonen bij opstarten' wordt bewaard in de kern", async () => {
    const backend = createMockBackend();
    expect((await backend.weergaveGet()).startup_hub).toBe(true);
    render(<App backend={backend} />);
    const first = await screen.findByRole("dialog", { name: "Welkom in ARNET" });
    fireEvent.click(within(first).getByRole("button", { name: "Startscherm sluiten" }));
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Startscherm openen" }));
    const hub = await screen.findByRole("dialog", { name: "Welkom in ARNET" });
    fireEvent.click(within(hub).getByLabelText("Niet meer tonen bij opstarten"));
    await waitFor(async () => expect((await backend.weergaveGet()).startup_hub).toBe(false));
    // Een nieuwe start: geen startscherm meer.
    cleanup();
    sessionStorage.clear();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    await new Promise((r) => setTimeout(r, 50));
    expect(screen.queryByRole("dialog", { name: "Welkom in ARNET" })).toBeNull();
  });

  it("een snelle actie gaat naar het juiste scherm en sluit het startscherm", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    const hub = await screen.findByRole("dialog", { name: "Welkom in ARNET" });
    fireEvent.click(within(hub).getByRole("button", { name: /Nieuw project/ }));
    expect(screen.queryByRole("dialog", { name: "Welkom in ARNET" })).toBeNull();
    expect(await screen.findByRole("heading", { level: 1, name: /Projecten/ })).toBeTruthy();
  });

  it("buiten de desktop-app geen eigen vensterknoppen; de AI-status staat in de titelbalk", async () => {
    render(<App backend={createMockBackend()} />);
    await screen.findByText("Systeemstatus");
    const bar = document.querySelector(".topbar") as HTMLElement;
    expect(bar.hasAttribute("data-tauri-drag-region")).toBe(true);
    expect(within(bar).queryByRole("button", { name: "Minimaliseren" })).toBeNull();
    await waitFor(() => expect(bar.querySelector(".ai-pill")?.textContent).toMatch(/AI (staat aan|niet klaar)/));
  });
});
