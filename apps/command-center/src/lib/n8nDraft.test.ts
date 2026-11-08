import { describe, expect, it } from "vitest";
import { parseN8nDraftRequest } from "./n8nDraft";

describe("ARIA naar n8n — uitsluitend voorstel", () => {
  it("herkent expliciet opdrachten, zonder uitvoering", () => {
    const r = parseN8nDraftRequest("ARIA, maak een n8n workflow die nieuwe webshopbestellingen controleert");
    expect(r?.name.startsWith("ARNET-ontwerp:")).toBe(true);
    expect(r?.purpose).toMatch(/webshopbestellingen/);
    expect(parseN8nDraftRequest("Create an n8n workflow to follow up new leads")).not.toBeNull();
  });
  it("onderschept geen gewone vragen of acties zonder n8n", () => {
    for (const text of [
      "Hoe werkt n8n en welke workflows zijn er?",
      "Leg uit hoe je een n8n workflow maakt",
      "Maak een Shopify bestelling",
      "Start n8n",
      "delete all n8n workflows",
      "Bouw een automatisering met Zapier",
      "Maak n8n workflow " + "x".repeat(1001)
    ]) expect(parseN8nDraftRequest(text)).toBeNull();
  });
});
