import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { BotText, parseDeliverables } from "./Chat";
import { RichText } from "./ReportCard";
import type { AssistantView } from "../lib/types";

afterEach(cleanup);

function readyBackend() {
  const b = createMockBackend();
  const orig = b.getSettings.bind(b);
  b.getSettings = async () => ({ ...(await orig()), welcome_done: true });
  return b;
}

describe("ARIA chat: geen dubbele teksten, bijlopen en overzichtelijke rapporten", () => {
  it("voorkomt dubbele verzending bij twee snelle submits (synchrone lock)", async () => {
    const backend = readyBackend();
    let calls = 0;
    let release!: () => void;
    const origAsk = backend.assistantAsk.bind(backend);
    backend.assistantAsk = async (agent, convId, text, onText) => {
      calls++;
      await new Promise<void>((r) => {
        release = r;
      });
      return origAsk(agent, convId, text, onText);
    };

    render(<App backend={backend} />);
    const input = (await screen.findByPlaceholderText(/Bericht aan/i)) as HTMLTextAreaElement;
    fireEvent.change(input, { target: { value: "Hallo ARIA" } });
    fireEvent.keyDown(input, { key: "Enter" });
    fireEvent.keyDown(input, { key: "Enter" });
    fireEvent.submit(input.closest("form")!);

    await waitFor(() => expect(calls).toBe(1));
    release();
    await waitFor(() => expect(screen.getAllByText("Hallo ARIA")).toHaveLength(1));
    expect(calls).toBe(1);
  });

  it("blijft verversen tot reported === 2 ook als er al een tussentijds assistentbericht staat", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      const backend = readyBackend();
      let polls = 0;
      const baseView: AssistantView = {
        conversation: { id: 1, agent_id: "aria", title: "Marktrapport", created_at: "2026-11-21T10:00:00Z", updated_at: "2026-11-21T10:00:00Z" },
        messages: [
          { id: 1, role: "gebruiker", content: "Maak een marktrapport", created_at: "2026-11-21T10:00:00Z" },
          { id: 2, role: "assistent", content: "Ik zet Marketing aan het werk.", created_at: "2026-11-21T10:00:01Z" },
          // Tussentijds bericht (id > message_id=2) terwijl het eindrapport nog niet is geplaatst (reported=1).
          { id: 3, role: "assistent", content: "Marketing wacht even op bevestiging.", created_at: "2026-11-21T10:00:05Z" },
        ],
        team: [
          { work_id: 77, message_id: 2, agent_id: "marketing", agent_name: "Marketing", title: "Marktrapport Q4", state: "COMPLETED", reported: 1 },
        ],
      };
      const doneView: AssistantView = {
        ...baseView,
        messages: [
          ...baseView.messages,
          {
            id: 4,
            role: "assistent",
            content: "✓ Marketing: Marktrapport Q4 (klaar)\n\n**Volledig resultaat** — Marketing · Marktrapport Q4\n\n## Samenvatting\n\nDe omzet steeg met 18%.",
            created_at: "2026-11-21T10:00:10Z",
          },
        ],
        team: [{ ...baseView.team[0], reported: 2 }],
      };

      backend.assistantConversations = async () => [baseView.conversation];
      backend.assistantSearch = async () => [baseView.conversation];
      backend.assistantView = async () => {
        polls++;
        return polls >= 2 ? doneView : baseView;
      };

      render(<App backend={backend} />);
      // B263: de chat staat op het dashboard; daar open je een sessie in de lijst.
      const ws = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
      fireEvent.click(await ws.findByRole("button", { name: /^Marktrapport/ }));
      await screen.findByText("Marketing wacht even op bevestiging.");

      // Polling moet doorlopen omdat reported < 2, ook al is state COMPLETED en bestaat bericht #3.
      await vi.advanceTimersByTimeAsync(2600);

      // Zodra het rapport binnen is: direct zichtbaar in de rapportbalk bovenaan én als rapportkaart.
      expect(await screen.findByText("1 document klaar")).toBeTruthy();
      expect(screen.getByRole("region", { name: "Document klaar: Marktrapport Q4" })).toBeTruthy();
    } finally {
      vi.useRealTimers();
    }
  });

  it("toont een duidelijke rapportkaart, opent het leesvenster en slaat op in Documenten/ARNET/Rapporten", async () => {
    const backend = createMockBackend();
    const text =
      "✓ Marketing: Weekrapport Q4 (klaar)\n\n" +
      "**Volledig resultaat** — Marketing · Weekrapport Q4\n\n" +
      "## Conclusie\n- Omzet steeg met **18%**\n- Beste kanaal: `Shopify`\n\n" +
      "| Kanaal | Omzet |\n|---|---|\n| Shopify | € 12.400 |\n| bol.com | € 4.100 |";

    const parsed = parseDeliverables(text);
    expect(parsed.reports).toHaveLength(1);
    expect(parsed.reports[0].author).toBe("Marketing");
    expect(parsed.reports[0].title).toBe("Weekrapport Q4");

    render(<BotText text={text} backend={backend} />);
    const card = screen.getByRole("region", { name: "Document klaar: Weekrapport Q4" });
    expect(within(card).getByText("Rapport klaar")).toBeTruthy();
    expect(within(card).getByText("Marketing")).toBeTruthy();

    // Opslaan in Bestanden
    fireEvent.click(within(card).getByRole("button", { name: "Opslaan" }));
    await waitFor(() => expect(within(card).getByRole("button", { name: "Open bestand" })).toBeTruthy());
    const files = await backend.filesList();
    expect(files.files).toHaveLength(1);
    expect(files.files[0].folder).toBe("Rapporten");
    expect(files.files[0].name).toContain("Weekrapport-Q4.md");

    // Groot leesvenster openen en tabellen + koppen controleren
    fireEvent.click(within(card).getByRole("button", { name: "Lezen" }));
    const dialog = screen.getByRole("dialog", { name: "Weekrapport Q4" });
    expect(within(dialog).getByRole("heading", { name: "Conclusie" })).toBeTruthy();
    expect(within(dialog).getByRole("table")).toBeTruthy();
    expect(within(dialog).getByText("€ 12.400")).toBeTruthy();

    fireEvent.click(within(dialog).getByRole("button", { name: "Sluiten" }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("formatteert koppen direct boven opsommingen en tabellen netjes in RichText", () => {
    const md = "### Actiepunten\n- Eerste punt\n- Tweede punt\n\n| Item | Status |\n|---|---|\n| Voorraad | OK |";
    const { container } = render(<RichText text={md} />);
    expect(screen.getByRole("heading", { name: "Actiepunten" })).toBeTruthy();
    expect(container.querySelectorAll("ul li")).toHaveLength(2);
    expect(container.querySelector("table")).toBeTruthy();
  });
});
