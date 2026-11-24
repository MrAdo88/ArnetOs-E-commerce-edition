// ARIA-acties, fase 1 (B102): een zin ("ARIA, open Downloads", "open Meta Ads en ga naar campagnes")
// wordt een lijst vaste stappen. Alleen bekende doelen: ARNET-schermen uit het ene menu-overzicht
// (navigatie.ts), mappen en officiële websites uit de kern (aria_acties.rs). Geen vrije tekst naar
// het systeem en geen AI die zelf iets uitvoert. Na elke stap wordt gecontroleerd of het echt
// gebeurde; "gelukt" pas na die controle. Begrijpt ARIA de zin niet helemaal, dan gaat hij gewoon
// naar het gesprek (zonder actie).

import type { Backend } from "./api";
import { PAGES, type Page } from "./navigatie";
import { translate, hasKey } from "../i18n";
import type { AriaActionReport, AriaFoundFile, AriaItem, AriaNews, AriaTargets, AriaWeather, CampaignStats, EmergencyStop, ThemeChoice } from "./types";

export type AriaStep =
  | { type: "page"; page: Page }
  | { type: "folder"; id: string; name: string }
  | { type: "site"; id: string; name: string; sub: string | null }
  /** B278: elk webadres of een zoekopdracht in het browservenster van ARNET ("ga naar google", "zoek op google naar …"). */
  | { type: "url"; input: string; name: string; home?: boolean }
  | { type: "theme"; theme: ThemeChoice }
  | { type: "campaigns" }
  | { type: "app"; id: string; name: string }
  | { type: "program"; id: string; name: string }
  /** Nieuwste bestanden van een soort (B124), eventueel in één bekende map. */
  | { type: "latest"; kind: string; exts: string[]; query: string; folder: string | null }
  /** Nieuwste projectbestand openen in een programma (B124): "open Blender en laad mijn laatste avatar-project". */
  | { type: "openLatest"; id: string; name: string; exts: string[]; query: string }
  /** Vervolg op een zoekresultaat (fase C): "open het", "open de tweede". */
  | { type: "openFound"; file: AriaFoundFile; app: { id: string; name: string } | null }
  /** Fase F (B126): een agent een opdracht geven; de agent werkt met zijn eigen rechten en goedkeuringen. */
  | { type: "delegate"; agent: string; agentName: string; task: string }
  /** De stand van een opdracht die ARIA gaf ("hoe staat het ermee?"). */
  | { type: "workStatus"; id: number }
  /** Wat het team vandaag deed. */
  | { type: "today" }
  | { type: "search"; query: string }
  /** B129 (v4 fase A): projectmap maken, eventueel met de gevonden bestanden (kopiëren of verplaatsen). */
  | { type: "project"; name: string; files: AriaFoundFile[]; mode: "copy" | "move" }
  /** Een gevonden bestand hernoemen (na bevestiging). */
  | { type: "rename"; file: AriaFoundFile; name: string }
  /** Een toegestaan programma netjes sluiten (na bevestiging). */
  | { type: "close"; id: string; name: string }
  /** "Stop alles": de noodstop aan (uitzetten blijft handwerk in ARNET). */
  | { type: "stopAll" }
  /** B130: venster van een programma naar voren halen ("wissel naar Blender"). */
  | { type: "focus"; id: string; name: string }
  /** B130: welke programma's nu open staan. */
  | { type: "runningApps" }
  /** B131: de webpagina die open staat lezen (openbare versie; paginatekst is data, geen opdracht). */
  | { type: "readPage" }
  /** B132: een veld op de open pagina invullen (verstuurt nooit vanzelf). */
  | { type: "fill"; field: string; value: string }
  /** B132: het laatst ingevulde formulier versturen: geeft altijd eerst een Bevestigen-knop. */
  | { type: "submitForm" }
  /** B133: wat ARIA met welke app kan (echte stand). */
  | { type: "capabilities" }
  /** B139 (AUIC fase 8): welk lokaal model "auto" koos en waarom. */
  | { type: "modelChoice" }
  /** B141 (AUIC fase 4): wat werkt goed bij een agent en waarom mislukken taken. */
  | { type: "experience"; agent: string; agentName: string }
  /** B136: wat ARIA laatst deed (uit het actielogboek). */
  | { type: "history" }
  /** B135: een gevonden document voorlezen ("lees het voor", "lees de tweede voor"). */
  | { type: "readDoc"; file: AriaFoundFile }
  | { type: "summarizeDoc"; file: AriaFoundFile; question: string | null }
  | { type: "weather"; place: string; day: 0 | 1 }
  /** Winkelgegevens nu ophalen (zelfde handeling als de knop "Nu ophalen" bij Webshop); alleen lezen. */
  | { type: "shopSync"; shops: ShopId[] }
  /** Een bestand op naam openen; bestaat het niet, dan zegt ARIA dat eerlijk (klanttest ARIA-008). */
  | { type: "openNamed"; query: string }
  | { type: "news"; topic: "algemeen" | "tech" }
  | { type: "webSearch"; query: string }
  /** B134 (v4 fase E): een groter doel ("ga verder met mijn 3D-avatar") wordt eerst een plan dat de gebruiker ziet. */
  | { type: "plan"; goal: string; query: string; apps: { id: string; name: string; project: string[] }[]; agent: { id: string; name: string } | null };

/** Wat de gebruiker eerst moet bevestigen (B129). */
export type ShopId = "shopify" | "woo" | "bol";

export type AriaConfirm =
  | { kind: "move"; name: string; files: string[] }
  | { kind: "rename"; path: string; name: string }
  | { kind: "close"; id: string; name: string }
  | { kind: "submit"; label: string; form: number };

export type AriaOutcome = "gelukt" | "geblokkeerd" | "mislukt" | "onbekend" | "inloggen" | "gestopt";

export interface AriaResult {
  step: AriaStep;
  outcome: AriaOutcome;
  message: string;
  /** Een vervolgknop, bijv. "Meta Ads koppelen". */
  next?: { label: string; page: Page; focus?: string };
  /** Programma dat eerst toestemming nodig heeft (B123): knop "Toestaan en openen". */
  allow?: { id: string; name: string; file?: string };
  /** Knoppen bij gevonden bestanden openen in dit programma i.p.v. het standaardprogramma (B124). */
  openWith?: { id: string; name: string };
  /** Opdracht die ARIA gaf (B126), voor "hoe staat het ermee?". */
  work?: number;
  /** Gevonden bestanden (fase 2): de gebruiker kiest zelf welk bestand opengaat. */
  files?: AriaFoundFile[];
  /** B129: knop "Bevestigen" (verplaatsen, hernoemen, sluiten). */
  confirm?: AriaConfirm;
  /** B129: verplaatste bestanden, voor de knop "Ongedaan maken". */
  undo?: AriaItem[];
  /** B129: taaknummer in het actielogboek. */
  taskId?: string;
  /** B132: het formulier waarin ARIA net iets invulde (voor "verstuur het formulier"). */
  form?: { label: string; form: number };
  /** B134: een plan dat pas na "Plan uitvoeren" gebeurt (elke stap met de gewone controles). */
  plan?: AriaStep[];
  /** B280: het echte weer en nieuws, voor de kaarten van de ARIA-uitvoer in de balk. */
  weather?: AriaWeather;
  news?: AriaNews;
}

// Fase 2 (B105): "zoek de factuur van Jansen", "find my invoice jansen".
const SEARCH = /^(?:zoek(?:\s+(?:naar|op))?|vind|find|search(?:\s+for)?|look\s+for|waar\s+(?:is|staat))\s+(.+)$/;
const SEARCH_FILLER = /\b(?:mijn|m'n|de|het|een|van|voor|met|my|the|a|an|of|for|with|bestand(?:en)?|files?|documents?|document(?:en)?|alsjeblieft|please|even|op|computer|pc|laptop)\b/g;

function searchQuery(clause: string): string | null {
  const m = clause.match(SEARCH);
  if (!m) return null;
  const q = m[1].replace(/[,.;]/g, " ").replace(SEARCH_FILLER, " ").replace(/\s+/g, " ").trim();
  return q.length >= 2 && q.length <= 80 ? q : null;
}

const norm = (s: string) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .replace(/[’`]/g, "'")
    .replace(/[^\p{L}\p{N}' .,;-]/gu, " ")
    .replace(/\s+/g, " ")
    .trim();

// B210: spraakherkenning schrijft de naam soms anders ("Hey Arya, ..."); dat mag de opdracht niet breken.
const LEAD = /^(?:(?:hey|he|hoi|hallo|ok|oke|okay|oké)[,\s]+)?(?:(?:aria|arya|ariya|arja|ariah|aaria)\b[,\s]*)?(?:(?:kun je|kan je|wil je|zou je|can you|could you|would you|please|alsjeblieft|graag)\s+)*/;
const VERBS =
  /^(?:open(?:en)?|opent|ga(?:\s+naar)?|navigeer(?:\s+naar)?|toon(?:\s+me)?|laat(?:\s+me)?\s+zien|start(?:en)?|breng\s+me\s+naar|zet|schakel(?:\s+naar|\s+over\s+naar)?|show(?:\s+me)?|go(?:\s+to)?|navigate(?:\s+to)?|take\s+me\s+to|bring\s+me\s+to|switch(?:\s+to)?|launch|display)\s+/;
const FILLER = /\b(?:mijn|m'n|de|het|een|naar|me|my|the|a|to|map|folder|scherm|pagina|page|app|website|site|venster|aan|on|op|in|weer|even|alsjeblieft|please)\b/g;
const SPLIT = /\s*(?:,|;|\ben\s+daarna\b|\ben\s+dan\b|\bdaarna\b|\ben\b|\bthen\b|\band\b)\s+/;

function target(clause: string): string | null {
  let c = clause.replace(/\blaat\s+(.*)\s+zien$/, "toon $1");
  if (!VERBS.test(c)) return null;
  c = c.replace(VERBS, "");
  return c.replace(FILLER, " ").replace(/\s+/g, " ").trim();
}

const THEMES: [RegExp, ThemeChoice][] = [
  [/^(?:donkere?|dark)(?:\s+(?:modus|mode|thema|theme|weergave))?$/, "donker"],
  [/^(?:lichte?|light)(?:\s+(?:modus|mode|thema|theme|weergave))?$/, "licht"],
];
const RUNNING = /(?:wat (?:er )?(?:loopt|draait)(?: er)?|lopende campagnes?|actieve campagnes?|what'?s running|running campaigns?|active campaigns?|wat er actief is)/;

// B124: "zoek mijn nieuwste GLB-bestand (in Downloads)", "find the latest glb file", "laad mijn laatste avatar project".
const LATEST = /^(?:(?:zoek|vind|find|search(?:\s+for)?|look\s+for|toon|show|laad|load|open)(?:\s+(?:me|mij))?\s+)?(?:(?:mijn|m'n|de|het|my|the)\s+)?(?:nieuwste|laatste|recentste|meest recente|latest|newest|most recent|last)\s+(.+)$/;
const LATEST_TAIL = /\s+(?:in|uit|from|op)\s+(?:(?:mijn|m'n|de|het|my|the)\s+)?(.+)$/;
const LATEST_FILLER = /\b(?:bestand(?:en)?|files?|projectbestand(?:en)?|project(?:en)?|projects?|map|folder|van|of|met|with)\b/g;
const LOAD_VERB = /^(?:laad|load|open|openen)\b/;

/** "nieuwste glb bestand in downloads" → soort, zoekwoorden, map. */
function latestParts(clause: string, targets: AriaTargets): { kind: string | null; exts: string[]; query: string; folder: string | null } | null {
  const m = clause.replace(/-/g, " ").match(LATEST);
  if (!m) return null;
  let rest = m[1];
  let folder: string | null = null;
  const tail = rest.match(LATEST_TAIL);
  if (tail) {
    const f = targets.folders.find((x) => x.aliases.some((a) => norm(a) === norm(tail[1]).replace(/\s+(?:map|folder)$/, "")));
    if (f) {
      folder = f.id;
      rest = rest.slice(0, tail.index);
    }
  }
  rest = ` ${norm(rest)} `;
  let kind: string | null = null;
  let exts: string[] = [];
  const kinds = [...(targets.file_kinds ?? [])].sort((a, b) => b[0].length - a[0].length);
  for (const [k, e] of kinds) {
    if (rest.includes(` ${norm(k).replace(/-/g, " ")} `)) {
      kind = k;
      exts = e;
      rest = rest.replace(` ${norm(k).replace(/-/g, " ")} `, " ");
      break;
    }
  }
  const query = rest.replace(LATEST_FILLER, " ").replace(/\s+/g, " ").trim();
  if (query.length > 60) return null;
  return { kind, exts, query, folder };
}

function pageAliases(pages: Page[]): [string, Page][] {
  const out: [string, Page][] = [];
  for (const p of pages) {
    const names = new Set<string>([PAGES[p].label, p]);
    const key = `nav.${p}`;
    if (hasKey(key)) for (const l of ["nl", "en"] as const) names.add(translate(l, key));
    for (const n of names) out.push([norm(n), p]);
  }
  // Langste naam eerst ("alle applicaties" vóór "applicaties").
  return out.sort((a, b) => b[0].length - a[0].length);
}

/**
 * Zet een zin om in stappen. Geeft null als niet elk deel een bekend doel heeft (dan gaat de zin
 * gewoon naar het gesprek met ARIA).
 */
/** Wat ARIA nog weet van de vorige opdracht (fase C): de gevonden bestanden, om "open het" te begrijpen. */
export interface AriaContext {
  files: AriaFoundFile[];
  openWith: { id: string; name: string } | null;
  /** Laatste opdracht die ARIA gaf (B126). */
  work?: number | null;
  /** B132: formulier waarin ARIA het laatst iets invulde. */
  form?: { label: string; form: number } | null;
  /** B225: welk gevonden bestand het laatst geopend, voorgelezen of samengevat werd (index in `files`). */
  last?: number | null;
  /** B225: pad van dat bestand (om het terug te vinden in de lijst van een eerdere beurt). */
  usedPath?: string | null;
}

// B126: "laat Marketing drie posts bedenken", "vraag Finance om de cashflow te checken", "ask Marketing to …".
const DELEGATE_NL = /^(?:laat|vraag)\s+(?:de\s+|het\s+)?(.+?)\s+(?:agent\s+)?(?:om\s+)?(.{4,})$/;
const DELEGATE_EN = /^(?:ask|tell|have|let)\s+(?:the\s+)?(.+?)\s+(?:agent\s+)?(?:to\s+)?(.{4,})$/;
const STATUS = /^(?:hoe\s+(?:staat\s+het(?:\s+(?:ermee|met\s+(?:de|die|mijn)\s+opdracht))?|gaat\s+het\s+(?:ermee|met\s+(?:de|die|mijn)\s+opdracht))|wat\s+is\s+de\s+stand|status|what'?s\s+the\s+status|how'?s\s+it\s+going|is\s+(?:het|hij|ze)\s+(?:al\s+)?klaar|is\s+it\s+done)\??$/;
const TODAY = /(?:wat\s+(?:hebben|deden)\s+(?:mijn\s+|de\s+)?(?:development\s+|ontwikkel)?agents?\s+vandaag\s+(?:gedaan|bereikt|afgerond)|wat\s+is\s+er\s+vandaag\s+(?:gedaan|afgerond)|samenvatting\s+van\s+vandaag|dagoverzicht|what\s+did\s+my\s+(?:development\s+)?agents\s+(?:do|complete|finish)\s+today|summari[sz]e\s+(?:what\s+)?my\s+(?:development\s+)?agents\s+(?:completed|did|finished)\s+today)/;

function delegation(clause: string, targets: AriaTargets): AriaStep | null {
  const m = clause.match(DELEGATE_NL) ?? clause.match(DELEGATE_EN);
  if (!m) return null;
  const who = norm(m[1]);
  const agent = (targets.agents ?? []).find(([id, name]) => norm(name) === who || norm(id) === who);
  if (!agent) return null;
  const task = m[2].replace(/^(?:om\s+|to\s+)/, "").trim();
  if (task.length < 4 || task.length > 500) return null;
  return { type: "delegate", agent: agent[0], agentName: agent[1], task };
}

// B129: "maak een projectmap Avatar", "zet deze bestanden in een nieuwe projectmap Avatar",
// "verplaats ze naar projectmap Klant X", "hernoem de tweede naar offerte klant", "sluit Blender", "stop alles".
const PROJECT_WORD = String.raw`(?:projectmap|project\s*map|project\s+folder|projectfolder|map|folder)`;
const NAMED = String.raw`(?:\s+(?:met\s+de\s+naam|genaamd|called|named|voor|for))?`;
const PROJECT = new RegExp(String.raw`^(?:maak|creeer|create|make)\s+(?:een\s+|a\s+)?(?:nieuwe?\s+|new\s+)?(?:projectmap|project\s*map|project\s+folder|projectfolder)${NAMED}\s+(.+)$`);
const ORGANIZE = new RegExp(String.raw`^(kopieer|copy|verplaats|move|zet|stop|put|organiseer|orden|organi[sz]e)\s+(?:(?:deze|die|de|alle|these|those|the|all|ze|them)\s+)*(?:(?:gevonden\s+)?(?:bestanden|files)\s+)?(?:in|naar|into|to)\s+(?:een\s+|a\s+|de\s+|het\s+|the\s+)?(?:nieuwe?\s+|new\s+)?${PROJECT_WORD}${NAMED}(?:\s+(.+))?$`);
const RENAME = /^(?:hernoem|rename)\s+(.+?)\s+(?:naar|in|to)\s+(.+)$/;
const CLOSE = /^(?:sluit|close|quit|beeindig)\s+(.+?)(?:\s+af)?$/;
// B130: "wissel naar Blender", "breng Blender naar voren", "switch to Blender", "welke programma's draaien er?".
const FOCUS: RegExp[] = [
  /^(?:wissel|schakel(?:\s+over)?|ga\s+terug)\s+naar\s+(.+)$/,
  /^(?:breng|zet|haal)\s+(.+?)\s+(?:naar\s+voren|op\s+de\s+voorgrond|vooraan)$/,
  /^(?:switch|change|go\s+back)\s+to\s+(.+)$/,
  /^focus(?:\s+on)?\s+(.+)$/,
  /^bring\s+(.+?)\s+to\s+(?:the\s+)?front$/,
];
// B131: "lees deze pagina (voor)", "wat staat er op deze pagina?", "read this page", "what's on this page?".
const READ_PAGE = /^(?:(?:lees|read)\s+(?:(?:deze|de|die|this|the)\s+)?(?:web)?(?:pagina|page|site|website)(?:\s+(?:voor|hardop|aloud|out\s+loud|to\s+me))?(?:\s+(?:voor|aan)\s+mij)?|wat\s+staat\s+er\s+op\s+(?:deze|de|die)\s+(?:web)?(?:pagina|site|website)|what'?s\s+on\s+(?:this|the)\s+(?:page|site|website)|what\s+does\s+(?:this|the)\s+page\s+say)$/;
// B132: "vul het zoekveld in met blauwe schoenen", "typ Jan Jansen in het veld naam", "fill in the search box with …",
// "verstuur het formulier". Ook als ruwe tekst (hoofdletters van de waarde blijven staan).
const FILL_RES: [RegExp, number, number][] = [
  [/^vul\s+(?:het\s+|de\s+)?(.+?)\s+in\s+met\s+(.+)$/i, 1, 2],
  [/^typ\s+(.+?)\s+in\s+(?:het\s+|de\s+)?((?:veld\s+)?\S+(?:\s+\S+)?)$/i, 2, 1],
  [/^(?:fill\s+in|fill)\s+(?:the\s+)?(.+?)\s+with\s+(.+)$/i, 1, 2],
  [/^type\s+(.+?)\s+in(?:to)?\s+(?:the\s+)?((?:field\s+)?\S+(?:\s+\S+)?)$/i, 2, 1],
];
// B133: "wat kun je?", "wat kan ARIA met welke app?", "welke koppelingen heb je?", "what can you do?".
const CAPABILITIES = /^(?:wat\s+(?:kun|kan)\s+(?:je|jij|aria)(?:\s+(?:allemaal|nu|voor\s+mij))*(?:\s+(?:met\s+)?(?:welke\s+)?(?:apps?|programma'?s|koppelingen))?|welke\s+koppelingen\s+(?:heb\s+je|zijn\s+er|werken(?:\s+er)?)(?:\s+nu)?|wat\s+is\s+er\s+gekoppeld|what\s+can\s+you\s+do(?:\s+with\s+(?:which|my)\s+apps)?|which\s+(?:apps|integrations)\s+are\s+connected)$/;
// B134: "ga verder met mijn 3D-avatar", "werk verder aan het winkellogo", "continue developing my avatar".
const PLAN = /^(?:ga\s+verder\s+met|werk\s+verder\s+aan|ga\s+door\s+met|continue(?:\s+(?:working\s+on|developing|with))?|keep\s+working\s+on)\s+(?:(?:mijn|m'n|de|het|my|the)\s+)?(.{2,80})$/;
const PLAN_FILLER = /\b(?:3d|2d|project(?:en)?|projects?|model(?:len)?|bestand(?:en)?|files?|ontwikkelen|ontwikkeling|maken|develop(?:ing)?|werk|work)\b/g;
/** Welke agent past bij het doel (alleen agents die er zijn; anders geen). */
const PLAN_AGENTS: [RegExp, string[]][] = [
  [/3d|avatar|blender|model|ontwerp|design|logo|beeld|afbeelding|animatie|video|foto/, ["creative", "video"]],
  [/campagne|advertentie|post|marketing|social/, ["marketing"]],
];
// B139: "welk model gebruik je?", "waarom dat model?", "which model are you using?".
const MODEL_CHOICE = /^(?:welk(?:e)?\s+(?:ai[- ]?)?model(?:len)?\s+(?:gebruik(?:t|en)?|kies(?:t)?)\s+(?:je|jij|de\s+agents?|mijn\s+agents?|ze)(?:\s+nu)?|waarom\s+(?:dat|dit|die)\s+model|which\s+model\s+(?:are\s+you|is\s+it|do\s+(?:you|the\s+agents))\s+(?:using|use))$/;
// B136: "wat heb je (net/vandaag) gedaan?", "toon je geschiedenis", "what did you do?".
const HISTORY = /^(?:wat\s+heb\s+je\s+(?:net\s+|vandaag\s+|laatst\s+|allemaal\s+)*gedaan|toon\s+(?:je|jouw|de)\s+(?:aria\s+)?geschiedenis|(?:aria\s+)?geschiedenis|what\s+(?:did\s+you\s+(?:just\s+)?do|have\s+you\s+(?:just\s+)?done)|show\s+(?:me\s+)?(?:your\s+)?history)$/;
// B141: "wat werkt goed bij Marketing?", "waarom mislukken taken van Finance?", "what works well for Marketing?".
const EXPERIENCE = [
  /^wat\s+werkt\s+(?:er\s+)?(?:goed|het\s+best)\s+(?:bij|voor)\s+(?:de\s+)?(.+?)(?:\s+agent)?$/,
  /^waarom\s+(?:mislukken|falen)\s+(?:de\s+)?(?:taken|opdrachten)\s+(?:van|bij)\s+(?:de\s+)?(.+?)(?:\s+agent)?$/,
  /^(?:what\s+works\s+(?:well|best)\s+for|why\s+do\s+tasks\s+fail\s+for)\s+(?:the\s+)?(.+?)(?:\s+agent)?$/,
];
const SUBMIT_FORM = /^(?:verstuur|verzend|submit|send)\s+(?:het\s+|dit\s+|the\s+|this\s+)?(?:formulier|form)$/;
const RAW_LEAD = /^\s*(?:(?:hey|he|hoi|hallo|ok|oke)\s+)?(?:aria[\s,:]*)?(?:(?:kun je|kan je|wil je|can you|could you|please)\s+)?/i;

function fillStep(body: string, text: string): AriaStep | null {
  const raw = text.trim().replace(RAW_LEAD, "").replace(/[.!?]+$/, "").trim();
  for (const [re, fi, vi] of FILL_RES) {
    const m = body.match(re);
    if (!m) continue;
    const r = raw.match(re);
    const field = m[fi].trim();
    const value = (r && norm(r[vi]) === norm(m[vi]) ? r[vi] : m[vi]).trim().replace(/^["'“”‘’]+|["'“”‘’]+$/g, "");
    if (!field || field.split(" ").length > 4 || !value || value.length > 500) return null;
    return { type: "fill", field, value };
  }
  return null;
}

const RUNNING_APPS = /^(?:welke\s+(?:programma'?s|apps?)\s+(?:draaien|staan\s+open|zijn\s+open|heb\s+ik\s+open)(?:\s+er)?(?:\s+nu)?|wat\s+(?:draait|staat\s+open)\s+(?:er\s+)?(?:nu\s+)?op\s+(?:mijn\s+)?(?:computer|pc|laptop)|(?:which|what)\s+(?:apps|programs)\s+are\s+(?:running|open)(?:\s+now)?)$/;
const STOP_ALL = /^(?:stop\s+(?:alles|alle\s+acties|everything|all)|noodstop(?:\s+aan)?|emergency\s+stop|alles\s+stoppen)$/;

/** De naam zoals de gebruiker hem schreef (hoofdletters, accenten): de laatste woorden van de zin, als die
 * na normaliseren gelijk zijn aan de herkende naam. Anders de herkende naam zelf. */
function rawName(text: string, normalized: string): string {
  const k = normalized.split(" ").length;
  const words = text.trim().split(/\s+/);
  const cand = words.slice(-k).join(" ").replace(/^["'“”‘’]+|["'“”‘’.!?]+$/g, "").trim();
  return cand && norm(cand) === normalized ? cand : normalized;
}

const ORDINAL: [RegExp, number][] = [
  [/^(?:de eerste|het eerste|eerste|the first(?: one)?|first(?: one)?|nummer 1|number 1)$/, 0],
  [/^(?:de tweede|het tweede|tweede|the second(?: one)?|second(?: one)?|nummer 2|number 2)$/, 1],
  [/^(?:de derde|het derde|derde|the third(?: one)?|third(?: one)?|nummer 3|number 3)$/, 2],
];
const FOLLOW = /^(?:open(?:en)?|start|laad|load)\s+(.+)$/;
// B225: verwijzingen die afhangen van wat er net gebeurde.
const PRONOUN = /^(?:het|die|dat|hem|deze|dit|it|that(?: one)?|this(?: one)?|dat bestand|dat document|that file)$/;
const OTHER = /^(?:(?:die|de|het|dat)\s+andere|andere|(?:the\s+)?other(?:\s+one)?)$/;
const LAST = /^(?:de laatste|het laatste|laatste|the last(?: one)?|last(?: one)?)$/;
const NEXT = /^(?:de volgende|het volgende|volgende|the next(?: one)?|next(?: one)?)$/;

/**
 * Welk gevonden bestand bedoelt de gebruiker? "de tweede", "de laatste", "het" (= het bestand van net),
 * "de volgende", en "die andere" (alleen als er precies twee zijn: dan is het er maar één). Bij twijfel null:
 * dan gokt ARIA niet maar gaat de zin naar het gewone gesprek.
 */
export function pickFile(which: string, ctx: AriaContext): number | null {
  const n = ctx.files.length;
  const w = which.replace(/\s+(?:document|bestand|file)$/, "").replace(/\s+(?:ook|too|as well|also)$/, "").trim();
  const last = ctx.last ?? null;
  let i: number | null = null;
  if (PRONOUN.test(w)) i = last ?? 0;
  else if (LAST.test(w)) i = n - 1;
  else if (NEXT.test(w)) i = last === null ? null : last + 1;
  else if (OTHER.test(w)) i = n === 2 ? (last === 1 ? 0 : 1) : null;
  else i = ORDINAL.find(([re]) => re.test(w))?.[1] ?? null;
  return i !== null && i >= 0 && i < n ? i : null;
}
// B135: "lees het voor", "lees de tweede voor", "read it out loud", "wat staat erin?".
const READ_DOC = /^(?:lees|read)\s+(.+?)(?:\s+(?:voor|hardop|aloud|out\s+loud|to\s+me))?$/;
const READ_DOC_WHAT = /^(?:wat\s+staat\s+er\s+in(?:\s+(?:het|dat|dit)\s+(?:bestand|document))?|what\s+does\s+it\s+say)$/;

// B156: "vat het samen", "vat de tweede samen", "summarize it", "wat staat erin over de betaling?".
const SUMMARIZE = /^(?:vat\s+(.+?)\s+samen|maak\s+een\s+samenvatting(?:\s+van\s+(.+))?|summari[sz]e\s+(.+)|give\s+me\s+a\s+summary(?:\s+of\s+(.+))?)$/;
const ASK_DOC = /^(?:wat\s+(?:staat|zegt)\s+(?:er\s+)?(?:in\s+)?(?:het|dat|dit)?\s*(?:document|bestand)?\s*over\s+(.+?)|what\s+does\s+it\s+say\s+about\s+(.+?))\??$/;
// B156: weer en nieuws. Na "in"/"voor"/"for" volgt de plaats (anders de plaats uit de instellingen).
// B200: ook "wat is het weer in Amsterdam", "het weer", "weer in Utrecht", "hoe warm wordt het", "temperatuur",
// "weersverwachting", "forecast". Niet bij "doe het weer" (weer = opnieuw): alleen na een vraag- of toonwoord.
const WEATHER = /(?:\b(?:wat\s+is|hoe\s+is|geef|toon|vertel)\b[^.?!]*\bhet\s+weer\b|^(?:en\s+)?(?:het\s+)?weer(?:\s+(?:in|voor|te|van)\s+[a-z][^?]*)?\??$|\bweersverwachting\b|\btemperatuur\b|\bhoe\s+(?:warm|koud)\b|\bforecast\b|\btemperature\b|\bweer(?:bericht)?\b.*\b(?:vandaag|morgen|nu|wordt|is)\b|\b(?:wat\s+voor|hoe\s+is\s+het|hoe\s+wordt\s+het)\s+weer\b|\bweerbericht\b|\b(?:gaat|zal)\s+het\s+(?:morgen\s+|vandaag\s+)?regenen\b|\bregent\s+het\b|\bweather\b|\bwill\s+it\s+rain\b|\bis\s+it\s+raining\b)/;
const WEATHER_PLACE = /\b(?:in|for|te)\s+([a-z][a-z' -]{1,40})/g;
const NEWS = /\b(?:nieuws|news|headlines|wat\s+(?:er\s+)?(?:gebeurt|speelt)\s+(?:er\s+)?in\s+nederland|what'?s\s+happening)\b/;
const TECH = /\b(?:tech(?:nologie|nology)?|ai|kunstmatige\s+intelligentie|computers?|gadgets?|it)\b/;

// "haal mijn Shopify-bestellingen op", "ververs de winkelgegevens", "sync woocommerce", "fetch my orders".
// Bewust smal: alleen ophalen/verversen. Een bredere vraag ("controleer mijn voorraad en voorkom …") gaat naar de AI.
const SHOP_VERB = /\b(?:haal|ophalen|ververs|vernieuw|synchroniseer|sync|fetch|refresh|pull|update)\b/;
const SHOP_NOUN = /\b(?:bestelling(?:en)?|orders?|winkel(?:s|gegevens)?|webshop|webwinkel|shop|store|shopify|woocommerce|woo|bol(?:\.com)?|aanbieding(?:en)?)\b/;
function shopSyncStep(clause: string): AriaStep | null {
  if (clause.length > 90 || !SHOP_VERB.test(clause) || !SHOP_NOUN.test(clause)) return null;
  // "haal ... op" hoort bij elkaar; "haal de afbeeldingen van shopify.com" is geen winkel ophalen.
  if (/\bhaal\b/.test(clause) && !/\bop\b/.test(clause)) return null;
  const shops: ShopId[] = [];
  if (/\bshopify\b/.test(clause)) shops.push("shopify");
  if (/\bwoo(?:commerce)?\b/.test(clause)) shops.push("woo");
  if (/\bbol(?:\.com)?\b/.test(clause)) shops.push("bol");
  return { type: "shopSync", shops: shops.length ? shops : ["shopify", "woo", "bol"] };
}

// "open het bestand verkooprapport-2025.xlsx", "open verkooprapport.xlsx", "open the file notes.txt".
const OPEN_NAMED = /^(?:open|toon|laat\s+zien|show)\s+(?:(?:het|de|mijn|m'n|the|my)\s+)?(?:(?:bestand|document|file)\s+(.+)|(\S+\.[a-z0-9]{2,5}))$/;
const WEB_TLD = /\.(?:com|nl|org|net|io|ai|be|de|eu|co|app|dev|shop|info|tv|me|uk|fr|es|it)(?:\/\S*)?$/;
function openNamedStep(body: string): AriaStep | null {
  const m = OPEN_NAMED.exec(body);
  const query = (m?.[1] ?? m?.[2] ?? "").trim();
  // B278: "open bol.com" is een website, geen bestand (alleen bij een kale naam met een web-extensie).
  if (!m?.[1] && WEB_TLD.test(query)) return null;
  return query && query.length <= 120 ? { type: "openNamed", query } : null;
}

function weatherStep(clause: string): AriaStep | null {
  if (!WEATHER.test(clause)) return null;
  const day: 0 | 1 = /\b(?:morgen|tomorrow)\b/.test(clause) ? 1 : 0;
  // De laatste "in <plaats>" telt ("wat voor weer is het morgen in Den Haag").
  const all = [...clause.matchAll(WEATHER_PLACE)];
  const raw = all.length ? all[all.length - 1][1].replace(/\b(?:vandaag|morgen|today|tomorrow|nu|now)\b/g, "").replace(/\?/g, "").trim() : "";
  const place = raw && !/^(?:de|het|een|the|a)$/.test(raw) ? raw : "";
  return { type: "weather", place, day };
}

// B158: "zoek op internet naar …", "zoek online …", "search the web for …", "wat zegt wikipedia over …".
const WEB_SEARCH = /^(?:zoek|search|look\s+up)\s+(?:(?:op|on)\s+(?:het\s+|the\s+)?(?:internet|web)|online|(?:the\s+)?(?:internet|web))\s+(?:naar\s+|for\s+)?(.{2,200})$|^(?:wat\s+zegt|what\s+does)\s+wikipedia\s+(?:over|say\s+about)\s+(.{2,200}?)\??$/;

function webSearchStep(clause: string): AriaStep | null {
  const m = clause.match(WEB_SEARCH);
  const q = m ? (m[1] ?? m[2] ?? "").replace(/\?$/, "").trim() : "";
  return q ? { type: "webSearch", query: q } : null;
}

function newsStep(clause: string): AriaStep | null {
  if (!NEWS.test(clause)) return null;
  return { type: "news", topic: TECH.test(clause) ? "tech" : "algemeen" };
}

function followUp(clause: string, ctx: AriaContext | null | undefined): AriaStep | null {
  if (!ctx?.files.length) return null;
  const sum = clause.match(SUMMARIZE);
  if (sum) {
    const i = pickFile(sum[1] ?? sum[2] ?? sum[3] ?? sum[4] ?? "het", ctx);
    if (i !== null) return { type: "summarizeDoc", file: ctx.files[i], question: null };
  }
  const current = ctx.files[ctx.last ?? 0] ?? ctx.files[0];
  const ask = clause.match(ASK_DOC);
  if (ask) return { type: "summarizeDoc", file: current, question: (ask[1] ?? ask[2]).trim() };
  if (READ_DOC_WHAT.test(clause)) return { type: "readDoc", file: current };
  const rd = clause.match(READ_DOC);
  if (rd) {
    const i = pickFile(rd[1], ctx);
    if (i !== null) return { type: "readDoc", file: ctx.files[i] };
  }
  const m = clause.match(FOLLOW);
  if (!m) return null;
  const i = pickFile(m[1].replace(/\s+(?:maar|dan|please|alsjeblieft|even)$/, "").trim(), ctx);
  if (i === null) return null;
  return { type: "openFound", file: ctx.files[i], app: ctx.openWith };
}

function today(): string {
  const d = new Date();
  return `Project ${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** B129: bestandsbeheer en sluiten (alleen hele zin, niet gesplitst op "en": namen kunnen "en" bevatten). */
function manage(body: string, text: string, targets: AriaTargets, ctx: AriaContext | null | undefined): AriaStep | null {
  if (STOP_ALL.test(body)) return { type: "stopAll" };
  if (RUNNING_APPS.test(body)) return { type: "runningApps" };
  if (SUBMIT_FORM.test(body)) return { type: "submitForm" };
  if (CAPABILITIES.test(body)) return { type: "capabilities" };
  if (MODEL_CHOICE.test(body)) return { type: "modelChoice" };
  for (const re of EXPERIENCE) {
    const m = body.match(re);
    if (!m) continue;
    const who = norm(m[1]);
    const agent = (targets.agents ?? []).find(([id, name]) => norm(name) === who || norm(id) === who);
    if (agent) return { type: "experience", agent: agent[0], agentName: agent[1] };
  }
  if (HISTORY.test(body)) return { type: "history" };
  const plan = body.match(PLAN);
  if (plan) {
    const goal = plan[1].trim();
    const query = norm(goal).replace(/-/g, " ").replace(PLAN_FILLER, " ").replace(/\s+/g, " ").trim();
    const apps = (targets.installed ?? []).filter((a) => (a.project ?? []).length).map((a) => ({ id: a.id, name: a.name, project: [...(a.project ?? [])] }));
    const ids = PLAN_AGENTS.find(([re]) => re.test(norm(goal)))?.[1] ?? [];
    const found = ids.map((id) => (targets.agents ?? []).find(([a]) => a === id)).find(Boolean);
    if (query && apps.length) return { type: "plan", goal, query, apps, agent: found ? { id: found[0], name: found[1] } : null };
  }
  const fill = fillStep(body, text);
  if (fill) return fill;
  for (const re of FOCUS) {
    const m = body.match(re);
    if (!m) continue;
    const t = m[1].replace(FILLER, " ").replace(/\s+/g, " ").trim();
    const program = (targets.installed ?? []).find((a) => a.aliases.some((x) => norm(x) === t));
    if (program) return { type: "focus", id: program.id, name: program.name };
  }
  const p = body.match(PROJECT);
  if (p) {
    const n = p[1].trim();
    return n.length <= 60 ? { type: "project", name: rawName(text, n), files: [], mode: "copy" } : null;
  }
  const o = body.match(ORGANIZE);
  if (o && ctx?.files.length) {
    const n = (o[2] ?? "").trim();
    if (n.length > 60) return null;
    if (n && targets.folders.some((f) => f.aliases.some((a) => norm(a) === n))) return null;
    const name = n ? rawName(text, n) : today();
    return { type: "project", name, files: ctx.files, mode: /^(?:verplaats|move)$/.test(o[1]) ? "move" : "copy" };
  }
  const r = body.match(RENAME);
  if (r && ctx?.files.length) {
    const hit = ORDINAL.find(([re]) => re.test(r[1].trim()));
    const n = r[2].trim();
    if (!hit || hit[1] >= ctx.files.length || !n || n.length > 60) return null;
    return { type: "rename", file: ctx.files[hit[1]], name: rawName(text, n) };
  }
  const c = body.match(CLOSE);
  if (c) {
    const t = c[1].replace(FILLER, " ").replace(/\s+/g, " ").trim();
    const program = (targets.installed ?? []).find((a) => a.aliases.some((x) => norm(x) === t));
    if (program) return { type: "close", id: program.id, name: program.name };
  }
  return null;
}

/** Bekende websites bij naam (B278): "ga naar google". Alleen openen; inloggen en verder doen blijft bij jou. */
const KNOWN_SITES: Record<string, [string, string]> = {
  google: ["https://www.google.com", "Google"],
  gmail: ["https://mail.google.com", "Gmail"],
  youtube: ["https://www.youtube.com", "YouTube"],
  wikipedia: ["https://nl.wikipedia.org", "Wikipedia"],
  chatgpt: ["https://chatgpt.com", "ChatGPT"],
  claude: ["https://claude.ai", "Claude"],
  facebook: ["https://www.facebook.com", "Facebook"],
  instagram: ["https://www.instagram.com", "Instagram"],
  linkedin: ["https://www.linkedin.com", "LinkedIn"],
  tiktok: ["https://www.tiktok.com", "TikTok"],
  "google maps": ["https://www.google.com/maps", "Google Maps"],
  maps: ["https://www.google.com/maps", "Google Maps"],
  bol: ["https://www.bol.com", "bol.com"],
  marktplaats: ["https://www.marktplaats.nl", "Marktplaats"],
};
const BROWSER_WORDS = /^(?:browser|webbrowser|internetbrowser|internet|web)$/;
const DOMAIN = /^(?:https?\s+)?((?:[a-z0-9-]+\.)+[a-z]{2,24})(?:\s.*)?$/;
const GOOGLE_SEARCH = /^(?:zoek\s+(?:op|via|met)\s+google(?:\s+(?:naar|op))?|google(?:\s+(?:naar|op))?|search\s+google\s+for|search\s+for\s+(.+?)\s+on\s+google)\s+(.{2,200})$/;

/** "zoek op google naar fietsen" → Google-zoekresultaten in het browservenster. */
function googleStep(clause: string): AriaStep | null {
  const m = GOOGLE_SEARCH.exec(clause);
  const q = m ? (m[2] ?? m[1] ?? "").trim() : "";
  if (!q) return null;
  return { type: "url", input: `https://www.google.com/search?q=${encodeURIComponent(q)}`, name: `Google: ${q}` };
}

/** Een website uit de zin (B278): "open de browser", "ga naar google", "open bol.com". Volledige adressen uit de ruwe tekst. */
function webStep(t: string, raw: string): AriaStep | null {
  if (BROWSER_WORDS.test(t)) return { type: "url", input: "https://www.google.com", name: "je browser", home: true };
  const known = KNOWN_SITES[t];
  if (known) return { type: "url", input: known[0], name: known[1] };
  const full = /https?:\/\/[^\s"'<>]+/i.exec(raw)?.[0];
  if (full && /^https?\b/.test(t)) return { type: "url", input: full, name: full.replace(/^https?:\/\//i, "").split("/")[0] };
  const d = DOMAIN.exec(t);
  if (d) return { type: "url", input: `https://${d[1]}`, name: d[1] };
  return null;
}

export function parseAriaCommand(text: string, pages: Page[], targets: AriaTargets, ctx?: AriaContext | null): AriaStep[] | null {
  const body = norm(text).replace(LEAD, "").replace(/^[,\s]+/, "");
  if (!body || body.length > 200) return null;
  const managed = manage(body, text, targets, ctx);
  if (managed) return [managed];
  // Een opdracht aan een agent ("laat Marketing posts bedenken en inplannen") is één zin: niet splitsen.
  const whole = delegation(body, targets);
  if (whole) return [whole];
  // Een bestandsnaam bevat punten en streepjes: als geheel herkennen, niet in stukken knippen.
  const named = openNamedStep(body);
  if (named) return [named];
  const clauses = body.split(SPLIT).filter(Boolean);
  if (clauses.length === 0 || clauses.length > 4) return null;
  const aliases = pageAliases(pages);
  const steps: AriaStep[] = [];
  for (const clause of clauses) {
    const lastSite = [...steps].reverse().find((s) => s.type === "site") as Extract<AriaStep, { type: "site" }> | undefined;
    // "laat zien wat er loopt" na Meta Ads: lopende campagnes lezen.
    if (RUNNING.test(clause) && (lastSite?.id === "meta-ads" || /campagn|campaign|meta|advertent|ads\b/.test(clause))) {
      steps.push({ type: "campaigns" });
      continue;
    }
    // B156: weer en nieuws (live, met bron).
    const live = googleStep(clause) ?? shopSyncStep(clause) ?? webSearchStep(clause) ?? weatherStep(clause) ?? newsStep(clause);
    if (live) {
      steps.push(live);
      continue;
    }
    // Fase F (B126): dagoverzicht, opdracht aan een agent, en de stand daarvan.
    if (READ_PAGE.test(clause)) {
      steps.push({ type: "readPage" });
      continue;
    }
    if (TODAY.test(clause)) {
      steps.push({ type: "today" });
      continue;
    }
    if (STATUS.test(clause) && ctx?.work) {
      steps.push({ type: "workStatus", id: ctx.work });
      continue;
    }
    const delegate = delegation(clause, targets);
    if (delegate) {
      steps.push(delegate);
      continue;
    }
    // Fase C: "open het" / "open de tweede" na een zoekresultaat.
    const follow = steps.length === 0 ? followUp(clause, ctx) : null;
    if (follow) {
      steps.push(follow);
      continue;
    }
    // B124: nieuwste bestand; na een programma ("open Blender en laad mijn laatste avatar project")
    // wordt het één stap: dat programma openen met dat bestand.
    const lastStep = steps[steps.length - 1];
    const latest = latestParts(clause, targets);
    if (latest) {
      if (lastStep?.type === "program" && (LOAD_VERB.test(clause) || latest.kind === null)) {
        const app = (targets.installed ?? []).find((a) => a.id === lastStep.id);
        const exts = latest.exts.length ? latest.exts : app?.project ?? [];
        if (!exts.length) return null;
        steps[steps.length - 1] = { type: "openLatest", id: lastStep.id, name: lastStep.name, exts, query: latest.query };
        continue;
      }
      if (latest.kind) {
        const folder = latest.folder ?? (lastStep?.type === "folder" ? lastStep.id : null);
        steps.push({ type: "latest", kind: latest.kind, exts: latest.exts, query: latest.query, folder });
        continue;
      }
    }
    const query = searchQuery(clause);
    if (query) {
      steps.push({ type: "search", query });
      continue;
    }
    const t = target(clause);
    if (!t) return null;
    const app = (targets.apps ?? []).find((a) => a.aliases.some((x) => norm(x) === t));
    if (app) {
      steps.push({ type: "app", id: app.id, name: app.name });
      continue;
    }
    // Geïnstalleerd programma (B123): exacte naam, of de naam zonder versienummer.
    const program = (targets.installed ?? []).find((a) => a.aliases.some((x) => norm(x) === t));
    if (program) {
      steps.push({ type: "program", id: program.id, name: program.name });
      continue;
    }
    const theme = THEMES.find(([re]) => re.test(t));
    if (theme) {
      steps.push({ type: "theme", theme: theme[1] });
      continue;
    }
    const folder = targets.folders.find((f) => f.aliases.some((a) => norm(a) === t || norm(a) === t.replace(/\s+(?:map|folder)$/, "")));
    if (folder) {
      steps.push({ type: "folder", id: folder.id, name: folder.name });
      continue;
    }
    if (lastSite) {
      const d = targets.destinations.find((x) => x.id === lastSite.id);
      const sub = d?.subs.find((s) => s.aliases.some((a) => norm(a) === t));
      if (sub) {
        steps.push({ type: "site", id: lastSite.id, name: lastSite.name, sub: sub.id });
        continue;
      }
    }
    let site: AriaStep | null = null;
    for (const d of targets.destinations) {
      for (const a of d.aliases) {
        const na = norm(a);
        if (t === na) site = { type: "site", id: d.id, name: d.name, sub: null };
        else if (t.startsWith(`${na} `)) {
          const rest = t.slice(na.length + 1);
          const sub = d.subs.find((s) => s.aliases.some((x) => norm(x) === rest));
          if (sub) site = { type: "site", id: d.id, name: d.name, sub: sub.id };
        }
        if (site) break;
      }
      if (site) break;
    }
    if (site) {
      steps.push(site);
      continue;
    }
    const page = aliases.find(([a]) => a === t);
    if (page) {
      steps.push({ type: "page", page: page[1] });
      continue;
    }
    const web = webStep(t, text);
    if (web) {
      steps.push(web);
      continue;
    }
    return null;
  }
  // "open de browser en ga naar google": één venster, niet eerst een lege startpagina.
  return steps.filter((st, i) => !(st.type === "url" && st.home && steps.slice(i + 1).some((x) => x.type === "url")));
}

export interface AriaDeps {
  backend: Backend;
  lang: "nl" | "en" | "ar";
  navigate: (page: Page, focus?: string | null) => void;
  currentPage: () => Page;
  setTheme: (t: ThemeChoice) => void;
  currentTheme: () => ThemeChoice;
  stopActive: boolean;
  navigationOn: boolean;
  pageLabel: (p: Page) => string;
  /** Wachten (in tests korter). */
  wait?: (ms: number) => Promise<void>;
  /** Fase C: heeft de gebruiker op Stop gedrukt? Wordt vóór elke stap (en tijdens wachten) gecontroleerd. */
  cancelled?: () => boolean;
  /** Fase C: na elke stap de tussenstand (voor live voortgang). */
  onProgress?: (results: AriaResult[]) => void;
  /** Fase C: hoe vaak een stap die door een tijdelijke fout mislukt opnieuw mag (standaard 1). */
  retries?: number;
  /** B129: na "stop alles" de nieuwe noodstopstand doorgeven aan de app. */
  onStopAll?: (s: EmergencyStop) => void;
  /** B132: het formulier waarin ARIA het laatst iets invulde (uit het geheugen van het gesprek). */
  form?: { label: string; form: number } | null;
}

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

async function waitFor<T>(check: () => T | null | undefined | false | Promise<T | null | undefined | false>, tries: number, ms: number, wait: (ms: number) => Promise<void>): Promise<T | null> {
  for (let i = 0; i < tries; i++) {
    const v = await check();
    if (v) return v;
    await wait(ms);
  }
  return null;
}

function money(cents: number, lang: string): string {
  return new Intl.NumberFormat(lang === "en" ? "en-GB" : lang === "ar" ? "ar" : "nl-NL", { style: "currency", currency: "EUR" }).format(cents / 100);
}

/** Voert de stappen na elkaar uit; stopt bij de eerste stap die niet lukt. */
export async function runAriaSteps(steps: AriaStep[], d: AriaDeps): Promise<AriaResult[]> {
  const t = (key: Parameters<typeof translate>[1], vars?: Record<string, string | number>) => translate(d.lang, key, vars);
  const wait = d.wait ?? sleep;
  const errText = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
  const out: AriaResult[] = [];
  const siteTabs = new Map<string, string>();
  const log = (kind: Parameters<Backend["ariaLog"]>[0], target: string, outcome: AriaOutcome, detail = "") =>
    d.backend.ariaLog(kind, target, outcome === "gestopt" ? "geblokkeerd" : outcome, detail).catch(() => undefined);
  const kindOf = (s: AriaStep): Parameters<Backend["ariaLog"]>[0] =>
    s.type === "folder" ? "map" : s.type === "site" || s.type === "url" ? "website" : s.type === "theme" ? "weergave" : s.type === "page" ? "scherm" : s.type === "app" || s.type === "program" || s.type === "openLatest" ? "app" : s.type === "latest" ? "zoeken" : s.type === "openFound" || s.type === "readDoc" || s.type === "summarizeDoc" ? "bestand" : s.type === "delegate" || s.type === "workStatus" || s.type === "today" ? "lezen" : s.type === "search" || s.type === "webSearch" ? "zoeken" : s.type === "project" || s.type === "rename" ? "bestand" : s.type === "close" || s.type === "focus" ? "app" : s.type === "fill" || s.type === "submitForm" ? "website" : "lezen";

  // Welke pagina: die ARIA in deze opdracht opende, anders het laatst geopende tabblad.
  const activeTab = async () => {
    const all = [...(await d.backend.browserTabs()), ...(await d.backend.browserEmbedTabs().catch(() => []))];
    const own = [...siteTabs.values()].pop();
    const tab = (own && all.find((x) => x.label === own)) || all[all.length - 1];
    return tab && tab.url && tab.url !== "about:blank" ? tab : null;
  };
  const retries = d.retries ?? 1;
  const tried = new Map<number, number>();
  for (let i = 0; i < steps.length; i++) {
    const step = steps[i];
    let r: AriaResult;
    // Stop gedrukt: deze en de volgende stappen gebeuren niet (eerlijk "gestopt", niet "mislukt").
    if (d.cancelled?.()) {
      r = { step, outcome: "gestopt", message: t("aria.stopped", { n: steps.length - i }) };
      out.push(r);
      d.onProgress?.([...out]);
      await log(kindOf(step), "gestopt door de gebruiker", "geblokkeerd", `${steps.length - i} stap(pen) niet uitgevoerd`);
      break;
    }
    // Noodstop: alles buiten ARNET staat stil; een ARNET-scherm openen kan nog (om hem uit te zetten).
    if (d.stopActive && step.type !== "page" && step.type !== "stopAll") {
      r = { step, outcome: "geblokkeerd", message: t("aria.stop") };
      out.push(r);
      await log(kindOf(step), "noodstop", "geblokkeerd");
      break;
    }
    if (!d.navigationOn && step.type !== "campaigns" && step.type !== "stopAll") {
      r = { step, outcome: "geblokkeerd", message: t("aria.off"), next: { label: t("aria.toSettings"), page: "settings", focus: "aria" } };
      out.push(r);
      break;
    }
    try {
      if (step.type === "stopAll") {
        // Veilig richting: alleen áán. Gelukt pas als de noodstop echt aan staat.
        await d.backend.setEmergencyStop(true, "Gevraagd aan ARIA: stop alles");
        const now = await d.backend.getEmergencyStop();
        d.onStopAll?.(now);
        r = now.active ? { step, outcome: "gelukt", message: t("aria.stopAllOk") } : { step, outcome: "mislukt", message: t("aria.stopAllFail") };
        await log("scherm", "noodstop", r.outcome, "stop alles (ARIA)");
      } else if (step.type === "project") {
        const rep = await d.backend.ariaOrganize(step.name, step.files.map((f) => f.path), step.mode, false);
        r = reportResult(step, rep);
        if (rep.permission === "bevestigen") r = { ...r, confirm: { kind: "move", name: step.name, files: step.files.map((f) => f.path) } };
      } else if (step.type === "rename") {
        const rep = await d.backend.ariaRename(step.file.path, step.name, false);
        r = reportResult(step, rep);
        if (rep.permission === "bevestigen") r = { ...r, confirm: { kind: "rename", path: step.file.path, name: step.name } };
      } else if (step.type === "focus") {
        const res = await d.backend.ariaFocusApp(step.id);
        // "gelukt" alleen als het systeem bevestigt dat het venster vooraan staat.
        r =
          res.status === "voorgrond"
            ? { step, outcome: "gelukt", message: res.message }
            : res.status === "toestemming"
              ? { step, outcome: "geblokkeerd", message: res.message, allow: { id: step.id, name: step.name } }
              : res.status === "doorgegeven"
                ? { step, outcome: "onbekend", message: res.message }
                : { step, outcome: "mislukt", message: res.message };
      } else if (step.type === "fill") {
        const tab = await activeTab();
        if (!tab) {
          r = { step, outcome: "mislukt", message: t("aria.readNoTab") };
        } else {
          const res = await d.backend.ariaFormFill(tab.label, step.field, step.value);
          const outcome: AriaOutcome = res.status === "ingevuld" ? "gelukt" : res.status === "geweigerd" ? "geblokkeerd" : res.status === "niet_gecontroleerd" ? "onbekend" : "mislukt";
          r = { step, outcome, message: res.message };
          if (res.status === "ingevuld" && res.form >= 0) r = { ...r, form: { label: tab.label, form: res.form }, confirm: { kind: "submit", label: tab.label, form: res.form } };
        }
      } else if (step.type === "plan") {
        // Alleen plannen: niets openen of opdragen tot de gebruiker op "Plan uitvoeren" klikt.
        const exts = [...new Set(step.apps.flatMap((a) => a.project))];
        const files = (await d.backend.ariaLatestFiles(exts, step.query, null)).slice(0, 5);
        if (!files.length) {
          r = { step, outcome: "mislukt", message: t("aria.planNone", { what: step.query }) };
        } else if (files.length > 1 && files[0].modified !== null && files[1].modified !== null && files[0].modified - files[1].modified < 120) {
          r = { step, outcome: "onbekend", message: t("aria.planChoose"), files };
        } else {
          const file = files[0];
          const ext = file.name.split(".").pop()!.toLowerCase();
          const app = step.apps.find((a) => a.project.includes(ext)) ?? null;
          const plan: AriaStep[] = [{ type: "openFound", file, app: app ? { id: app.id, name: app.name } : null }];
          const lines = [t("aria.planOpen", { file: file.name, app: app?.name ?? t("aria.planDefaultApp") })];
          if (step.agent) {
            const task = `Ga verder met "${step.goal}". Werkbestand: ${file.name}. Maak een voorstel voor de volgende stap en lever het resultaat als bestand in de ARNET-map; verander het werkbestand niet zonder akkoord.`;
            plan.push({ type: "delegate", agent: step.agent.id, agentName: step.agent.name, task });
            lines.push(t("aria.planDelegate", { name: step.agent.name }));
          } else {
            lines.push(t("aria.planNoAgent"));
          }
          r = { step, outcome: "onbekend", message: `${t("aria.planTitle", { goal: step.goal })}\n${lines.map((l, n) => `${n + 1}. ${l}`).join("\n")}\n${t("aria.planAsk")}`, plan };
        }
        await log("lezen", `plan: ${step.goal.slice(0, 80)}`, r.outcome, files.length ? files[0].name : "geen bestand");
      } else if (step.type === "experience") {
        const x = await d.backend.ariaAgentExperience(step.agent);
        const parts: string[] = [];
        parts.push(x.werkwijzen.length ? `${t("aria.expWorks", { name: x.agent })}\n${x.werkwijzen.slice(0, 3).map((w) => `• ${w.tools.join(" → ")} (${w.keer}×, ${Math.round(w.geslaagd * 100)}% ${t("aria.expDone")})`).join("\n")}` : t("aria.expNoWorks", { name: x.agent }));
        if (x.faalredenen.length) parts.push(`${t("aria.expFails")}\n${x.faalredenen.slice(0, 3).map((f) => `• ${f.tool}: ${f.soort} (${f.keer}×)`).join("\n")}`);
        r = { step, outcome: "gelukt", message: parts.join("\n") };
      } else if (step.type === "modelChoice") {
        const list = await d.backend.ariaModelChoices();
        r = list.length
          ? { step, outcome: "gelukt", message: `${t("aria.modelTitle")}\n${list.map((c) => `• ${c.agent}: ${c.model} — ${c.reden}`).join("\n")}` }
          : { step, outcome: "gelukt", message: t("aria.modelNone") };
      } else if (step.type === "history") {
        const items = await d.backend.ariaHistory(10);
        const when = (iso: string) => {
          const dt = new Date(iso);
          return Number.isNaN(dt.getTime()) ? iso : dt.toLocaleString(d.lang === "en" ? "en-GB" : d.lang === "ar" ? "ar" : "nl-NL", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
        };
        r = items.length
          ? { step, outcome: "gelukt", message: `${t("aria.histTitle", { n: items.length })}\n${items.map((h) => `• ${when(h.time)} · ${h.action}: ${t(`aria.state.${h.outcome}` as Parameters<typeof translate>[1])}${h.detail ? ` — ${h.detail.slice(0, 120)}` : ""}${h.task_id ? ` (${h.task_id})` : ""}`).join("\n")}` }
          : { step, outcome: "gelukt", message: t("aria.histNone") };
      } else if (step.type === "summarizeDoc") {
        const sum = await d.backend.ariaSummarizeDocument(step.file.path, step.question);
        const head = step.question ? t("aria.sum.answer", { name: sum.name }) : t("aria.sum.title", { name: sum.name });
        const parts = [head, sum.text, ...(sum.partial ? [t("aria.sum.partial")] : []), ...sum.warnings.map((w) => `⚠ ${w}`)];
        r = { step, outcome: "gelukt", message: parts.join("\n") };
      } else if (step.type === "shopSync") {
        // Elke winkel apart, zodat één mislukte winkel de andere niet verbergt. Nooit "gelukt" zonder echte uitkomst.
        const notLinked = (m: string) => /^Vul eerst|niet gekoppeld|geen webshop|geen winkel/i.test(m);
        const lines: string[] = [];
        let ok = 0;
        let failed = 0;
        for (const shop of step.shops) {
          const name = shop === "shopify" ? "Shopify" : shop === "woo" ? "WooCommerce" : "bol.com";
          try {
            let detail: string;
            if (shop === "shopify") {
              const sum = await d.backend.shopifySyncNow();
              detail = t("aria.shop.dShopify", { products: sum.product_count, orders: sum.orders_today });
            } else if (shop === "woo") {
              detail = t("aria.shop.dItems", { n: (await d.backend.wooSyncNow()).items });
            } else {
              detail = t("aria.shop.dOffers", { n: (await d.backend.bolSyncNow()).offers });
            }
            ok += 1;
            lines.push(t("aria.shop.ok", { shop: name, detail }));
          } catch (e) {
            const msg = errText(e);
            // Niet gekoppeld en niet uitdrukkelijk gevraagd: overslaan in plaats van een fout melden.
            if (notLinked(msg) && step.shops.length > 1) continue;
            failed += 1;
            lines.push(t("aria.shop.fail", { shop: name, reason: msg }));
          }
        }
        if (ok === 0 && failed === 0) {
          r = { step, outcome: "geblokkeerd", message: t("aria.shop.none"), next: { label: t("aria.shop.connect"), page: "settings", focus: "webshop" } };
        } else {
          r = { step, outcome: ok > 0 ? "gelukt" : "mislukt", message: lines.join("\n") };
          if (failed > 0) r.next = { label: t("aria.shop.connect"), page: "settings", focus: "webshop" };
        }
        await log("lezen", `winkel: ${step.shops.join(", ")}`, r.outcome, lines.join(" | "));
      } else if (step.type === "openNamed") {
        const files = await d.backend.ariaSearchFiles(step.query);
        const exact = files.filter((f) => f.name.toLowerCase() === step.query.toLowerCase());
        const pick = exact.length === 1 ? exact[0] : files.length === 1 ? files[0] : null;
        if (files.length === 0) {
          // Niets gevonden: dat zeggen, en niet doen alsof er iets is geopend.
          r = { step, outcome: "mislukt", message: t("aria.fileMissing", { q: step.query }) };
          await log("bestand", step.query, "mislukt", "niet gevonden in de bekende mappen");
        } else if (pick) {
          const opened = await openFoundFile(d.backend, pick, d.lang);
          r = { step, outcome: opened.ok ? "onbekend" : "mislukt", message: opened.message };
        } else {
          r = { step, outcome: "gelukt", message: t("aria.filesFound", { n: files.length, q: step.query }), files };
          await log("zoeken", step.query, "gelukt", `${files.length} bestand(en) gevonden`);
        }
      } else if (step.type === "weather") {
        const w = await d.backend.ariaWeather(step.place, step.day);
        const nr = (n: number) => n.toLocaleString(d.lang === "en" ? "en-GB" : "nl-NL", { maximumFractionDigits: 1 });
        const lines = [t("aria.wx.line", { place: w.plaats, when: t(w.dag ? "aria.wx.tomorrow" : "aria.wx.today"), desc: w.omschrijving })];
        if (w.temp_nu !== null) lines.push(t("aria.wx.now", { t: nr(w.temp_nu) }));
        if (w.temp_min !== null && w.temp_max !== null) lines.push(t("aria.wx.range", { min: nr(w.temp_min), max: nr(w.temp_max) }));
        if (w.regenkans !== null) lines.push(t("aria.wx.rain", { p: w.regenkans }));
        lines.push(t("aria.src", { src: `${w.bron} (${w.bron_url})`, time: new Date(w.opgehaald).toLocaleTimeString(d.lang === "en" ? "en-GB" : "nl-NL", { hour: "2-digit", minute: "2-digit" }) }));
        r = { step, outcome: "gelukt", message: lines.join(" "), weather: w };
      } else if (step.type === "webSearch") {
        const res = await d.backend.ariaWebSearch(step.query);
        const lines = [t("aria.web.title", { q: res.vraag, src: res.aanbieder }), ...res.treffers.map((h) => `• ${h.titel}${h.fragment ? ` — ${h.fragment.slice(0, 160)}` : ""}\n  ${h.url}`)];
        if (!res.treffers.length) lines.push(t("aria.web.none"));
        if (res.aanbieder === "Wikipedia") lines.push(t("aria.web.wikiNote"));
        r = { step, outcome: "gelukt", message: lines.join("\n") };
      } else if (step.type === "news") {
        const n = await d.backend.ariaNews(step.topic);
        const when = (iso: string | null) => (iso ? new Date(iso).toLocaleString(d.lang === "en" ? "en-GB" : "nl-NL", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }) : "");
        const lines = [t(n.onderwerp === "tech" ? "aria.news.tech" : "aria.news.general"), ...n.berichten.map((b) => `• ${b.titel} — ${b.bron}${b.tijd ? `, ${when(b.tijd)}` : ""}\n  ${b.link}`)];
        if (!n.berichten.length) lines.push(t("aria.news.none"));
        if (n.mislukt.length) lines.push(`⚠ ${n.mislukt.join("; ")}`);
        r = { step, outcome: "gelukt", message: lines.join("\n"), news: n };
      } else if (step.type === "readDoc") {
        const doc = await d.backend.ariaReadDocument(step.file.path);
        const parts = [t("aria.docTitle", { name: doc.name, words: doc.words }), doc.truncated ? `${doc.text}…` : doc.text, ...doc.warnings.map((w) => `⚠ ${w}`)];
        if (doc.truncated) parts.push(t("aria.docMore"));
        // Tekst uit het document wordt alleen getoond/voorgelezen, nooit uitgevoerd.
        r = { step, outcome: "gelukt", message: parts.join("\n") };
      } else if (step.type === "capabilities") {
        const caps = await d.backend.ariaCapabilities();
        const lines = caps.map((c) => `• ${c.name}: ${t(`aria.cap.${c.status}` as Parameters<typeof translate>[1])} (${t("aria.capOps", { n: c.operations.filter((o) => o.allowed).length, m: c.operations.length })})${c.next ? ` — ${c.next}` : ""}`);
        r = { step, outcome: "gelukt", message: `${t("aria.capTitle")}\n${lines.join("\n")}` };
        await log("lezen", "wat ARIA kan", "gelukt", `${caps.length} koppelingen`);
      } else if (step.type === "submitForm") {
        // Nooit meteen versturen: altijd eerst een Bevestigen-knop.
        const f = d.form ?? null;
        r = f ? { step, outcome: "onbekend", message: t("aria.submitAsk"), confirm: { kind: "submit", label: f.label, form: f.form } } : { step, outcome: "mislukt", message: t("aria.submitNone") };
      } else if (step.type === "readPage") {
        const tab = await activeTab();
        if (!tab) {
          r = { step, outcome: "mislukt", message: t("aria.readNoTab") };
        } else {
          const page = await d.backend.ariaReadPage(tab.url);
          const parts = [t("aria.readTitle", { title: page.title || tab.title || tab.url })];
          if (page.headings.length) parts.push(`${t("aria.readHeadings")}\n${page.headings.map((h) => `• ${h}`).join("\n")}`);
          if (page.text) parts.push(page.text.length > 500 ? `${page.text.slice(0, 500)}…` : page.text);
          parts.push(...page.warnings.map((w) => `⚠ ${w}`));
          parts.push(page.note);
          // Paginatekst wordt alleen getoond/voorgelezen, nooit als opdracht uitgevoerd.
          r = { step, outcome: page.login_required ? "inloggen" : "gelukt", message: parts.join("\n") };
        }
        await log("lezen", tab?.url ? `pagina: ${tab.url.slice(0, 100)}` : "pagina", r.outcome);
      } else if (step.type === "runningApps") {
        const list = await d.backend.ariaRunningApps();
        r = { step, outcome: "gelukt", message: list.length ? `${t("aria.runningList", { n: list.length })}\n${list.map((a) => `• ${a.name}`).join("\n")}` : t("aria.runningNone") };
        await log("lezen", "draaiende programma's", "gelukt", `${list.length} programma('s)`);
      } else if (step.type === "close") {
        const res = await d.backend.ariaCloseApp(step.id, false);
        r = res.status === "bevestigen" ? { step, outcome: "onbekend", message: res.message, confirm: { kind: "close", id: step.id, name: step.name } } : { step, outcome: "mislukt", message: res.message };
      } else if (step.type === "page") {
        d.navigate(step.page);
        const ok = await waitFor(() => d.currentPage() === step.page, 10, 60, wait);
        r = ok ? { step, outcome: "gelukt", message: t("aria.pageOk", { name: d.pageLabel(step.page) }) } : { step, outcome: "mislukt", message: t("aria.pageFail", { name: d.pageLabel(step.page) }) };
        await log("scherm", d.pageLabel(step.page), r.outcome);
      } else if (step.type === "theme") {
        d.setTheme(step.theme);
        const ok = await waitFor(() => d.currentTheme() === step.theme, 10, 60, wait);
        r = ok ? { step, outcome: "gelukt", message: t(step.theme === "donker" ? "aria.themeDark" : "aria.themeLight") } : { step, outcome: "mislukt", message: t("aria.themeFail") };
        await log("weergave", step.theme, r.outcome);
      } else if (step.type === "folder") {
        await d.backend.ariaOpenFolder(step.id);
        // Of het venster echt opengaat, ziet ARNET niet: eerlijk "doorgegeven", niet "gelukt".
        r = { step, outcome: "onbekend", message: t("aria.folderAsked", { name: folderName(step, d.lang) }) };
        await log("map", step.name, "onbekend", "doorgegeven aan het bestandsbeheer van het systeem");
      } else if (step.type === "app") {
        await d.backend.ariaOpenApp(step.id);
        // Of het venster verschijnt, ziet ARNET niet: eerlijk "doorgegeven".
        r = { step, outcome: "onbekend", message: t("aria.appAsked", { name: appName(step, d.lang) }) };
        await log("app", step.name, "onbekend", "doorgegeven aan het systeem");
      } else if (step.type === "program") {
        const res = await d.backend.ariaLaunchApp(step.id);
        if (res.status === "toestemming") {
          r = { step, outcome: "geblokkeerd", message: res.message, allow: { id: step.id, name: step.name } };
        } else {
          // "gelukt" alleen als ARNET het programma echt ziet draaien.
          r = { step, outcome: res.status === "doorgegeven" ? "onbekend" : "gelukt", message: res.message };
        }
        await log("app", step.name, r.outcome, res.status);
      } else if (step.type === "delegate") {
        await d.backend.ariaCheck("opdrachten");
        const w = await d.backend.workCreate({ agent_id: step.agent, title: step.task.slice(0, 200), description: step.task, required_outputs: "", acceptance_criteria: "", priority: 2 });
        // Gelukt = de opdracht staat echt in de takenmotor (nummer terug); het werk zelf volgt.
        r = { step, outcome: "gelukt", message: t("aria.delegated", { id: w.id, name: w.agent_name }), work: w.id };
        await log("lezen", `opdracht #${w.id} → ${w.agent_name}`, "gelukt", step.task.slice(0, 120));
      } else if (step.type === "workStatus") {
        const w = (await d.backend.workList()).find((x) => x.id === step.id);
        if (!w) {
          r = { step, outcome: "mislukt", message: t("aria.workGone", { id: step.id }) };
        } else {
          const extra = w.result || w.next_action;
          r = { step, outcome: "gelukt", message: `${t("aria.workState", { id: w.id, name: w.agent_name, state: t(`aria.ws.${w.state}`) })}${extra ? `\n${extra}` : ""}`, work: w.id };
        }
      } else if (step.type === "today") {
        await d.backend.ariaCheck("lezen");
        const day = await d.backend.workToday();
        const line = (x: { id: number; agent: string; title: string; note: string; evidence: number }) => `• #${x.id} ${x.agent}: ${x.title}${x.note ? ` — ${x.note}` : ""}${x.evidence ? ` (${x.evidence} bewijs)` : ""}`;
        const parts: string[] = [];
        if (day.done.length) parts.push(`${t("aria.todayDone", { n: day.done.length })}\n${day.done.map(line).join("\n")}`);
        if (day.waiting.length) parts.push(`${t("aria.todayWaiting", { n: day.waiting.length })}\n${day.waiting.map(line).join("\n")}`);
        if (day.busy.length) parts.push(t("aria.todayBusy", { n: day.busy.length }));
        if (day.failed.length) parts.push(`${t("aria.todayFailed", { n: day.failed.length })}\n${day.failed.map(line).join("\n")}`);
        r = { step, outcome: "gelukt", message: parts.length ? parts.join("\n") : t("aria.todayNone") };
        await log("lezen", "dagoverzicht", "gelukt", `${day.done.length} klaar, ${day.waiting.length} wacht, ${day.busy.length} bezig, ${day.failed.length} mislukt`);
      } else if (step.type === "openFound") {
        if (step.app) {
          const res = await d.backend.ariaOpenWith(step.app.id, step.file.path);
          if (res.status === "toestemming") r = { step, outcome: "geblokkeerd", message: res.message, allow: { ...step.app, file: step.file.path } };
          else r = { step, outcome: res.status === "doorgegeven" ? "onbekend" : "gelukt", message: res.message };
        } else {
          await d.backend.ariaOpenFile(step.file.path);
          r = { step, outcome: "onbekend", message: t("aria.fileAsked", { name: step.file.name }) };
        }
        await log("bestand", step.file.name, r.outcome, step.app ? `in ${step.app.name}` : "standaardprogramma");
      } else if (step.type === "latest") {
        const files = (await d.backend.ariaLatestFiles(step.exts, step.query, step.folder)).slice(0, 5);
        const what = `${step.kind}${step.query ? ` "${step.query}"` : ""}`;
        r = files.length
          ? { step, outcome: "gelukt", message: t("aria.latestFound", { what, name: files[0].name }), files }
          : { step, outcome: "gelukt", message: t("aria.latestNone", { what }) };
        await log("zoeken", what, "gelukt", `${files.length} bestand(en), nieuwste eerst`);
      } else if (step.type === "openLatest") {
        const files = (await d.backend.ariaLatestFiles(step.exts, step.query, null)).slice(0, 5);
        const what = step.query || step.exts.join("/");
        if (!files.length) {
          r = { step, outcome: "mislukt", message: t("aria.projectNone", { what, name: step.name }) };
        } else if (files.length > 1 && files[0].modified !== null && files[1].modified !== null && files[0].modified - files[1].modified < 120) {
          // Twee bijna even nieuw: niet gokken, de gebruiker kiest.
          r = { step, outcome: "onbekend", message: t("aria.projectChoose", { name: step.name }), files, openWith: { id: step.id, name: step.name } };
        } else {
          const res = await d.backend.ariaOpenWith(step.id, files[0].path);
          if (res.status === "toestemming") r = { step, outcome: "geblokkeerd", message: res.message, allow: { id: step.id, name: step.name, file: files[0].path } };
          else r = { step, outcome: res.status === "doorgegeven" ? "onbekend" : "gelukt", message: res.message };
        }
        await log("app", `${step.name} → ${what}`, r.outcome, files.length ? files[0].name : "geen bestand");
      } else if (step.type === "search") {
        const files = await d.backend.ariaSearchFiles(step.query);
        r = files.length
          ? { step, outcome: "gelukt", message: t("aria.filesFound", { n: files.length, q: step.query }), files }
          : { step, outcome: "gelukt", message: t("aria.filesNone", { q: step.query }) };
        await log("zoeken", step.query, "gelukt", `${files.length} bestand(en) gevonden`);
      } else if (step.type === "site" || step.type === "url") {
        // B278: een vrij webadres mag ook (niveau "navigeren"); de noodstop en de instelling gelden net zo.
        if (step.type === "url") await d.backend.ariaCheck("navigeren");
        const [url, name] = step.type === "site" ? await d.backend.ariaDestination(step.id, step.sub) : [step.input, step.name];
        const want = (await d.backend.ariaPageState(url)).host;
        const key = step.type === "site" ? step.id : "web";
        // Zelfde site als de vorige stap ("open Meta Ads en ga naar campagnes"): in hetzelfde venster.
        const reuse = siteTabs.get(key);
        const tab = reuse ? (await d.backend.browserGo(reuse, url), { label: reuse }) : await d.backend.browserOpen(url, false, "standaard");
        siteTabs.set(key, tab.label);
        const seen = await waitFor(
          async () => {
            const tabs = await d.backend.browserTabs();
            const now = tabs.find((x) => x.label === tab.label);
            if (!now) return { closed: true as const, url: "" };
            // Pas na het laden: tot dan toont het venster het gevraagde adres, niet een eventuele
            // doorverwijzing naar de inlogpagina ("gelukt" mag alleen na die controle).
            return now.url && now.url !== "about:blank" && !now.loading ? { closed: false as const, url: now.url } : null;
          },
          12,
          500,
          wait,
        );
        if (!seen) {
          r = { step, outcome: "onbekend", message: t("aria.siteSlow", { name }) };
        } else if (seen.closed) {
          r = { step, outcome: "mislukt", message: t("aria.siteClosed", { name }) };
        } else {
          const state = await d.backend.ariaPageState(seen.url);
          const sameSite = state.host === want || state.host.endsWith(`.${want.split(".").slice(-2).join(".")}`);
          if (state.login_required) r = { step, outcome: "inloggen", message: t("aria.siteLogin", { name }) };
          else if (sameSite) r = { step, outcome: "gelukt", message: t(step.type === "site" && step.sub ? "aria.siteSubOk" : "aria.siteOk", { name }) };
          else r = { step, outcome: "onbekend", message: t("aria.siteElsewhere", { name, host: state.host }) };
        }
        await log("website", `${name}${step.type === "site" && step.sub ? ` → ${step.sub}` : ""}`, r.outcome);
      } else {
        await d.backend.ariaCheck("lezen");
        let campaigns: CampaignStats[];
        try {
          campaigns = (await d.backend.marketingSyncNow()).campaigns;
        } catch (e) {
          r = { step, outcome: "geblokkeerd", message: t("aria.adsNotConnected", { reason: errText(e) }), next: { label: t("aria.connectAds"), page: "koppeling", focus: "metaads" } };
          await log("lezen", "Meta Ads", "geblokkeerd", errText(e));
          out.push(r);
          break;
        }
        const running = campaigns.filter((c) => c.status.toUpperCase() === "ACTIVE");
        r = running.length
          ? {
              step,
              outcome: "gelukt",
              message: `${t("aria.adsRunning", { n: running.length })}\n${running.map((c) => `• ${c.name}: ${money(c.spend_cents, d.lang)} · ${c.clicks} ${t("aria.clicks")}`).join("\n")}`,
            }
          : { step, outcome: "gelukt", message: t("aria.adsNone") };
        await log("lezen", "Meta Ads", "gelukt", `${running.length} lopende campagnes`);
      }
    } catch (e) {
      const msg = errText(e);
      const blocked = /noodstop|staat uit|kent ARIA niet|niet in ARIA's lijst|geen programma|bekende mappen|niet \(meer\)|Onbekend/.test(msg);
      // Fase C: een tijdelijke fout (bijv. "lukte niet", time-out) één keer opnieuw proberen; nooit
      // bij een weigering, en niet als de gebruiker intussen op Stop drukte.
      const n = tried.get(i) ?? 0;
      if (!blocked && n < retries && !d.cancelled?.()) {
        tried.set(i, n + 1);
        await log(kindOf(step), "opnieuw proberen", "onbekend", msg);
        await wait(800);
        i--;
        continue;
      }
      r = { step, outcome: blocked ? "geblokkeerd" : "mislukt", message: msg };
      await log(kindOf(step), "name" in step ? step.name : step.type === "search" ? step.query : step.type, r.outcome, msg);
    }
    if (tried.get(i)) r = { ...r, message: `${r.message} ${t("aria.retried")}` };
    out.push(r);
    d.onProgress?.([...out]);
    if (r.outcome === "mislukt" || r.outcome === "geblokkeerd") break;
  }
  return out;
}

/** B129: een rapport van de kern omzetten naar een ARIA-resultaat (eerlijk: "gelukt" alleen als gecontroleerd). */
function reportResult(step: AriaStep, rep: AriaActionReport): AriaResult {
  const outcome: AriaOutcome =
    rep.permission === "bevestigen" ? "onbekend" : rep.permission !== "toegestaan" ? "geblokkeerd" : rep.state === "klaar" && rep.verified ? "gelukt" : rep.state === "deels" ? "onbekend" : "mislukt";
  const moved = rep.items.filter((i) => i.state === "verplaatst");
  return { step, outcome, message: rep.message, taskId: rep.task_id, ...(moved.length ? { undo: moved } : {}) };
}

/** B129: na "Bevestigen" de actie echt uitvoeren. */
export async function confirmAction(backend: Backend, c: AriaConfirm): Promise<{ ok: boolean; message: string; undo?: AriaItem[] }> {
  try {
    if (c.kind === "submit") {
      const res = await backend.ariaFormSubmit(c.label, c.form, true);
      return { ok: res.status === "verstuurd", message: res.message };
    }
    if (c.kind === "close") {
      const res = await backend.ariaCloseApp(c.id, true);
      return { ok: res.status === "gesloten" || res.status === "draaide_niet", message: res.message };
    }
    const rep = c.kind === "move" ? await backend.ariaOrganize(c.name, c.files, "move", true) : await backend.ariaRename(c.path, c.name, true);
    const moved = rep.items.filter((i) => i.state === "verplaatst");
    return { ok: rep.state === "klaar" && rep.verified, message: rep.message, ...(moved.length ? { undo: moved } : {}) };
  } catch (e) {
    return { ok: false, message: typeof e === "string" ? e : e instanceof Error ? e.message : String(e) };
  }
}

/** B129: verplaatsen ongedaan maken. */
export async function undoMove(backend: Backend, items: AriaItem[]): Promise<{ ok: boolean; message: string }> {
  try {
    const rep = await backend.ariaUndoMove(items);
    return { ok: rep.state === "klaar" && rep.verified, message: rep.message };
  } catch (e) {
    return { ok: false, message: typeof e === "string" ? e : e instanceof Error ? e.message : String(e) };
  }
}

/** Fase C: waar kan "Verder" beginnen? De eerste stap die niet gelukt is (gestopt of mislukt). */
export function resumeIndex(steps: AriaStep[], results: AriaResult[]): number | null {
  const last = results[results.length - 1];
  if (!last || !["gestopt", "mislukt"].includes(last.outcome)) return null;
  const at = results.length - 1;
  return at < steps.length ? at : null;
}

/** Fase C: wat ARIA onthoudt voor een vervolgzin ("open het"). */
export function contextFrom(results: AriaResult[]): AriaContext | null {
  const withFiles = [...results].reverse().find((r) => r.files?.length);
  const work = [...results].reverse().find((r) => r.work)?.work ?? null;
  const form = [...results].reverse().find((r) => r.form)?.form ?? null;
  // B225: het bestand dat het laatst gebruikt werd ("open die andere", "lees het voor").
  const used = [...results].reverse().find((r) => r.step.type === "openFound" || r.step.type === "readDoc" || r.step.type === "summarizeDoc")?.step;
  const usedPath = used && "file" in used ? used.file.path : null;
  const idx = usedPath && withFiles?.files ? withFiles.files.findIndex((f) => f.path === usedPath) : -1;
  if (!withFiles && !work && !form && !usedPath) return null;
  return { files: withFiles?.files ?? [], openWith: withFiles?.openWith ?? null, work, form, last: idx >= 0 ? idx : null, usedPath };
}

/** B225: de context van de vorige beurten aanvullen met wat er net gebeurde. */
export function mergeContext(prev: AriaContext | null, next: AriaContext | null): AriaContext | null {
  if (!next) return prev;
  const files = next.files.length ? next.files : (prev?.files ?? []);
  const path = next.usedPath ?? null;
  const found = path ? files.findIndex((f) => f.path === path) : -1;
  return {
    files,
    openWith: next.files.length ? next.openWith : (prev?.openWith ?? null),
    work: next.work ?? prev?.work ?? null,
    form: next.form ?? prev?.form ?? null,
    last: found >= 0 ? found : next.files.length ? null : (prev?.last ?? null),
    usedPath: path ?? (next.files.length ? null : (prev?.usedPath ?? null)),
  };
}

function folderName(step: Extract<AriaStep, { type: "folder" }>, lang: string): string {
  const key = `aria.folder.${step.id}`;
  return lang !== "nl" && hasKey(key) ? translate(lang as "en", key) : step.name;
}

function appName(step: Extract<AriaStep, { type: "app" }>, lang: string): string {
  const key = `aria.app.${step.id}`;
  return lang !== "nl" && hasKey(key) ? translate(lang as "en", key) : step.name.toLowerCase();
}

/** Een gevonden bestand openen (na een klik van de gebruiker); geeft de uitkomst als tekst. */
export async function openFoundFile(backend: Backend, file: AriaFoundFile, lang: "nl" | "en" | "ar"): Promise<{ ok: boolean; message: string }> {
  try {
    await backend.ariaOpenFile(file.path);
    await backend.ariaLog("bestand", file.name, "onbekend", "doorgegeven aan het systeem").catch(() => undefined);
    return { ok: true, message: translate(lang, "aria.fileAsked", { name: file.name }) };
  } catch (e) {
    const msg = typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
    await backend.ariaLog("bestand", file.name, /geen programma|bekende mappen|noodstop|staat uit/.test(msg) ? "geblokkeerd" : "mislukt", msg).catch(() => undefined);
    return { ok: false, message: msg };
  }
}

/** Korte samenvatting om voor te lezen (spraak). */
export function ariaSummary(results: AriaResult[]): string {
  return results.map((r) => r.message.split("\n")[0]).join(" ");
}

/** "Toestaan en openen" (B123): toestemming geven en meteen starten. */
export async function allowAndLaunch(backend: Backend, app: { id: string; name: string; file?: string }): Promise<{ ok: boolean; message: string }> {
  try {
    await backend.ariaAllowApp(app.id, true);
    const res = app.file ? await backend.ariaOpenWith(app.id, app.file) : await backend.ariaLaunchApp(app.id);
    await backend.ariaLog("app", app.name, res.status === "doorgegeven" ? "onbekend" : "gelukt", res.status).catch(() => undefined);
    return { ok: res.status !== "doorgegeven", message: res.message };
  } catch (e) {
    return { ok: false, message: typeof e === "string" ? e : e instanceof Error ? e.message : String(e) };
  }
}

/** Een gevonden bestand openen in een programma (keuze van de gebruiker, B124). */
export async function openWithProgram(backend: Backend, app: { id: string; name: string }, file: AriaFoundFile): Promise<{ ok: boolean; message: string }> {
  try {
    const res = await backend.ariaOpenWith(app.id, file.path);
    if (res.status === "toestemming") return allowAndLaunch(backend, { ...app, file: file.path });
    await backend.ariaLog("app", `${app.name} → ${file.name}`, res.status === "doorgegeven" ? "onbekend" : "gelukt", res.status).catch(() => undefined);
    return { ok: res.status !== "doorgegeven", message: res.message };
  } catch (e) {
    return { ok: false, message: typeof e === "string" ? e : e instanceof Error ? e.message : String(e) };
  }
}

/** Fase B (B127): wat ARIA hardop zegt vóór het uitvoeren ("Ik open Blender."). Kort; het echte resultaat volgt daarna. */
export function ariaAnnounce(steps: AriaStep[], lang: "nl" | "en" | "ar"): string {
  const t = (key: Parameters<typeof translate>[1], vars?: Record<string, string | number>) => translate(lang, key, vars);
  const first = steps[0];
  if (!first) return "";
  const more = steps.length > 1 ? ` ${t("aria.say.more", { n: steps.length - 1 })}` : "";
  const name = (() => {
    switch (first.type) {
      case "program":
      case "openLatest":
        return t("aria.say.open", { name: first.name });
      case "app":
      case "folder":
      case "site":
      case "url":
        return t("aria.say.open", { name: first.name });
      case "page":
        return t("aria.say.go");
      case "latest":
      case "search":
        return t("aria.say.search");
      case "delegate":
        return t("aria.say.delegate", { name: first.agentName });
      case "today":
      case "workStatus":
      case "campaigns":
        return t("aria.say.check");
      case "focus":
        return t("aria.say.switch", { name: first.name });
      case "fill":
        return t("aria.say.fill");
      case "plan":
        return t("aria.say.plan");
      case "readDoc":
        return t("aria.say.read");
      case "summarizeDoc":
        return t("aria.say.summary");
      case "shopSync":
        return t("aria.say.shop");
      case "openNamed":
        return t("aria.say.openNamed");
      case "weather":
        return t("aria.say.weather");
      case "news":
        return t("aria.say.news");
      case "webSearch":
        return t("aria.say.web");
      case "submitForm":
      case "modelChoice":
      case "experience":
      case "history":
      case "capabilities":
      case "readPage":
      case "runningApps":
        return t("aria.say.check");
      case "stopAll":
        return t("aria.say.stopAll");
      default:
        return t("aria.say.ok");
    }
  })();
  return `${name}${more}`;
}
