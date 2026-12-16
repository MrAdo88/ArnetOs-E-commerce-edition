// Fase C (ARIA's wensen ronde 3): einddatum bij een herinnering en het seintje vóór geheugenvoorstellen vervallen.
// Zelfde regels als de kern (`geheugen::is_verlopen`, `geheugen::lees_einddatum`, `geheugen::bijna_vervallen`);
// de interface en de demo-backend (mock.ts) gebruiken ze.

import { localDay } from "./rules";

/** Zoveel dagen vóór het vervallen (na 30 dagen) meldt de briefing dat voorstellen bijna vervallen. */
export const SEINTJE_DAGEN = 5;

/** Is de einddatum (lokale dag JJJJ-MM-DD) voorbij? De einddatum zelf telt nog mee; onleesbaar = verlopen. */
/** Een geldige dag in de vorm JJJJ-MM-DD met voorloopnullen (zelfde controle als `geheugen::check_einddatum`). */
export function isDag(d: string): boolean {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(d);
  return m !== null && geldig(Number(m[1]), Number(m[2]), Number(m[3]));
}

export function isVerlopen(geldigTot: string | null | undefined, vandaag: string = localDay()): boolean {
  if (!geldigTot) return false;
  if (!/^\d{4}-\d{2}-\d{2}$/.test(geldigTot)) return true;
  return geldigTot < vandaag;
}

/** Wat ARNET in een "onthoud …"-zin over een einddatum leest. */
export type Einddatum = { soort: "geen" } | { soort: "datum"; dag: string } | { soort: "twijfel" };

const MAANDEN: Record<string, number> = {
  januari: 1, january: 1, jan: 1, februari: 2, february: 2, feb: 2, maart: 3, march: 3, mrt: 3, mar: 3, april: 4, apr: 4,
  mei: 5, may: 5, juni: 6, june: 6, jun: 6, juli: 7, july: 7, jul: 7, augustus: 8, august: 8, aug: 8, september: 9, sept: 9,
  sep: 9, oktober: 10, october: 10, okt: 10, oct: 10, november: 11, nov: 11, december: 12, dec: 12,
};
const DATUMACHTIG = [
  "morgen", "overmorgen", "volgende", "komende", "eind", "einde", "begin", "half", "medio", "maandag", "dinsdag", "woensdag",
  "donderdag", "vrijdag", "zaterdag", "zondag", "tomorrow", "next", "end", "friday", "monday", "weekend",
];

/** Woorden na "N-M" of "N/M" (zonder jaar) die zeggen dat het om een aantal of een deel gaat (zelfde lijst als de kern). */
const EENHEDEN = [
  "dag", "dagen", "werkdag", "werkdagen", "week", "weken", "maand", "maanden", "jaar", "jaren", "uur", "uren", "minuten", "%",
  "procent", "stuks", "stuk", "euro", "€", "keer", "van", "days", "weeks", "months", "hours", "percent", "pieces", "times", "of",
  "items",
];

const pad = (n: number) => String(n).padStart(2, "0");
const iso = (j: number, m: number, d: number) => `${j}-${pad(m)}-${pad(d)}`;

/** Bestaat deze dag (geen 31 februari)? */
function geldig(j: number, m: number, d: number): boolean {
  if (m < 1 || m > 12 || d < 1) return false;
  return d <= new Date(j, m, 0).getDate();
}
const laatsteDag = (j: number, m: number) => iso(j, m, new Date(j, m, 0).getDate());

function jaartal(w: string | undefined): number | null {
  return w && /^\d{4}$/.test(w) ? Number(w) : null;
}
function dagnummer(w: string): number | null {
  const d = w.replace(/(ste|st|nd|rd|th|e)$/, "");
  if (!/^\d{1,2}$/.test(d)) return null;
  const n = Number(d);
  return n >= 1 && n <= 31 ? n : null;
}
const maand = (w: string | undefined): number | null => (w !== undefined && w in MAANDEN ? MAANDEN[w] : null);

function maakDatum(jaar: number | null, m: number, d: number, vandaag: string): Einddatum {
  const ditJaar = Number(vandaag.slice(0, 4));
  if (jaar !== null) return geldig(jaar, m, d) && iso(jaar, m, d) >= vandaag ? { soort: "datum", dag: iso(jaar, m, d) } : { soort: "twijfel" };
  if (!geldig(ditJaar, m, d)) return { soort: "twijfel" };
  if (iso(ditJaar, m, d) >= vandaag) return { soort: "datum", dag: iso(ditJaar, m, d) };
  return geldig(ditJaar + 1, m, d) ? { soort: "datum", dag: iso(ditJaar + 1, m, d) } : { soort: "twijfel" };
}

function leesDatum(w: string[], start: number, vandaag: string): Einddatum | null {
  let i = start;
  if (w[i] === "en" && w[i + 1] === "met") i += 2;
  while (["the", "de", "het"].includes(w[i])) i += 1;
  const eerste = w[i];
  if (eerste === undefined) return null;
  const ditJaar = Number(vandaag.slice(0, 4));
  if (["eind", "einde", "end"].includes(eerste)) {
    let j = i + 1;
    while (["van", "of", "de", "het", "the", "deze", "dit", "this"].includes(w[j])) j += 1;
    const m = maand(w[j]);
    if (m !== null) {
      const jr = jaartal(w[j + 1]);
      if (jr !== null) return laatsteDag(jr, m) >= vandaag ? { soort: "datum", dag: laatsteDag(jr, m) } : { soort: "twijfel" };
      const dit = laatsteDag(ditJaar, m);
      return { soort: "datum", dag: dit >= vandaag ? dit : laatsteDag(ditJaar + 1, m) };
    }
    if (w[j] === "maand" || w[j] === "month") return { soort: "datum", dag: laatsteDag(ditJaar, Number(vandaag.slice(5, 7))) };
    if (w[j] === "jaar" || w[j] === "year") return { soort: "datum", dag: laatsteDag(ditJaar, 12) };
    return { soort: "twijfel" };
  }
  const d = dagnummer(eerste);
  const m1 = maand(w[i + 1]);
  if (d !== null && m1 !== null) return maakDatum(jaartal(w[i + 2]), m1, d, vandaag);
  const m = maand(eerste);
  if (m !== null) {
    const dd = w[i + 1] !== undefined ? dagnummer(w[i + 1]) : null;
    return dd !== null ? maakDatum(jaartal(w[i + 2]), m, dd, vandaag) : { soort: "twijfel" };
  }
  // Een bedrag of percentage ("tot €10", "korting tot 10-20%") is nooit een datum.
  if (/[%€$]/.test(eerste)) return null;
  if (/[-/]/.test(eerste)) {
    const delen = eerste.split(/[-/]/);
    // "tot 2-3 dagen", "tot 1/2 van de voorraad": een aantal of een deel, geen datum.
    if (delen.length === 2 && EENHEDEN.includes(w[i + 1])) return null;
    const n = delen.map((x) => (/^\d+$/.test(x) ? Number(x) : null));
    if (delen.length === 3 && n.every((x) => x !== null) && delen[0].length === 4) return maakDatum(n[0]!, n[1]!, n[2]!, vandaag);
    if (delen.length === 3 && n.every((x) => x !== null) && delen[2].length === 4) return maakDatum(n[2]!, n[1]!, n[0]!, vandaag);
    if (delen.length === 2 && n.every((x) => x !== null)) return maakDatum(null, n[1]!, n[0]!, vandaag);
    return { soort: "twijfel" };
  }
  return DATUMACHTIG.includes(eerste) ? { soort: "twijfel" } : null;
}

/**
 * Een einddatum in een "onthoud …"-zin ("onthoud tot 31 december dat de actie loopt", "… tot eind december").
 * Alleen "tot"/"tot en met"/"until" + dag en maand, "eind <maand>", "eind deze maand", "eind dit jaar" of cijfers. Bij twijfel
 * (weekdag, "volgende maand", alleen een maand, twee verschillende data, een datum in het verleden) geen einddatum.
 */
export function leesEinddatum(text: string, vandaag: string = localDay()): Einddatum {
  const woorden = text
    .toLowerCase()
    .split(/\s+/)
    .map((w) => w.replace(/^[^\p{L}\p{N}\-/%€$]+|[^\p{L}\p{N}\-/%€$]+$/gu, "").replace(/^[-/]+|[-/]+$/g, ""))
    .filter((w) => w.length > 0);
  let gevonden: string | null = null;
  for (let i = 0; i < woorden.length; i++) {
    if (!["tot", "until", "till", "t/m"].includes(woorden[i])) continue;
    const r = leesDatum(woorden, i + 1, vandaag);
    if (r === null) continue;
    if (r.soort !== "datum") return { soort: "twijfel" };
    if (gevonden !== null && gevonden !== r.dag) return { soort: "twijfel" };
    gevonden = r.dag;
  }
  return gevonden ? { soort: "datum", dag: gevonden } : { soort: "geen" };
}

/** Hoeveel voorstellen binnen `SEINTJE_DAGEN` dagen vervallen (wachten 25 tot 30 dagen). */
export function bijnaVervallen(voorstellen: { approved: boolean; created_at: string }[], voorstelDagen: number, nu: number = Date.now()): number {
  const oudste = new Date(nu - voorstelDagen * 86_400_000).toISOString();
  const grens = new Date(nu - (voorstelDagen - SEINTJE_DAGEN) * 86_400_000).toISOString();
  return voorstellen.filter((m) => !m.approved && m.created_at >= oudste && m.created_at < grens).length;
}

/** De regel voor de briefing (zelfde tekst als `geheugen::bijna_vervallen_regel`), of null bij 0. */
export function bijnaVervallenRegel(n: number): string | null {
  if (n <= 0) return null;
  return `${n === 1 ? "1 geheugenvoorstel vervalt" : `${n} geheugenvoorstellen vervallen`} binnen ${SEINTJE_DAGEN} dagen; zeg 'loop de geheugenvoorstellen door'`;
}
