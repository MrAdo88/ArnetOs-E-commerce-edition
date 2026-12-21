// B546 (gesprek 16-12, REA installeren): ARIA's terminalopdracht. Eén goedkeuring voor de hele taak, daarna draait ARIA
// de volgende opdrachten zelf; zonder goedkeuring draait er niets en een wis-opdracht wacht altijd op een klik.
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import type { AssistantView } from "../lib/types";

afterEach(() => cleanup());

describe("ARIA en de terminal: één goedkeuring per taak (B546)", () => {
  it("Hele taak goedkeuren laat ARIA de volgende opdracht zelf draaien; wissen wacht toch op de knop", async () => {
    const backend = createMockBackend();
    await backend.patchSettings({ aria_beheren: true, revision: (await backend.getSettings()).revision ?? "" });
    const real = backend.assistantAsk.bind(backend);
    const plan = ["node --version", "npx --yes rea-agents setup --client claude_code --yes", "Remove-Item C:\\tmp\\oud -Recurse"];
    let beurt = 0;
    vi.spyOn(backend, "assistantAsk").mockImplementation(async (...args) => {
      const v = await real(...args);
      const opdracht = plan[beurt++];
      return { ...v, action: null, terminal_opdracht: opdracht ? { opdracht, map: null, reden: "REA installeren" } : null } as AssistantView;
    });
    const run = vi.spyOn(backend, "ariaTerminalRun");
    const zelf = vi.spyOn(backend, "ariaTerminalSelfRun");
    const bewaard = vi.spyOn(backend, "assistantRecordAction");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "installeer REA van github" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    // Eerst draait er niets: de kaart zegt dat eerlijk en biedt de hele taak aan.
    const heleTaak = await work.findByRole("button", { name: "Hele taak goedkeuren" }, { timeout: 8000 });
    expect(work.getByRole("button", { name: "Alleen deze opdracht" })).toBeTruthy();
    expect(work.getAllByText(/Er is nog niets gedraaid/).length).toBeGreaterThan(0);
    expect(run).not.toHaveBeenCalled();
    fireEvent.click(heleTaak);
    await waitFor(() => expect(run).toHaveBeenCalledWith("node --version", null), { timeout: 8000 });
    // De volgende opdracht draait ARIA zelf, zonder klik.
    await waitFor(() => expect(zelf).toHaveBeenCalledWith(expect.any(Number), "npx --yes rea-agents setup --client claude_code --yes", null), { timeout: 10000 });
    expect(await work.findByText(/ARIA voerde dit zelf uit/, undefined, { timeout: 8000 })).toBeTruthy();
    // B549: de eigen uitkomst staat één keer in het gesprek, als uitkomst van ARIA (geen klik van de gebruiker).
    await waitFor(() => expect(bewaard.mock.calls.filter((c) => String(c[3]).includes("ARIA voerde dit zelf uit")).length).toBe(1), { timeout: 8000 });
    expect(bewaard.mock.calls.find((c) => String(c[3]).includes("ARIA voerde dit zelf uit"))?.[2]).toBeNull();
    expect(bewaard.mock.calls.some((c) => String(c[2] ?? "").includes("Zelf uitgevoerd"))).toBe(false);
    expect(bewaard.mock.calls.filter((c) => String(c[3]).includes("rea-agents setup")).length).toBe(1);
    // Wissen draait niet zelf: weer een kaart, met de reden.
    expect(await work.findByText(/vraagt je klik, ook al keurde je de taak goed: deze opdracht wist/, undefined, { timeout: 10000 })).toBeTruthy();
    expect(zelf.mock.calls.some((c) => String(c[1]).startsWith("Remove-Item"))).toBe(false);
    expect(run.mock.calls.some((c) => String(c[0]).startsWith("Remove-Item"))).toBe(false);
  }, 60000);
});
