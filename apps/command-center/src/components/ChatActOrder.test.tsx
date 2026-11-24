// B277: een ARIA-handeling ("Gelukt"/"Done") staat in het gesprek waar hij gebeurde, niet vast onderaan.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(() => cleanup());

describe("Volgorde van handelingen in de chat (B277)", () => {
  it("een nieuw bericht komt ónder een eerdere handeling, niet erboven", async () => {
    render(<App backend={createMockBackend()} />);
    await screen.findByText("Systeemstatus");
    const work = within(await screen.findByRole("region", { name: "Werkplek met ARIA" }));
    const say = (t: string) => {
      fireEvent.change(work.getByLabelText(/^Bericht aan/), { target: { value: t } });
      fireEvent.click(work.getByRole("button", { name: "Bericht versturen" }));
    };
    say("Hoe ging de verkoop?");
    await work.findByText(/In de app reken ik je verkoop uit/, undefined, { timeout: 5000 });
    say("wat kun je");
    const act = await work.findByText("wat kun je");
    say("Bedankt, en hoe staat de omzet?");
    const later = await work.findByText("Bedankt, en hoe staat de omzet?", undefined, { timeout: 5000 });
    // De latere vraag staat in het document ná de handeling.
    expect(act.compareDocumentPosition(later) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // En na het antwoord daarop staat de handeling nog steeds niet onderaan.
    await work.findAllByText(/In de app reken ik je verkoop uit/, undefined, { timeout: 5000 });
    const bubbles = Array.from(document.querySelectorAll(".chat-msg"));
    expect(bubbles[bubbles.length - 1].querySelector(".aria-act")).toBeNull();
  });
});
