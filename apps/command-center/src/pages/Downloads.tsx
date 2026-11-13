import { useState } from "react";
import { HardDriveDownload, RotateCcw, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatBytes, formatLeft, isActive, useDownloads, type DlTask } from "../lib/downloads";
import { BrandIcon } from "../components/BrandIcon";
import { downloadPercent } from "../lib/downloadProgress";

type Tab = "actief" | "wachtrij" | "voltooid";

/** Eén download of installatie: logo, voortgang (alleen echt gemeten), annuleren en opnieuw. */
function Row({ t, onDone }: { t: DlTask; onDone: () => void }) {
  const { navigate } = useApp();
  const [error, setError] = useState<string | null>(null);
  const act = async (f: () => Promise<unknown>) => {
    setError(null);
    try {
      await f();
    } catch (e) {
      setError(errorText(e));
    } finally {
      onDone();
    }
  };
  const pct = downloadPercent(t.fraction, t.state);
  const facts = [
    t.done !== null && t.total !== null ? `${formatBytes(t.done)} / ${formatBytes(t.total)}` : null,
    t.bytesPerSecond ? `${formatBytes(t.bytesPerSecond)}/s` : null,
    t.secondsLeft !== null && t.secondsLeft !== undefined && t.state === "bezig" ? formatLeft(t.secondsLeft) : null,
  ].filter(Boolean);
  return (
    <li className="card dl-row" aria-label={t.title}>
      {t.brand ? (
        <BrandIcon name={t.brand} size={26} />
      ) : (
        <span className="dl-icon" aria-hidden>
          <HardDriveDownload size={24} />
        </span>
      )}
      <div className="dl-main">
        <div className="row between">
          <b>{t.title}</b>
          {t.state === "bezig" && pct !== null && <b>{pct}%</b>}
          {t.state === "klaar" && <span className="badge ok">Klaar</span>}
          {t.state === "mislukt" && <span className="badge danger">Mislukt</span>}
          {t.state === "geannuleerd" && <span className="badge off">Gestopt</span>}
          {t.state === "wachtrij" && <span className="badge planned">In de wachtrij</span>}
        </div>
        <span className="muted small-text">{t.error ?? t.stage}</span>
        {isActive(t) &&
          (pct !== null ? (
            <div className="progress" role="progressbar" aria-label={`Voortgang ${t.title}`} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct}>
              <div className="progress-fill" style={{ width: `${pct}%` }} />
            </div>
          ) : (
            <div className="progress indeterminate" role="progressbar" aria-label={`Voortgang ${t.title}: nog niet te meten`}>
              <div className="progress-fill" />
            </div>
          ))}
        {facts.length > 0 && <span className="muted small-text">{facts.join(" · ")}</span>}
        {(t.state === "geannuleerd" || t.state === "mislukt") && t.resumable && <span className="muted small-text">Opnieuw starten gaat verder waar hij was.</span>}
        {error && (
          <span className="error-text small-text" role="alert">
            {error}
          </span>
        )}
      </div>
      <div className="dl-actions">
        {t.cancel && (
          <button className="icon-btn" onClick={() => void act(t.cancel!)} aria-label={`${t.title} annuleren`} title="Annuleren">
            <X size={17} aria-hidden />
          </button>
        )}
        {t.retry && (
          <button className="icon-btn" onClick={() => void act(t.retry!)} aria-label={`${t.title} opnieuw proberen`} title="Opnieuw proberen">
            <RotateCcw size={17} aria-hidden />
          </button>
        )}
        <button className="link small-text" onClick={() => navigate(t.page)}>
          Openen
        </button>
      </div>
    </li>
  );
}

/**
 * Downloads & Installaties (B98): alles wat ARNET downloadt of installeert op één plek, met echte
 * voortgang waar die gemeten wordt en anders een eerlijk bewegend balkje.
 */
export function Downloads() {
  const { backend } = useApp();
  const { tasks, reload } = useDownloads(backend, 1500);
  const [tab, setTab] = useState<Tab>("actief");
  const list = tasks ?? [];
  const groups: Record<Tab, DlTask[]> = {
    actief: list.filter((t) => t.state === "bezig"),
    wachtrij: list.filter((t) => t.state === "wachtrij"),
    voltooid: list.filter((t) => !isActive(t)),
  };
  const shown = groups[tab];
  return (
    <div className="stack downloads">
      <p className="muted">
        Alles wat ARNET downloadt of installeert: AI-modellen, de beeldmotor, spraak en updates. Een percentage en resterende tijd staan er alleen als ARNET ze echt meet; anders zie
        je een bewegend balkje. Pauzeren kan niet; annuleer, en een download die het ondersteunt gaat bij opnieuw starten verder waar hij was.
      </p>
      <div className="row" role="tablist" aria-label="Downloads">
        {(["actief", "wachtrij", "voltooid"] as Tab[]).map((id) => (
          <button key={id} role="tab" aria-selected={tab === id} className={`btn ${tab === id ? "primary" : "ghost"}`} onClick={() => setTab(id)}>
            {id === "actief" ? "Actief" : id === "wachtrij" ? "Wachtrij" : "Voltooid"} ({groups[id].length})
          </button>
        ))}
      </div>
      {tasks === null ? (
        <p className="muted">Laden…</p>
      ) : shown.length === 0 ? (
        <div className="card empty">
          <p className="muted">{tab === "actief" ? "Er loopt nu geen download." : tab === "wachtrij" ? "Er staat niets in de wachtrij." : "Nog niets afgerond in deze sessie."}</p>
        </div>
      ) : (
        <ul className="dl-list">
          {shown.map((t) => (
            <Row key={t.id} t={t} onDone={reload} />
          ))}
        </ul>
      )}
    </div>
  );
}
