// Sessies (B263, Universal Agent Workspace) tegen de demo-backend: dezelfde regels als assistent.rs.
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

// jsdom kan geen foto's tekenen: de omzetting naar PNG nabootsen (de echte zit in lib/photo.ts, getest in photo.test.ts).
vi.mock("../lib/photo", async (orig) => ({
  ...(await orig<typeof import("../lib/photo")>()),
  photoToPng: async (f: File) => ({ name: f.name.replace(/\.[^.]+$/, "") + ".png", base64: btoa("\x89PNG\r\n\x1a\nnep") }),
}));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

async function openSessions() {
  const backend = createMockBackend();
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
  fireEvent.click(within(menu).getAllByRole("button", { name: /^ARIA/ })[0]);
  fireEvent.click(within(menu).getAllByRole("button", { name: /^Gesprekken/ }).at(-1)!);
  const side = within(await screen.findByRole("complementary", { name: "Sessies" }));
  const main = within(screen.getByRole("region", { name: "Gesprek" }));
  const say = async (text: string) => {
    fireEvent.change(main.getByLabelText(/^Bericht aan/), { target: { value: text } });
    fireEvent.click(main.getByRole("button", { name: "Bericht versturen" }));
    await waitFor(() => expect(main.getAllByText(text).some((e) => e.closest(".chat-msg"))).toBe(true));
    // Het antwoord is klaar als de stopknop weg is (het invoerveld blijft sinds B308 altijd bruikbaar).
    await waitFor(() => expect(main.queryByRole("button", { name: "Antwoord stoppen" })).toBeNull());
  };
  return { backend, side, main, say };
}

describe("Sessies (B263)", () => {
  it("nieuwe sessies, wisselen zonder menging, hernoemen, vastpinnen, zoeken, archiveren, kopiëren en wissen", async () => {
    const { backend, side, main, say } = await openSessions();
    await say("Hoe staat de voorraad?");
    await side.findByRole("button", { name: /^Hoe staat de voorraad\?/ });
    // Tweede sessie: het eerste gesprek is niet zichtbaar.
    fireEvent.click(side.getByRole("button", { name: /^Nieuwe sessie/ }));
    await waitFor(() => expect(main.queryByText("Hoe staat de voorraad?")).toBeNull());
    await say("Bedenk een slogan");
    await side.findByRole("button", { name: /^Bedenk een slogan/ });
    // Terug naar de eerste: alleen die berichten.
    fireEvent.click(side.getByRole("button", { name: /^Hoe staat de voorraad\?/ }));
    await main.findByText("Hoe staat de voorraad?");
    expect(main.queryByText("Bedenk een slogan")).toBeNull();

    // Hernoemen.
    const first = (await backend.assistantSearch(null, "voorraad", false))[0];
    // B283: de handelingen zitten achter de knop met drie puntjes.
    const action = (name: string) => {
      fireEvent.click(side.getByRole("button", { name: `Meer voor ${first.title}` }));
      fireEvent.click(side.getByRole("menuitem", { name }));
    };
    action("Hernoemen");
    fireEvent.change(side.getByLabelText("Nieuwe naam"), { target: { value: "Voorraad juni" } });
    fireEvent.click(side.getByRole("button", { name: "Opslaan" }));
    await side.findByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ });
    first.title = "Voorraad juni";

    // Vastpinnen: komt bovenaan onder "Vastgepind".
    action("Vastpinnen");
    await side.findByText("Vastgepind");
    expect((await backend.assistantSearch(null, "", false))[0].pinned).toBe(true);

    // Zoeken op berichttekst.
    fireEvent.change(side.getByLabelText("Zoek in sessies"), { target: { value: "slogan" } });
    await waitFor(() => expect(side.queryByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ })).toBeNull());
    side.getByRole("button", { name: /^Bedenk een slogan/ });
    fireEvent.change(side.getByLabelText("Zoek in sessies"), { target: { value: "" } });
    await side.findByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ });

    // Archiveren: weg uit Actief, wel in Archief, en terug te halen.
    action("Archiveren");
    await waitFor(() => expect(side.queryByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ })).toBeNull());
    fireEvent.click(side.getByRole("tab", { name: "Archief" }));
    await side.findByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ });
    action("Terughalen");
    await waitFor(() => expect(side.queryByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ })).toBeNull());
    fireEvent.click(side.getByRole("tab", { name: "Actief" }));
    await side.findByRole("button", { name: /^(?:Vastgepind\s*)?Voorraad juni/ });

    // Kopiëren: een nieuwe sessie met dezelfde berichten.
    action("Sessie kopiëren");
    await side.findByRole("button", { name: /^Kopie van Voorraad juni/ });
    await main.findByText("Hoe staat de voorraad?");

    // Wissen vraagt eerst bevestiging.
    action("Sessie wissen");
    expect(await backend.assistantSearch(null, "Voorraad juni", false)).not.toHaveLength(0);
    fireEvent.click(side.getByRole("button", { name: "Ja, wissen" }));
    await waitFor(() => expect(side.queryByRole("button", { name: /^📌? ?Voorraad juni/ })).toBeNull());
    const left = await backend.assistantSearch(null, "", false);
    expect(left.map((c) => c.title).sort()).toEqual(["Bedenk een slogan", "Kopie van Voorraad juni"]);
  });

  it("berichtacties: kopiëren, bewerken en opnieuw sturen, opnieuw genereren", async () => {
    const writeText = vi.fn(async () => undefined);
    vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText } });
    const { backend, main, say } = await openSessions();
    await say("Eerste vraag");
    const user = () => main.getAllByText("Eerste vraag").map((e) => e.closest(".chat-msg")).find(Boolean) as HTMLElement;
    fireEvent.click(within(user()).getByRole("button", { name: "Bericht kopiëren" }));
    await waitFor(() => expect(writeText).toHaveBeenCalledWith("Eerste vraag"));

    // Bewerken: oude vraag en antwoord verdwijnen, de nieuwe vraag krijgt een nieuw antwoord.
    fireEvent.click(within(user()).getByRole("button", { name: "Bewerken en opnieuw sturen" }));
    fireEvent.change(main.getByLabelText("Bericht bewerken"), { target: { value: "Aangepaste vraag" } });
    fireEvent.click(main.getByRole("button", { name: "Opnieuw sturen" }));
    await main.findByText("Aangepaste vraag");
    await waitFor(() => expect(main.queryAllByText("Eerste vraag").filter((e) => e.closest(".chat-msg"))).toHaveLength(0));
    const [conv] = await backend.assistantSearch(null, "", false);
    await waitFor(async () => {
      const v = await backend.assistantView(conv.id);
      expect(v.messages.map((m) => m.role)).toEqual(["gebruiker", "assistent"]);
      expect(v.messages[0].content).toBe("Aangepaste vraag");
    });

    // Opnieuw genereren: dezelfde vraag, één nieuw antwoord (geen dubbel).
    const before = (await backend.assistantView(conv.id)).messages.at(-1)!.id;
    await waitFor(() => expect(main.getByRole("button", { name: "Opnieuw genereren" }).hasAttribute("disabled")).toBe(false));
    fireEvent.click(main.getByRole("button", { name: "Opnieuw genereren" }));
    await waitFor(async () => {
      const v = await backend.assistantView(conv.id);
      expect(v.messages.map((m) => m.role)).toEqual(["gebruiker", "assistent"]);
      expect(v.messages.at(-1)!.id).not.toBe(before);
    });
    expect(main.getAllByText("Aangepaste vraag").filter((e) => e.closest(".chat-msg"))).toHaveLength(1);
  });

  it("bijlagen: tekstbestand toevoegen en met de vraag sturen; een foto gaat als beeld mee (B263, B280)", async () => {
    const { backend, main } = await openSessions();
    const input = main.getByLabelText("Bijlage kiezen") as HTMLInputElement;
    const file = (name: string, text: string, type = "text/plain") => {
      const f = new File([text], name, { type });
      // jsdom heeft geen File.arrayBuffer in elke versie: de inhoud zelf teruggeven.
      Object.defineProperty(f, "arrayBuffer", { value: async () => new TextEncoder().encode(text).buffer });
      return f;
    };
    // B280: via + → Foto's uploaden; de app zet de foto om naar PNG (hier nagebootst) en hij staat klaar als beeld.
    fireEvent.click(main.getByRole("button", { name: "Toevoegen" }));
    expect(main.getByRole("menuitem", { name: /Foto's uploaden/ })).toBeTruthy();
    expect(main.getByRole("menuitem", { name: /Bestanden uploaden/ })).toBeTruthy();
    expect(main.getByRole("menuitem", { name: /Plugins/ })).toBeTruthy();
    fireEvent.change(main.getByLabelText("Foto kiezen"), { target: { files: [file("vakantie.jpg", "x", "image/jpeg")] } });
    within(await main.findByRole("list", { name: "Klaargezette bijlagen" })).getByText(/vakantie\.png/);
    fireEvent.change(input, { target: { files: [file("offerte.txt", "Totaal: EUR 1.250,00")] } });
    const staged = within(await main.findByRole("list", { name: "Klaargezette bijlagen" }));
    staged.getByText(/offerte\.txt/);
    // Zonder tekst versturen mag met een bijlage: ARNET vraagt wat erin staat.
    fireEvent.click(main.getByRole("button", { name: "Bericht versturen" }));
    const sent = within(await main.findByRole("list", { name: "Bijlagen bij dit bericht" }));
    sent.getByText(/offerte\.txt/);
    sent.getByText(/vakantie\.png/);
    expect(main.queryByRole("list", { name: "Klaargezette bijlagen" })).toBeNull();
    const [conv] = await backend.assistantSearch(null, "", false);
    const v = await backend.assistantView(conv.id);
    expect(v.messages[0].content).toBe("Wat staat er in de bijlage?");
    expect(v.attachments?.map((a) => [a.name, a.kind, a.message_id])).toEqual([
      ["vakantie.png", "afbeelding", v.messages[0].id],
      ["offerte.txt", "tekst", v.messages[0].id],
    ]);
  });

  it("stoppen: een antwoord dat nog geschreven wordt, stopt; je vraag blijft staan (B263)", async () => {
    const { backend, main } = await openSessions();
    fireEvent.change(main.getByLabelText(/^Bericht aan/), { target: { value: "Schrijf een heel lang verhaal" } });
    fireEvent.click(main.getByRole("button", { name: "Bericht versturen" }));
    fireEvent.click(await main.findByRole("button", { name: "Antwoord stoppen" }));
    await main.findByText(/^Gestopt\. Je kunt je vraag aanpassen/);
    const [conv] = await backend.assistantSearch(null, "", false);
    const v = await backend.assistantView(conv.id);
    expect(v.messages.map((m) => [m.role, m.content.slice(0, 7)])).toEqual([["gebruiker", "Schrijf"], ["assistent", "Gestopt"]]);
    // Daarna gewoon verder: de verstuurknop is terug.
    await main.findByRole("button", { name: "Bericht versturen" });
  });

  it("AI per sessie: alleen gekoppelde AI, betaald staat erbij, en de keuze blijft bij die sessie (B263)", async () => {
    const { backend, main, say } = await openSessions();
    await say("Eerste vraag");
    const select = (await main.findByLabelText("AI voor deze sessie")) as HTMLSelectElement;
    const labels = Array.from(select.options).map((o) => o.textContent ?? "");
    expect(labels[0]).toBe("AI: zoals de agent");
    const unlinked = (await backend.aiRegisterOverview()).filter((e) => e.status === "UNCONFIGURED").map((e) => e.label);
    for (const l of unlinked) expect(labels.some((x) => x.startsWith(l))).toBe(false);
    expect(labels.filter((x) => x !== labels[0]).every((x) => /\((gratis, op deze computer|betaald)\)$/.test(x))).toBe(true);
    const ollama = Array.from(select.options).find((o) => o.value.startsWith("ollama|"))!;
    fireEvent.change(select, { target: { value: ollama.value } });
    const [conv] = await backend.assistantSearch(null, "", false);
    await waitFor(async () => expect((await backend.assistantSearch(null, "", false))[0].model_provider).toBe("ollama"));
    expect(conv.id).toBeGreaterThan(0);
  });

  it("lange sessies: eerst de laatste berichten, oudere op verzoek; zoeken binnen één sessie (B263)", async () => {
    const { backend, side, main, say } = await openSessions();
    await say("Vraag 0");
    const [conv] = await backend.assistantSearch(null, "", false);
    for (let i = 1; i < 40; i++) await backend.assistantAsk("aria", conv.id, `Vraag ${i}`);
    // Klik op de sessie die al open is: hij wordt vers opgehaald (80 berichten, er staan er 60 in beeld).
    fireEvent.click(await side.findByRole("button", { name: /^Vraag 0/ }));
    // Een sessie met 80 berichten opbouwen kost onder volle testbelasting meer dan de standaard 1 s.
    const older = await main.findByRole("button", { name: /^Eerdere berichten tonen/ }, { timeout: 5000 });
    expect(older.textContent).toContain("(20)");
    expect(main.queryAllByText("Vraag 1").filter((e) => e.closest(".chat-msg"))).toHaveLength(0);
    fireEvent.click(older);
    await waitFor(() => expect(main.getAllByText("Vraag 1").some((e) => e.closest(".chat-msg"))).toBe(true));
    expect(main.queryByRole("button", { name: /^Eerdere berichten tonen/ })).toBeNull();
    // Zoeken binnen de sessie toont alle treffers, ook oude.
    fireEvent.change(main.getByLabelText("Zoek in deze sessie"), { target: { value: "Vraag 3" } });
    await main.findByText("11 berichten gevonden.");
    fireEvent.change(main.getByLabelText("Zoek in deze sessie"), { target: { value: "bestaat niet" } });
    await main.findByText("Niets gevonden in deze sessie.");
  }, 20000);

  it("werkstappen: live tijdens het antwoorden, daarna ingeklapt bij het antwoord, met de echte stappen (B263)", async () => {
    const { main, say } = await openSessions();
    await say("Maak een campagne voor de zomer");
    const summary = await main.findByRole("button", { name: /^Klaar in .* · \d+ stappen/ });
    fireEvent.click(summary);
    for (const t of ["Gegevens uit ARNET erbij gepakt", "Verbonden met Demo · geen echte AI", "Antwoord gecontroleerd"]) main.getByText(t);
    main.getByText("Marketing aan het werk gezet");
  });
});
