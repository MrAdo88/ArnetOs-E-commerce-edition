// Chat (B239): geen dubbele tekst, niets blijft hangen en geen valse foutmelding.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Chat (B239)", () => {
  it("vraag en antwoord staan precies één keer in beeld; mislukt alleen het bijwerken van de lijst, dan is er geen foutmelding", async () => {
    const backend = createMockBackend();
    let release: () => void = () => undefined;
    let asked = false;
    const ask = backend.assistantAsk.bind(backend);
    backend.assistantAsk = async (agent, conv, text, onText) => {
      onText?.("Hallo daar.");
      await new Promise<void>((r) => (release = r));
      const v = await ask(agent, conv, text);
      const last = [...v.messages].reverse().find((m) => m.role === "assistent")!;
      last.content = "Hallo daar. Alles loopt.";
      asked = true;
      return v;
    };
    const list = backend.assistantConversations.bind(backend);
    backend.assistantConversations = async (agent) => {
      if (asked) throw new Error("lijst tijdelijk niet beschikbaar");
      return list(agent);
    };
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    const input = await rail.findByLabelText(/^Bericht aan/);
    fireEvent.change(input, { target: { value: "Hoe staat de winkel ervoor?" } });
    fireEvent.click(rail.getByRole("button", { name: "Bericht versturen" }));
    // Tijdens het schrijven: de vraag één keer en het begin van het antwoord.
    await rail.findByText("Hallo daar.", { exact: false });
    expect(rail.getAllByText("Hoe staat de winkel ervoor?").filter((e) => e.closest(".chat-msg"))).toHaveLength(1);
    release();
    await rail.findByText("Hallo daar. Alles loopt.", { exact: false });
    await new Promise((r) => setTimeout(r, 50));
    expect(rail.getAllByText("Hoe staat de winkel ervoor?").filter((e) => e.closest(".chat-msg"))).toHaveLength(1);
    expect(rail.getAllByText(/Hallo daar\./).filter((e) => e.closest(".chat-msg"))).toHaveLength(1);
    expect(rail.queryByRole("alert")).toBeNull();
    // Het invoerveld is weer vrij.
    await waitFor(() => expect((input as HTMLTextAreaElement).disabled).toBe(false));
  });
});
