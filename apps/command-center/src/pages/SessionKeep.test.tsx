// B283: terug naar de chat na een andere pagina = je laatste gesprek staat er nog (niet leeg).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Gesprek blijft open (B283)", () => {
  it("na Instellingen en terug staat het laatste gesprek nog open", async () => {
    render(<App backend={createMockBackend()} />);
    await screen.findByText("Systeemstatus");
    let work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Onthoud dit gesprek graag" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    await work.findByText(/Dit is de demo/, undefined, { timeout: 5000 });
    // Naar Instellingen en weer terug naar het dashboard.
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    await screen.findByRole("heading", { name: /Instellingen/ });
    expect(screen.queryByRole("region", { name: "Werkplek met ARIA" })).toBeNull();
    fireEvent.click(screen.getAllByRole("button", { name: /^Home$|^Dashboard$|^Vandaag$/ })[0]);
    work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    expect(await work.findByText("Onthoud dit gesprek graag")).toBeTruthy();
    expect(work.getByText(/Dit is de demo/)).toBeTruthy();
  });
});
