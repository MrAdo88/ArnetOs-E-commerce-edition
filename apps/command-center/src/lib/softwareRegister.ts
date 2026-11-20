import type { AriaCapability, ConnectorServer, SoftwareEntry, SoftwareRegistry } from "./types";
import CATALOG from "../../../../crates/arnet-core/data/appcatalogus.json";
import PROGRAMS from "../../../../crates/arnet-core/data/programmas.json";
import BASE_DESKTOP from "../../../../iso/config/package-lists/20-desktop.list.chroot?raw";
import BASE_OFFICE from "../../../../iso/config/package-lists/30-office.list.chroot?raw";
import L_ECOM from "../../../../iso/edities/e-commerce/pakketten.list.chroot?raw";
import L_BUSINESS from "../../../../iso/edities/business/pakketten.list.chroot?raw";
import L_CREATORS from "../../../../iso/edities/creators/pakketten.list.chroot?raw";
import L_MARKETING from "../../../../iso/edities/marketing/pakketten.list.chroot?raw";
import L_DEVELOPER from "../../../../iso/edities/developer/pakketten.list.chroot?raw";
import L_DESIGN from "../../../../iso/edities/design/pakketten.list.chroot?raw";
import L_EDUCATION from "../../../../iso/edities/education/pakketten.list.chroot?raw";
import L_MEDIA from "../../../../iso/edities/media/pakketten.list.chroot?raw";

/**
 * Softwareregister (B161): dezelfde regels als `crates/arnet-core/src/software.rs`, voor de demo-backend.
 * In de echte app bouwt de kern het register; de interface toont het alleen. Programma's en de
 * app-catalogus komen uit dezelfde databestanden als in de kern.
 */

export const EDITION_CHOICES: [string, string][] = [
  ["e-commerce", "E-commerce Edition"],
  ["business", "Business Edition"],
  ["creators", "Creators Edition"],
  ["marketing", "Marketing Edition"],
  ["developer", "Developer Edition"],
  ["design", "Design Edition"],
  ["education", "Education Edition"],
  ["media", "Media Edition"],
];
const LISTS: [string, string][] = [
  ["e-commerce", L_ECOM], ["business", L_BUSINESS], ["creators", L_CREATORS], ["marketing", L_MARKETING],
  ["developer", L_DEVELOPER], ["design", L_DESIGN], ["education", L_EDUCATION], ["media", L_MEDIA],
];
const packages = (list: string) => list.split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("#"));

function isoEditions(pkgs: string[]): string[] {
  const inList = (l: string) => packages(l).some((p) => pkgs.includes(p));
  if ([BASE_DESKTOP, BASE_OFFICE].some(inList)) return EDITION_CHOICES.map(([id]) => id);
  return LISTS.filter(([, l]) => inList(l)).map(([id]) => id);
}

const LINK_META: Record<string, [string, string, string]> = {
  shopify: ["Webshop", "winkel", "webshop"],
  "meta-ads": ["Advertenties", "geld", "marketing"],
  "meta-posts": ["Social media", "publiceren", "marketing"],
  google: ["Mail, agenda en opslag", "apps", ""],
  microsoft: ["Mail, agenda en opslag", "apps", ""],
  notion: ["Notities", "apps", ""],
  automatisering: ["Automatisering", "apps", ""],
  "ai-koppeling": ["AI-model", "ai", ""],
};

function aiText(c: AriaCapability): string {
  const read = c.operations.some((o) => !o.write);
  const writes = c.operations.filter((o) => o.write);
  const parts: string[] = [];
  if (read) parts.push("lezen");
  if (writes.length) parts.push(writes.every((o) => o.confirm) ? "schrijven met jouw akkoord" : "schrijven");
  if (!parts.length) return "niets";
  const s = parts.join(" · ");
  return s[0].toUpperCase() + s.slice(1);
}

const WRITE_OPS = ["schrijven", "uitvoeren", "verwijderen", "publiceren", "betalen", "extern"];
const access = (ops: string[]): "lezen" | "schrijven" | null => (ops.some((o) => WRITE_OPS.includes(o)) ? "schrijven" : ops.includes("lezen") ? "lezen" : null);

export interface RegistryInputs {
  capabilities: AriaCapability[];
  /** Gevonden programma's: naam en herkenningsnamen (kleine letters). */
  installed: { id: string; name: string; aliases: string[] }[];
  flatpak: string[] | null;
  edition: string;
  /** Pagina's per editie (voor koppelingen die een pagina nodig hebben). */
  pagesOf: (edition: string) => string[];
  recommended: { id: string; name: string; purpose: string; editions: string[] }[];
  agents: { id: string; name: string; tools: Record<string, string[]> }[];
  tools: [string, string][];
  /** MCP-connectors (B165). */
  connectors?: ConnectorServer[];
}

export function buildRegistry(i: RegistryInputs): SoftwareRegistry {
  const all = EDITION_CHOICES.map(([id]) => id);
  const agentTools = i.agents.map((a) => ({
    id: a.id,
    name: a.name,
    tools: Object.fromEntries(Object.entries(a.tools).flatMap(([t, ops]) => { const x = access(ops); return x ? [[t, x]] : []; })) as Record<string, "lezen" | "schrijven">,
  }));
  const agentsFor = (tool: string) => (tool ? agentTools.flatMap((a) => (a.tools[tool] ? [{ agent: a.id, name: a.name, access: a.tools[tool] }] : [])) : []);
  const marks = (eds: string[], mark: string) => eds.map((edition) => ({ edition, mark }));
  const match = (names: string[]) => i.installed.find((a) => names.some((n) => a.aliases.includes(n) || a.name.toLowerCase() === n));
  const entries: SoftwareEntry[] = [];
  const matched: string[] = [];
  const OPEN = "Openen (ARIA, als jij het programma toestaat)";

  for (const c of i.capabilities) {
    const meta = LINK_META[c.id];
    if (!meta) continue;
    const [category, tool, page] = meta;
    const eds = page ? all.filter((e) => i.pagesOf(e).includes(page)) : all;
    entries.push({ id: `koppeling:${c.id}`, name: c.name, category, route: "koppeling", status: c.status, detail: c.detail, editions: marks(eds, "koppeling"), tool, agents: agentsFor(tool), ai: aiText(c) });
  }

  const hook = i.capabilities.find((c) => c.id === "automatisering")?.status ?? "niet_gekoppeld";
  const [hookStatus, hookDetail] =
    hook === "geblokkeerd"
      ? ["geblokkeerd", "Noodstop staat aan."]
      : hook === "verbonden" || hook === "sleutel_aanwezig"
        ? ["webhook_klaar", "Er staat een webhook of n8n klaar. Of deze app in jouw Zapier, Make of n8n zit, controleer je daar zelf."]
        : ["geen_webhook", "Voeg eerst een webhook of n8n toe bij Instellingen → Apps & Accounts."];
  const cats = CATALOG.categories as Record<string, string>;
  for (const [id, name, category] of CATALOG.apps as [string, string, string, string | null][]) {
    entries.push({ id: `webhook:${id}`, name, category: cats[category] ?? category, route: "webhook", status: hookStatus, detail: hookDetail, editions: marks(all, "webhook"), tool: "apps", agents: agentsFor("apps"), ai: "Alleen versturen, met jouw akkoord (lezen kan niet)" });
  }

  for (const [id, name, category, pkgs, names] of PROGRAMS.programs as [string, string, string, string[], string[]][]) {
    const found = match(names);
    if (found) matched.push(found.id);
    entries.push({ id: `iso:${id}`, name, category, route: "iso", status: found ? "geinstalleerd" : "niet_gevonden", detail: found ? "Op deze computer gevonden." : "Niet op deze computer gevonden.", editions: marks(isoEditions(pkgs), "iso"), tool: "", agents: [], ai: OPEN });
  }

  for (const r of i.recommended) {
    const byName = match([r.name.toLowerCase()]);
    if (byName) matched.push(byName.id);
    const found = !!byName || !!i.flatpak?.includes(r.id);
    entries.push({
      id: `flathub:${r.id}`, name: r.name, category: r.purpose, route: "flathub", status: found ? "geinstalleerd" : "niet_gevonden",
      detail: found ? "Op deze computer gevonden." : i.flatpak ? "Niet geïnstalleerd. Te installeren via Ontdekken." : "Niet gevonden. Flathub bestaat alleen op Linux; op Windows en macOS zelf downloaden.",
      editions: marks(r.editions, "aanbevolen"), tool: "", agents: [], ai: OPEN,
    });
  }

  for (const c of i.connectors ?? [])
    for (const t of c.tools) {
      const [status, ai] = t.permission === "lezen" ? ["mcp_lezen", "Gebruiken zonder goedkeuring (de server zegt: alleen lezen)"] : t.permission === "akkoord" ? ["mcp_akkoord", "Gebruiken, elke keer met jouw akkoord"] : ["mcp_uit", "Niets (staat uit)"];
      entries.push({
        id: `mcp:${c.name}/${t.name}`, name: `${t.name} (${c.name})`, category: "MCP-tool", route: "mcp", status,
        detail: c.last_error ? `Laatste verbinding mislukt: ${c.last_error}` : t.description, editions: [], tool: "apps", agents: t.permission === "uit" ? [] : agentsFor("apps"), ai,
      });
    }

  for (const a of i.installed.filter((a) => !matched.includes(a.id))) {
    if (entries.some((e) => e.route === "computer" && e.name.toLowerCase() === a.name.toLowerCase())) continue;
    entries.push({ id: `computer:${a.id}`, name: a.name, category: "Programma", route: "computer", status: "geinstalleerd", detail: "Op deze computer gevonden.", editions: [], tool: "", agents: [], ai: OPEN });
  }

  return {
    edition: i.edition,
    counts: {
      total: entries.length,
      installed: entries.filter((e) => e.status === "geinstalleerd").length,
      connected: entries.filter((e) => e.route === "koppeling" && e.status === "verbonden").length,
      key_only: entries.filter((e) => e.route === "koppeling" && e.status === "sleutel_aanwezig").length,
      for_edition: entries.filter((e) => e.route !== "webhook" && e.editions.some((m) => m.edition === i.edition)).length,
    },
    entries,
    editions: EDITION_CHOICES,
    tools: i.tools,
    agents: agentTools,
  };
}
