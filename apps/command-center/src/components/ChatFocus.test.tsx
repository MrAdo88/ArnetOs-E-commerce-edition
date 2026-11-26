// Chat (B308): direct door kunnen typen, zonder steeds op het invoerveld te klikken.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Chat: direct door typen (B308)", () => {
  it("typen zonder te klikken komt in het chatveld; tijdens het antwoord blijft het veld bruikbaar en daarna houdt het de cursor", async () => {
    const backend = createMockBackend();
    let release: () => void = () => undefined;
    const ask = backend.assistantAsk.bind(backend);
    backend.assistantAsk = async (agent, conv, text, onText) => {
      await new Promise<void>((r) => (release = r));
      return ask(agent, conv, text, onText);
    };
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    const input = (await rail.findByLabelText(/^Bericht aan/)) as HTMLTextAreaElement;
    // Nergens geklikt: een letter typen zet de cursor in het chatveld.
    (document.activeElement as HTMLElement | null)?.blur();
    fireEvent.keyDown(window, { key: "H" });
    expect(document.activeElement).toBe(input);
    // Sneltoetsen (Ctrl/Cmd) en typen in een ander veld blijven met rust.
    input.blur();
    fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    expect(document.activeElement).not.toBe(input);
    // Versturen met Enter; terwijl ARIA antwoordt kun je al verder typen.
    input.focus();
    fireEvent.change(input, { target: { value: "Hoe staat de winkel ervoor?" } });
    fireEvent.keyDown(input, { key: "Enter" });
    await waitFor(() => expect(input.value).toBe(""));
    expect(input.disabled).toBe(false);
    fireEvent.change(input, { target: { value: "En de voorraad?" } });
    // Nog een Enter tijdens het antwoord verstuurt niets en gooit de tekst niet weg.
    fireEvent.keyDown(input, { key: "Enter" });
    expect(input.value).toBe("En de voorraad?");
    release();
    await rail.findAllByText("Hoe staat de winkel ervoor?");
    await waitFor(() => expect(document.activeElement).toBe(input));
    expect(input.value).toBe("En de voorraad?");
  });
});
