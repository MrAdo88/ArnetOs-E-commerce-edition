// B282: wat de AI van ARIA aanvraagt, wordt echt uitgevoerd (zelfde router en rechten als een getypte opdracht).
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

function setup(action: string) {
  const backend = createMockBackend();
  const opened: string[] = [];
  const open = backend.browserOpen.bind(backend);
  backend.browserOpen = async (input, priv, profile) => {
    opened.push(input);
    return open(input, priv, profile);
  };
  const ask = backend.assistantAsk.bind(backend);
  backend.assistantAsk = async (...args: Parameters<typeof backend.assistantAsk>) => ({ ...(await ask(...args)), action });
  return { backend, opened };
}

async function say(text: string) {
  const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
  // Een zin die ARIA zelf niet herkent, gaat naar de AI; die vraagt de handeling aan.
  fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: text } });
  fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
  return work;
}

describe("ARIA voert uit wat de AI aanvraagt (B282)", () => {
  it("opent Google echt als de AI daarom vraagt", async () => {
    const { backend, opened } = setup("zoek op google naar fietsen");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    await say("Kun je voor mij wat fietsen opzoeken?");
    await waitFor(() => expect(opened).toEqual(["https://www.google.com/search?q=fietsen"]), { timeout: 5000 });
  });

  it("zegt eerlijk dat iets niet kon als de handeling niet uit te voeren is", async () => {
    const { backend, opened } = setup("open ProgrammaDatNietBestaat");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = await say("Start dat programma eens");
    // B480: een programma dat niet op de computer staat, krijgt een eerlijke melding (geen gok over toestemming).
    expect(await work.findByText(/Ik vind geen programma "ProgrammaDatNietBestaat"/, undefined, { timeout: 5000 })).toBeTruthy();
    expect(opened).toEqual([]);
  });
});
