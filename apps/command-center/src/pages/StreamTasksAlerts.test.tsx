// B496: proactieve actie-banners en 1-klik snelfilters op Livestream-planning en Mijn Taken.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

function localDayOffset(days: number): string {
  const d = new Date(Date.now() + days * 86_400_000);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

afterEach(() => cleanup());

describe("Actie-banners en snelfilters op Livestream en Mijn Taken (B496)", () => {
  it("toont een checklist-banner en snelfilter voor geplande livestreams bij Winkel → Livestream", async () => {
    const backend = createMockBackend();
    const soon = new Date(Date.now() + 2 * 3_600_000).toISOString();
    const later = new Date(Date.now() + 26 * 3_600_000).toISOString();
    const ready = await backend.streamPlan({
      title: "Afgevinkte Stream",
      platform: "twitch",
      starts_at: soon,
      duration_mins: 45,
      notes: "",
    });
    for (let i = 0; i < ready.checklist.length; i += 1) {
      await backend.streamSetCheck(ready.id, i, true);
    }
    await backend.streamPlan({
      title: "Lancering Live",
      platform: "youtube",
      starts_at: later,
      duration_mins: 60,
      notes: "",
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: "Winkel" }));
    fireEvent.click(await within(menu).findByRole("button", { name: "Livestream" }));

    expect(await screen.findByText(/1 geplande livestream heeft nog \d+ open checklistpunten/)).toBeTruthy();
    const main = screen.getByRole("main");
    expect(within(main).getByText("Afgevinkte Stream")).toBeTruthy();
    expect(within(main).getByText("Lancering Live")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alleen met open checklist tonen (1)" }));
    expect(within(main).queryByText("Afgevinkte Stream")).toBeNull();
    expect(within(main).getByText("Lancering Live")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Alle geplande streams tonen" }));
    expect(within(main).getByText("Afgevinkte Stream")).toBeTruthy();
  });

  it("toont een te-laat/vandaag-banner en snelfilter op Mijn Taken bij Start", async () => {
    const backend = createMockBackend();
    for (const existing of await backend.todosList()) {
      await backend.todoDelete(existing.id);
    }
    await backend.todoAdd("Leverancier bellen", localDayOffset(-2));
    await backend.todoAdd("Facturen nalopen", localDayOffset(0));
    await backend.todoAdd("Voorraad tellen", localDayOffset(2));

    render(<App backend={backend} />);
    const todosEl = await screen.findByRole("region", { name: "Mijn Taken" });
    const todos = within(todosEl);
    expect(await todos.findByText("1 te laat · 1 voor vandaag")).toBeTruthy();
    expect(todos.getByText("Leverancier bellen")).toBeTruthy();
    expect(todos.getByText("Facturen nalopen")).toBeTruthy();
    expect(todos.getByText("Voorraad tellen")).toBeTruthy();

    fireEvent.click(todos.getByRole("button", { name: "Alleen te laat & vandaag tonen (2)" }));
    expect(todos.queryByText("Voorraad tellen")).toBeNull();
    expect(todos.getByText("Leverancier bellen")).toBeTruthy();
    expect(todos.getByText("Facturen nalopen")).toBeTruthy();

    fireEvent.click(todos.getByRole("button", { name: "Alle taken tonen" }));
    expect(todos.getByText("Voorraad tellen")).toBeTruthy();
  });
});
