// ARIA-acties, fase 1 (B102): een zin ("ARIA, open Downloads", "open Meta Ads en ga naar campagnes")
// wordt een lijst vaste stappen. Alleen bekende doelen: ARNET-schermen uit het ene menu-overzicht
// (navigatie.ts), mappen en officiële websites uit de kern (aria_acties.rs). Geen vrije tekst naar
// het systeem en geen AI die zelf iets uitvoert. Na elke stap wordt gecontroleerd of het echt
// gebeurde; "gelukt" pas na die controle. Begrijpt ARIA de zin niet helemaal, dan gaat hij gewoon
// naar het gesprek (zonder actie).

import type { Backend } from "./api";
import { PAGES, type Page } from "./navigatie";
import { translate, hasKey } from "../i18n";
import type { AriaFoundFile, AriaTargets, CampaignStats, ThemeChoice } from "./types";

export type AriaStep =
  | { type: "page"; page: Page }
  | { type: "folder"; id: string; name: string }
  | { type: "site"; id: string; name: string; sub: string | null }
  | { type: "theme"; theme: ThemeChoice }
  | { type: "campaigns" }
  | { type: "app"; id: string; name: string }
  | { type: "program"; id: string; name: string }
  /** Nieuwste bestanden van een soort (B124), eventueel in één bekende map. */
  | { type: "latest"; kind: string; exts: string[]; query: string; folder: string | null }
  /** Nieuwste projectbestand openen in een programma (B124): "open Blender en laad mijn laatste avatar-project". */
  | { type: "openLatest"; id: string; name: string; exts: string[]; query: string }
  | { type: "search"; query: string };

export type AriaOutcome = "gelukt" | "geblokkeerd" | "mislukt" | "onbekend" | "inloggen";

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
  /** Gevonden bestanden (fase 2): de gebruiker kiest zelf welk bestand opengaat. */
  files?: AriaFoundFile[];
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

const LEAD = /^(?:(?:hey|he|hoi|hallo|ok|oke)\s+)?(?:aria\s*)?(?:(?:kun je|kan je|wil je|zou je|can you|could you|would you|please|alsjeblieft|graag)\s+)*/;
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
export function parseAriaCommand(text: string, pages: Page[], targets: AriaTargets): AriaStep[] | null {
  const body = norm(text).replace(LEAD, "").replace(/^[,\s]+/, "");
  if (!body || body.length > 200) return null;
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
    return null;
  }
  return steps;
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
  const log = (kind: Parameters<Backend["ariaLog"]>[0], target: string, outcome: AriaOutcome, detail = "") => d.backend.ariaLog(kind, target, outcome, detail).catch(() => undefined);
  const kindOf = (s: AriaStep): Parameters<Backend["ariaLog"]>[0] =>
    s.type === "folder" ? "map" : s.type === "site" ? "website" : s.type === "theme" ? "weergave" : s.type === "page" ? "scherm" : s.type === "app" || s.type === "program" || s.type === "openLatest" ? "app" : s.type === "latest" ? "zoeken" : s.type === "search" ? "zoeken" : "lezen";

  for (const step of steps) {
    let r: AriaResult;
    // Noodstop: alles buiten ARNET staat stil; een ARNET-scherm openen kan nog (om hem uit te zetten).
    if (d.stopActive && step.type !== "page") {
      r = { step, outcome: "geblokkeerd", message: t("aria.stop") };
      out.push(r);
      await log(kindOf(step), "noodstop", "geblokkeerd");
      break;
    }
    if (!d.navigationOn && step.type !== "campaigns") {
      r = { step, outcome: "geblokkeerd", message: t("aria.off"), next: { label: t("aria.toSettings"), page: "settings", focus: "aria" } };
      out.push(r);
      break;
    }
    try {
      if (step.type === "page") {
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
      } else if (step.type === "site") {
        const [url, name] = await d.backend.ariaDestination(step.id, step.sub);
        const want = (await d.backend.ariaPageState(url)).host;
        // Zelfde site als de vorige stap ("open Meta Ads en ga naar campagnes"): in hetzelfde venster.
        const reuse = siteTabs.get(step.id);
        const tab = reuse ? (await d.backend.browserGo(reuse, url), { label: reuse }) : await d.backend.browserOpen(url, false, "standaard");
        siteTabs.set(step.id, tab.label);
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
          else if (sameSite) r = { step, outcome: "gelukt", message: t(step.sub ? "aria.siteSubOk" : "aria.siteOk", { name }) };
          else r = { step, outcome: "onbekend", message: t("aria.siteElsewhere", { name, host: state.host }) };
        }
        await log("website", `${name}${step.sub ? ` → ${step.sub}` : ""}`, r.outcome);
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
      const blocked = /noodstop|staat uit|kent ARIA niet|niet in ARIA's lijst|geen programma/.test(msg);
      r = { step, outcome: blocked ? "geblokkeerd" : "mislukt", message: msg };
      await log(kindOf(step), "name" in step ? step.name : step.type === "search" ? step.query : step.type, r.outcome, msg);
    }
    out.push(r);
    if (r.outcome === "mislukt" || r.outcome === "geblokkeerd") break;
  }
  return out;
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
