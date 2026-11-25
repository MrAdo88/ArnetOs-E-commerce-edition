// Werkstappen bij een antwoord blijven bewaard (B274): na het opnieuw openen van de app staan ze er nog.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Bewaarde werkstappen (B274)", () => {
  it("toont de stappen van een eerder antwoord ook na opnieuw openen", async () => {
    const backend = createMockBackend();
    const first = render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    let rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(await rail.findByLabelText(/^Bericht aan/), { target: { value: "Hoe staat de verkoop ervoor?" } });
    fireEvent.click(rail.getByRole("button", { name: "Bericht versturen" }));
    await rail.findByText(/Klaar in .* stappen/);

    // "Herstart": de app opnieuw openen met dezelfde gegevens, zonder wat het venster nog wist.
    first.unmount();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.click(await rail.findByRole("button", { name: /^Hoe staat de verkoop ervoor\?/ }));
    const summary = await rail.findByRole("button", { name: /Klaar in .* stappen/ });
    fireEvent.click(summary);
    expect(await rail.findByText("Verbonden met Demo · geen echte AI")).toBeTruthy();
    expect(rail.getByText("Antwoord gecontroleerd")).toBeTruthy();
  });
});
