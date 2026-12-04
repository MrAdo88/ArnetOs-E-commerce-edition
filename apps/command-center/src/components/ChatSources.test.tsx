import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";

afterEach(() => cleanup());

describe("Bronregel onder assistentberichten (B399, ARIA-feedback fase 5)", () => {
  it("toont een uitklapbare bronregel bij cijfers/verkoop, verbergt die bij groeten en legt details uit op 'waar komt dat vandaan?'", async () => {
    const backend = createMockBackend();

    // Directe backend-controle: groet → geen bron; omzetvraag → bronregel; "waar komt dat vandaan?" → details.
    const v1 = await backend.assistantAsk("aria", null, "Hoi");
    expect(v1.messages.at(-1)?.sources).toBeUndefined();
    expect(v1.messages.at(-1)?.model_used).toBe("demo · voorbeeldmodel");
    const v2 = await backend.assistantAsk("aria", v1.conversation.id, "Hoe gaat mijn verkoop vandaag?");
    expect(v2.messages.at(-1)?.sources?.short_line).toContain("Bron: Administratie");
    const v3 = await backend.assistantAsk("aria", v1.conversation.id, "Waar komt dat vandaan?");
    expect(v3.messages.at(-1)?.content).toContain("bronnen achter mijn vorige antwoord");
    expect(v3.messages.at(-1)?.content).toContain("Administratie");
    expect(v3.messages.at(-1)?.model_used).toBeUndefined();

    // UI-controle: uitklapbare bronregel + modelbadge zichtbaar in de chat.
    const uiBackend = createMockBackend();
    render(<App backend={uiBackend} />);
    await screen.findByText("Systeemstatus");

    const rail = screen.getByRole("region", { name: "Werkplek met ARIA" });
    const say = (text: string) => {
      const input = within(rail).getByLabelText(/Bericht aan ARIA/);
      fireEvent.change(input, { target: { value: text } });
      fireEvent.submit(input.closest("form")!);
    };

    say("Hoi");
    await within(rail).findByText(/Dit is de demo/, undefined, { timeout: 5000 });
    expect(rail.querySelector(".chat-sources")).toBeNull();
    expect(await within(rail).findByText("demo · voorbeeldmodel", undefined, { timeout: 5000 })).toBeTruthy();

    say("Hoe gaat mijn verkoop vandaag?");
    const summary = await within(rail).findByText(/Bron: Administratie/, undefined, { timeout: 5000 });
    expect(summary).toBeTruthy();
    fireEvent.click(summary);
    expect(await within(rail).findByText(/Demo-overzicht zonder echte winkelkoppeling/, undefined, { timeout: 5000 })).toBeTruthy();
  });
});
