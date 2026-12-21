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
  | { soort: "stil"; winkel: string; perWeekTiende: number; laatst: string };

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
  // Review M5: elke niet-geannuleerde bestelling telt (ook nog niet betaald of terugbetaald).
  const geteld = orders.filter((o) => !o.cancelled).map((o) => localDay(new Date(o.created_at)));
  const tel = (van: string, tot: string) => geteld.filter((d) => d >= van && d <= tot).length;
  // Review K4: vandaag en de 6 dagen ervoor; review K5: bestellingen in minstens 3 van de 4 weken daarvoor.
  const recent = tel(dagTerug(vandaag, 6), vandaag);
  const ervoor = tel(dagTerug(vandaag, 34), dagTerug(vandaag, 7));
  const wekenMet = [0, 1, 2, 3].filter((w) => tel(dagTerug(vandaag, 13 + 7 * w), dagTerug(vandaag, 7 + 7 * w)) > 0).length;
  if (ervoor < STILLE_WEEK_MIN_PER_WEEK * 4 || wekenMet < 3) return { soort: "geen_gegevens" };
  if (recent > 0) return { soort: "gewoon" };
  const winkel = sync.shop_name?.trim() || "je Shopify-winkel";
  const gelukt = Date.parse(sync.last_sync);
  let reden: string | null = null;
  if (!ingesteld) reden = "staat niet meer ingesteld (de cijfers zijn van de laatste keer)";
  else if (sync.last_error?.trim()) reden = `gaf een fout bij de laatste poging ("${[...sync.last_error].slice(0, 80).join("")}")`;
  else if (Number.isNaN(gelukt)) reden = "heeft geen leesbaar tijdstip van de laatste synchronisatie";
  else if ((nuMs - gelukt) / 3_600_000 >= KOPPELING_VEROUDERD_UUR) reden = `is voor het laatst bijgewerkt op ${lokaal(sync.last_sync)}`;
  if (reden) return { soort: "koppeling", winkel, reden };
  // Review K6: in tienden, half naar boven (zelfde als de kern).
  return { soort: "stil", winkel, perWeekTiende: Math.floor((ervoor * 10 + 2) / 4), laatst: lokaal(sync.last_sync) };
}

export function weekRegel(stand: WeekStand): { sleutel: string; regel: string } | null {
  if (stand.soort === "koppeling")
    return {
      sleutel: "stille_week_koppeling",
      regel: `Koppeling controleren: ${stand.winkel} toont de afgelopen 7 dagen geen nieuwe bestellingen, maar de winkelkoppeling ${stand.reden}. Dat zegt dus niets over je verkoop; zeg 'controleer mijn koppelingen'`,
    };
  if (stand.soort === "stil") {
    const t = stand.perWeekTiende;
    const n = t % 10 === 0 ? String(t / 10) : `${Math.floor(t / 10)},${t % 10}`;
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
