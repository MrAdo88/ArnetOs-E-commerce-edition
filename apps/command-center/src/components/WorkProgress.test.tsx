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

  it("een onbekende opdracht zegt dat eerlijk", async () => {
    render(<WorkProgress backend={createMockBackend()} id={999} interval={20} />);
    expect(await screen.findByText(/999/)).toBeTruthy();
  });
});
