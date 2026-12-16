import { useCallback, useState } from "react";
import { AlertTriangle, CheckCircle2, Code2, Download, FileSearch, FlaskConical, GitBranch, Hourglass, RotateCcw, Search, Sparkles, Wrench } from "lucide-react";
import type { Backend } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { formatDateTime } from "../lib/format";
import type { DevSoort, DevStap } from "../lib/types";

/** Ontwikkelactiviteit (B172) in de rechterbalk (tabblad Team): alleen echte stappen van de takenmotor,
 * werkkopieën, downloads en vaardigheden. Een vaardigheid uitzetten staat in het logboek. */
const SOORT: Record<DevSoort, [string, typeof Search]> = {
  onderzoek: ["Onderzoek", Search],
  repository: ["Repository", GitBranch],
  download: ["Download", Download],
  analyse: ["Code lezen", FileSearch],
  wijziging: ["Wijziging (kopie)", Code2],
  voorstel: ["Voorstel", Wrench],
  test: ["Test", FlaskConical],
  vaardigheid: ["Vaardigheid", Sparkles],
  akkoord: ["Wacht op akkoord", Hourglass],
  fout: ["Fout", AlertTriangle],
};

function testUitslag(s: DevStap): string {
  if (s.soort !== "test") return "";
  if (s.uitkomst.includes("GESLAAGD")) return " geslaagd";
  if (s.uitkomst.includes("MISLUKT")) return " mislukt";
  return "";
}

export function DevActivity({ backend, interval = 5000 }: { backend: Backend; interval?: number }) {
  const data = usePolled(useCallback(() => backend.devActivity(), [backend]), interval);
  const [note, setNote] = useState("");
  const d = data.data;
  if (data.error && !d) return <p className="muted small-text rail-empty">Ontwikkelactiviteit niet te laden: {data.error}</p>;
  if (!d) return null;
  const actief = d.vaardigheden.filter((v) => v.status === "actief");
  const leeg = d.stappen.length === 0 && d.werkkopieen.length === 0 && d.downloads.length === 0 && d.vaardigheden.length === 0 && d.downloads_bezig.length === 0;

  // B536: een geleerde onderzoeksaanpak van ARIA (geslaagd bewezen, nog uit) aanzetten.
  const aanzetten = async (naam: string) => {
    try {
      setNote(await backend.skillActivate(naam));
      await data.reload();
    } catch (e) {
      setNote(String(e));
    }
  };

  const uitzetten = async (naam: string) => {
    try {
      setNote(await backend.skillDeactivate(naam));
      await data.reload();
    } catch (e) {
      setNote(String(e));
    }
  };

  return (
    <section className="rail-team" aria-label="Ontwikkeling">
      <h3>
        <Code2 size={16} aria-hidden /> Ontwikkeling
      </h3>
      {leeg ? (
        <p className="muted small-text rail-empty">Nog geen ontwikkelwerk. Agents die code onderzoeken, downloaden, wijzigen of testen verschijnen hier.</p>
      ) : (
        <>
          <p className="muted small-text" aria-label="Ontwikkeling in cijfers">
            {d.actief.length} lopend · {d.wacht_op_akkoord} wacht op akkoord · {d.werkkopieen.length} werkkopie(ën) · {d.downloads.length} download(s) · {actief.length} actieve vaardigheid/vaardigheden
          </p>
          {d.actief.length > 0 && (
            <ul className="rail-notes" aria-label="Lopend ontwikkelwerk">
              {d.actief.map((t) => (
                <li key={t.id}>
                  <span>
                    <b>{t.titel}</b> — {t.agent} · {t.state === "APPROVAL_REQUIRED" ? "wacht op jouw akkoord" : t.state === "BLOCKED" ? "loopt vast" : "bezig"} ({t.laatste})
                  </span>
                </li>
              ))}
            </ul>
          )}
          <ul className="rail-notes" aria-label="Laatste ontwikkelstappen">
            {d.stappen.slice(0, 12).map((s, i) => {
              const [label, Icon] = SOORT[s.soort] ?? ["Stap", Wrench];
              return (
                <li key={`${s.item_id}-${s.at}-${i}`} className={s.ok ? "" : "warn"}>
                  <span>
                    <Icon size={13} aria-hidden /> <b>{label}{testUitslag(s)}</b>
                    {s.herstel && (
                      <>
                        {" "}
                        <RotateCcw size={12} aria-hidden /> herstelpoging
                      </>
                    )}{" "}
                    {s.wat && <code>{s.wat}</code>} — {s.agent}
                    {s.uitkomst && <small className="muted"> · {s.uitkomst}</small>}
                  </span>
                  <small className="muted">
                    {s.titel} · {formatDateTime(s.at)}
                  </small>
                </li>
              );
            })}
          </ul>
          {d.downloads_bezig.length > 0 && (
            <ul className="rail-notes" aria-label="Downloads bezig">
              {d.downloads_bezig.map((x) => (
                <li key={x.repo + x.sinds}>
                  <span>
                    <Download size={13} aria-hidden /> {x.repo}: {(x.ontvangen / 1048576).toFixed(1)} MB
                    {x.totaal > 0 ? ` van ${(x.totaal / 1048576).toFixed(1)} MB (${Math.round((100 * x.ontvangen) / x.totaal)}%)` : " (grootte onbekend)"} — stoppen kan via de werkstroom of de noodstop
                  </span>
                </li>
              ))}
            </ul>
          )}
          {d.downloads.length > 0 && (
            <ul className="rail-notes" aria-label="Downloads">
              {d.downloads.slice(0, 5).map((x) => (
                <li key={x.project}>
                  <span>
                    <Download size={13} aria-hidden /> {x.repo} → <code>{x.project}</code> · {x.licentie ? `licentie ${x.licentie}` : "geen licentie"}
                  </span>
                </li>
              ))}
            </ul>
          )}
          {d.vaardigheden.length > 0 && (
            <ul className="rail-notes" aria-label="Vaardigheden">
              {d.vaardigheden.map((v) => (
                <li key={`${v.naam}-${v.versie}`}>
                  <span>
                    {v.status === "actief" ? <CheckCircle2 size={13} aria-hidden /> : <Sparkles size={13} aria-hidden />} {v.naam} v{v.versie} · {v.status}
                    {v.uitslag && <small className="muted"> · {v.uitslag}</small>}
                  </span>
                  {v.status === "actief" && (
                    <button className="btn ghost small" onClick={() => void uitzetten(v.naam)} aria-label={`Vaardigheid ${v.naam} uitzetten`}>
                      Uitzetten
                    </button>
                  )}
                  {v.status === "geslaagd" && v.naam.startsWith("onderzoek-") && (
                    <button className="btn ghost small" onClick={() => void aanzetten(v.naam)} aria-label={`Aanpak ${v.naam} activeren`}>
                      Activeren
                    </button>
                  )}
                </li>
              ))}
            </ul>
          )}
          {note && (
            <p className="small-text" role="status">
              {note}
            </p>
          )}
        </>
      )}
    </section>
  );
}
