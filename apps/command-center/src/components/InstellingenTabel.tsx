import { lokaleTijd, wieTekst } from "../lib/instellingenTekst";
import { useState } from "react";
import type { InstellingenOverzicht, InstellingRij, InstellingWijziging } from "../lib/types";

/**
 * B557: de echte instellingen als tabel in de chat met ARIA. Een schakelaar of "Voorstellen" verandert niets: het wordt
 * een voorstel (nu → straks, gevolg) dat pas na Bevestigen gebeurt. Wat de chat niet mag (ARIA's eigen rechten omhoog,
 * betalen, veiligheid omlaag) staat grijs, met de uitleg waar je het zelf doet.
 */
export function InstellingenTabel({ overzicht, onVoorstel, onBekijk, busy }: { overzicht: InstellingenOverzicht; onVoorstel: (sleutel: string, waarde: string) => void; onBekijk: (onderwerp: string) => void; busy?: boolean }) {
  return (
    <div className="aria-instellingen" aria-label={overzicht.titel}>
      <strong className="small-text">{overzicht.titel}</strong>
      <table className="aria-instellingen-tabel">
        <tbody>
          {overzicht.rijen.map((r) => (
            <tr key={r.sleutel}>
              <th scope="row" className="small-text">
                {r.label}
              </th>
              <td>
                <Waarde rij={r} onVoorstel={onVoorstel} onBekijk={onBekijk} busy={busy} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Waarde({ rij, onVoorstel, onBekijk, busy }: { rij: InstellingRij; onVoorstel: (sleutel: string, waarde: string) => void; onBekijk: (onderwerp: string) => void; busy?: boolean }) {
  const [tekst, setTekst] = useState(rij.waarde === "geen" || rij.waarde === "(leeg)" ? "" : rij.waarde);
  if (rij.soort === "rechten") {
    return (
      <span className="aria-instellingen-opties">
        {rij.opties.map((o) => (
          <label key={o.sleutel} title={o.uitleg ?? undefined} className="small-text">
            <input
              type="checkbox"
              checked={o.aan}
              disabled={busy || !o.wijzigbaar}
              aria-label={`${rij.label}: ${o.label}`}
              onChange={() => onVoorstel(o.sleutel, o.aan ? "uit" : "aan")}
            />{" "}
            {o.label}
          </label>
        ))}
      </span>
    );
  }
  if (rij.soort === "aanuit") {
    return (
      <label title={rij.uitleg ?? undefined} className="small-text">
        <input type="checkbox" checked={!!rij.aan} disabled={busy || !rij.wijzigbaar} aria-label={rij.label} onChange={() => onVoorstel(rij.sleutel, rij.aan ? "uit" : "aan")} />{" "}
        {rij.waarde}
        {!rij.wijzigbaar && rij.uitleg && <span className="muted"> · {rij.uitleg}</span>}
      </label>
    );
  }
  if (rij.soort === "agent") {
    return (
      <span className="small-text">
        {rij.waarde}{" "}
        <button className="btn small ghost" disabled={busy} onClick={() => onBekijk(`agent ${rij.sleutel.replace(/^agent\./, "")}`)}>
          Bekijk
        </button>
      </span>
    );
  }
  if (rij.soort === "keuze") {
    return (
      <select className="small-text" value={rij.waarde} disabled={busy || !rij.wijzigbaar} aria-label={rij.label} onChange={(e) => onVoorstel(rij.sleutel, e.target.value)}>
        {!rij.keuzes.includes(rij.waarde) && <option value={rij.waarde}>{rij.waarde}</option>}
        {rij.keuzes.map((k) => (
          <option key={k} value={k}>
            {k}
          </option>
        ))}
      </select>
    );
  }
  return (
    <span className="small-text">
      <input className="small-text" value={tekst} aria-label={rij.label} disabled={busy} onChange={(e) => setTekst(e.target.value)} size={Math.min(28, Math.max(6, tekst.length + 2))} />{" "}
      <button className="btn small ghost" disabled={busy || tekst.trim() === rij.waarde} onClick={() => onVoorstel(rij.sleutel, tekst.trim() || "geen")}>
        Voorstellen
      </button>
    </span>
  );
}

/** B557: de geschiedenis van instellingen met een knop "Terugzetten" bij wat is toegepast. */
export function WijzigingenLijst({ lijst, onTerugzetten, busy }: { lijst: InstellingWijziging[]; onTerugzetten: (id: number) => void; busy?: boolean }) {
  return (
    <ul className="aria-files" aria-label="Geschiedenis van instellingen">
      {lijst.map((w) => (
        <li key={w.id}>
          <span className="aria-file-name small-text">
            #{w.id} {lokaleTijd(w.voorgesteld_at)} · <strong>{w.label}</strong>: {w.nu} → {w.straks} · {w.status}
            {w.resultaat ? ` (${w.resultaat})` : ""}
            {w.terug_van ? ` (terugzetten van #${w.terug_van})` : ""} · {wieTekst(w)}
          </span>
          {w.status === "toegepast" && (
            <button className="btn small ghost" disabled={busy} onClick={() => onTerugzetten(w.id)}>
              Terugzetten
            </button>
          )}
        </li>
      ))}
    </ul>
  );
}
