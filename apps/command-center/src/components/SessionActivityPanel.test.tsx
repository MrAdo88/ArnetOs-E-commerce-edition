// B390: Uitgebreide rechterkolom voor het grote ARIA-gesprek + directe scherm-popup bij goedkeuringen.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import type { Approval, BoardEntry, WorkItem } from "../lib/types";

beforeEach(() => {
  sessionStorage.setItem("arnet.hub", "1");
  localStorage.clear();
});

afterEach(() => {
  cleanup();
  sessionStorage.clear();
  localStorage.clear();
  vi.restoreAllMocks();
});

async function openSessionsWith(backend = createMockBackend()) {
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
  fireEvent.click(within(menu).getAllByRole("button", { name: /^ARIA/ })[0]);
  fireEvent.click(within(menu).getAllByRole("button", { name: /^Gesprekken/ }).at(-1)!);
  const panel = await screen.findByRole("complementary", { name: "Activiteit in deze sessie" });
  const main = screen.getByRole("region", { name: "Gesprek" });
  return { backend, panel: within(panel), main: within(main) };
}

describe("ARIA-gesprek rechterkolom (B390)", () => {
  it("toont 3 tabbladen (Live, Resultaten, Context) en laat 1-klik goedkeuren/afwijzen direct in de kolom toe", async () => {
    const backend = createMockBackend();
    const { panel } = await openSessionsWith(backend);

    // Drie rustige tabbladen aanwezig.
    expect(panel.getByRole("tab", { name: /^Live/ })).toBeTruthy();
    expect(panel.getByRole("tab", { name: /^Resultaten/ })).toBeTruthy();
    expect(panel.getByRole("tab", { name: /^Context/ })).toBeTruthy();

    // Wachtende goedkeuring uit de demo-backend staat direct op Live met 1-klik knoppen.
    const open = await backend.listApprovals("wacht", 50);
    expect(open.length).toBeGreaterThan(0);
    const first = open[0];
    expect(await panel.findByText(first.title)).toBeTruthy();

    // Direct goedkeuren in de rechterkolom werkt via dezelfde kern (decideApproval).
    fireEvent.click(panel.getByRole("button", { name: `Direct goedkeuren: ${first.title}` }));
    await waitFor(async () => {
      const stillOpen = await backend.listApprovals("wacht", 50);
      expect(stillOpen.some((a) => a.id === first.id)).toBe(false);
    });
  });

  it("toont samenwerking op het Teambord en belangrijke signalen alleen als er iets speelt", async () => {
    const backend = createMockBackend();
    const runningItem: WorkItem = {
      id: 77,
      parent_id: null,
      root_id: 77,
      agent_id: "marketing",
      agent_name: "Marketing",
      task_id: null,
      title: "Zomercampagne opzetten",
      description: "Maak een voorstel voor de zomercampagne",
      required_outputs: "Campagneplan",
      acceptance_criteria: "Duidelijk budget",
      priority: 1,
      state: "RUNNING",
      depends_on: [],
      permissions: null,
      attempts: 1,
      max_attempts: 3,
      steps_used: 2,
      result: null,
      evidence: [],
      next_action: "",
      approval_id: null,
      created_by: "aria",
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
    };
    const boardEntry: BoardEntry = {
      id: 11,
      root_id: 77,
      key: "Doelgroepanalyse",
      kind: "notitie",
      content: "Marketing deelt top 3 doelgroepen met Creative.",
      author: "Marketing",
      work_item_id: 77,
      version: 1,
      verified: true,
      updated_at: new Date().toISOString(),
    };
    vi.spyOn(backend, "workList").mockResolvedValue([runningItem]);
    vi.spyOn(backend, "workBoard").mockResolvedValue([boardEntry]);
    vi.spyOn(backend, "workStalled").mockResolvedValue([
      {
        item_id: 77,
        title: "Zomercampagne opzetten",
        agent_name: "Marketing",
        state: "RUNNING",
        minutes: 18,
        reason: "Wacht op antwoord van tool",
      },
    ]);

    const { panel } = await openSessionsWith(backend);
    expect(await panel.findByText("Zomercampagne opzetten")).toBeTruthy();
    expect(await panel.findByText("Samenwerking (Teambord)")).toBeTruthy();
    expect(await panel.findByText("Doelgroepanalyse")).toBeTruthy();
    expect(await panel.findByText(/Marketing loopt vast \(18 min\)/)).toBeTruthy();
  });

  it("toont voltooide resultaten en zet een taak pas na expliciete bevestiging om in een automatisering", async () => {
    const backend = createMockBackend();
    const doneWork: WorkItem = {
      id: 91,
      parent_id: null,
      root_id: 91,
      agent_id: "finance",
      agent_name: "Finance",
      task_id: null,
      title: "Weekoverzicht omzet",
      description: "Maak elk weekend een kort omzetoverzicht",
      required_outputs: "Overzicht",
      acceptance_criteria: "Echte cijfers",
      priority: 1,
      state: "COMPLETED",
      depends_on: [],
      permissions: null,
      attempts: 1,
      max_attempts: 3,
      steps_used: 3,
      result: "Omzet deze week: overzicht klaar voor controle.",
      evidence: ["shopify"],
      next_action: "",
      approval_id: null,
      created_by: "aria",
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
      input_tokens: 420,
      output_tokens: 180,
      cost_millicents: 0,
    };
    const origView = backend.assistantView.bind(backend);
    vi.spyOn(backend, "assistantView").mockImplementation(async (id) => {
      const v = await origView(id);
      return {
        ...v,
        team: [
          {
            work_id: 91,
            message_id: v.messages[0]?.id ?? 1,
            agent_id: "finance",
            agent_name: "Finance",
            title: "Weekoverzicht omzet",
            state: "COMPLETED",
          },
        ],
      };
    });
    vi.spyOn(backend, "workList").mockResolvedValue([doneWork]);
    const createSpy = vi.spyOn(backend, "automationCreate");

    const { panel, main } = await openSessionsWith(backend);
    // Start een sessie zodat `view` geladen is.
    fireEvent.change(main.getByLabelText(/^Bericht aan/), { target: { value: "Maak weekoverzicht" } });
    fireEvent.click(main.getByRole("button", { name: "Bericht versturen" }));
    await waitFor(() => expect(main.queryByRole("button", { name: "Antwoord stoppen" })).toBeNull());

    fireEvent.click(panel.getByRole("tab", { name: /^Resultaten/ }));
    expect(await panel.findByText("Weekoverzicht omzet")).toBeTruthy();

    // Klik op "Herhaal dit automatisch": nog niets aangemaakt vóór bevestiging!
    fireEvent.click(panel.getByRole("button", { name: /Herhaal dit automatisch/ }));
    expect(createSpy).not.toHaveBeenCalled();

    // Bevestigen via "Inplannen".
    fireEvent.click(panel.getByRole("button", { name: "Inplannen" }));
    await waitFor(() => expect(createSpy).toHaveBeenCalledTimes(1));
    expect(await panel.findByText(/Ingepland: Weekoverzicht omzet/)).toBeTruthy();
  });

  it("toont Context met voorkeuren opslaan (blokkeert sleutels) en eerlijke AI-kosten", async () => {
    const backend = createMockBackend();
    vi.spyOn(backend, "aiUsageByModel").mockResolvedValue([
      {
        provider: "openai",
        model: "gpt-4o",
        aanroepen: 2,
        input_tokens: 1200,
        output_tokens: 400,
        kosten_millicents: null,
        onbekende_kosten: 2,
        agents: 1,
        gemiddeld_tokens: 800,
      },
    ]);

    const { panel } = await openSessionsWith(backend);
    fireEvent.click(panel.getByRole("tab", { name: "Context" }));

    // Eerlijke weergave bij onbekende prijs (nooit verzonnen €0).
    expect(await panel.findByText(/prijs onbekend/i)).toBeTruthy();

    // Voorkeur met een API-sleutel wordt geweigerd.
    fireEvent.click(panel.getByRole("button", { name: /Toevoegen/ }));
    fireEvent.change(panel.getByLabelText("Titel van voorkeur"), { target: { value: "OpenAI" } });
    fireEvent.change(panel.getByLabelText("Inhoud van voorkeur"), { target: { value: "sk-proj-1234567890abcdef" } });
    fireEvent.click(panel.getByRole("button", { name: "Opslaan" }));
    expect(await panel.findByText(/Geen wachtwoorden, tokens of API-sleutels/i)).toBeTruthy();

    // Gewone voorkeur opslaan werkt via memoryAdd (kind = "voorkeur").
    fireEvent.change(panel.getByLabelText("Koppeling of onderwerp"), { target: { value: "Shopify" } });
    fireEvent.change(panel.getByLabelText("Titel van voorkeur"), { target: { value: "Prijzen afronden" } });
    fireEvent.change(panel.getByLabelText("Inhoud van voorkeur"), { target: { value: "Altijd eindigen op ,95" } });
    fireEvent.click(panel.getByRole("button", { name: "Opslaan" }));
    expect(await panel.findByText("Prijzen afronden")).toBeTruthy();
    expect(panel.getByText("Altijd eindigen op ,95")).toBeTruthy();

    // En weer verwijderen.
    fireEvent.click(panel.getByRole("button", { name: "Voorkeur verwijderen: Prijzen afronden" }));
    await waitFor(() => expect(panel.queryByText("Altijd eindigen op ,95")).toBeNull());
  });

  it("B393: toont proactieve workflow-voorstellen in Resultaten met Inplannen (pas na bevestiging) en Negeren", async () => {
    const backend = createMockBackend();
    vi.spyOn(backend, "automationSuggestions").mockResolvedValue([
      {
        key: "finance|weekoverzicht",
        title: "Weekoverzicht omzet",
        instruction: "Maak een kort weekoverzicht",
        agent_id: "finance",
        agent_name: "Finance",
        count: 3,
        window_days: 30,
        reason: "3× uitgevoerd in de afgelopen 30 dagen",
        schedule: { kind: "wekelijks", time: "09:00", days: [1], day_of_month: 1, date: "" },
        schedule_label: "Iedere week (maandag) om 09:00",
        last_run_at: new Date().toISOString(),
      },
    ]);
    const dismissSpy = vi.spyOn(backend, "automationSuggestionDismiss");
    const createSpy = vi.spyOn(backend, "automationCreate");

    const { panel } = await openSessionsWith(backend);
    fireEvent.click(panel.getByRole("tab", { name: /^Resultaten/ }));

    expect(await panel.findByText("Weekoverzicht omzet")).toBeTruthy();
    expect(panel.getByText(/3× uitgevoerd/)).toBeTruthy();

    // Klik op "Voorstel inplannen": vult formulier vooraf in, maakt nog niets aan vóór bevestiging.
    fireEvent.click(panel.getByRole("button", { name: "Voorstel inplannen: Weekoverzicht omzet" }));
    expect(createSpy).not.toHaveBeenCalled();

    // Bevestigen via "Inplannen".
    fireEvent.click(panel.getByRole("button", { name: "Inplannen" }));
    await waitFor(() => expect(createSpy).toHaveBeenCalledTimes(1));

    // Negeren roept automationSuggestionDismiss aan.
    fireEvent.click(panel.getByRole("button", { name: "Voorstel negeren: Weekoverzicht omzet" }));
    await waitFor(() => expect(dismissSpy).toHaveBeenCalledWith("finance|weekoverzicht"));
  });
});

describe("Directe goedkeurings-popup op het scherm (B390)", () => {
  it("blijft rustig bij vooraf bestaande demo-goedkeuring, maar opent wel handmatig vanuit de rechterkolom", async () => {
    const backend = createMockBackend();
    const { panel } = await openSessionsWith(backend);

    // Voorbeeld-goedkeuring (demo: true) opent niet ongevraagd bij opstarten.
    expect(screen.queryByRole("dialog", { name: "Directe goedkeuring gevraagd" })).toBeNull();

    const [first] = await backend.listApprovals("wacht", 50);
    fireEvent.click(await panel.findByRole("button", { name: `Open popup voor ${first.title}` }));

    const dialog = await screen.findByRole("dialog", { name: "Directe goedkeuring gevraagd" });
    expect(within(dialog).getByText(first.title)).toBeTruthy();

    // "Later bekijken" sluit de popup zonder te beslissen.
    fireEvent.click(within(dialog).getByRole("button", { name: "Later bekijken" }));
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "Directe goedkeuring gevraagd" })).toBeNull());
    expect((await backend.listApprovals("wacht", 50)).some((a) => a.id === first.id)).toBe(true);
  });

  it("verschijnt automatisch als popup zodra een echte goedkeuring wacht en laat direct goedkeuren of afwijzen toe", async () => {
    const backend = createMockBackend("e-commerce", {
      accessRequest: { path: "/home/demo/Documenten", schrijven: false },
    });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");

    // Echte (demo: false) goedkeuring verschijnt direct als popup op het scherm.
    const dialog = await screen.findByRole("dialog", { name: "Directe goedkeuring gevraagd" });
    expect(within(dialog).getByText(/Toegang tot map \/home\/demo\/Documenten/)).toBeTruthy();

    // Direct goedkeuren in de popup handelt hem af en sluit de popup.
    fireEvent.click(within(dialog).getByRole("button", { name: "Goedkeuren" }));
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "Directe goedkeuring gevraagd" })).toBeNull());
    expect((await backend.getSettings()).computer_folders).toEqual([{ path: "/home/demo/Documenten", schrijven: false }]);
  });

  it("verschijnt automatisch zodra tijdens de sessie een nieuwe goedkeuring binnenkomt en ondersteunt Afwijzen", async () => {
    const backend = createMockBackend();
    const list: Approval[] = await backend.listApprovals("wacht", 50);
    let injected = false;
    const newApproval: Approval = {
      id: 999,
      task_id: 50,
      agent_id: "webshop",
      agent_name: "Webshop",
      kind: "uitgave",
      title: "Kortingscode 15% activeren",
      detail: "Voor herfstcampagne op alle jassen.",
      amount_cents: 4500,
      platform: "shopify",
      platform_label: "Shopify",
      status: "wacht",
      reason: null,
      created_at: new Date().toISOString(),
      decided_at: null,
      decided_by: null,
      executed_at: null,
      demo: false,
    };
    const origList = backend.listApprovals.bind(backend);
    vi.spyOn(backend, "listApprovals").mockImplementation(async (status, limit) => {
      const base = await origList(status, limit);
      if (!injected || (status && status !== newApproval.status)) return base;
      return [newApproval, ...base];
    });
    const decideSpy = vi.spyOn(backend, "decideApproval").mockImplementation(async (id, approve) => {
      if (id === 999) {
        newApproval.status = approve ? "goedgekeurd" : "afgewezen";
        // Deze afwijzing maakte een patroon af: de kern noemt het geheugenvoorstel.
        return { ...newApproval, memory_proposal: approve ? null : 7 };
      }
      return list[0];
    });

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    expect(screen.queryByRole("dialog", { name: "Directe goedkeuring gevraagd" })).toBeNull();

    // Nieuwe goedkeuring komt binnen.
    injected = true;
    const dialog = await screen.findByRole("dialog", { name: "Directe goedkeuring gevraagd" }, { timeout: 5000 });
    expect(within(dialog).getByText("Kortingscode 15% activeren")).toBeTruthy();
    expect(within(dialog).getByText(/€\s*45,00/)).toBeTruthy();

    // Afwijzen via de popup: eerst een reden kiezen (ARIA leert van afwijzen); één tik wijst af met die reden.
    fireEvent.click(within(dialog).getByRole("button", { name: "Afwijzen" }));
    expect(decideSpy).not.toHaveBeenCalled();
    const picker = within(within(dialog).getByRole("group", { name: "Waarom wijs je dit af? (optioneel)" }));
    expect(picker.getByRole("button", { name: "Afwijzen zonder reden" })).toBeTruthy();
    fireEvent.click(picker.getByRole("button", { name: "Te lang" }));
    await waitFor(() => expect(decideSpy).toHaveBeenCalledWith(999, false, "te_lang", null));
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "Directe goedkeuring gevraagd" })).toBeNull());
    // De popup is weg, maar de melding over het geheugenvoorstel blijft staan, met een knop naar Geheugen.
    expect(await screen.findByText("ARIA stelt voor dit te onthouden: bekijk het bij Geheugen.")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Bekijk bij Geheugen" }));
    await waitFor(() => expect(screen.queryByText("ARIA stelt voor dit te onthouden: bekijk het bij Geheugen.")).toBeNull());
  });

  // ARIA kijkt concepten na (B490): het nakijkblok staat ook in de popup en in de rechterkolom van het gesprek.
  async function metNagekekenMail() {
    const backend = createMockBackend();
    await backend.saveSettings({ ...(await backend.getSettings()), youtube_client_id: "demo-client", aria_nakijken: true });
    await backend.appsConnect("google");
    await backend.appsProposeMail("google", "klant@voorbeeld.nl", "Bestelling", "Beste klant, je pakket komt morgen.", null);
    return backend;
  }

  it("ARIA kijkt concepten na: de popup toont de uitkomst en 'Verbeterde versie gebruiken' vervangt alleen het concept", async () => {
    const backend = await metNagekekenMail();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const dialog = within(await screen.findByRole("dialog", { name: "Directe goedkeuring gevraagd" }));
    expect(dialog.getByText("Mail versturen aan klant@voorbeeld.nl")).toBeTruthy();
    const review = within(dialog.getByRole("group", { name: "ARIA keek dit na" }));
    expect(review.getByText(/demo: voorbeeldvoorkeur, niet echt nagekeken/)).toBeTruthy();
    fireEvent.click(review.getByRole("button", { name: "Verbeterde versie gebruiken" }));
    expect(await dialog.findByText("De verbeterde versie staat nu in het concept (nog niet goedgekeurd).")).toBeTruthy();
    const a = (await backend.listApprovals(null, 100)).find((x) => x.title === "Mail versturen aan klant@voorbeeld.nl")!;
    expect([a.status, a.nakijk?.vervangen]).toEqual(["wacht", true]);
    expect(a.detail.endsWith("Hartelijke groet")).toBe(true);
  });

  it("ARIA kijkt concepten na: de rechterkolom toont de uitkomst, en 'ARIA kijkt dit na…' zolang de vraag loopt", async () => {
    const backend = await metNagekekenMail();
    const lopend: Approval = {
      id: 998, task_id: 0, agent_id: "assistent", agent_name: "Assistent", kind: "actie", title: "Mail versturen aan wacht@voorbeeld.nl",
      detail: "Beste klant, even geduld.", amount_cents: null, platform: null, platform_label: null, status: "wacht", reason: null,
      created_at: new Date().toISOString(), decided_at: null, decided_by: null, executed_at: null, demo: false,
      nakijk: { status: "loopt", punten: [], verbeterd: null, reden: null, at: null, vervangen: false },
    };
    const origList = backend.listApprovals.bind(backend);
    vi.spyOn(backend, "listApprovals").mockImplementation(async (status, limit) => {
      const base = await origList(status, limit);
      return status && status !== "wacht" ? base : [lopend, ...base];
    });
    const { panel } = await openSessionsWith(backend);
    const kaart = (titel: string) => within((panel.getAllByText(titel)[0].closest(".ses-approval-card") as HTMLElement));
    await panel.findAllByText("Mail versturen aan klant@voorbeeld.nl");
    expect(kaart("Mail versturen aan klant@voorbeeld.nl").getByRole("group", { name: "ARIA keek dit na" })).toBeTruthy();
    expect(kaart("Mail versturen aan klant@voorbeeld.nl").getByText(/demo: voorbeeldvoorkeur/)).toBeTruthy();
    expect(kaart("Mail versturen aan wacht@voorbeeld.nl").getByText("ARIA kijkt dit na…")).toBeTruthy();
  });
});
