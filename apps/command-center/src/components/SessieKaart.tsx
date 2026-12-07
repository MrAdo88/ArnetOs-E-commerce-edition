import { History } from "lucide-react";
import type { AriaContext } from "../lib/ariaActies";
import type { SessieOverzicht, SessieVerwijzingen } from "../lib/types";

// Neural FastPath fase 2: "Waar we waren" bij een opnieuw geopende sessie. De kern maakt het overzicht (fastpath.rs).

const MAX = 50;

/** Alleen wat ARIA vond gaat mee; nooit bevestigingen, goedkeuringen, formulieren of opdrachten. */
export function sessieUitContext(c: AriaContext): SessieVerwijzingen {
  return {
    bestanden: c.files.slice(0, MAX).map(({ name, path, folder, modified }) => ({ name, path, folder, modified })),
    links: (c.links ?? []).filter((l) => /^https?:\/\//i.test(l.url)).slice(0, MAX).map(({ text, url }) => ({ text, url })),
    gebruikt: c.usedPath ?? null,
  };
}

export function contextUitSessie(v: SessieVerwijzingen): AriaContext | null {
  if (v.bestanden.length === 0 && v.links.length === 0) return null;
  const last = v.gebruikt ? v.bestanden.findIndex((f) => f.path === v.gebruikt) : -1;
  return { files: v.bestanden, openWith: null, last: last >= 0 ? last : null, usedPath: v.gebruikt, ...(v.links.length ? { links: v.links } : {}) };
}

export function SessieKaart({ o }: { o: SessieOverzicht }) {
  const { bestanden, links } = o.verwijzingen;
  if (o.besluiten.length + o.open_werk.length + bestanden.length + links.length === 0) return null;
  const blok = (kop: string, regels: string[]) =>
    regels.length > 0 && (
      <>
        <strong>{kop}</strong>
        <ul>{regels.map((r, i) => <li key={i}>{r}</li>)}</ul>
      </>
    );
  return (
    <details className="small-text" role="group" aria-label="Waar we waren">
      <summary><History size={13} aria-hidden /> Waar we waren</summary>
      <p className="muted">Begon met: {o.eerste_vraag}</p>
      {blok("Besloten", o.besluiten.map((b) => b.tekst))}
      {blok("Loopt nog", o.open_werk.map((w) => `${w.titel} (${w.agent})`))}
      {blok("Laatst gevonden bestanden", bestanden.slice(0, 5).map((f) => f.name))}
      {blok("Laatst gevonden links", links.slice(0, 5).map((l) => l.text))}
    </details>
  );
}
