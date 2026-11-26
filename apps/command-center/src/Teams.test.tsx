// Persoonlijke teams fase C–E (B100): wizard, account, talen en Mijn team — tegen de demo-backend.
// De echte regels (geen duplicaten, rechten, workspaces) zijn ook in de Rust-kern getest.
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "./App";
import { createMockBackend } from "./lib/api";
import { translate, translateError } from "./i18n";
import { nl } from "./i18n/nl";
import { en } from "./i18n/en";
import { ar } from "./i18n/ar";

afterEach(() => {
  cleanup();
  localStorage.clear();
  document.documentElement.dir = "ltr";
  document.documentElement.lang = "nl";
});

const wizard = async (name = "Welkom bij ARNET") => within(await screen.findByRole("dialog", { name }));
const next = (w: ReturnType<typeof within>, label = "Verder") => fireEvent.click(w.getByRole("button", { name: label }));

async function withAccount(providers: ("google" | "github" | "apple")[] = []) {
  const backend = createMockBackend("e-commerce", { newUser: true, authProviders: providers });
  const s = await backend.getSettings();
  await backend.patchSettings({ supabase_url: "https://arnet.supabase.co", revision: s.revision ?? "" });
  await backend.setSecret("supabase_anon_key", "publiek");
  return backend;
}

describe("Persoonlijke teams (B100)", () => {
  it("vertalingen: elke sleutel in alle drie de talen, met dezelfde invulplekken", () => {
    for (const dict of [en, ar]) {
      expect(Object.keys(dict).sort()).toEqual(Object.keys(nl).sort());
      for (const k of Object.keys(nl) as (keyof typeof nl)[]) {
        const vars = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort().join();
        expect(vars(dict[k]), k).toBe(vars(nl[k]));
        expect(dict[k].trim().length, k).toBeGreaterThan(0);
      }
    }
    expect(translate("ar", "common.step", { n: 2, total: 7 })).toBe("الخطوة 2 من 7");
    expect(translateError("en", "Inloggen met Google is geannuleerd. Er is niets veranderd")).toBe("Signing in with Google was cancelled. Nothing has changed");
    expect(translateError("nl", "Iets onbekends")).toBe("Iets onbekends");
  });

  it("wizard: Verder neemt het getoonde teamvoorstel over, zonder aparte klik (klanttest UX-003)", async () => {
    const backend = createMockBackend("e-commerce", { newUser: true });
    render(<App backend={backend} />);
    let w = await wizard();
    fireEvent.click(w.getByLabelText(/Nederlands/));
    // B260 (UX-001): zonder ingesteld account is er geen lege stap "Account"; Verder gaat naar het bedrijf.
    next(w);
    fireEvent.change(await w.findByLabelText("Hoe heet je bedrijf of project?"), { target: { value: "Nova Commerce" } });
    fireEvent.click(w.getByLabelText("Webshop / e-commerce"));
    next(w);
    fireEvent.click(await w.findByLabelText("Meer verkopen"));
    next(w);
    w = await wizard();
    fireEvent.click(await w.findByLabelText(/Stel een team voor mij samen/));
    // Het voorstel staat in beeld; de klant tikt meteen op Verder.
    await w.findByRole("button", { name: "Gebruik dit voorstel" });
    next(w);
    expect(await w.findByLabelText(/Later instellen/)).toBeTruthy();
    expect(w.queryByText(/Kies minstens één agent/)).toBeNull();
    next(w);
    expect(await w.findByText("Klaar om te starten?")).toBeTruthy();
    expect(w.getByText(/ARIA \+ \d+ specialist/)).toBeTruthy();
  });

  it("nieuwe gebruiker: registreert met e-mail, stelt een eigen team samen en start zonder duplicaten (scenario 1, 5, 6, 12)", async () => {
    const backend = await withAccount();
    render(<App backend={backend} />);
    let w = await wizard();
    // 1. Taal (voorstel = taal van de computer; jsdom: Engels → we kiezen zelf Nederlands)
    fireEvent.click(w.getByLabelText(/Nederlands/));
    next(w);
    // 2. Account: registreren met e-mail → bevestigingsmail
    fireEvent.click(await w.findByRole("tab", { name: "Registreren" }));
    expect(w.getByText(/Inloggen met Apple, Google of GitHub staat nog niet aan/)).toBeTruthy();
    fireEvent.change(w.getByLabelText("E-mailadres"), { target: { value: "sanne@groenetanden.nl" } });
    fireEvent.change(w.getByLabelText("Wachtwoord"), { target: { value: "lang-genoeg-1" } });
    fireEvent.click(w.getByRole("button", { name: "Registreren" }));
    expect(await w.findByText(/Kijk in je mail \(sanne@groenetanden.nl\)/)).toBeTruthy();
    next(w);
    // 3. Bedrijf (verplicht: naam)
    await w.findByLabelText("Hoe heet je bedrijf of project?");
    next(w);
    expect(await w.findByRole("alert")).toBeTruthy();
    fireEvent.change(w.getByLabelText("Hoe heet je bedrijf of project?"), { target: { value: "Groene Tanden" } });
    fireEvent.click(w.getByLabelText("Webshop / e-commerce"));
    next(w);
    // 4. Doelen
    fireEvent.click(await w.findByLabelText("Marketing en advertenties"));
    next(w);
    // 5. Team: zelf samenstellen, marketing twee keer met eigen namen
    w = await wizard();
    fireEvent.click(await w.findByLabelText(/Stel zelf mijn team samen/));
    fireEvent.change(w.getByLabelText("Rol toevoegen"), { target: { value: "marketing" } });
    fireEvent.click(w.getByRole("button", { name: /^Toevoegen/ }));
    fireEvent.click(w.getByRole("button", { name: /Nog een Marketing/ }));
    fireEvent.change(w.getByLabelText("Naam s1"), { target: { value: "Mila" } });
    fireEvent.change(w.getByLabelText("Specialisme s1"), { target: { value: "Advertenties" } });
    fireEvent.change(w.getByLabelText("Naam s2"), { target: { value: "Sam" } });
    fireEvent.change(w.getByLabelText("Specialisme s2"), { target: { value: "SEO" } });
    expect(w.getByText(/Daarnaast kies je 2 specialist/)).toBeTruthy();
    next(w);
    // 6. AI en koppelingen: later; één automatisering aanvinken
    fireEvent.click(await w.findByLabelText(/Later instellen/));
    expect(w.getByText("Instagram/Facebook (alleen nodig om te plaatsen)")).toBeTruthy();
    fireEvent.click(await w.findByLabelText("Contentplanning voor de week"));
    // Werkwijze en meldingen (B113): standaard "Gewoon" en geld altijd vragen; wij kiezen voorzichtig.
    expect((w.getByLabelText(/^Gewoon/) as HTMLInputElement).checked).toBe(true);
    expect((w.getByLabelText(/Bij geld altijd eerst mij vragen/) as HTMLInputElement).checked).toBe(true);
    fireEvent.click(w.getByLabelText(/^Voorzichtig/));
    fireEvent.click(w.getByLabelText(/^Alleen belangrijk/));
    fireEvent.click(w.getByLabelText(/Geen meldingen 's nachts/));
    next(w);
    // 7. Controleren en starten
    expect(await w.findByText("Klaar om te starten?")).toBeTruthy();
    expect(w.getByText(/Voorzichtig · Geld: altijd eerst vragen · Alleen belangrijk · Geen meldingen 's nachts/)).toBeTruthy();
    expect(w.getByText(/Mila \(Marketing\), Sam \(Marketing\)/)).toBeTruthy();
    fireEvent.click(w.getByRole("button", { name: "Start mijn team" }));
    w = await wizard();
    expect(await w.findByText("Je team staat klaar", {}, { timeout: 5000 })).toBeTruthy();
    expect(w.getByText(/Je team van 2 specialist\(en\) staat klaar: Mila, Sam/)).toBeTruthy();

    // Twee marketingagents, onafhankelijk; het team toont alleen het gekozen team (+ coördinator).
    const list = await backend.listAgents();
    expect(list.map((a) => a.name).sort()).toEqual(["CEO", "Mila", "Sam"]);
    expect(list.find((a) => a.name === "Sam")!.specialism).toBe("SEO");
    expect(list.find((a) => a.name === "Mila")!.specialism).toBe("Advertenties");
    // Nog eens afronden (dubbele klik / netwerkfout): niets dubbel.
    const st = await backend.onboardingLoad();
    await backend.onboardingFinish(st.draft);
    expect((await backend.listAgents()).length).toBe(3);
    expect((await backend.automationsList()).length).toBe(1);
    const s = await backend.getSettings();
    expect([s.welcome_done, s.company_name]).toEqual([true, "Groene Tanden"]);
    // Werkwijze toegepast op het gekozen team; meldingen en stille uren ingesteld.
    for (const a of list.filter((x) => x.name !== "CEO")) {
      expect((await backend.agentSettings(a.id)).stored.config.autonomy, a.name).toBe(1);
      expect(a.auto_limit_cents, a.name).toBe(0);
    }
    expect([s.notify_desktop, s.notify_approvals, s.notify_budget, s.notify_sales, s.quiet_from, s.quiet_until]).toEqual([true, true, true, false, 22, 7]);
  });

  it("onderbroken wizard gaat verder waar je was (scenario 4)", async () => {
    const backend = createMockBackend("e-commerce", { newUser: true });
    const { unmount } = render(<App backend={backend} />);
    let w = await wizard();
    fireEvent.click(w.getByLabelText(/Nederlands/));
    next(w);
    // B260 (UX-001): de stap "Account" wordt overgeslagen zolang het account niet is ingesteld.
    const name = (await w.findByLabelText("Hoe heet je bedrijf of project?")) as HTMLInputElement;
    expect(w.queryByText(/nog niet ingesteld op deze computer/)).toBeNull();
    expect(w.getByText(/Stap 2 van 6/)).toBeTruthy();
    // B260 (UX-002): leeg laten zet de melding bij het veld en de cursor erin.
    fireEvent.change(name, { target: { value: "" } });
    next(w);
    expect((await w.findByRole("alert")).textContent).toBe("Vul de naam van je bedrijf of project in");
    expect(name.getAttribute("aria-invalid")).toBe("true");
    expect(document.activeElement).toBe(name);
    expect(name.closest("label")?.contains(w.getByRole("alert"))).toBe(true);
    fireEvent.change(name, { target: { value: "Studio Noor" } });
    expect(w.queryByRole("alert")).toBeNull();
    next(w);
    await w.findByText("Waar moet je team je mee helpen? (meerdere mag)");
    unmount();
    // App opnieuw open: zelfde stap, ingevulde gegevens nog aanwezig.
    render(<App backend={backend} />);
    w = await wizard();
    expect(await w.findByText("Je gaat verder waar je gebleven was.")).toBeTruthy();
    expect(w.getByText("Waar moet je team je mee helpen? (meerdere mag)")).toBeTruthy();
    fireEvent.click(w.getByRole("button", { name: "Terug" }));
    expect(((await w.findByLabelText("Hoe heet je bedrijf of project?")) as HTMLInputElement).value).toBe("Studio Noor");
    // Terug vanaf het bedrijf slaat de lege stap ook over en komt bij de taal uit.
    fireEvent.click(w.getByRole("button", { name: "Terug" }));
    expect(await w.findByLabelText(/Nederlands/)).toBeTruthy();
  });

  it("Engels en Arabisch door de wizard; Arabisch van rechts naar links (scenario 10)", async () => {
    const backend = createMockBackend("e-commerce", { newUser: true });
    render(<App backend={backend} />);
    let w = await wizard();
    fireEvent.click(w.getByLabelText(/English/));
    w = await wizard("Welcome to ARNET");
    expect(w.getByText("Which language do you want to use ARNET in?")).toBeTruthy();
    expect(within(screen.getByRole("navigation", { name: "Main menu" })).getByRole("button", { name: /^Helpers/ })).toBeTruthy();
    fireEvent.click(w.getByLabelText(/العربية/));
    w = await wizard("مرحبًا بك في ARNET");
    await waitFor(() => expect(document.documentElement.dir).toBe("rtl"));
    expect(document.documentElement.lang).toBe("ar");
    expect(screen.getByRole("navigation", { name: "القائمة الرئيسية" })).toBeTruthy();
    next(w, "التالي");
    // Validatie in het Arabisch (B260: geen lege stap "Account" ertussen)
    await w.findByLabelText("ما اسم عملك أو مشروعك؟");
    next(w, "التالي");
    expect((await w.findByRole("alert")).textContent).toBe("أدخل اسم عملك أو مشروعك");
    fireEvent.change(w.getByLabelText("ما اسم عملك أو مشروعك؟"), { target: { value: "متجر الابتسامة" } });
    next(w, "التالي");
    await w.findByText(/بماذا يجب أن يساعدك فريقك/);
    next(w, "التالي");
    fireEvent.click(await w.findByLabelText(/اختر فريقًا جاهزًا/));
    fireEvent.click(await w.findByRole("button", { name: "اختر متجر إلكتروني" }));
    expect(w.getAllByText("خدمة العملاء").length).toBeGreaterThan(0);
    next(w, "التالي");
    await w.findByText("كيف تريد استخدام الذكاء الاصطناعي؟");
    next(w, "التالي");
    expect(await w.findByText("جاهز للبدء؟")).toBeTruthy();
    fireEvent.click(w.getByRole("button", { name: "ابدأ فريقي" }));
    expect(await (await wizard("مرحبًا بك في ARNET")).findByText("فريقك جاهز", {}, { timeout: 3000 })).toBeTruthy();
    // Later weer terug naar Nederlands (scenario 16)
    expect((await backend.weergaveGet()).ui_language).toBe("ar");
  });

  it("Apple/Google/GitHub: alleen aangezette aanmelders; annuleren is een begrijpelijke melding (scenario 2, 3)", async () => {
    const backend = await withAccount(["google"]);
    render(<App backend={backend} />);
    const w = await wizard();
    fireEvent.click(w.getByLabelText(/Nederlands/));
    next(w);
    const google = await w.findByRole("button", { name: "Doorgaan met Google" });
    expect(w.queryByRole("button", { name: "Doorgaan met Apple" })).toBeNull();
    expect(w.queryByRole("button", { name: "Doorgaan met GitHub" })).toBeNull();
    expect(w.getByText(/geeft alleen toegang tot je ARNET-account/)).toBeTruthy();
    fireEvent.click(google);
    expect((await w.findByRole("alert")).textContent).toMatch(/geannuleerd. Er is niets veranderd/);
    // Wachtwoord vergeten: code, verlopen code, nieuwe code
    fireEvent.change(w.getByLabelText("E-mailadres"), { target: { value: "sanne@groenetanden.nl" } });
    fireEvent.click(w.getByRole("button", { name: "Wachtwoord vergeten?" }));
    fireEvent.click(w.getByRole("button", { name: "Stuur een code" }));
    expect(await w.findByText(/Als er een account is met dit adres/)).toBeTruthy();
    fireEvent.change(w.getByLabelText("Code uit de mail"), { target: { value: "000000" } });
    fireEvent.change(w.getByLabelText("Nieuw wachtwoord"), { target: { value: "nieuw-wachtwoord" } });
    fireEvent.click(w.getByRole("button", { name: "Nieuw wachtwoord opslaan" }));
    expect((await w.findByRole("alert")).textContent).toMatch(/verlopen/);
    fireEvent.change(w.getByLabelText("Code uit de mail"), { target: { value: "123456" } });
    fireEvent.click(w.getByRole("button", { name: "Nieuw wachtwoord opslaan" }));
    expect(await w.findByText("Ingelogd als sanne@groenetanden.nl")).toBeTruthy();
  });

  it("Mijn team: hernoemen breekt niets, archiveren vraagt overdracht en laat geen planning achter (scenario 8, 14, 16)", async () => {
    const backend = createMockBackend("e-commerce");
    const auto = await backend.automationCreate(
      { title: "Weekplanning", instruction: "Stel posts voor", agent_id: "marketing", schedule: { kind: "wekelijks", time: "10:00", days: [1], day_of_month: 1, date: "" }, timezone: "Europe/Amsterdam", catch_up: "een_keer", max_cost_cents: 0 },
      undefined,
    );
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(within(screen.getByRole("navigation", { name: "Hoofdmenu" })).getAllByRole("button", { name: /^Hulpjes/ })[0]);
    // B211: Mijn team zit achter een knop in het agentscherm.
    fireEvent.click(await screen.findByRole("button", { name: /Agent toevoegen of archiveren/ }));
    const card = within(await screen.findByRole("listitem", { name: "Marketing" }));
    fireEvent.click(card.getByRole("button", { name: "Aanpassen Marketing" }));
    fireEvent.change(card.getByLabelText("Naam marketing"), { target: { value: "Mila" } });
    fireEvent.click(card.getByRole("button", { name: "Opslaan" }));
    const mila = within(await screen.findByRole("listitem", { name: "Mila" }));
    // Zelfde ID, automatisering nog gekoppeld
    expect((await backend.automationsList()).find((a) => a.id === auto.id)!.agent_id).toBe("marketing");
    // Archiveren met lopend werk → eerst kiezen aan wie
    fireEvent.click(mila.getByRole("button", { name: "Archiveren Mila" }));
    const transfer = within(await screen.findByRole("group", { name: "Overdragen aan" }));
    expect(transfer.getByText(/Mila heeft nog werk: .*1 automatisering/)).toBeTruthy();
    fireEvent.change(transfer.getByRole("combobox"), { target: { value: "finance" } });
    fireEvent.click(transfer.getByRole("button", { name: /Overdragen en archiveren/ }));
    expect(await screen.findByRole("region", { name: "Gearchiveerd" })).toBeTruthy();
    expect((await backend.automationsList()).find((a) => a.id === auto.id)!.agent_id).toBe("finance");
    // Een rol tweede keer toevoegen
    fireEvent.change(screen.getByLabelText("Kies een rol"), { target: { value: "klantenservice" } });
    fireEvent.change(within(screen.getByRole("region", { name: "Agent toevoegen" })).getByLabelText("Naam"), { target: { value: "Kim" } });
    fireEvent.click(within(screen.getByRole("region", { name: "Agent toevoegen" })).getByRole("button", { name: "Toevoegen" }));
    expect(await screen.findByRole("listitem", { name: "Kim" })).toBeTruthy();
    const kim = (await backend.teamAll()).find((a) => a.name === "Kim")!;
    expect([kim.personal, kim.hard_limit_cents, kim.auto_limit_cents]).toEqual([true, 0, 0]);
  });

  it("bestaande gebruiker: geen verplichte wizard, wel vrijwillig personaliseren (scenario 11)", async () => {
    const backend = createMockBackend("e-commerce");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    expect(screen.queryByRole("dialog", { name: "Welkom bij ARNET" })).toBeNull();
    const before = (await backend.listAgents()).length;
    fireEvent.click(within(screen.getByRole("navigation", { name: "Hoofdmenu" })).getAllByRole("button", { name: /^Hulpjes/ })[0]);
    // B211: Mijn team zit achter een knop in het agentscherm.
    fireEvent.click(await screen.findByRole("button", { name: /Agent toevoegen of archiveren/ }));
    fireEvent.click(await screen.findByRole("button", { name: /Mijn team personaliseren/ }));
    const w = await wizard();
    expect(w.getByText("In welke taal wil je ARNET gebruiken?")).toBeTruthy();
    fireEvent.click(w.getByRole("button", { name: "Overslaan" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect((await backend.listAgents()).length).toBe(before);
  });

  it("Instellingen: taal van interface, gesprekken en content apart, en de tijdzone (scenario 16)", async () => {
    const backend = createMockBackend("e-commerce");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    fireEvent.click(screen.getByRole("button", { name: /^Algemeen/ }));
    fireEvent.change(await screen.findByLabelText("Taal van gesprekken"), { target: { value: "en" } });
    fireEvent.change(screen.getByLabelText("Tijdzone"), { target: { value: "Asia/Dubai" } });
    await waitFor(async () => expect((await backend.weergaveGet()).chat_language).toBe("en"));
    await waitFor(async () => expect((await backend.weergaveGet()).timezone).toBe("Asia/Dubai"));
    fireEvent.change(screen.getByLabelText("Taal van de interface"), { target: { value: "en" } });
    expect(await screen.findByRole("navigation", { name: "Main menu" })).toBeTruthy();
  });
});
