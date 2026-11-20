import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { createMockBackend } from "../lib/api";
import type { CodeerHulp as Hulp } from "../lib/types";
import { CodeerHulp } from "./CodeerHulp";

afterEach(cleanup);

const hulp = (over: Partial<Hulp>): Hulp => ({ id: "cline", naam: "Cline", wat: "AI-agent in de editor", licentie: "Apache-2.0", soort: "extensie", geinstalleerd: false, detail: "", kan_installeren: true, nodig: "", opdracht: "codium --install-extension saoudrizwan.claude-dev", ...over });

describe("AI-codeerhulp (B180)", () => {
  it("demo: eerlijk wat nodig is, niets te installeren", async () => {
    render(<CodeerHulp backend={{ ...createMockBackend(), secretStatus: async () => [] }} />);
    expect(await screen.findByText(/Nodig: VSCodium of VS Code/)).toBeTruthy();
    expect(screen.getByRole("link", { name: /Handleiding/ }).getAttribute("href")).toBe("https://docs.all-hands.dev/");
    expect(screen.queryByRole("button", { name: /installeren/ })).toBeNull();
  });

  it("installeren pas na bevestiging, met de vaste opdracht zichtbaar; daarna de echte stand", async () => {
    let installed = false;
    const calls: string[] = [];
    const backend = {
      ...createMockBackend(),
      secretStatus: async () => [],
      codeerhulpOverzicht: async () => [hulp(installed ? { geinstalleerd: true, detail: "aanwezig in codium", kan_installeren: false } : {})],
      codeerhulpInstalleren: async (id: string) => {
        calls.push(id);
        installed = true;
        return "Cline geïnstalleerd en gecontroleerd";
      },
    };
    render(<CodeerHulp backend={backend} />);
    fireEvent.click(await screen.findByRole("button", { name: "Cline installeren" }));
    expect(calls).toEqual([]);
    expect(screen.getByText("codium --install-extension saoudrizwan.claude-dev")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Annuleren" }));
    expect(calls).toEqual([]);
    fireEvent.click(screen.getByRole("button", { name: "Cline installeren" }));
    fireEvent.click(screen.getByRole("button", { name: "Ja, installeren" }));
    await waitFor(() => expect(screen.getByRole("status").textContent).toContain("geïnstalleerd en gecontroleerd"));
    expect(calls).toEqual(["cline"]);
    expect(await screen.findByText(/aanwezig in codium/)).toBeTruthy();
  });

  it("een mislukte installatie wordt eerlijk gemeld", async () => {
    const backend = { ...createMockBackend(), secretStatus: async () => [], codeerhulpOverzicht: async () => [hulp({})], codeerhulpInstalleren: async () => { throw "Cline installeren mislukt (geen internet)"; } };
    render(<CodeerHulp backend={backend} />);
    fireEvent.click(await screen.findByRole("button", { name: "Cline installeren" }));
    fireEvent.click(screen.getByRole("button", { name: "Ja, installeren" }));
    await waitFor(() => expect(screen.getByRole("status").textContent).toContain("mislukt"));
  });

  it("AI-proef (B189): demo zegt eerlijk dat Node.js ontbreekt; met Node start een taak voor de QA-agent", async () => {
    const { unmount } = render(<CodeerHulp backend={{ ...createMockBackend(), secretStatus: async () => [] }} />);
    fireEvent.click(await screen.findByRole("button", { name: "AI-proef starten" }));
    await waitFor(() => expect(screen.getByRole("status", { name: "Uitslag AI-proef" }).textContent).toContain("Node.js ontbreekt"));
    unmount();
    const mock = createMockBackend();
    render(<CodeerHulp backend={{ ...mock, secretStatus: async () => [], aiProefStarten: async () => ({ ...(await mock.workCreate({ agent_id: "finance", title: "AI-proef", description: "Repareer som in arnet-proef", required_outputs: "", acceptance_criteria: "", priority: 2 })), id: 42, agent_name: "QA-specialist" }) }} />);
    fireEvent.click(await screen.findByRole("button", { name: "AI-proef starten" }));
    await waitFor(() => expect(screen.getByRole("status", { name: "Uitslag AI-proef" }).textContent).toContain("taak #42 voor QA-specialist"));
    expect(screen.getByRole("status", { name: "Uitslag AI-proef" }).textContent).toContain("goedkeuring");
  });
});
