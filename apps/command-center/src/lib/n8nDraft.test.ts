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
  it("weigert expliciete ontkenningen in Nederlands en Engels", () => {
    for (const text of [
      "ARIA, maak geen n8n workflow voor deze klant",
      "ARIA, maak alsjeblieft niet een n8n workflow",
      "Please don't create an n8n workflow for my team",
      "Do not build an n8n automation for my account",
      "I do not want you to create an n8n workflow",
      "Ik wil niet dat je een n8n workflow gaat bouwen"
    ]) expect(parseN8nDraftRequest(text)).toBeNull();
  });
  it("laat bevestigende opdrachten met een beperking van het workflowgedrag toe", () => {
    expect(parseN8nDraftRequest("Maak een n8n workflow die geen e-mails verstuurt")).not.toBeNull();
    expect(parseN8nDraftRequest("Create an n8n workflow that does not send emails")).not.toBeNull();
  });
});
