import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { Uitleg } from "../components/Uitleg";
import { errorText } from "../lib/api";
import type { ServerPackStatus } from "../lib/types";

/**
 * ARNET Server-pakket (B176): zelf gehoste programma's in containers. Niets gebeurt vanzelf: installeren
 * (downloaden), starten, stoppen en verwijderen doe je met een knop. Alleen wat echt getest is, zit erin.
 */

const STATE: Record<string, [string, string]> = {
  draait: ["Draait", "ok"],
  start_op: ["Start op…", "via"],
  gestopt: ["Gestopt", "off"],
  niet_geinstalleerd: ["Niet geïnstalleerd", "off"],
  onbekend: ["Onbekend (geen Docker of Podman)", "off"],
};

export function ServerPack() {
  const { backend } = useApp();
  const [st, setSt] = useState<ServerPackStatus | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const reload = useCallback(() => void backend.serverPackStatus().then(setSt).catch((e) => setNote({ ok: false, text: errorText(e) })), [backend]);
  useEffect(reload, [reload]);
  const act = async (id: string, label: string, f: () => Promise<void>) => {
    setBusy(id);
    setNote(null);
    try {
      await f();
      setNote({ ok: true, text: label });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
      reload();
    }
  };
  const included = st?.services.filter((s) => s.service.included) ?? [];
  const later = st?.services.filter((s) => !s.service.included) ?? [];
  return (
    <div className="stack" role="region" aria-label="Server-pakket">
      <p className="lead">
        <b>Voor gevorderden, optioneel.</b> Extra programma's (zoals n8n voor automatiseringen) die op je eigen computer draaien in plaats van bij een bedrijf op
        internet. ARNET werkt ook zonder.
      </p>
      <p className="muted">
        Ze draaien in "containers"; alleen wat daarmee echt getest is, zit erin.
        <Uitleg term="een container">Een afgesloten doosje op je computer waarin een programma draait, los van de rest. Daarvoor is het gratis programma Docker of Podman nodig; zonder kan hier niets geïnstalleerd worden.</Uitleg>
      </p>
      <p className={st?.runtime ? "cm-ok" : "muted"}>{st ? st.runtime_note : "Controleren…"}</p>
      {note && (
        <p className={note.ok ? "cm-ok" : "error-banner"} role={note.ok ? "status" : "alert"}>
          {note.text}
        </p>
      )}
      <ul className="cm-list">
        {included.map(({ service: s, state }) => {
          const [label, cls] = STATE[state] ?? [state, "off"];
          const installed = state === "draait" || state === "start_op" || state === "gestopt";
          return (
            <li key={s.id} className="cm-item" aria-label={s.name}>
              <div className="cm-item-head">
                <b>{s.name}</b>
                <span className={`sw-st ${cls}`}>{label}</span>
              </div>
              <p className="small">{s.purpose}</p>
              <p className="muted small">
                Licentie: {s.license} · ongeveer {s.download_mb} MB downloaden · adres: {s.url}
              </p>
              <div className="row">
                <button
                  className="btn small"
                  disabled={busy !== null || !st?.runtime}
                  onClick={() => act(s.id, `${s.name} gestart. Open ${s.url} in je browser.`, () => backend.serverPackStart(s.id))}
                >
                  {busy === s.id ? "Bezig… (downloaden kan minuten duren)" : installed ? "Starten" : `Installeren (${s.download_mb} MB)`}
                </button>
                {installed && (
                  <>
                    <button className="btn small ghost" disabled={busy !== null} onClick={() => act(s.id, `${s.name} gestopt.`, () => backend.serverPackStop(s.id))}>
                      Stoppen
                    </button>
                    <button className="btn small ghost" disabled={busy !== null} onClick={() => act(s.id, `${s.name} verwijderd; je gegevens zijn bewaard.`, () => backend.serverPackRemove(s.id, false))}>
                      Verwijderen (gegevens bewaren)
                    </button>
                    <button
                      className="btn small ghost"
                      disabled={busy !== null}
                      onClick={() => {
                        if (window.confirm(`${s.name} en al zijn gegevens verwijderen? Dat kan niet terug.`))
                          void act(s.id, `${s.name} en zijn gegevens zijn verwijderd.`, () => backend.serverPackRemove(s.id, true));
                      }}
                    >
                      Verwijderen met gegevens
                    </button>
                  </>
                )}
              </div>
            </li>
          );
        })}
      </ul>
      {later.length > 0 && (
        <section className="card stack">
          <h2 className="section-title">Nog niet in het pakket</h2>
          <ul className="small cn-routes">
            {later.map(({ service: s }) => (
              <li key={s.id}>
                <b>{s.name}</b> ({s.purpose}): {s.reason}
              </li>
            ))}
          </ul>
        </section>
      )}
      <p className="muted small">
        De programma's zijn alleen op deze computer bereikbaar, niet vanaf internet (127.0.0.1). Wachtwoorden voor de databases maakt ARNET zelf en bewaart ze in
        de sleutelkluis van je computer (keyring); ze staan niet in
        bestanden of het logboek.
      </p>
    </div>
  );
}
