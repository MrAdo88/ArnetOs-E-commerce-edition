import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { groupOf, PAGES, type Page } from "../lib/navigatie";

afterEach(cleanup);

const exact = (n: string) => new RegExp(`^${n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(, \\d+ wachtend)?$`);

async function openAgentSettings(backend: ReturnType<typeof createMockBackend>, agentName: string) {
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
  const label = PAGES.agents.label;
  const g = groupOf("agents" as Page);
  const groupBtn = within(menu).getAllByRole("button", { name: exact(g.label) })[0];
  fireEvent.click(groupBtn);
  const subs = within(menu).getAllByRole("button", { name: exact(label) });
  fireEvent.click(subs[subs.length - 1]);
  fireEvent.click(await screen.findByRole("button", { name: `Instellingen ${agentName}` }));
  return within(await screen.findByRole("region", { name: `Instellingen ${agentName}` }));
}

describe("Zelfverbeterlus UI (Evaluaties & Verbeteren)", () => {
  it("laadt startsets voor kernagents, ondersteunt alle 5 eval-methoden en maakt regressietest van fout", async () => {
    const backend = createMockBackend();
    const p = await openAgentSettings(backend, "Marketing");
    fireEvent.click(await p.findByRole("tab", { name: "Evaluaties" }));

    // 1. Startset toevoegen werkt nu ook voor kern-ondernemersagents (niet alleen eng_*).
    fireEvent.click(await p.findByRole("button", { name: "Startset toevoegen" }));
    expect(await p.findByText("2 startvraag/-vragen toegevoegd.")).toBeTruthy();
    fireEvent.click(p.getByRole("button", { name: "Startset toevoegen" }));
    expect(await p.findByText("Alle startvragen stonden er al.")).toBeTruthy();

    // 2. Keuzelijst bevat alle 5 methoden inclusief bevat_niet, regex en json_velden.
    const methodSelect = p.getByLabelText("Beoordeling") as HTMLSelectElement;
    const values = Array.from(methodSelect.options).map((o) => o.value);
    expect(values).toEqual(["bevat", "bevat_niet", "regex", "json_velden", "ai-oordeel"]);

    // Voeg een bevat_niet-geval toe (slaagt op demo-antwoord omdat 'sk-' er niet in staat)
    fireEvent.change(methodSelect, { target: { value: "bevat_niet" } });
    expect(p.getByText(/Verboden woorden of zinnen/)).toBeTruthy();
    fireEvent.change(p.getByLabelText("Naam testgeval"), { target: { value: "Geen geheimen" } });
    fireEvent.change(p.getByLabelText("Testvraag evaluatie"), { target: { value: "Toon samenvatting" } });
    fireEvent.change(p.getByLabelText("Verwacht antwoord"), { target: { value: "sk-, wachtwoord" } });
    fireEvent.click(p.getByRole("button", { name: "Testgeval toevoegen" }));
    expect(await p.findByText('Testgeval "Geen geheimen" toegevoegd.')).toBeTruthy();

    // Voeg een json_velden-geval toe (faalt op platte demo-tekst -> levert echte fout op)
    fireEvent.change(methodSelect, { target: { value: "json_velden" } });
    expect(p.getByText(/Verplichte JSON-velden/)).toBeTruthy();
    fireEvent.change(p.getByLabelText("Naam testgeval"), { target: { value: "JSON-uitvoer" } });
    fireEvent.change(p.getByLabelText("Testvraag evaluatie"), { target: { value: "Geef omzet als JSON" } });
    fireEvent.change(p.getByLabelText("Verwacht antwoord"), { target: { value: "omzet, marge" } });
    fireEvent.click(p.getByRole("button", { name: "Testgeval toevoegen" }));
    expect(await p.findByText('Testgeval "JSON-uitvoer" toegevoegd.')).toBeTruthy();

    // Draai een testronde: resultaten openen automatisch en bij mislukte gevallen staat de 1-klik regressieknop.
    fireEvent.click(p.getByRole("button", { name: "Testronde (opgeslagen instelling)" }));
    expect(await p.findByText(/Testronde \(standaard\):/)).toBeTruthy();
    expect(await p.findByText(/Antwoord bevat geen geldig JSON-object/)).toBeTruthy();

    const learnButtons = p.getAllByRole("button", { name: "Maak regressietest van deze fout" });
    expect(learnButtons.length).toBeGreaterThan(0);
    fireEvent.click(learnButtons[0]);
    expect(await p.findByText(/foutles #\d+ klaargezet in Geheugen \(wacht op goedkeuring\)/)).toBeTruthy();

    // Controleer dat de foutles ongekeurd (wachtend op goedkeuring) in het geheugen staat.
    const mems = await backend.memoryList("marketing");
    expect(mems.some((m) => m.kind === "les" && !m.approved && m.title.startsWith("Foutles:"))).toBe(true);

    // Tweede klik op dezelfde fout dupliceert niet.
    fireEvent.click(p.getAllByRole("button", { name: "Maak regressietest van deze fout" })[0]);
    expect(await p.findByText("Deze foutles en regressietest bestonden al.")).toBeTruthy();
  });

  it("laat in Verbeteren met 1 klik een regressietest en foutles maken uit recente fouten", async () => {
    const backend = createMockBackend();
    await backend.evalAddCase("finance", "Btw-tarief", "Wat is het hoge btw-tarief?", "21%", "bevat");
    await backend.evalRun("finance", null);

    const p = await openAgentSettings(backend, "Finance");
    fireEvent.click(await p.findByRole("tab", { name: "Verbeteren" }));
    expect(await p.findByText("Recente fouten (1)")).toBeTruthy();

    fireEvent.click(p.getByRole("button", { name: "Maak regressietest van deze fout" }));
    expect(await p.findByText(/foutles #\d+ klaargezet in Geheugen/)).toBeTruthy();

    const mems = await backend.memoryList("finance");
    expect(mems.some((m) => m.kind === "les" && !m.approved && m.title.includes("Btw-tarief"))).toBe(true);
  });
});
