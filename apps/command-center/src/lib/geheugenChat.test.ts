// B390 (gevraagd door ARIA zelf): geheugenvoorstellen in de chat doorlopen; de demo volgt dezelfde regels als de kern.
import { describe, expect, it } from "vitest";
import { createMockBackend } from "./api";
import { GEHEUGEN_CHECK_KOP, GEHEUGEN_LIJST_KOP, leesBesluit, lijktOp, vraagtGeheugenvoorstellen } from "./mock";

describe("Geheugenvoorstellen in de chat (B390)", () => {
  it("leest een besluit zoals de kern", () => {
    expect(leesBesluit("goed 1 en 3, wis 2, pas 4 aan: maandbudget is €1.200, 5 later")).toEqual({
      goed: [1, 3],
      wis: [2],
      aanpassen: [[4, "maandbudget is €1.200"]],
      later: [5],
    });
    expect(leesBesluit("Pas #4 aan: maandbudget is €1.200, ook voor ads; goed #7")?.aanpassen).toEqual([[4, "maandbudget is €1.200, ook voor ads"]]);
    expect(leesBesluit("goed 1 2 later")).toEqual({ goed: [1], wis: [], aanpassen: [], later: [2] });
    expect(leesBesluit("ja")).toBeNull();
    expect(leesBesluit("hoe ging week 12?")).toBeNull();
    expect(leesBesluit("paspoort 3 aan: x")).toBeNull();
    expect(lijktOp("De gebruiker verstuurt alleen op vrijdag", "gebruiker verstuurt alleen op vrijdag.")).toBe(true);
    expect(lijktOp("De gebruiker verstuurt alleen op vrijdag", "De gebruiker rekent altijd in euro's")).toBe(false);
    expect(vraagtGeheugenvoorstellen("Loop de geheugenvoorstellen door")).toBe(true);
    expect(vraagtGeheugenvoorstellen("Waarom stapelen de geheugenvoorstellen zich op?")).toBe(false);
  });

  it("lijst, controle en pas na 'ja' uitvoeren", async () => {
    const backend = createMockBackend();
    await backend.memoryProposeStartset();
    const wacht = (await backend.memoryList(null)).filter((m) => !m.approved);
    expect(wacht.length).toBeGreaterThanOrEqual(3);
    const [a, b, c] = wacht.map((m) => m.id).sort((x, y) => x - y);

    let v = await backend.assistantAsk("aria", null, "loop de geheugenvoorstellen door", () => {});
    const id = v.conversation.id;
    expect(v.messages[1].content.startsWith(GEHEUGEN_LIJST_KOP[0])).toBe(true);
    expect(v.messages[1].content).toContain(`#${a} · Feit · gedeeld`);

    v = await backend.assistantAsk("aria", id, `goed ${a}, wis ${b}, pas ${c} aan: eigen tekst over deze regel`, () => {});
    expect(v.messages[3].content.startsWith(GEHEUGEN_CHECK_KOP[0])).toBe(true);
    expect((await backend.memoryList(null)).filter((m) => !m.approved)).toHaveLength(wacht.length);

    v = await backend.assistantAsk("aria", id, "ja", () => {});
    expect(v.messages[5].content.startsWith("Gedaan: 1 goedgekeurd, 1 gewist, 1 aangepast en goedgekeurd.")).toBe(true);
    const na = await backend.memoryList(null);
    expect(na.find((m) => m.id === a)?.approved).toBe(true);
    expect(na.find((m) => m.id === b)).toBeUndefined();
    expect(na.find((m) => m.id === c)).toMatchObject({ approved: true, content: "eigen tekst over deze regel" });
  });
});
