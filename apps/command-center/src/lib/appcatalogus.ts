import type { IntegrationManifest } from "./integraties";
// De lijst zelf staat in de kern, zodat het softwareregister (B161) dezelfde apps telt.
import DATA from "../../../../crates/arnet-core/data/appcatalogus.json";

/**
 * App-catalogus (B101, stap 1 naar "honderden apps"): bekende zakelijke apps die je vandaag al met
 * ARNET kunt verbinden **via je eigen Zapier, Make of n8n** (webhook). Eerlijk benoemd:
 * - ARNET stuurt na jouw goedkeuring een bericht naar je webhook; jouw zap of scenario zet het door
 *   naar de app. Lezen uit de app en direct koppelen kan (nog) niet.
 * - Of een app in Zapier, Make of n8n zit, controleer je daar zelf; ARNET belooft het niet.
 * - Apps die ARNET al direct koppelt (Google Analytics, Drive, Agenda, OneDrive, Outlook-agenda)
 *   staan hier niet: die vind je bij de eigen koppelingen.
 * - Logo's: Simple Icons 13.21.0 (CC0), meegeleverd in public/brand-icons/catalog; een logo betekent
 *   geen samenwerking. Zonder logo: de eerste letter. Microsoft-apps: het Microsoft-logo van B95.
 */

export type CatalogCategory =
  | "crm" | "marketing" | "social" | "ecommerce" | "projecten" | "communicatie" | "documenten" | "finance"
  | "support" | "agenda" | "formulieren" | "ontwerp" | "ontwikkeling" | "hr" | "data";

export const CATALOG_CATEGORY: Record<CatalogCategory, string> = DATA.categories as Record<CatalogCategory, string>;

export interface CatalogApp {
  id: string;
  name: string;
  category: CatalogCategory;
  /** Bestand in brand-icons/catalog (zonder .svg), "@naam" voor een BrandIcon, of null (eerste letter). */
  logo: string | null;
}

type Row = [string, string, CatalogCategory, string | null];
const ROWS = DATA.apps as Row[];

export const CATALOG: CatalogApp[] = ROWS.map(([id, name, category, logo]) => ({ id, name, category, logo }));

/** BrandIcon-naam voor een catalogus-app ("catalog:…", een bestaande naam of "mono:X"). */
export function catalogBrand(a: CatalogApp): string {
  if (!a.logo) return `mono:${a.name}`;
  return a.logo.startsWith("@") ? a.logo.slice(1) : `catalog:${a.logo}`;
}

export function catalogApp(id: string): CatalogApp | undefined {
  return CATALOG.find((a) => a.id === id);
}

/** Zoeken op naam en soort (hoofdletters en accenten maken niet uit). */
export function searchCatalog(query: string, category: CatalogCategory | "" = ""): CatalogApp[] {
  const norm = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  const q = norm(query.trim());
  return CATALOG.filter((a) => (!category || a.category === category) && (!q || norm(a.name).includes(q) || norm(CATALOG_CATEGORY[a.category]).includes(q)));
}

/** Een console-beschrijving voor een catalogus-app (zelfde console als de eigen koppelingen). */
export function catalogManifest(focus: string): IntegrationManifest | undefined {
  const a = focus.startsWith("app:") ? catalogApp(focus.slice(4)) : undefined;
  if (!a) return undefined;
  return {
    id: `app:${a.id}`,
    name: a.name,
    brands: [catalogBrand(a), "zapier", "make", "n8n"],
    category: "werk",
    lead: `${a.name} via je eigen Zapier, Make of n8n. ARNET stuurt na jouw goedkeuring een bericht; jouw zap of scenario zet het in ${a.name}.`,
    method: "webhook",
    theme: null,
    can: [`Agents of ARIA sturen na jouw goedkeuring gegevens naar ${a.name} (bijv. een nieuwe klant, taak of rij)`, "Werkt met jouw eigen Zapier-, Make- of n8n-account (de kosten daarvan staan bij die dienst)"],
    rights: [
      ["Een bericht naar jouw webhook sturen, per keer jouw akkoord", "webhook"],
      [`Niets lezen uit ${a.name}`, "—"],
      ["Het webhook-adres staat alleen in de keyring (het is geheim)", "keyring"],
    ],
    prepare: [
      { text: `Zoek ${a.name} in Zapier en maak een zap: "Webhooks by Zapier → Catch Hook" en daarna een actie in ${a.name}.`, link: { label: "Apps in Zapier", url: "https://zapier.com/apps" } },
      { text: `Of in Make: "Webhooks → Custom webhook" en daarna een module van ${a.name}.`, link: { label: "Apps in Make", url: "https://www.make.com/en/integrations" } },
      { text: "Of in n8n: een Webhook-stap en daarna de stap van de app.", link: { label: "Apps in n8n", url: "https://n8n.io/integrations/" } },
      { text: `Kopieer het webhook-adres en plak het in ARNET bij Zapier, Make en n8n. Noem de webhook "${a.name}", dan ziet ARNET dat hij bij deze app hoort.` },
    ],
    setup: { page: "apps", focus: "webhooks", label: "Koppelingen → Zapier, Make en n8n" },
    notYet: `Lezen uit ${a.name} en een directe koppeling (zonder Zapier, Make of n8n) kunnen nog niet. Of ${a.name} in Zapier, Make of n8n zit, zie je daar zelf.`,
    tip: `Tip: geef de webhook de naam "${a.name}". Eén webhook kan via paden in Zapier ook naar meer apps gaan.`,
    next: `Vraag ARIA of een agent iets naar ${a.name} te sturen; je keurt elk bericht eerst goed bij Goedkeuringen.`,
  };
}
