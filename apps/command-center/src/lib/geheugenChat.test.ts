// B394 (gevraagd door ARIA zelf): geheugenvoorstellen in de chat doorlopen; de demo volgt dezelfde regels als de kern.
import { describe, expect, it } from "vitest";
import { createMockBackend } from "./api";
import {
  GEHEUGEN_CHECK_KOP,
  GEHEUGEN_LIJST_KOP,
  KOPPELINGEN_KOP,
  MARKERING_NAAM,
  koppelingenGevraagd,
  leesBesluit,
  lijktOp,
  markering,
  vraagtActies,
  vraagtGeheugenvoorstellen,
  vraagtMarkeringen,
} from "./mock";

describe("Geheugenvoorstellen in de chat (B394)", () => {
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
    // B504: een lange geplakte prompt met losse woorden "geheugen" en "voorstellen" hoort bij de AI.
    expect(vraagtGeheugenvoorstellen(`Plak deze prompt in Antigravity: ${"werk stap voor stap ".repeat(15)} verbeter het geheugen en werk de beste voorstellen uit`)).toBe(false);
    // Review: zelfde gevallen als de kern.
    expect(leesBesluit("ok, en hoe ging week 12?")).toBeNull();
    expect(leesBesluit("wis 3 niet, goed 4")).toBeNull();
    expect(leesBesluit("goed 1, later 2")).toEqual({ goed: [1], wis: [], aanpassen: [], later: [2] });
    expect(leesBesluit("pas 4 aan: verzend op vrijdag, goed verpakt in 2 dozen")).toEqual({ goed: [], wis: [], aanpassen: [[4, "verzend op vrijdag, goed verpakt in 2 dozen"]], later: [] });
    expect(leesBesluit("pas 4 aan: verzend niet op zondag")?.aanpassen).toEqual([[4, "verzend niet op zondag"]]);
    expect(lijktOp("Het maandbudget voor marketing is 1000 euro", "Het maandbudget voor marketing is 1500 euro")).toBe(false);
    expect(lijktOp("De gebruiker wil op vrijdag geen nieuwsbrieven versturen", "De gebruiker wil op vrijdag wel nieuwsbrieven versturen")).toBe(false);
    expect(vraagtGeheugenvoorstellen("onthoud dat ik geheugenvoorstellen altijd zelf goedkeur")).toBe(false);
    expect(markering("Dat was goed nieuws! Wat nu?")).toBeNull();
    expect(markering("Dat was fout van mij, ik bedoelde vorige week")).toBeNull();
    expect(vraagtActies("Is de Black Friday-actie gelukt?")).toBe(false);
    expect(koppelingenGevraagd("Hoe werkt een koppeling met Notion?")).toBe(false);
    expect(koppelingenGevraagd("Welke integraties zijn er standaard?")).toBe(false);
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

describe("Koppelingen en acties in de chat (B396, B397)", () => {
  it("herkent de vragen zoals de kern en geeft een eerlijk demo-antwoord", async () => {
    expect(koppelingenGevraagd("Controleer mijn koppelingen")).toBe(true);
    expect(koppelingenGevraagd("maak een koppeling met notion")).toBe(false);
    expect(vraagtActies("is mijn prijswijziging gelukt?")).toBe(true);
    expect(vraagtActies("hoe staan mijn transacties?")).toBe(false);
    const backend = createMockBackend();
    let v = await backend.assistantAsk("aria", null, "controleer mijn koppelingen", () => {});
    expect(v.messages[1].content.startsWith(KOPPELINGEN_KOP)).toBe(true);
    v = await backend.assistantAsk("aria", null, "hoe staan mijn acties?", () => {});
    expect(v.messages[1].content).toMatch(/^Er wachten \d+ goedkeuring\(en\) op jou/);
  });
});

describe("Antwoorden markeren (B395)", () => {
  it("herkent een markering zoals de kern", () => {
    expect(markering("dat was fout: ik vroeg iets anders")).toEqual([false, "ik vroeg iets anders"]);
    expect(markering("Goed antwoord!")).toEqual([true, ""]);
    expect(markering("Dat klopt niet, ik bedoelde vorige week")).toBeNull();
    expect(markering("dat is goed")).toBeNull();
    expect(markering("goed antwoorden geven is lastig")).toBeNull();
    expect(vraagtMarkeringen("Welke antwoorden heb ik gemarkeerd?")).toBe(true);
  });

  it("een fout gemarkeerd antwoord wordt een testgeval voor de CEO", async () => {
    const backend = createMockBackend();
    let v = await backend.assistantAsk("aria", null, "Hoe zou ik je kunnen verbeteren?", () => {});
    const id = v.conversation.id;
    v = await backend.assistantAsk("aria", id, "dat was fout.", () => {});
    expect(v.messages[v.messages.length - 1].content.startsWith("Wat had ik moeten antwoorden?")).toBe(true);
    v = await backend.assistantAsk("aria", id, "dat was fout: ik vroeg wat er aan jou moet veranderen", () => {});
    expect(v.messages[v.messages.length - 1].content.startsWith("Gemarkeerd als fout en bewaard als testgeval #")).toBe(true);
    const cases = (await backend.evalOverview("ceo")).cases.filter((c) => c.name.startsWith(MARKERING_NAAM[0]));
    expect(cases).toHaveLength(1);
    expect(cases[0].prompt).toBe("Hoe zou ik je kunnen verbeteren?");
    v = await backend.assistantAsk("aria", id, "welke antwoorden heb ik gemarkeerd?", () => {});
    expect(v.messages[v.messages.length - 1].content.startsWith("Gemarkeerde antwoorden (1 in totaal")).toBe(true);
  });
});
