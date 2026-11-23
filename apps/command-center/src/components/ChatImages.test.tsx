// Afbeeldingen in het gesprek (B273): echte Studio-voortgang, daarna het beeld zelf; nooit een nepvoorbeeld.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import type { AssistantImage, AssistantView } from "../lib/types";

afterEach(() => cleanup());

describe("Afbeeldingen in de chat (B273)", () => {
  it("toont de voortgang van de Studio en daarna het beeld, en meldt een mislukking eerlijk", async () => {
    const backend = createMockBackend();
    let image: AssistantImage | null = null;
    const withImages = (v: AssistantView): AssistantView => {
      const last = [...v.messages].reverse().find((m) => m.role === "assistent");
      if (!last) return v;
      if (!image) image = { job_id: 7, work_id: 3, message_id: last.id, kind: "afbeelding", prompt: "zomerposter met zon", state: "bezig", progress: 0.4, message: "", outputs: [] };
      return { ...v, images: [image] };
    };
    const ask = backend.assistantAsk.bind(backend);
    backend.assistantAsk = async (...args: Parameters<typeof backend.assistantAsk>) => withImages(await ask(...args));
    const viewOf = backend.assistantView.bind(backend);
    backend.assistantView = async (id) => withImages(await viewOf(id));
    const previews: string[] = [];
    backend.creativePreview = async (path) => {
      previews.push(path);
      return "data:image/png;base64,iVBORw0KGgo=";
    };

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(await rail.findByLabelText(/^Bericht aan/), { target: { value: "Maak een zomerposter" } });
    fireEvent.click(rail.getByRole("button", { name: "Bericht versturen" }));

    // Bezig: echte voortgang, geen beeld.
    await rail.findByText("Afbeelding maken… 40%");
    expect(rail.getByRole("progressbar").getAttribute("aria-valuenow")).toBe("40");
    expect(rail.queryByRole("img", { name: "zomerposter met zon" })).toBeNull();
    expect(previews).toEqual([]);

    // Klaar: het beeld verschijnt (na de volgende verversing).
    image = { ...image!, state: "klaar", progress: 1, outputs: ["/studio/poster.png"] };
    await rail.findByRole("img", { name: "zomerposter met zon" }, { timeout: 4000 });
    expect(previews).toEqual(["/studio/poster.png"]);
    expect(rail.queryByText(/Afbeelding maken/)).toBeNull();
  }, 10000);

  it("mislukt is nooit klaar: de reden staat erbij en er is geen beeld", async () => {
    const backend = createMockBackend();
    const ask = backend.assistantAsk.bind(backend);
    backend.assistantAsk = async (...args: Parameters<typeof backend.assistantAsk>) => {
      const v = await ask(...args);
      const last = [...v.messages].reverse().find((m) => m.role === "assistent")!;
      return { ...v, images: [{ job_id: 8, work_id: 4, message_id: last.id, kind: "afbeelding", prompt: "logo", state: "mislukt", progress: 0.2, message: "Te weinig geheugen", outputs: [] }] };
    };
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(await rail.findByLabelText(/^Bericht aan/), { target: { value: "Maak een logo" } });
    fireEvent.click(rail.getByRole("button", { name: "Bericht versturen" }));
    await rail.findByText("Afbeelding mislukt: Te weinig geheugen");
    expect(rail.queryByRole("img", { name: "logo" })).toBeNull();
  });
});
