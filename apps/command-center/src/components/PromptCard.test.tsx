// B415: ARIA schrijft prompts zoals ChatGPT (promptkaart met Kopiëren, Bewerken, Uitvoeren) en voert ze uit.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { PromptCard, PromptRunContext, runMessage, MAX_MESSAGE, textKind } from "./PromptCard";
import { isStructuredReport, RichText } from "./ReportCard";

afterEach(() => cleanup());

const ANTWOORD = "Hier is je prompt:\n\n```prompt\nRol: copywriter.\nOpdracht: schrijf een slogan voor [merk].\n```\n\nTip: vul het merk in.";

describe("Promptkaart (B415)", () => {
  it("toont een prompt uit het antwoord als kaart en voert de (bewerkte) prompt uit", () => {
    const run = vi.fn();
    render(
      <PromptRunContext.Provider value={{ run, busy: false }}>
        <RichText text={ANTWOORD} />
      </PromptRunContext.Provider>,
    );
    const card = screen.getByRole("figure", { name: "Prompt" });
    expect(within(card).getByText(/Opdracht: schrijf een slogan voor \[merk\]/)).toBeTruthy();
    expect(screen.getByText("Tip: vul het merk in.")).toBeTruthy();

    fireEvent.click(within(card).getByRole("button", { name: /Bewerken/ }));
    const box = within(card).getByLabelText("Prompt bewerken") as HTMLTextAreaElement;
    fireEvent.change(box, { target: { value: "Rol: copywriter.\nOpdracht: schrijf een slogan voor Arnet." } });
    fireEvent.click(within(card).getByRole("button", { name: "Prompt uitvoeren" }));
    expect(run).toHaveBeenCalledWith("Rol: copywriter.\nOpdracht: schrijf een slogan voor Arnet.");
    expect(within(card).getByText("Opnieuw uitvoeren")).toBeTruthy();
    expect(runMessage(" x ")).toBe("Voer deze prompt uit:\n\nx");
  });

  it("zonder chat (bijv. in een rapport) alleen kopiëren; bezig of te lang: niet uitvoeren", () => {
    const { unmount } = render(<PromptCard text="Schrijf een gedicht." />);
    expect(screen.queryByRole("button", { name: "Prompt uitvoeren" })).toBeNull();
    expect(screen.getByRole("button", { name: "Prompt kopiëren" })).toBeTruthy();
    unmount();

    const run = vi.fn();
    const { rerender } = render(
      <PromptRunContext.Provider value={{ run, busy: true }}>
        <PromptCard text="Schrijf een gedicht." />
      </PromptRunContext.Provider>,
    );
    const btn = screen.getByRole("button", { name: "Prompt uitvoeren" }) as HTMLButtonElement;
    expect(btn.disabled).toBe(true);
    rerender(
      <PromptRunContext.Provider value={{ run, busy: false }}>
        <PromptCard text={"x".repeat(MAX_MESSAGE)} />
      </PromptRunContext.Provider>,
    );
    // (de kaart volgt de tekst die nog binnenkomt, zolang je hem niet zelf bewerkt)
    expect((screen.getByRole("button", { name: "Prompt uitvoeren" }) as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByText(/Te lang om hier uit te voeren/)).toBeTruthy();
    expect(run).not.toHaveBeenCalled();
  });

  it("B416: een e-mail staat in een eigen venster met alleen de tekst voor de ontvanger; onderwerp en tekst apart te kopiëren", async () => {
    const write = vi.fn(async () => undefined);
    Object.defineProperty(navigator, "clipboard", { value: { writeText: write }, configurable: true });
    const answer =
      "Hier is een nette reactie op de klacht:\n\n```mail\nOnderwerp: Excuses voor de late levering\n\nBeste [naam],\n\nSorry dat je bestelling te laat was.\n\nMet vriendelijke groet,\nNoah\n```\n\nVul nog de naam van de klant in.";
    render(<RichText text={answer} />);
    const card = screen.getByRole("figure", { name: "E-mail" });
    expect(within(card).getByText("Excuses voor de late levering")).toBeTruthy();
    // Uitleg voor de gebruiker staat buiten het venster.
    expect(within(card).queryByText(/Hier is een nette reactie/)).toBeNull();
    expect(within(card).queryByText(/Vul nog de naam/)).toBeNull();
    expect(screen.getByText("Vul nog de naam van de klant in.")).toBeTruthy();
    // Geen Uitvoeren bij een mail: ARIA verstuurt zelf niets.
    expect(within(card).queryByRole("button", { name: "Prompt uitvoeren" })).toBeNull();
    fireEvent.click(within(card).getByRole("button", { name: "E-mail kopiëren" }));
    await waitFor(() => expect(write).toHaveBeenLastCalledWith("Beste [naam],\n\nSorry dat je bestelling te laat was.\n\nMet vriendelijke groet,\nNoah"));
    fireEvent.click(within(card).getByRole("button", { name: "Onderwerp kopiëren" }));
    await waitFor(() => expect(write).toHaveBeenLastCalledWith("Excuses voor de late levering"));

    cleanup();
    render(<RichText text={"```tekst\nHoi Sam, kun je morgen om 10 uur bellen?\n```"} />);
    expect(screen.getByRole("figure", { name: "Tekst" })).toBeTruthy();
    expect(textKind("E-mail")).toBe("mail");
    expect(textKind("ts")).toBeNull();
    // Een lange mail of prompt in een venster is geen "document klaar".
    const longMail = `Hier is je mail:\n\n\`\`\`mail\nOnderwerp: x\n\n${"Een zin voor de klant. ".repeat(20)}\n\n${"Nog een alinea. ".repeat(20)}\n\nGroet\n\`\`\`\n\nVul de naam in.`;
    expect(isStructuredReport(longMail)).toBe(false);
    expect(isStructuredReport(`# Rapport\n\n${"Tekst. ".repeat(80)}`)).toBe(true);
  });

  it("in de chat: ARIA schrijft een prompt, Uitvoeren stuurt hem rechtstreeks naar de AI (niet langs de vaste opdrachten)", async () => {
    const backend = createMockBackend();
    const ask = vi.spyOn(backend, "assistantAsk");
    const files = vi.spyOn(backend, "ariaSearchFiles");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: "Schrijf een prompt voor een productbeschrijving" } });
    fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));

    const card = await work.findByRole("figure", { name: "Prompt" }, { timeout: 8000 });
    // Een prompt met woorden als "zoek" of "open" mag nooit zelf een ARNET-handeling starten.
    fireEvent.click(within(card).getByRole("button", { name: /Bewerken/ }));
    fireEvent.change(within(card).getByLabelText("Prompt bewerken"), { target: { value: "zoek de factuur van Jansen" } });
    await waitFor(() => expect((within(card).getByRole("button", { name: "Prompt uitvoeren" }) as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(within(card).getByRole("button", { name: "Prompt uitvoeren" }));

    await waitFor(() => expect(ask).toHaveBeenCalledTimes(2), { timeout: 8000 });
    expect(ask.mock.calls[1][2]).toBe("Voer deze prompt uit:\n\nzoek de factuur van Jansen");
    expect(ask.mock.calls[1][1]).toBe(ask.mock.calls[0][1] ?? (await backend.assistantConversations("aria"))[0].id);
    expect(files).not.toHaveBeenCalled();
    await work.findByText(/In de app voert ARIA de prompt nu uit/, undefined, { timeout: 8000 });
  });
});
