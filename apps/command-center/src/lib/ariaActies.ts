// ARIA-acties, fase 1 (B102): een zin ("ARIA, open Downloads", "open Meta Ads en ga naar campagnes")
// wordt een lijst vaste stappen. Alleen bekende doelen: ARNET-schermen uit het ene menu-overzicht
// (navigatie.ts), mappen en officiële websites uit de kern (aria_acties.rs). Geen vrije tekst naar
// het systeem en geen AI die zelf iets uitvoert. Na elke stap wordt gecontroleerd of het echt
// gebeurde; "gelukt" pas na die controle. Begrijpt ARIA de zin niet helemaal, dan gaat hij gewoon
// naar het gesprek (zonder actie).

import type { Backend } from "./api";
import { PAGES, type Page } from "./navigatie";
import { translate, hasKey } from "../i18n";
import type { AriaTargets, CampaignStats, ThemeChoice } from "./types";

export type AriaStep =
  | { type: "page"; page: Page }
  | { type: "folder"; id: string; name: string }
  | { type: "site"; id: string; name: string; sub: string | null }
  | { type: "theme"; theme: ThemeChoice }
  | { type: "campaigns" };

export type AriaOutcome = "gelukt" | "geblokkeerd" | "mislukt" | "onbekend" | "inloggen";

export interface AriaResult {
  step: AriaStep;
  outcome: AriaOutcome;
  message: string;
  /** Een vervolgknop, bijv. "Meta Ads koppelen". */
  next?: { label: string; page: Page; focus?: string };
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
    const t = target(clause);
    if (!t) return null;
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

  for (const step of steps) {
    let r: AriaResult;
    // Noodstop: alles buiten ARNET staat stil; een ARNET-scherm openen kan nog (om hem uit te zetten).
    if (d.stopActive && step.type !== "page") {
      r = { step, outcome: "geblokkeerd", message: t("aria.stop") };
      out.push(r);
      await log(step.type === "folder" ? "map" : step.type === "site" ? "website" : step.type === "theme" ? "weergave" : "lezen", "noodstop", "geblokkeerd");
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
      const blocked = /noodstop|staat uit|kent ARIA niet|niet in ARIA's lijst/.test(msg);
      r = { step, outcome: blocked ? "geblokkeerd" : "mislukt", message: msg };
      const kind = step.type === "folder" ? "map" : step.type === "site" ? "website" : step.type === "theme" ? "weergave" : step.type === "page" ? "scherm" : "lezen";
      await log(kind, "name" in step ? step.name : step.type, r.outcome, msg);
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

/** Korte samenvatting om voor te lezen (spraak). */
export function ariaSummary(results: AriaResult[]): string {
  return results.map((r) => r.message.split("\n")[0]).join(" ");
}
