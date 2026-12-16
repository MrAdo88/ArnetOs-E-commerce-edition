// Fase D (ronde 3): een stille week opmerken. Zelfde regels als `shopify::week_stand`, `shopify::week_regel` en
// `ceo::stille_week_regel` in de kern (de demo-backend volgt de kern). Alleen lezen uit de momentopname.
import { localDay } from "./rules";

export const STILLE_WEEK_MIN_PER_WEEK = 2;
export const KOPPELING_VEROUDERD_UUR = 24;
export const STILLE_WEEK_OPNIEUW_DAGEN = 7;

export interface WeekOrder {
  created_at: string;
  financial_status: string;
  cancelled: boolean;
}

export type WeekStand =
  | { soort: "geen_gegevens" }
  | { soort: "gewoon" }
  | { soort: "koppeling"; winkel: string; reden: string }
  | { soort: "stil"; winkel: string; perWeek: number; laatst: string };

const NIET_GETELD = ["PENDING", "VOIDED", "EXPIRED", "REFUNDED"];
const dagTerug = (vandaag: string, n: number) => {
  const [j, m, d] = vandaag.split("-").map(Number);
  return localDay(new Date(j, m - 1, d - n, 12));
};
const lokaal = (iso: string) => {
  const d = new Date(iso);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${p(d.getDate())}-${p(d.getMonth() + 1)}-${d.getFullYear()} ${p(d.getHours())}:${p(d.getMinutes())}`;
};

export function weekStand(
  orders: WeekOrder[],
  sync: { shop_name: string | null; last_sync: string | null; last_error: string | null },
  ingesteld: boolean,
  vandaag: string,
  nuMs = Date.now(),
): WeekStand {
  if (!sync.last_sync) return { soort: "geen_gegevens" };
  const geteld = orders.filter((o) => !o.cancelled && !NIET_GETELD.includes((o.financial_status ?? "").toUpperCase())).map((o) => localDay(new Date(o.created_at)));
  const tel = (van: string, tot: string) => geteld.filter((d) => d >= van && d <= tot).length;
  const recent = tel(dagTerug(vandaag, 7), vandaag);
  const ervoor = tel(dagTerug(vandaag, 35), dagTerug(vandaag, 8));
  if (ervoor < STILLE_WEEK_MIN_PER_WEEK * 4) return { soort: "geen_gegevens" };
  if (recent > 0) return { soort: "gewoon" };
  const winkel = sync.shop_name?.trim() || "je Shopify-winkel";
  const gelukt = Date.parse(sync.last_sync);
  let reden: string | null = null;
  if (!ingesteld) reden = "staat niet meer ingesteld (de cijfers zijn van de laatste keer)";
  else if (sync.last_error?.trim()) reden = `gaf een fout bij de laatste poging ("${[...sync.last_error].slice(0, 80).join("")}")`;
  else if (Number.isNaN(gelukt)) reden = "heeft geen leesbaar tijdstip van de laatste synchronisatie";
  else if ((nuMs - gelukt) / 3_600_000 >= KOPPELING_VEROUDERD_UUR) reden = `is voor het laatst bijgewerkt op ${lokaal(sync.last_sync)}`;
  if (reden) return { soort: "koppeling", winkel, reden };
  return { soort: "stil", winkel, perWeek: ervoor / 4, laatst: lokaal(sync.last_sync) };
}

export function weekRegel(stand: WeekStand): { sleutel: string; regel: string } | null {
  if (stand.soort === "koppeling")
    return {
      sleutel: "stille_week_koppeling",
      regel: `Koppeling controleren: ${stand.winkel} toont de afgelopen 7 dagen geen nieuwe bestellingen, maar de winkelkoppeling ${stand.reden}. Dat zegt dus niets over je verkoop; zeg 'controleer mijn koppelingen'`,
    };
  if (stand.soort === "stil") {
    const n = stand.perWeek.toFixed(1).replace(/\.0$/, "").replace(".", ",");
    return {
      sleutel: "stille_week",
      regel: `Stille week bij ${stand.winkel}: de afgelopen 7 dagen geen bestellingen, terwijl er de 4 weken daarvoor gemiddeld ${n} per week waren (koppeling werkt, laatst bijgewerkt ${stand.laatst})`,
    };
  }
  return null;
}

/** Eén keer per week (zelfde als `ceo::stille_week_regel`): `gemeld` is de map sleutel → lokale dag van de melding. */
export function eensPerWeek(r: { sleutel: string; regel: string } | null, gemeld: Map<string, string>, vandaag: string): string | null {
  if (!r) return null;
  const d = gemeld.get(r.sleutel);
  if (d === vandaag) return r.regel;
  if (d !== undefined && d > dagTerug(vandaag, STILLE_WEEK_OPNIEUW_DAGEN)) return null;
  gemeld.set(r.sleutel, vandaag);
  return r.regel;
}
