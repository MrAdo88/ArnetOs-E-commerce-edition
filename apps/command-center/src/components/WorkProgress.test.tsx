import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { createMockBackend } from "../lib/api";
import { WorkProgress } from "./WorkProgress";

afterEach(cleanup);

const nieuw = { agent_id: "marketing", title: "Drie posts bedenken", description: "Drie posts bedenken", required_outputs: "", acceptance_criteria: "", priority: 2 };

describe("WorkProgress (B145): live voortgang van een doorgegeven opdracht", () => {
  it("volgt de opdracht tot klaar en stopt dan met verversen", async () => {
    const backend = createMockBackend();
    const w = await backend.workCreate(nieuw);
    render(<WorkProgress backend={backend} id={w.id} interval={20} />);
    const box = await screen.findByRole("group", { name: `Voortgang opdracht #${w.id}` });
    expect(box.textContent).toContain("in de wachtrij");
    expect(box.textContent).toContain("wordt live bijgewerkt");
    expect(box.textContent).toContain("Stoppen");
    await backend.workRunNow();
    await waitFor(() => expect(box.textContent).toContain("klaar"));
    expect(box.textContent).toContain("1 stappen gedaan");
    expect(box.textContent).toContain("Voorbeeldresultaat (demo)");
    expect(box.textContent).not.toContain("wordt live bijgewerkt");
    expect(screen.queryByRole("button", { name: "Stoppen" })).toBeNull();
  });

  it("stoppen gaat via de takenmotor en staat in het logboek", async () => {
    const backend = createMockBackend();
    const w = await backend.workCreate(nieuw);
    render(<WorkProgress backend={backend} id={w.id} interval={20} />);
    fireEvent.click(await screen.findByRole("button", { name: "Stoppen" }));
    await waitFor(() => expect(screen.getByRole("group").textContent).toContain("gestopt"));
    expect((await backend.workList()).find((x) => x.id === w.id)?.state).toBe("CANCELLED");
    expect(JSON.stringify(await backend.readLog(50))).toContain(`Werkstroom geannuleerd`);
  });

  it("B507: tijdens downloaden en installeren staat er bezig met de tussenstand, niet wacht op goedkeuring", async () => {
    const item = { id: 7, parent_id: null, state: "APPROVAL_REQUIRED", steps_used: 2, next_action: "", result: null, evidence: [], title: "Krita", agent_name: "Developer" };
    const step = (kind: string, tool: string | null, output: string) => ({ id: 1, at: "", kind, tool, input: null, output, ok: true, provider: "", model: "" });
    let steps = [step("notitie", null, "Bezig: Krita 5.3 downloaden en installeren; dit kan enkele minuten duren")];
    const backend = { workList: async () => [item], workSteps: async () => steps } as unknown as Parameters<typeof WorkProgress>[0]["backend"];
    render(<WorkProgress backend={backend} id={7} interval={20} />);
    const box = await screen.findByRole("group", { name: "Voortgang opdracht #7" });
    await waitFor(() => expect(box.textContent).toContain("Krita 5.3 downloaden en installeren"));
    expect(box.textContent).toContain("bezig");
    // Wacht de opdracht echt op een goedkeuring, dan zegt de kaart dat ook.
    steps = [step("gereedschap", "computer.installeren", "Wacht op jouw goedkeuring")];
    await waitFor(() => expect(box.textContent).not.toContain("downloaden en installeren"));
    expect(box.textContent).not.toMatch(/\bbezig\b/);
  });

  it("een onbekende opdracht zegt dat eerlijk", async () => {
    render(<WorkProgress backend={createMockBackend()} id={999} interval={20} />);
    expect(await screen.findByText(/999/)).toBeTruthy();
  });
});
