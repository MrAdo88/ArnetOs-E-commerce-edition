// B434/B435: directe 0-token ARIA-chatoverzichten voor verlopen regels, facturen, offertes en klantvragen.
import { describe, expect, it } from "vitest";
import { createMockBackend, vraagtOpenKlantvragen, vraagtOpenstaandeFacturen, vraagtOpenstaandeOffertes, vraagtVerlopenRegels } from "./mock";

function daysAgo(days: number): string {
  const d = new Date(Date.now() - days * 86_400_000);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

describe("B434: 0-token ARIA-chatoverzichten voor verlopen regels en openstaande facturen", () => {
  it("herkent vragen over verlopen regels zonder valse positieven en antwoordt uit geheugen", async () => {
    expect(vraagtVerlopenRegels("Welke regels zijn verlopen?")).toBe(true);
    expect(vraagtVerlopenRegels("Zijn er verlopen regels?")).toBe(true);
    expect(vraagtVerlopenRegels("Which rules are expired?")).toBe(true);
    expect(vraagtVerlopenRegels("Hoe werkt een verlopen regel?")).toBe(false);
    expect(vraagtVerlopenRegels("Wat zijn de btw-tarieven?")).toBe(false);

    const backend = createMockBackend();
    const empty = await backend.assistantAsk("aria", null, "Welke regels zijn verlopen?");
    expect(empty.messages.at(-1)?.content).toContain("nog geen goedgekeurde regels");

    await backend.memoryAdd({
      agent_id: null,
      kind: "feit",
      project: "",
      title: "Btw-tarieven NL",
      content: "Samenvatting",
      source: "https://www.belastingdienst.nl/btw",
      checked_at: daysAgo(120),
    });
    const nl = await backend.assistantAsk("aria", null, "Welke regels zijn verlopen?");
    expect(nl.messages.at(-1)?.content).toContain("Btw-tarieven NL");
    expect(nl.messages.at(-1)?.content).toContain("langer dan 90 dagen");

    const en = await backend.assistantAsk("aria", null, "Which rules are expired?");
    expect(en.messages.at(-1)?.content).toContain("Expired rules");
    expect(en.messages.at(-1)?.content).toContain("Btw-tarieven NL");
  });

  it("herkent vragen over openstaande/te late facturen zonder valse positieven", async () => {
    expect(vraagtOpenstaandeFacturen("Welke facturen zijn te laat?")).toBe(true);
    expect(vraagtOpenstaandeFacturen("Toon mijn openstaande facturen")).toBe(true);
    expect(vraagtOpenstaandeFacturen("Which invoices are overdue?")).toBe(true);
    expect(vraagtOpenstaandeFacturen("Maak een factuur voor Jansen")).toBe(false);
    expect(vraagtOpenstaandeFacturen("Wat moet er op een factuur staan?")).toBe(false);
    expect(vraagtOpenstaandeFacturen("Stuur een herinnering naar Jansen")).toBe(false);

    const backend = createMockBackend();
    const none = await backend.assistantAsk("aria", null, "Welke facturen zijn te laat?");
    expect(none.messages.at(-1)?.content).toContain("geen verstuurde facturen meer open");

    await backend.invoiceCreate({
      customer_name: "Bakkerij De Zon",
      customer_email: "factuur@dezon.nl",
      customer_address: "Hoofdstraat 1",
      notes: "",
      lines: [{ description: "Advies", quantity: 1, unit_cents: 10000, vat_code: "hoog" }],
      customer_vat_id: "",
    });
    const withDraft = await backend.assistantAsk("aria", null, "Toon mijn openstaande facturen");
    expect(withDraft.messages.at(-1)?.content).toContain("1 concept");
  });

  it("B435: herkent vragen over openstaande/verlopen offertes en open klantvragen zonder valse positieven", async () => {
    expect(vraagtOpenstaandeOffertes("Welke offertes staan nog open?")).toBe(true);
    expect(vraagtOpenstaandeOffertes("Zijn er verlopen offertes?")).toBe(true);
    expect(vraagtOpenstaandeOffertes("Which quotes are expired?")).toBe(true);
    expect(vraagtOpenstaandeOffertes("Maak een offerte voor Van Dijk")).toBe(false);
    expect(vraagtOpenstaandeOffertes("Wat moet er op een offerte staan?")).toBe(false);

    expect(vraagtOpenKlantvragen("Zijn er open klantvragen?")).toBe(true);
    expect(vraagtOpenKlantvragen("Show customer questions")).toBe(true);
    expect(vraagtOpenKlantvragen("Schrijf een antwoord op een klantvraag")).toBe(false);
    expect(vraagtOpenKlantvragen("Hoe werkt klantenservice?")).toBe(false);

    const backend = createMockBackend();
    const noQuotes = await backend.assistantAsk("aria", null, "Welke offertes staan nog open?");
    expect(noQuotes.messages.at(-1)?.content).toContain("geen verstuurde offertes open");

    const rel = await backend.relationCreate({
      kind: "klant",
      name: "Van Dijk Advies",
      contact: "Anna",
      email: "anna@vandijk.nl",
      phone: "",
      address: "Kerkstraat 1",
      kvk: "",
      vat_id: "",
      iban: "",
      payment_days: 14,
      notes: "",
    });
    const q = await backend.quoteCreate({
      relation_id: rel.id,
      title: "Webshop bouw",
      intro: "",
      valid_days: 30,
      lines: [{ description: "Ontwerp", quantity: 1, unit_cents: 100000, vat_code: "hoog" }],
    });
    await backend.quoteStatus(q.id, "verstuurd");
    const openQuotes = await backend.assistantAsk("aria", null, "Welke offertes staan nog open?");
    expect(openQuotes.messages.at(-1)?.content).toContain("Van Dijk Advies");
    expect(openQuotes.messages.at(-1)?.content).toContain(q.number);

    const noSupport = await backend.assistantAsk("aria", null, "Zijn er open klantvragen?");
    expect(noSupport.messages.at(-1)?.content).toContain("geen open klantvragen");
  });
});
