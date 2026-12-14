// B434/B435/B457/B461/B481/B487/B490/B491/B498: directe 0-token ARIA-chatoverzichten voor verlopen regels, facturen, offertes, klantvragen, btw, uren, inkoop, bank, dropshipping, contentkalender, livestreams, Mijn Taken en automatiseringen.
import { describe, expect, it } from "vitest";
import {
  createMockBackend,
  vraagtAutomatiseringen,
  vraagtBankOverzicht,
  vraagtBtwOverzicht,
  vraagtContentkalender,
  vraagtDropshippingOverzicht,
  vraagtInkoopfacturen,
  vraagtLivestreams,
  vraagtOpenKlantvragen,
  vraagtOpenstaandeFacturen,
  vraagtOpenstaandeOffertes,
  vraagtTakenlijst,
  vraagtUrenOverzicht,
  vraagtVerlopenRegels,
} from "./mock";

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

  it("B457: herkent vragen over btw-overzicht en uren zonder valse positieven op algemene belasting- of tariefvragen", async () => {
    expect(vraagtBtwOverzicht("Hoe staat mijn btw dit kwartaal?")).toBe(true);
    expect(vraagtBtwOverzicht("Toon mijn btw-overzicht")).toBe(true);
    expect(vraagtBtwOverzicht("What is my VAT overview?")).toBe(true);
    expect(vraagtBtwOverzicht("Hoeveel btw betaal ik in Nederland op kleding?")).toBe(false);
    expect(vraagtBtwOverzicht("Wat is het btw-tarief op boeken?")).toBe(false);
    expect(vraagtBtwOverzicht("Bereken 21% btw op €49,95")).toBe(false);

    expect(vraagtUrenOverzicht("Hoeveel uren heb ik deze week gewerkt?")).toBe(true);
    expect(vraagtUrenOverzicht("Welke uren zijn nog niet gefactureerd?")).toBe(true);
    expect(vraagtUrenOverzicht("Show my unbilled hours")).toBe(true);
    expect(vraagtUrenOverzicht("Hoe bereken ik mijn uurtarief?")).toBe(false);
    expect(vraagtUrenOverzicht("Start timer voor Molen")).toBe(false);

    const backend = createMockBackend();
    const emptyVat = await backend.assistantAsk("aria", null, "Hoe staat mijn btw dit kwartaal?");
    expect(emptyVat.messages.at(-1)?.content).toContain("nog geen boekingen");

    await backend.bookkeepingAdd({
      day: daysAgo(0),
      kind: "inkomst",
      category: "Verkoop",
      description: "Webshop bestelling",
      gross_cents: 12100,
      vat_code: "hoog",
    });
    const filledVat = await backend.assistantAsk("aria", null, "Toon mijn btw-overzicht");
    expect(filledVat.messages.at(-1)?.content).toMatch(/Saldo te betalen:\*\* €\s?21,00/);

    await backend.hoursAdd({
      day: daysAgo(0),
      client: "Molen Studio",
      project: "Website",
      description: "Bouw",
      minutes: 120,
      rate_cents: 8500,
    });
    const hours = await backend.assistantAsk("aria", null, "Welke uren zijn nog niet gefactureerd?");
    expect(hours.messages.at(-1)?.content).toContain("Molen Studio");
    expect(hours.messages.at(-1)?.content).toMatch(/€\s?170,00/);

    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).toMatch(/Nog niet gefactureerde uren: €\s?170,00/);
  });

  it("B461: herkent vragen over inkoopfacturen en bankoverzicht zonder valse positieven", async () => {
    expect(vraagtInkoopfacturen("Welke inkoopfacturen zijn te laat?")).toBe(true);
    expect(vraagtInkoopfacturen("Welke inkoopfacturen moet ik betalen?")).toBe(true);
    expect(vraagtInkoopfacturen("Which bills are overdue?")).toBe(true);
    expect(vraagtInkoopfacturen("Betaal de inkoopfactuur van Kantoorhuis")).toBe(false);
    expect(vraagtInkoopfacturen("Wat zijn inkoopfacturen?")).toBe(false);
    expect(vraagtOpenstaandeFacturen("Welke inkoopfacturen zijn te laat?")).toBe(false);

    expect(vraagtBankOverzicht("Hoe staat mijn bank?")).toBe(true);
    expect(vraagtBankOverzicht("Zijn er onverwerkte bankmutaties?")).toBe(true);
    expect(vraagtBankOverzicht("Show my bank overview")).toBe(true);
    expect(vraagtBankOverzicht("Importeer bankafschrift van ING")).toBe(false);
    expect(vraagtBankOverzicht("Maak 100 euro over via de bank")).toBe(false);

    const backend = createMockBackend();
    const emptyPurchases = await backend.assistantAsk("aria", null, "Welke inkoopfacturen zijn te laat?");
    expect(emptyPurchases.messages.at(-1)?.content).toContain("geen onbetaalde inkoopfacturen");

    const sup = await backend.relationCreate({
      kind: "leverancier",
      name: "Kantoorhuis & Co",
      contact: "",
      email: "factuur@kantoorhuis.nl",
      phone: "",
      address: "Werkstraat 1",
      kvk: "",
      vat_id: "",
      iban: "NL20INGB0001234567",
      payment_days: 14,
      notes: "",
    });
    await backend.purchaseCreate({
      relation_id: sup.id,
      number: "KH-501",
      invoice_date: daysAgo(30),
      due_date: daysAgo(5),
      description: "Papier",
      lines: [{ description: "Dozen", category: "Inkoop", net_cents: 10000, vat_code: "hoog", vat_cents: null }],
    });
    const filledPurchases = await backend.assistantAsk("aria", null, "Welke inkoopfacturen zijn te laat?");
    expect(filledPurchases.messages.at(-1)?.content).toContain("Kantoorhuis & Co");
    expect(filledPurchases.messages.at(-1)?.content).toContain("KH-501");
    expect(filledPurchases.messages.at(-1)?.content).toContain("ARNET betaalt inkoopfacturen nooit zelf");

    const emptyBank = await backend.assistantAsk("aria", null, "Hoe staat mijn bank?");
    expect(emptyBank.messages.at(-1)?.content).toContain("nog geen bankafschriften");

    const csv =
      `"Datum";"Naam / Omschrijving";"Rekening";"Tegenrekening";"Code";"Af Bij";"Bedrag (EUR)";"Mutatiesoort";"Mededelingen";"Saldo na mutatie";"Tag"\n` +
      `"20261021";"Klant X";"NL69INGB0123456789";"NL02RABO0123456789";"OV";"Bij";"100,00";"Overschrijving";"Betaling";"1.000,00";""\n` +
      `"20261022";"KPN";"NL69INGB0123456789";"NL25ABNA0123456789";"IC";"Af";"45,00";"Incasso";"Telefoon";"955,00";""\n`;
    await backend.bankImport(btoa(csv));
    const filledBank = await backend.assistantAsk("aria", null, "Zijn er onverwerkte bankmutaties?");
    expect(filledBank.messages.at(-1)?.content).toContain("NL69INGB0123456789");
    expect(filledBank.messages.at(-1)?.content).toContain("2 (1 bij, 1 af)");

    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).toContain("Te late inkoopfacturen: 1");
    expect(briefing.text).toContain("Onverwerkte bankmutaties: 2 (1 bij, 1 af)");
  });

  it("B481: herkent vragen over dropshipping-overzicht en toont bestellingen, marges en briefing zonder valse positieven", async () => {
    expect(vraagtDropshippingOverzicht("Hoe staat mijn dropshipping?")).toBe(true);
    expect(vraagtDropshippingOverzicht("Welke bestellingen moet ik nog bestellen?")).toBe(true);
    expect(vraagtDropshippingOverzicht("Welke producten hebben een lage marge?")).toBe(true);
    expect(vraagtDropshippingOverzicht("Show my dropshipping overview")).toBe(true);
    expect(vraagtDropshippingOverzicht("Bestel bij AliExpress voor #1004")).toBe(false);
    expect(vraagtDropshippingOverzicht("Zoek een leverancier voor hoesjes")).toBe(false);
    expect(vraagtDropshippingOverzicht("Wat is dropshipping?")).toBe(false);

    const backend = createMockBackend();
    const unsynced = await backend.assistantAsk("aria", null, "Hoe staat mijn dropshipping?");
    expect(unsynced.messages.at(-1)?.content).toContain("nog niet gesynchroniseerd");

    const s = await backend.getSettings();
    await backend.saveSettings({ ...s, shopify_shop: "testwinkel.myshopify.com" });
    await backend.shopifySyncNow();
    await backend.financeSetCost("1", 1900);
    await backend.dropshipSetSupplier("1", {
      supplier: "AliExpress",
      url: "https://aliexpress.com/item/1",
      shipping_cents: 250,
      lead_days: 7,
    });

    const synced = await backend.assistantAsk("aria", null, "Hoe staat mijn dropshipping?");
    expect(synced.messages.at(-1)?.content).toContain("#1004");
    expect(synced.messages.at(-1)?.content).toContain("Bamboe telefoonhoes");
    expect(synced.messages.at(-1)?.content).toContain("ARNET bestelt nooit zelf bij leveranciers");

    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).toContain("Dropshipping-bestellingen: 1 open");
    expect(briefing.text).toContain("Dropshipping marge-aandacht: 1 product(en) (Bamboe telefoonhoes)");
  });

  it("B487: herkent vragen over contentkalender en toont weekoverzicht en briefing zonder valse positieven", async () => {
    expect(vraagtContentkalender("Wat staat er op mijn contentkalender?")).toBe(true);
    expect(vraagtContentkalender("Welke posts staan er gepland?")).toBe(true);
    expect(vraagtContentkalender("Wat moet ik vandaag posten?")).toBe(true);
    expect(vraagtContentkalender("Show my content calendar")).toBe(true);
    expect(vraagtContentkalender("Maak een contentkalender voor volgende week")).toBe(false);
    expect(vraagtContentkalender("Schrijf een Instagram post over koffie")).toBe(false);
    expect(vraagtContentkalender("Plan elke vrijdag een post")).toBe(false);

    const backend = createMockBackend();
    const empty = await backend.assistantAsk("aria", null, "Wat staat er op mijn contentkalender?");
    expect(empty.messages.at(-1)?.content).toContain("nog geen posts in je contentkalender");

    const today = daysAgo(0);
    await backend.contentMake(today, "winteractie", "vaste klanten", ["instagram"]);

    const filled = await backend.assistantAsk("aria", null, "Wat moet ik vandaag posten?");
    expect(filled.messages.at(-1)?.content).toContain("Instagram");
    expect(filled.messages.at(-1)?.content).toContain("winteractie");
    expect(filled.messages.at(-1)?.content).toContain("ARNET plaatst nooit zelf op social media");

    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).toContain("Contentkalender deze week: 1 voor vandaag (Instagram)");
  });

  it("B490: herkent vragen over geplande livestreams en toont checklist en briefing zonder valse positieven", async () => {
    expect(vraagtLivestreams("Wanneer is mijn volgende livestream?")).toBe(true);
    expect(vraagtLivestreams("Welke livestreams staan gepland?")).toBe(true);
    expect(vraagtLivestreams("Show my upcoming streams")).toBe(true);
    expect(vraagtLivestreams("Plan een livestream voor vrijdag")).toBe(false);
    expect(vraagtLivestreams("Start OBS voor mijn stream")).toBe(false);
    expect(vraagtLivestreams("Hoe werkt een livestream?")).toBe(false);

    const backend = createMockBackend();
    const empty = await backend.assistantAsk("aria", null, "Wanneer is mijn volgende livestream?");
    expect(empty.messages.at(-1)?.content).toContain("geen livestreams gepland");

    const future = new Date(Date.now() + 3 * 3_600_000).toISOString();
    await backend.streamPlan({
      title: "Productlancering Live",
      platform: "youtube",
      starts_at: future,
      duration_mins: 60,
      notes: "",
    });

    const filled = await backend.assistantAsk("aria", null, "Welke livestreams staan gepland?");
    expect(filled.messages.at(-1)?.content).toContain("Productlancering Live");
    expect(filled.messages.at(-1)?.content).toContain("checklistpunten open");
    expect(filled.messages.at(-1)?.content).toContain("ARNET start nooit zelf een livestream");

    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).toContain("Geplande livestreams: 1 (Productlancering Live");
  });

  it("B491: herkent vragen over Mijn Taken en toont overzicht en briefing zonder agent-taken of schrijfopdrachten te kapen", async () => {
    expect(vraagtTakenlijst("Wat staat er op mijn takenlijst?")).toBe(true);
    expect(vraagtTakenlijst("Toon mijn to-do lijst")).toBe(true);
    expect(vraagtTakenlijst("Welke eigen taken heb ik?")).toBe(true);
    expect(vraagtTakenlijst("Show my to-do list")).toBe(true);
    expect(vraagtTakenlijst("mijn taken")).toBe(true);
    expect(vraagtTakenlijst("Hoe staan mijn facturen en taken?")).toBe(false);
    expect(vraagtTakenlijst("Welke taken doet mijn team?")).toBe(false);
    expect(vraagtTakenlijst("Voeg leverancier bellen toe aan mijn takenlijst")).toBe(false);
    expect(vraagtTakenlijst("Vink mijn taak af")).toBe(false);
    expect(vraagtTakenlijst("Hoe werkt een takenlijst?")).toBe(false);

    const emptyBackend = createMockBackend("e-commerce", { newUser: true });
    const empty = await emptyBackend.assistantAsk("aria", null, "Wat staat er op mijn takenlijst?");
    expect(empty.messages.at(-1)?.content).toContain("geen open taken");

    await emptyBackend.todoAdd("Leverancier bellen", daysAgo(2));
    await emptyBackend.todoAdd("Facturen nalopen", daysAgo(0));
    await emptyBackend.todoAdd("Ideeën bundelen", null);

    const filled = await emptyBackend.assistantAsk("aria", null, "Wat staat er op mijn takenlijst?");
    expect(filled.messages.at(-1)?.content).toContain("Te laat (1)");
    expect(filled.messages.at(-1)?.content).toContain("Leverancier bellen");
    expect(filled.messages.at(-1)?.content).toContain("Voor vandaag (1)");
    expect(filled.messages.at(-1)?.content).toContain("Facturen nalopen");
    expect(filled.messages.at(-1)?.content).toContain("Zonder datum (1)");
    expect(filled.messages.at(-1)?.content).toContain("ARNET vinkt nooit zelf je eigen taken af");

    const en = await emptyBackend.assistantAsk("aria", null, "Show my to-do list");
    expect(en.messages.at(-1)?.content).toContain("My Tasks (3 open, read-only)");
    expect(en.messages.at(-1)?.content).toContain("Overdue (1)");

    const briefing = await emptyBackend.briefingRefreshNow();
    expect(briefing.text).toContain("Eigen taken (Mijn Taken): 1 te laat, 1 voor vandaag (Leverancier bellen, Facturen nalopen)");
  });

  it("B498: herkent vragen over automatiseringen en routines en toont gedeeld overzicht en briefing zonder aanmaak- of suggestievragen te kapen", async () => {
    expect(vraagtAutomatiseringen("Welke automatiseringen lopen er?")).toBe(true);
    expect(vraagtAutomatiseringen("Zijn er geblokkeerde automatiseringen?")).toBe(true);
    expect(vraagtAutomatiseringen("Staan mijn automatische routines aan?")).toBe(true);
    expect(vraagtAutomatiseringen("Show my automations")).toBe(true);
    expect(vraagtAutomatiseringen("Maak een automatisering die elke ochtend om 8 uur mijn bestellingen controleert")).toBe(false);
    expect(vraagtAutomatiseringen("Welke taken kan ik automatiseren?")).toBe(false);
    expect(vraagtAutomatiseringen("Pauzeer mijn automatisering")).toBe(false);
    expect(vraagtAutomatiseringen("Wat deed je zelf vandaag?")).toBe(false);
    expect(vraagtAutomatiseringen("Hoe werkt een automatisering?")).toBe(false);

    const backend = createMockBackend();
    const empty = await backend.assistantAsk("aria", null, "Welke automatiseringen lopen er?");
    expect(empty.messages.at(-1)?.content).toContain("Geen geplande automatiseringen ingesteld.");

    const a = await backend.automationCreate({
      title: "Dagelijkse voorraadcheck",
      instruction: "Controleer lage voorraad",
      agent_id: "ceo",
      schedule: { kind: "werkdagen", time: "08:00", days: [1], day_of_month: 1, date: "" },
      timezone: "Europe/Amsterdam",
      catch_up: "een_keer",
      max_cost_cents: null,
      concept: { soort: "", aan: "", app: "" },
    });
    const filled = await backend.assistantAsk("aria", null, "Toon mijn automatiseringen");
    expect(filled.messages.at(-1)?.content).toContain("1 automatisering(en) (1 actief, 0 gepauzeerd, 0 geblokkeerd)");
    expect(filled.messages.at(-1)?.content).toContain("Dagelijkse voorraadcheck");

    await backend.automationSetStatus(a.id, "gepauzeerd");
    const paused = await backend.assistantAsk("aria", null, "Welke automatiseringen lopen er?");
    expect(paused.messages.at(-1)?.content).toContain("1 automatisering(en) (0 actief, 1 gepauzeerd, 0 geblokkeerd)");

    const briefing = await backend.briefingRefreshNow();
    expect(briefing.text).not.toContain("Automatiseringen met aandachtspunt");
  });
});
