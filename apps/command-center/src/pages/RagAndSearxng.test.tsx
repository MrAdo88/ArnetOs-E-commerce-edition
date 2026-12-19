import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { groupOf, PAGES, type Page } from "../lib/navigatie";

afterEach(() => {
  cleanup();
  localStorage.clear();
});

const exact = (n: string) => new RegExp(`^${n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(, \\d+ wachtend)?$`);

function nav(label: string) {
  const page = (Object.keys(PAGES) as Page[]).find((p) => PAGES[p].label === label);
  if (page === "settings") {
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    return;
  }
  const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
  if (page) {
    const g = groupOf(page);
    const groupBtn = within(menu).queryAllByRole("button", { name: exact(g.label) })[0];
    if (groupBtn) {
      fireEvent.click(groupBtn);
      const subs = within(menu).queryAllByRole("button", { name: exact(label) });
      if (subs.length && (g.label !== label || subs.length > 1)) {
        fireEvent.click(subs[subs.length - 1]);
        return;
      }
    }
  }
  fireEvent.click(within(menu).getByRole("button", { name: exact(label) }));
}

describe("Lokale Ollama-embeddings en eigen SearXNG UI", () => {
  it("Learning Studio toont al aanwezig lokaal embedding-model en activeert zonder download-bevestiging", async () => {
    const confirmSpy = vi.spyOn(window, "confirm").mockReturnValue(true);
    const backend = createMockBackend();
    await backend.memoryAdd({
      agent_id: "marketing",
      kind: "feit",
      project: "",
      title: "Terugstuurregels",
      content: "Klanten kunnen binnen 30 dagen kosteloos retourneren.",
      source: "test",
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    nav(PAGES.learning.label);

    fireEvent.click(await screen.findByRole("tab", { name: /Instellingen/i }));
    expect(await screen.findByText(/al aanwezig in Ollama/i)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /nomic-embed-text direct activeren/i }));
    expect(confirmSpy).not.toHaveBeenCalled();
    expect(await screen.findByText(/Klaar met nomic-embed-text:/i)).toBeTruthy();
    expect(
      await screen.findByText(/Aan met nomic-embed-text: 0 van 0 bibliotheekstukken en 1 van 1 herinneringen doorzoekbaar op betekenis/i),
    ).toBeTruthy();

    // Overstappen naar bge-m3 vraagt wél bevestiging voor de download.
    fireEvent.change(screen.getByLabelText("Lokaal embedding-model"), { target: { value: "bge-m3" } });
    fireEvent.click(screen.getByRole("button", { name: /Zoeken op betekenis inschakelen/i }));
    expect(confirmSpy).toHaveBeenCalled();
    expect(await screen.findByText(/Klaar met bge-m3:/i)).toBeTruthy();
    confirmSpy.mockRestore();
  });

  it("Instellingen slaat eigen SearXNG-adres op, weigert onveilig http en laat ariaWebSearch via SearXNG zoeken", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    nav("Instellingen");

    const aiTab = screen.queryByRole("tab", { name: /AI & Agents/i }) ?? screen.queryByRole("button", { name: /AI & Agents/i });
    if (aiTab) fireEvent.click(aiTab);

    const input = await screen.findByLabelText("Eigen SearXNG-adres");

    // Onveilig extern http-adres wordt geweigerd.
    fireEvent.change(input, { target: { value: "http://example.com" } });
    fireEvent.click(screen.getByRole("button", { name: "Test SearXNG" }));
    expect(await screen.findByText(/https-adres/i)).toBeTruthy();

    // Geldig lokaal adres werkt en wordt opgeslagen.
    fireEvent.change(input, { target: { value: "http://127.0.0.1:8888" } });
    fireEvent.click(screen.getByRole("button", { name: "Test SearXNG" }));
    expect(await screen.findByText(/SearXNG werkt/i)).toBeTruthy();

    await waitFor(async () => {
      const s = await backend.getSettings();
      expect(s.searxng_url).toBe("http://127.0.0.1:8888");
    });

    const res = await backend.ariaWebSearch("shopify btw regels");
    expect(res.aanbieder).toBe("SearXNG");
  });
});
