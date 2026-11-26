import { describe, expect, it } from "vitest";
import { classifyReply, normalize, refersBack, routeIntent, TEST_ANDERS, TEST_JA, TEST_NEE, TEST_ROUTE_OVERIG, TEST_VERWIJST, TEST_VERWIJST_NIET } from "./ariaIntent";

describe("ARIA begrijpt ja en nee in context (B211)", () => {
  it("ja, nee en twijfel in drie talen (zelfde zinnen als intentie.rs)", () => {
    for (const t of TEST_JA) expect(classifyReply(t), t).toBe("ja");
    for (const t of TEST_NEE) expect(classifyReply(t), t).toBe("nee");
    for (const t of TEST_ANDERS) expect(classifyReply(t), t).toBe("anders");
  });
  it("schrijfwijzen worden gelijkgetrokken", () => {
    expect(normalize("Oké!!  Doe   maar.")).toBe("ok doe maar");
    expect(normalize("Jaaaa")).toBe("ja");
    expect(normalize("Neeee")).toBe("nee");
    expect(normalize("Yeah")).toBe("yes");
  });
  it("gedeelde wegwijzer (B240/B245, gelijk aan intentie::route)", () => {
    expect(routeIntent("Wie doet wat in mijn team?")).toEqual({ kind: "wie_doet_wat" });
    expect(routeIntent("Hoe ging de verkoop deze week?")).toEqual({ kind: "data_vraag", onderwerp: "verkoop", periode: "week" });
    expect(routeIntent("Welke facturen zijn te laat?")).toEqual({ kind: "data_vraag", onderwerp: "facturen", periode: "week" });
    expect(routeIntent("Wat staat er vandaag in het logboek?")).toEqual({ kind: "data_vraag", onderwerp: "logboek", periode: "vandaag" });
    expect(routeIntent("How were sales this month?")).toEqual({ kind: "data_vraag", onderwerp: "verkoop", periode: "maand" });
    expect(routeIntent("Hoeveel goedkeuringen wachten er?")).toEqual({ kind: "data_vraag", onderwerp: "goedkeuringen", periode: "week" });
    expect(routeIntent("Welke automatiseringen lopen er?")).toEqual({ kind: "data_vraag", onderwerp: "automatiseringen", periode: "week" });
    expect(routeIntent("Staan mijn automatische routines aan?")).toEqual({ kind: "data_vraag", onderwerp: "automatiseringen", periode: "week" });
    expect(routeIntent("Hoe staat de voorraadsync ervoor?")).toEqual({ kind: "data_vraag", onderwerp: "automatiseringen", periode: "week" });
    expect(routeIntent("Which automations are running?")).toEqual({ kind: "data_vraag", onderwerp: "automatiseringen", periode: "week" });
    for (const t of TEST_ROUTE_OVERIG) expect(routeIntent(t), t).toEqual({ kind: "overig" });
  });
  it("vervolgzin verwijst terug naar het gesprek (B320, zelfde zinnen als intentie::verwijst_terug)", () => {
    for (const t of TEST_VERWIJST) expect(refersBack(t), t).toBe(true);
    for (const t of TEST_VERWIJST_NIET) expect(refersBack(t), t).toBe(false);
  });
});
