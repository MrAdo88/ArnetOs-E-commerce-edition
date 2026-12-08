import { useCallback, useState } from "react";
import { Download, FolderOpen, Play } from "lucide-react";
import type { Backend } from "../lib/api";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import type { BrowserDownload } from "../lib/types";

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  const units = ["KB", "MB", "GB"];
  let v = n / 1024;
  let u = 0;
  while (v >= 1024 && u < units.length - 1) {
    v /= 1024;
    u++;
  }
  return `${v.toLocaleString("nl-NL", { maximumFractionDigits: v < 10 ? 1 : 0 })} ${units[u]}`;
}

/** Percentage 0–100, of null als de totale grootte onbekend is. */
export function downloadPercent(d: BrowserDownload): number | null {
  if (d.state === "klaar") return 100;
  if (!d.total) return null;
  return Math.min(99, Math.floor((d.received / d.total) * 100));
}

/**
 * Downloads uit de ARNET Browser in Activiteit (rechts in het ARIA-gesprek): naam, voortgang en, als hij
 * klaar is, knoppen om het bestand of de map te openen. Verschijnt alleen als er iets gedownload is.
 */
export function BrowserDownloads({ backend }: { backend: Backend }) {
  const list = usePolled(useCallback(() => backend.browserDownloads(), [backend]), 1000);
  const [error, setError] = useState<string | null>(null);
  const downloads = list.data ?? [];
  if (downloads.length === 0) return null;
  const busy = downloads.filter((d) => d.state === "bezig").length;

  const open = async (d: BrowserDownload, folder: boolean) => {
    setError(null);
    try {
      await backend.browserDownloadOpen(d.id, folder);
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <section className="ses-section" aria-label="Downloads">
      <div className="ses-section-head">
        <span className="ses-section-title">
          <Download size={13} aria-hidden /> Downloads{busy > 0 ? ` (${busy} bezig)` : ""}
        </span>
      </div>
      {error && (
        <p className="error-text small-text" role="status">
          {error}
        </p>
      )}
      <ul className="ses-simple-list">
        {downloads.slice(0, 6).map((d) => {
          const pct = downloadPercent(d);
          return (
            <li key={d.id} className="ses-simple-item ses-download">
              <strong title={d.path}>{d.name}</strong>
              <div
                className={`ses-dl-bar ${d.state}${pct === null ? " onbekend" : ""}`}
                role="progressbar"
                aria-label={`Voortgang ${d.name}`}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={pct ?? undefined}
              >
                <span style={{ width: `${d.state === "mislukt" ? 100 : pct ?? 35}%` }} />
              </div>
              <span className="muted small-text">
                {d.state === "bezig"
                  ? pct !== null
                    ? `${pct}% · ${formatBytes(d.received)} van ${formatBytes(d.total)}`
                    : `${formatBytes(d.received)} binnen…`
                  : d.state === "klaar"
                    ? `Klaar · ${formatBytes(d.received)} · in Downloads/ARNET`
                    : "Mislukt. Probeer het opnieuw of gebruik je gewone browser."}
              </span>
              <div className="ses-result-actions">
                {d.state === "klaar" && (
                  <button type="button" className="btn small" onClick={() => void open(d, false)} aria-label={`Open ${d.name}`}>
                    <Play size={12} aria-hidden /> Openen
                  </button>
                )}
                <button type="button" className="btn ghost small" onClick={() => void open(d, true)} aria-label={`Toon ${d.name} in map`}>
                  <FolderOpen size={12} aria-hidden /> Map
                </button>
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
