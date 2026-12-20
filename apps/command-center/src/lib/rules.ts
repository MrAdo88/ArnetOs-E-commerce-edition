// Gedeelde rekenregels (btw, facturen, grootboek, uren, UTM, experimenten, groei-playbooks).
// Zelfde regels als de Rust-kern; de interface en de demo-backend (mock.ts) gebruiken ze.

import type {
  VatCode,
  Playbook,
  GrowthProductInput,
  ExperimentVariant,
  ExperimentVerdict,
  NewUtmLink,
  AccountKind,
  LedgerLine,
  InvoiceLine,
  AiProvider,
  SecretName,
  HomeBlock,
  Weergave,
} from "./types";


/** Totalen van een factuur, zoals facturatie.rs ze berekent. */
export function invoiceTotals(lines: InvoiceLine[]) {
  const rate = { hoog: 21, laag: 9, nul: 0, verlegd: 0, geen: 0 } as const;
  const vat: [string, number, number][] = [];
  (["hoog", "laag", "nul", "verlegd", "geen"] as const).forEach((code) => {
    const ls = lines.filter((l) => l.vat_code === code);
    if (!ls.length) return;
    const base = ls.reduce((s, l) => s + l.quantity * l.unit_cents, 0);
    vat.push([code, base, Math.round((base * rate[code]) / 100)]);
  });
  const net = lines.reduce((s, l) => s + l.quantity * l.unit_cents, 0);
  return { net_cents: net, vat, total_cents: net + vat.reduce((s, v) => s + v[2], 0) };
}

/** Landcodes van btw-nummers in de andere EU-landen (zoals relaties::EU_VAT_PREFIXES). */
const EU_VAT_PREFIXES = ["AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "EL", "ES", "FI", "FR", "HR", "HU", "IE", "IT", "LT", "LU", "LV", "MT", "PL", "PT", "RO", "SE", "SI", "SK", "XI"];

/** Zelfde controle als facturatie::check_reverse_charge; geeft het genormaliseerde btw-nummer. */
export function checkReverseCharge(lines: InvoiceLine[], vatId: string): string {
  const v = vatId.replace(/[\s.]/g, "").toUpperCase();
  if (v && !/^[A-Z]{2}[A-Z0-9]{2,13}$/.test(v)) throw "Ongeldig btw-nummer van de klant (bijv. DE123456789)";
  const reverse = lines.filter((l) => l.vat_code === "verlegd").length;
  if (reverse) {
    if (reverse !== lines.length) throw "Bij verlegde btw moeten alle regels 'btw verlegd' zijn; maak voor de rest een aparte factuur";
    if (!v) throw "Bij verlegde btw is het btw-nummer van de klant verplicht";
    if (!EU_VAT_PREFIXES.includes(v.slice(0, 2))) throw "Btw verleggen kan alleen naar een ondernemer in een ander EU-land (btw-nummer zoals DE…, BE…, FR…)";
  }
  return v;
}

/** Kwartaal van een datum, bijv. "2026-Q4" (zelfde als de Rust-kant). */
export function quarterOf(day: string): string {
  const [y, m] = day.split("-").map(Number);
  return `${y}-Q${Math.floor((m - 1) / 3) + 1}`;
}

export const CATEGORIES = [
  "Omzet webshop",
  "Overige inkomsten",
  "Inkoop",
  "Advertenties",
  "Verzendkosten",
  "Software & abonnementen",
  "Bank- en betaalkosten",
  "Overige kosten",
];

/** Kostencategorieën op een inkoopfactuur (zoals inkoop::COST_CATEGORIES). */
export const COST_CATEGORIES = CATEGORIES.slice(2);

/** Btw over een nettobedrag, zoals inkoop::vat_on. */
export function vatOn(net: number, code: VatCode): number {
  const pct = code === "hoog" || code === "verlegd" || code === "verlegd_buiten_eu" ? 21 : code === "laag" ? 9 : 0;
  return Math.floor((net * pct + 50) / 100);
}

/** Btw naar jou verlegd (EU of buiten de EU): bedrag zonder btw, zoals boekhouding::is_reverse_charge. */
export const isReverseCharge = (code: string) => code === "verlegd" || code === "verlegd_buiten_eu";

/** Btw bij een bedrag, zoals in boekhouding.rs. */
export function vatFor(gross: number, code: VatCode): number {
  if (code === "hoog") return Math.round((gross * 21) / 121);
  if (code === "laag") return Math.round((gross * 9) / 109);
  if (code === "verlegd" || code === "verlegd_buiten_eu") return Math.round((gross * 21) / 100);
  return 0;
}


/** Rekeningschema, zelfde als grootboek::ACCOUNTS. */
export const GL_ACCOUNTS: [string, string, AccountKind][] = [
  ["0200", "Inventaris", "activa"],
  ["0210", "Vervoermiddelen", "activa"],
  ["1000", "Kas", "activa"],
  ["1100", "Bank", "activa"],
  ["1300", "Debiteuren", "activa"],
  ["1350", "Te ontvangen van Shopify", "activa"],
  ["1510", "Voorbelasting (te vorderen btw)", "activa"],
  ["3000", "Voorraad", "activa"],
  ["0500", "Eigen vermogen", "passiva"],
  ["0510", "Privé (opnamen en stortingen)", "passiva"],
  ["0700", "Lening", "passiva"],
  ["1500", "Te betalen btw", "passiva"],
  ["1520", "Btw verlegd", "passiva"],
  ["1530", "Btw buitenland (OSS)", "passiva"],
  ["1540", "Af te dragen btw (aangifte)", "passiva"],
  ["1600", "Crediteuren", "passiva"],
  ["1700", "Nog te betalen kosten", "passiva"],
  ["4000", "Personeelskosten", "kosten"],
  ["4100", "Huisvestingskosten", "kosten"],
  ["4200", "Vervoerskosten", "kosten"],
  ["4300", "Kantoorkosten", "kosten"],
  ["4500", "Software en abonnementen", "kosten"],
  ["4600", "Advertentiekosten", "kosten"],
  ["4700", "Verzendkosten", "kosten"],
  ["4800", "Afschrijvingen", "kosten"],
  ["4900", "Bank- en betaalkosten", "kosten"],
  ["4990", "Overige kosten", "kosten"],
  ["7000", "Inkoopwaarde van de omzet", "kosten"],
  ["8000", "Omzet webshop", "opbrengst"],
  ["8010", "Omzet facturen", "opbrengst"],
  ["8900", "Overige opbrengsten", "opbrengst"],
  ["9000", "Rente en financiële baten en lasten", "kosten"],
];
const CATEGORY_ACCOUNT: Record<string, string> = {
  "Omzet webshop": "8000",
  "Omzet facturen": "8010",
  "Overige inkomsten": "8900",
  Inkoop: "7000",
  Advertenties: "4600",
  Verzendkosten: "4700",
  "Software & abonnementen": "4500",
  "Bank- en betaalkosten": "4900",
};

/** Zelfde als grootboek::from_cashbook. */
export function cashbookLines(kind: string, category: string, gross: number, vat: number, code: string, source: string): LedgerLine[] {
  const counter = source === "factuur" ? "1300" : source === "inkoop" ? "1600" : source === "shopify" ? "1350" : "1100";
  const main = CATEGORY_ACCOUNT[category] ?? "4990";
  const dr = (account: string, c: number) => ({ account, debit_cents: c, credit_cents: 0 });
  const cr = (account: string, c: number) => ({ account, debit_cents: 0, credit_cents: c });
  if (kind === "inkomst") return [dr(counter, gross), cr(main, gross - vat), ...(vat ? [cr(code === "hoog" || code === "laag" ? "1500" : "1530", vat)] : [])];
  if (isReverseCharge(code)) return [dr(main, gross), cr(counter, gross), ...(vat ? [dr("1510", vat), cr("1520", vat)] : [])];
  return [dr(main, gross - vat), ...(vat ? [dr("1510", vat)] : []), cr(counter, gross)];
}

/** Zelfde als uren::parse_minutes: "2:30", "2,5", "2u", "90m", "45" → minuten. */
export function parseDuration(input: string): number {
  const s = input.trim().toLowerCase().replace(/\s/g, "");
  const bad = `'${input}' is geen tijdsduur. Schrijf bijv. 2:30, 2,5 of 90m`;
  let minutes: number;
  if (s.includes(":")) {
    const [h, m] = s.split(":");
    if (!/^\d+$/.test(h) || !/^\d+$/.test(m) || Number(m) >= 60) throw bad;
    minutes = Number(h) * 60 + Number(m);
  } else if (s.endsWith("m")) {
    if (!/^\d+$/.test(s.slice(0, -1))) throw bad;
    minutes = Number(s.slice(0, -1));
  } else if (/[,.]/.test(s) || /[uh]$/.test(s)) {
    const h = Number(s.replace(/[uh]$/, "").replace(",", "."));
    if (!Number.isFinite(h) || s.replace(/[uh]$/, "") === "") throw bad;
    minutes = Math.round(h * 60);
  } else {
    if (!/^\d+$/.test(s)) throw bad;
    minutes = Number(s);
  }
  if (minutes < 1 || minutes > 24 * 60) throw "Een registratie is minimaal 1 minuut en maximaal 24 uur";
  return minutes;
}

/** 150 → "2:30" */
export const formatMinutes = (m: number) => `${Math.floor(m / 60)}:${String(m % 60).padStart(2, "0")}`;

/** Zelfde afronding als uren::amount */
export const hoursAmount = (minutes: number, rateCents: number) => Math.floor((minutes * rateCents + 30) / 60);

/** Maandag van de week van een datum, als JJJJ-MM-DD (lokale tijd). */
export function mondayOf(d: Date): string {
  const m = new Date(d.getFullYear(), d.getMonth(), d.getDate() - ((d.getDay() + 6) % 7));
  return `${m.getFullYear()}-${String(m.getMonth() + 1).padStart(2, "0")}-${String(m.getDate()).padStart(2, "0")}`;
}

/** Zelfde regels als utm.rs: kleine letters, spaties → streepjes. */
export function utmValue(v: string): string {
  return v.trim().toLowerCase().split(/\s+/).filter(Boolean).join("-");
}

/** Zelfde als utm::build in Rust (voor de demo in de browser en de tests). */
export function buildUtm(link: NewUtmLink): string {
  const base = link.base.trim();
  if (!/^https?:\/\//i.test(base)) throw "De link moet beginnen met https:// (of http://)";
  const host = base.split("://")[1]?.split(/[/?#]/)[0] ?? "";
  if (!host.includes(".")) throw "Dat is geen volledige link (er ontbreekt een websitenaam zoals jouwwinkel.nl)";
  if (/\s/.test(base)) throw "Er staan spaties in de link";
  for (const [name, v] of [["bron (source)", link.source], ["medium", link.medium], ["campagne", link.campaign]] as const) {
    if (!utmValue(v)) throw `Vul de ${name} in`;
  }
  const [withoutFragment, ...frag] = base.split("#");
  const [path, query = ""] = withoutFragment.split("?");
  const params = query.split("&").filter((p) => p && !p.toLowerCase().startsWith("utm_"));
  const enc = (v: string) => Array.from(new TextEncoder().encode(v), (b) => (/[A-Za-z0-9\-._~]/.test(String.fromCharCode(b)) ? String.fromCharCode(b) : "%" + b.toString(16).toUpperCase().padStart(2, "0"))).join("");
  const codes: [string, string][] = [["utm_source", link.source], ["utm_medium", link.medium], ["utm_campaign", link.campaign], ["utm_term", link.term], ["utm_content", link.content]];
  for (const [k, v] of codes) {
    const c = utmValue(v);
    if (c) params.push(`${k}=${enc(c)}`);
  }
  return `${path}?${params.join("&")}${frag.length ? "#" + frag.join("#") : ""}`;
}

// --- Growth Commander 10.4: zelfde toets als crates/arnet-core/src/growth_auto.rs ---

function normalCdf(z: number): number {
  const x = Math.abs(z) / Math.SQRT2;
  const t = 1 / (1 + 0.3275911 * x);
  const poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
  const erf = 1 - poly * Math.exp(-x * x);
  return z >= 0 ? 0.5 * (1 + erf) : 0.5 * (1 - erf);
}

export function twoProportionP(c1: number, n1: number, c2: number, n2: number): number | null {
  if (n1 <= 0 || n2 <= 0) return null;
  const pool = (c1 + c2) / (n1 + n2);
  const se = Math.sqrt(pool * (1 - pool) * (1 / n1 + 1 / n2));
  if (se === 0) return 1;
  const z = (c1 / n1 - c2 / n2) / se;
  return Math.min(1, Math.max(0, 2 * (1 - normalCdf(Math.abs(z)))));
}

const nlNum = (x: number, d: number) => x.toFixed(d).replace(".", ",");
export const ratePct = (c: number, n: number) => (n === 0 ? 0 : (c * 100) / n);

export function experimentVerdict(variants: ExperimentVariant[], min: number): ExperimentVerdict {
  const none = (state: ExperimentVerdict["state"], text: string): ExperimentVerdict => ({ state, text, p_value: null, winner: null });
  const missing = variants.filter((v) => v.visitors === null).map((v) => v.label);
  if (missing.length)
    return none("geen_gegevens", `Nog geen cijfers voor variant ${missing.join(" en ")}. Deel de experimentlinks en wacht op de volgende GA4-ophaalronde, of vul de cijfers zelf in.`);
  const data = variants.map((v) => ({ l: v.label, n: v.visitors ?? 0, c: v.conversions ?? 0 }));
  const short = data.filter((d) => d.n < min).map((d) => `${d.l} heeft ${d.n} van de ${min}`);
  if (short.length) return none("te_weinig_gegevens", `Nog te weinig bezoekers: variant ${short.join(", ")}. Pas daarna wordt er vergeleken.`);
  const enough = data.every((d) => d.n >= 3 * min);
  const thin = data.filter((d) => d.c < 5 || d.n - d.c < 5).map((d) => d.l);
  if (thin.length) {
    const text = `Te weinig aankopen voor een betrouwbare vergelijking (minimaal 5 per variant; te weinig bij ${thin.join(", ")}).`;
    return enough ? none("geen_verschil", `${text} Ook na 3× de minimale steekproef: er is geen winnaar aan te wijzen.`) : none("te_weinig_gegevens", text);
  }
  const sorted = [...data].sort((a, b) => ratePct(b.c, b.n) - ratePct(a.c, a.n));
  const best = sorted[0];
  const alpha = 0.05 / (data.length - 1);
  const worst = Math.max(0, ...sorted.slice(1).map((o) => twoProportionP(best.c, best.n, o.c, o.n) ?? 1));
  const rates = sorted.map((d) => `${d.l} ${nlNum(ratePct(d.c, d.n), 2)}% (${d.c} van ${d.n})`).join(" · ");
  const tie = sorted.slice(1).some((o) => ratePct(o.c, o.n) >= ratePct(best.c, best.n));
  if (!tie && worst < alpha)
    return { state: "winnaar", text: `Variant ${best.l} wint: ${rates}. Het verschil is significant (p = ${nlNum(worst, 4)}, grens ${nlNum(alpha, 3)}).`, p_value: worst, winner: best.l };
  if (enough) return { state: "geen_verschil", text: `Geen betrouwbaar verschil na 3× de minimale steekproef: ${rates} (p = ${nlNum(worst, 4)}). Kies wat het makkelijkst is.`, p_value: worst, winner: null };
  return { state: "geen_duidelijk_verschil", text: `Nog geen duidelijk verschil: ${rates} (p = ${nlNum(worst, 4)}, nodig: onder ${nlNum(alpha, 3)}). Het experiment loopt door.`, p_value: worst, winner: null };
}
// --- Growth Commander: demo-versie van crates/arnet-core/src/growth.rs (zelfde regels, minder bronnen) ---

export const EMPTY_GROWTH_INPUT: GrowthProductInput = {
  shopify_id: null,
  name: "",
  url: "",
  description: "",
  audience: "",
  countries: "NL",
  price_cents: null,
  cost_cents: null,
  shipping_cents: null,
  goal: "verkoop",
  monthly_budget_cents: 0,
};

export const GROWTH_DIAGNOSES: Record<string, string> = {
  aanbod_niet_klaar: "Het product is nog niet klaar om te promoten",
  verlies_per_verkoop: "Elke verkoop kost geld: eerst prijs of kosten aanpassen",
  meting_klopt_niet: "De meting klopt waarschijnlijk niet: eerst de meting repareren",
  klikken_zonder_aankopen: "Mensen klikken, maar kopen niet: kijk naar de productpagina en het aanbod",
  weinig_klikken: "De advertenties worden gezien, maar weinig aangeklikt: test andere beelden en teksten",
  advertenties_onrendabel: "De advertenties kosten meer dan ze aan winst opleveren",
  te_weinig_zichtbaarheid: "Waarschijnlijk te weinig zichtbaarheid: er komen te weinig mensen langs",
  eerst_gegevens: "Te weinig gegevens om te beoordelen: koppel eerst je winkel of vul de gegevens in",
  groeit: "Er wordt verkocht: tijd om te testen wat meer oplevert",
};

const GROWTH_VIDEO = "TikTok, Instagram Reels en YouTube Shorts (dezelfde video)";
/** Zelfde playbooks als crates/arnet-core/src/growth.rs */
export const GROWTH_PLAYBOOKS: Playbook[] = [
  {
    id: "verkoop",
    name: "Meer verkopen",
    goal: "verkoop",
    description: "Laat zien welk probleem het product oplost, hoe het werkt en beantwoord twijfels.",
    cta: "Bekijk {name} via {link}",
    steps: [
      [0, GROWTH_VIDEO, "Probleem → oplossing", "Last van [het probleem]? Zo los je het op met {name}."],
      [2, "Pinterest", "Productfoto in gebruik + korte uitleg", "{name}: [voor wie het is] in één beeld."],
      [4, GROWTH_VIDEO, "Demonstratie (laat het werken zien)", "Zo werkt {name} in 15 seconden."],
      [7, GROWTH_VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord over {name}."],
      [9, "Instagram (post of carrousel)", "Uitleg in 3–5 beelden", "3 dingen die je moet weten voor je {name} koopt."],
      [11, GROWTH_VIDEO, "Achter de schermen", "Zo pakken we {name} voor je in."],
    ],
  },
  {
    id: "lancering",
    name: "Nieuw product lanceren",
    goal: "",
    description: "Aankondigen, onthullen, laten werken en je bestaande klanten (met toestemming) laten weten dat het er is.",
    cta: "Bekijk {name} via {link}",
    steps: [
      [0, GROWTH_VIDEO, "Aankondiging (nog niet alles laten zien)", "Binnenkort: iets nieuws voor [voor wie het is]."],
      [2, GROWTH_VIDEO, "Onthulling", "Dit is {name}."],
      [3, "Pinterest", "Productfoto in gebruik + korte uitleg", "{name}: nieuw, voor [voor wie het is]."],
      [5, GROWTH_VIDEO, "Demonstratie (laat het werken zien)", "Zo werkt {name} in 15 seconden."],
      [8, GROWTH_VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord."],
      [12, "E-mail aan klanten die toestemming gaven", "Korte mail met de link", "Nieuw bij ons: {name}."],
    ],
  },
  {
    id: "bekendheid",
    name: "Meer bekendheid",
    goal: "bekendheid",
    description: "Nuttige en eerlijke inhoud waar mensen je door leren kennen, zonder steeds te verkopen.",
    cta: "Meer van {name}: {link}",
    steps: [
      [0, GROWTH_VIDEO, "Achter de schermen", "Zo maken of kiezen wij {name}."],
      [2, GROWTH_VIDEO, "Tip die ook zonder je product nuttig is", "[Handige tip voor je doelgroep] in 20 seconden."],
      [4, "Pinterest", "Inspiratiebeeld", "{name} in [situatie waarin het gebruikt wordt]."],
      [7, GROWTH_VIDEO, "Ervaring van een klant (met toestemming)", "[Naam klant] gebruikt {name} zo."],
      [9, "Instagram (post of carrousel)", "Uitleg in 3–5 beelden", "3 dingen die je moet weten over [onderwerp]."],
      [12, GROWTH_VIDEO, "Fabel ontkracht", "[Veelgehoorde fabel]? Zo zit het echt."],
    ],
  },
  {
    id: "leads",
    name: "Klanten werven (diensten)",
    goal: "leads",
    description: "Voor diensten en de Marketing-editie: laat zien dat je het probleem begrijpt en nodig uit voor een gesprek.",
    cta: "Plan een kennismaking via {link}",
    steps: [
      [0, GROWTH_VIDEO, "Probleem herkennen", "Herken je dit? [Probleem van je klant]."],
      [2, "LinkedIn (post)", "Praktijkvoorbeeld zonder namen", "Zo hielpen we een [soort klant] met [resultaat, niet overdreven]."],
      [4, GROWTH_VIDEO, "Eén gratis tip", "1 tip voor [doelgroep] die je vandaag kunt gebruiken."],
      [7, "Pinterest", "Checklist als afbeelding", "Checklist: [onderwerp] in 5 stappen."],
      [9, GROWTH_VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord."],
      [12, "LinkedIn (post)", "Uitnodiging voor een kennismaking", "Past {name} bij jou? Plan een kort gesprek."],
    ],
  },
];

// ---- Contentkalender (B69) ----
export const CONTENT_CHANNELS: [string, string][] = [["instagram", "Instagram"], ["tiktok", "TikTok"], ["facebook", "Facebook"], ["linkedin", "LinkedIn"], ["x", "X (Twitter)"]];

/** Maandag van de week van een datum (JJJJ-MM-DD), zoals `contentkalender::week_of` in de kern. */
export function weekOf(date: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date.trim());
  const d = m ? new Date(Date.UTC(+m[1], +m[2] - 1, +m[3])) : null;
  if (!d || d.getUTCMonth() !== +m![2] - 1) throw "Geef een datum als JJJJ-MM-DD";
  d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
  return d.toISOString().slice(0, 10);
}

// ---- AI-aanbieders (K1, zelfde lijst als ai.rs / store::AI_PROVIDERS) ----
export interface AiProviderInfo {
  id: AiProvider;
  label: string;
  note: string;
  /** Sleutel in de keyring; null = geen (Ollama). */
  secret: SecretName | null;
  /** Sleutel verplicht (bij een eigen adres optioneel). */
  keyRequired: boolean;
  modelHint: string;
  /** Gaan je gegevens naar een andere partij? */
  external: boolean;
}

export const AI_PROVIDERS: AiProviderInfo[] = [
  { id: "ollama", label: "Ollama (lokaal)", note: "Gratis en offline. AI draait op deze computer.", secret: null, keyRequired: false, modelHint: "Leeg = het eerste model dat je in Ollama hebt gedownload", external: false },
  { id: "openai", label: "OpenAI", note: "Met je eigen API-sleutel. Kosten per gebruik bij OpenAI.", secret: "openai_api_key", keyRequired: true, modelHint: "Verplicht: kies een model (knop Verbinding testen toont ze)", external: true },
  { id: "anthropic", label: "Claude (Anthropic)", note: "Met je eigen API-sleutel. Kosten per gebruik bij Anthropic.", secret: "anthropic_api_key", keyRequired: true, modelHint: "Leeg = claude-opus-5-5", external: true },
  { id: "gemini", label: "Google Gemini", note: "Met je eigen API-sleutel (Google AI Studio). Kosten per gebruik bij Google.", secret: "gemini_api_key", keyRequired: true, modelHint: "Verplicht: kies een model (knop Verbinding testen toont ze)", external: true },
  { id: "mistral", label: "Mistral", note: "Europese aanbieder. Met je eigen API-sleutel; kosten per gebruik.", secret: "mistral_api_key", keyRequired: true, modelHint: "Verplicht: kies een model (knop Verbinding testen toont ze)", external: true },
  { id: "openrouter", label: "OpenRouter", note: "Eén sleutel voor honderden modellen (o.a. Llama, DeepSeek, Qwen). Kosten per gebruik.", secret: "openrouter_api_key", keyRequired: true, modelHint: "Verplicht, bijv. aanbieder/model (knop Verbinding testen toont ze)", external: true },
  { id: "groq", label: "Groq", note: "Zeer snelle open modellen. Met je eigen API-sleutel; kosten per gebruik.", secret: "groq_api_key", keyRequired: true, modelHint: "Verplicht: kies een model (knop Verbinding testen toont ze)", external: true },
  { id: "deepseek", label: "DeepSeek", note: "Eigen API-sleutel; directe API, betaalde verzoeken kosten geld.", secret: "deepseek_api_key", keyRequired: true, modelHint: "Kies een model uit Verbinding testen", external: true },
  { id: "xai", label: "Grok (xAI)", note: "Direct bij xAI, onafhankelijk van GroqCloud. Betaald per API-gebruik.", secret: "xai_api_key", keyRequired: true, modelHint: "Kies een model uit Verbinding testen", external: true },
  { id: "compatibel", label: "Eigen AI-adres", note: "Elke AI met een OpenAI-compatibele API: LM Studio of vLLM op je eigen computer of server, Azure, enz.", secret: "compatibel_api_key", keyRequired: false, modelHint: "Verplicht: de naam van het model op jouw server", external: true },
];

export const aiProvider = (id: string): AiProviderInfo | undefined => AI_PROVIDERS.find((p) => p.id === id);

// ---- ARNET Browser (B72, zelfde regels als browser.rs) ----
export const SEARCH_ENGINES: [string, string, string][] = [
  ["duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q={q}"],
  ["google", "Google", "https://www.google.com/search?q={q}"],
  ["bing", "Bing", "https://www.bing.com/search?q={q}"],
  ["startpage", "Startpage", "https://www.startpage.com/do/search?q={q}"],
  ["ecosia", "Ecosia", "https://www.ecosia.org/search?q={q}"],
];

export const AI_HUB: [string, string, string, string][] = [
  ["chatgpt", "ChatGPT", "https://chatgpt.com/", "OpenAI; met je eigen ChatGPT-account"],
  ["claude", "Claude", "https://claude.ai/", "Anthropic; met je eigen Claude-account"],
  ["gemini", "Gemini", "https://gemini.google.com/", "Google; met je Google-account"],
  ["perplexity", "Perplexity", "https://www.perplexity.ai/", "Zoeken met bronnen"],
  ["copilot", "Microsoft Copilot", "https://copilot.microsoft.com/", "Microsoft; met je Microsoft-account"],
  ["grok", "Grok", "https://grok.com/", "xAI; met je X- of Grok-account"],
];

/** Alleen http(s), geen inlog in het adres (browser::check_url). */
export function checkUrl(url: string): string {
  const u = url.trim();
  const m = /^https?:\/\/([^/?#]*)/i.exec(u);
  if (!m) throw "ARNET Browser opent alleen http- en https-adressen";
  if (!m[1] || m[1].includes("@") || u.length > 4000 || /[\s\u0000-\u001f]/.test(u)) throw "Dit is geen geldig webadres";
  return u;
}

/** Adresbalk: een adres of anders zoeken (browser::resolve_input). */
export function resolveInput(input: string, engine: string): string {
  const t = input.trim();
  if (!t || t.length > 2000) throw "Typ een adres of zoekwoorden";
  const lower = t.toLowerCase();
  if (lower.startsWith("http://") || lower.startsWith("https://")) return checkUrl(t);
  if (lower.includes("://") || /^(javascript|data|file):/.test(lower)) throw "ARNET Browser opent alleen http- en https-adressen";
  const first = t.split("/")[0];
  if (!t.includes(" ") && first.includes(".") && !first.startsWith(".") && !first.endsWith(".") && /^[\p{L}\p{N}.:-]+$/u.test(first)) return checkUrl(`https://${t}`);
  const tmpl = SEARCH_ENGINES.find((e) => e[0] === engine)?.[2] ?? SEARCH_ENGINES[0][2];
  return tmpl.replace("{q}", encodeURIComponent(t));
}


/** Blokken op Home in de standaardvolgorde (zelfde lijst als weergave::BLOCKS in de kern). */
export const HOME_BLOCKS: HomeBlock[] = ["vandaag", "agents", "activiteit", "snelstart", "aanbevolen", "bedrijf", "systeem", "browser"];

export const DEFAULT_WEERGAVE: Weergave = {
  theme: "donker",
  density: "ruim",
  text_size: "groot",
  font_family: "inter",
  reading_space: "ruim",
  chat_colors: "neon",
  sidebar_collapsed: false,
  rail_collapsed: false,
  pinned: [],
  motion: true,
  avatar_motion: true,
  aria_avatar: "",
  aria_weergave: "",
  visual_kwaliteit: "auto",
  startup_hub: true,
  hidden_blocks: [],
  block_order: [...HOME_BLOCKS],
  display_name: "",
  assistant_name: "ARIA",
  voice_reply: true,
  voice_id: "",
  voice_speed: 1,
  voice_lang: "auto",
  voice_mic_ok: false,
  voice_barge_in: false,
  voice_live_kroko: false,
  voice_profiles: {},
  voice_library: {},
  voice_default: "",
  avatar_custom: {},
  ui_language: "",
  chat_language: "",
  content_language: "",
  timezone: "",
};

/** Aanbeveling op Home (B73): altijd afgeleid uit echte gegevens, nooit verzonnen. */
export interface HomeSuggestion {
  id: string;
  title: string;
  text: string;
  /** Pagina-ID uit navigatie.ts */
  page: string;
  tone: "warn" | "ai" | "ok";
}

export interface SuggestionInput {
  pendingApprovals: number;
  agentSignals: { name: string; signal: string }[];
  aiReady: boolean | null;
  lowStock: string[];
  lateInvoices: number;
  shopLinked: boolean;
  hasShopPage: boolean;
  hasInvoices: boolean;
}

/** Hoogstens drie aanbevelingen, belangrijkste eerst. */
export function homeSuggestions(i: SuggestionInput): HomeSuggestion[] {
  const out: HomeSuggestion[] = [];
  if (i.pendingApprovals > 0)
    out.push({ id: "akkoord", title: `${i.pendingApprovals} ${i.pendingApprovals === 1 ? "ding wacht" : "dingen wachten"} op jouw akkoord`, text: "Bekijk en beslis; agents gaan pas daarna verder", page: "approvals", tone: "warn" });
  for (const s of i.agentSignals.slice(0, 1)) out.push({ id: `signaal-${s.name}`, title: `${s.name}: let op`, text: s.signal, page: "workspace", tone: "warn" });
  if (i.aiReady === false) out.push({ id: "ai", title: "Kies je AI", text: "Gratis op je eigen computer (Ollama) of met je eigen sleutel", page: "aiconnect", tone: "ai" });
  if (i.lowStock.length > 0)
    out.push({ id: "voorraad", title: `${i.lowStock.length} ${i.lowStock.length === 1 ? "product is" : "producten zijn"} bijna op`, text: i.lowStock.slice(0, 3).join(", "), page: "webshop", tone: "warn" });
  if (i.hasInvoices && i.lateInvoices > 0)
    out.push({ id: "facturen", title: `${i.lateInvoices} ${i.lateInvoices === 1 ? "factuur is" : "facturen zijn"} te laat betaald`, text: "Stuur een herinnering (pas na jouw akkoord)", page: "invoices", tone: "warn" });
  if (i.hasShopPage && !i.shopLinked) out.push({ id: "winkel", title: "Koppel je webshop", text: "Dan zie je echte bestellingen in plaats van voorbeelden", page: "settings", tone: "ai" });
  return out.slice(0, 3);
}

/** Begroeting bij het uur van de dag. */
export function greeting(hour: number): string {
  return hour < 6 ? "Goedenacht" : hour < 12 ? "Goedemorgen" : hour < 18 ? "Goedemiddag" : "Goedenavond";
}

/**
 * Snelheid en geheugen van één ARNET LLM-run in gewone taal. Wat niet gemeten is, heet
 * "niet gemeten" en nooit 0 (CLAUDE.md: "geen gegevens" is geen 0).
 */
export function formatLlmMetrics(m: import("./types").ArnetLlmMetrics | undefined): string {
  if (!m) return "Snelheid en geheugen niet gemeten";
  const sec = (ms: number) => `${(ms / 1000).toLocaleString("nl-NL", { minimumFractionDigits: 1, maximumFractionDigits: 1 })} s`;
  const speed = (v: number) => v.toLocaleString("nl-NL", { maximumFractionDigits: v < 10 ? 1 : 0 });
  return [
    `eerste woord ${m.first_output_ms == null ? "niet gemeten" : `na ${sec(m.first_output_ms)}`}`,
    `${m.generation_tokens_per_s == null ? "schrijfsnelheid niet gemeten" : `${speed(m.generation_tokens_per_s)} tokens per seconde`}`,
    `totaal ${sec(m.total_ms)}`,
    `geheugen ${m.peak_memory_mb == null ? "niet gemeten" : `${m.peak_memory_mb.toLocaleString("nl-NL")} MB`}`,
  ].join(" · ");
}

/**
 * Zelfde schatting als arnet_llm_planner::classify in de kern (alleen CPU): benodigd geheugen
 * = bestandsgrootte in MiB × 1,25 + 512; bruikbaar = RAM min 25 % (minstens 2 GiB reserve).
 */
export function arnetLlmFit(sizeBytes: number, ramMb: number | null): import("./types").ArnetLlmAdvice & { can_download: boolean } {
  const MiB = 1_048_576;
  const required_mb = Math.floor((Math.ceil(sizeBytes / MiB) * 5) / 4) + 512;
  const usable_mb = ramMb == null ? null : Math.max(0, ramMb - Math.max(Math.floor(ramMb / 4), 2048));
  let fit: import("./types").ArnetLlmAdvice["fit"];
  let reason: string;
  if (usable_mb == null) { fit = "unknown"; reason = "Werkgeheugen onbekend; niet automatisch starten"; }
  else if (required_mb > usable_mb) { fit = "too_large"; reason = "Het geschatte benodigde geheugen overschrijdt het veilige CPU-budget"; }
  else if (required_mb <= usable_mb / 2) { fit = "recommended"; reason = "Comfortabele CPU-geheugenmarge; werkelijke vrije RAM kan lager zijn"; }
  else if (required_mb <= Math.floor((usable_mb * 3) / 4)) { fit = "fits"; reason = "Past naar schatting binnen het CPU-geheugenbudget"; }
  else { fit = "heavy"; reason = "Weinig geheugenruimte over; andere toepassingen kunnen de proef verstoren"; }
  return { name: "", required_mb, usable_mb, fit, can_preview: false, reason, can_download: fit !== "too_large" && fit !== "unknown" };
}

/** Korte uitleg bij "past op deze computer" (ARNET LLM-catalogus en planner). */
export const ARNET_LLM_FIT_LABEL: Record<import("./types").ArnetLlmAdvice["fit"], string> = {
  recommended: "Past goed op deze computer",
  fits: "Past op deze computer",
  heavy: "Zwaar voor deze computer",
  too_large: "Te groot voor deze computer",
  unknown: "Werkgeheugen onbekend",
};

/**
 * Een cijfer uit een koppeling die nog nooit is gelezen, is onbekend: toon dan een streepje, nooit 0.
 * (Klanttest HONEST-002: een winkel die niet gevonden werd, toonde "Omzet vandaag € 0,00".)
 */
export const NOT_READ = "—";
export function readOrDash(read: boolean, text: () => string): string {
  return read ? text() : NOT_READ;
}

/** ARNET-modellen fase 5 (zelfde als geheugen.rs): na zoveel dagen zonder nakijken mag een regel niet meer als feit gelden. */
export const RULE_STALE_DAYS = 90;

/** Vandaag als JJJJ-MM-DD in lokale tijd (zoals db::today). */
export function localDay(d: Date = new Date()): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** Is de bron van deze regel te lang niet nagekeken? Leeg of ongeldig = geen regel, dus niet verlopen. */
export function ruleStale(checkedAt: string | null | undefined, today: string = localDay()): boolean {
  if (!checkedAt || !/^\d{4}-\d{2}-\d{2}$/.test(checkedAt)) return false;
  const days = Math.round((Date.parse(`${today}T00:00:00Z`) - Date.parse(`${checkedAt}T00:00:00Z`)) / 86_400_000);
  return days > RULE_STALE_DAYS;
}

/** Controle van een regel die verandert, zelfde meldingen als geheugen::check_rule. Geeft de fout of null. */
export function ruleError(kind: string, source: string, checkedAt: string, today: string = localDay()): string | null {
  if (kind !== "feit") return "Een regel die verandert is altijd van de soort feit";
  const src = source.trim();
  if (!src.startsWith("https://") || src.length < 12 || /\s/.test(src))
    return "Een regel die verandert heeft een officiële bron nodig: het volledige https-adres van de pagina waar de regel staat";
  if (!/^\d{4}-\d{2}-\d{2}$/.test(checkedAt) || Number.isNaN(Date.parse(`${checkedAt}T00:00:00Z`))) return "Nagekeken op: geef de datum als JJJJ-MM-DD";
  if (checkedAt > today) return "Nagekeken op: die datum ligt in de toekomst";
  return null;
}
