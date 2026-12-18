import type { InstellingWijziging } from "./types";

/** B559: een UTC-moment uit de kern ("2026-12-18T00:52:47Z") als lokale tijd "2026-12-18 01:52". */
export function lokaleTijd(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 16).replace("T", " ");
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

/**
 * B559: wie deed wat. Een voorstel komt van ARIA of van jou; alleen jouw klik (of een zelf getypt "ja"/"nee") beslist,
 * dus toegepast/mislukt = door jou bevestigd en afgewezen = door jou afgewezen. Verlopen = door niemand bevestigd.
 */
export function wieTekst(w: InstellingWijziging): string {
  const voorstel = `voorgesteld door ${w.voorgesteld_door === "gebruiker" ? "jou" : w.voorgesteld_door}`;
  if (w.status === "toegepast" || w.status === "mislukt") return `${voorstel}, bevestigd door jou`;
  if (w.status === "afgewezen") return `${voorstel}, afgewezen door jou`;
  if (w.status === "verlopen") return `${voorstel}, niet op tijd bevestigd`;
  if (w.status === "vervangen") return `${voorstel}, vervangen door een nieuwer voorstel`;
  return voorstel;
}
