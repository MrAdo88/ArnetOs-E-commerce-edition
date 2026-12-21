// B320: een vervolgzin met een verwijswoord ("zoek dat op internet") gaat naar de AI die het gesprek kent,
// niet naar het vaste zoeken met een onzinnige zoekterm ("dat internet").
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

async function open(backend: ReturnType<typeof createMockBackend>) {
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
  const say = (t: string) => {
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: t } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
  };
  return { work, say };
}

describe("Vervolgzinnen in de chat (B320)", () => {
  it("na een eerdere vraag gaat 'zoek dat op internet' naar de AI, niet naar het zoeken in bestanden", async () => {
    const backend = createMockBackend();
    const ask = vi.spyOn(backend, "assistantAsk");
    const files = vi.spyOn(backend, "ariaSearchFiles");
    const { work, say } = await open(backend);
    say("Hoe ging de verkoop?");
    await work.findByText(/In de app reken ik je verkoop uit/, undefined, { timeout: 5000 });
    say("zoek dat op internet");
    await waitFor(() => expect(ask).toHaveBeenCalledTimes(2), { timeout: 5000 });
    expect(ask.mock.calls[1][2]).toBe("zoek dat op internet");
    expect(ask.mock.calls[1][1]).toBe(ask.mock.calls[0][1] ?? (await backend.assistantConversations("aria"))[0].id);
    expect(files).not.toHaveBeenCalled();
  });

  it("zonder eerder gesprek en met een eigen zoekterm blijft het vaste zoeken", async () => {
    const backend = createMockBackend();
    const ask = vi.spyOn(backend, "assistantAsk");
    const files = vi.spyOn(backend, "ariaSearchFiles");
    const { say } = await open(backend);
    say("zoek de factuur van Jansen");
    await waitFor(() => expect(files).toHaveBeenCalled(), { timeout: 5000 });
    expect(ask).not.toHaveBeenCalled();
  });
  it("B560: 'ga verder met de afbeeldingen voor shopify' zonder passend projectbestand gaat naar de AI, niet naar 'Mislukt'", async () => {
    const backend = createMockBackend();
    await backend.ariaAllowApp("linux:blender", true);
    const ask = vi.spyOn(backend, "assistantAsk");
    const { work, say } = await open(backend);
    say("ga verder met de afbeeldingen voor shopify");
    await waitFor(() => expect(ask).toHaveBeenCalledTimes(1), { timeout: 5000 });
    expect(ask.mock.calls[0][2]).toBe("ga verder met de afbeeldingen voor shopify");
    expect(work.queryByText(/Ik vind geen projectbestand/)).toBeNull();
  });

  it("B560: is er wel een projectbestand, dan blijft 'ga verder met mijn 3D-avatar' een plan zonder de AI", async () => {
    const backend = createMockBackend();
    await backend.ariaAllowApp("linux:blender", true);
    const ask = vi.spyOn(backend, "assistantAsk");
    const { work, say } = await open(backend);
    say("ga verder met mijn 3D-avatar");
    await work.findByRole("button", { name: "Plan uitvoeren" }, { timeout: 5000 });
    expect(ask).not.toHaveBeenCalled();
  });
});
