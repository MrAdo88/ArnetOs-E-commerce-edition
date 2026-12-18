import { lokaleTijd, wieTekst } from "../lib/instellingenTekst";
import { useState } from "react";
import type { InstellingenOverzicht, InstellingRij, InstellingWacht, InstellingWijziging } from "../lib/types";

/** B567: geeft het open voorstel terug (of null als het geweigerd werd of al zo stond). */
type OnVoorstel = (sleutel: string, waarde: string) => Promise<InstellingWacht | null> | void;
type WachtMap = Record<string, InstellingWacht>;

/** B567: "wacht op Bevestigen (#12: aan)" naast een schakelaar of veld met een open voorstel. */
function WachtLabel({ w }: { w: InstellingWacht | null | undefined }) {
  if (!w) return null;
  return <span className="aria-instellingen-wacht small-text" role="status"> · wacht op Bevestigen (#{w.id}: {w.straks})</span>;
}

/**
 * B557: de echte instellingen als tabel in de chat met ARIA. Een schakelaar of "Voorstellen" verandert niets: het wordt
 * een voorstel (nu → straks, gevolg) dat pas na Bevestigen gebeurt. Wat de chat niet mag (ARIA's eigen rechten omhoog,
 * betalen, veiligheid omlaag) staat grijs, met de uitleg waar je het zelf doet.
 */
export function InstellingenTabel({ overzicht, onVoorstel, onBekijk, busy }: { overzicht: InstellingenOverzicht; onVoorstel: OnVoorstel; onBekijk: (onderwerp: string) => void; busy?: boolean }) {
  // B567: wat je in déze tabel net voorstelde. De tabel is een momentopname; zonder dit leek een klik niets te doen
  // (de schakelaar blijft de echte waarde tonen tot Bevestigen) en klikte je nog eens.
  const [wacht, setWacht] = useState<WachtMap>({});
  const stel = async (sleutel: string, waarde: string) => {
    const w = await onVoorstel(sleutel, waarde);
    if (w) setWacht((m) => ({ ...m, [sleutel]: w }));
  };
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
                <Waarde rij={r} onVoorstel={stel} onBekijk={onBekijk} busy={busy} wacht={wacht} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Waarde({ rij, onVoorstel, onBekijk, busy, wacht }: { rij: InstellingRij; onVoorstel: (sleutel: string, waarde: string) => void; onBekijk: (onderwerp: string) => void; busy?: boolean; wacht: WachtMap }) {
  const [tekst, setTekst] = useState(rij.waarde === "geen" || rij.waarde === "(leeg)" ? "" : rij.waarde);
  const rijWacht = wacht[rij.sleutel] ?? rij.wacht ?? null;
  if (rij.soort === "rechten") {
    return (
      <span className="aria-instellingen-opties">
        {rij.opties.map((o) => {
          const w = wacht[o.sleutel] ?? o.wacht ?? null;
          return (
            <label key={o.sleutel} title={o.uitleg ?? undefined} className="small-text">
              <input
                type="checkbox"
                checked={o.aan}
                disabled={busy || !o.wijzigbaar || !!w}
                aria-label={`${rij.label}: ${o.label}`}
                onChange={() => !w && onVoorstel(o.sleutel, o.aan ? "uit" : "aan")}
              />{" "}
              {o.label}
              <WachtLabel w={w} />
            </label>
          );
        })}
      </span>
    );
  }
  if (rij.soort === "aanuit") {
    return (
      <label title={rij.uitleg ?? undefined} className="small-text">
        <input type="checkbox" checked={!!rij.aan} disabled={busy || !rij.wijzigbaar || !!rijWacht} aria-label={rij.label} onChange={() => !rijWacht && onVoorstel(rij.sleutel, rij.aan ? "uit" : "aan")} />{" "}
        {rij.waarde}
        <WachtLabel w={rijWacht} />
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
      <span>
      <select className="small-text" value={rij.waarde} disabled={busy || !rij.wijzigbaar || !!rijWacht} aria-label={rij.label} onChange={(e) => !rijWacht && onVoorstel(rij.sleutel, e.target.value)}>
        {!rij.keuzes.includes(rij.waarde) && <option value={rij.waarde}>{rij.waarde}</option>}
        {rij.keuzes.map((k) => (
          <option key={k} value={k}>
            {k}
          </option>
        ))}
      </select>
      <WachtLabel w={rijWacht} />
      </span>
    );
  }
  return (
    <span className="small-text">
      <input className="small-text" value={tekst} aria-label={rij.label} disabled={busy} onChange={(e) => setTekst(e.target.value)} size={Math.min(28, Math.max(6, tekst.length + 2))} />{" "}
      <button className="btn small ghost" disabled={busy || tekst.trim() === rij.waarde || !!rijWacht} onClick={() => !rijWacht && onVoorstel(rij.sleutel, tekst.trim() || "geen")}>
        Voorstellen
      </button>
      <WachtLabel w={rijWacht} />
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
