import { useEffect, useState } from "react";
import { useApp } from "../App";
import type { DownloadProgress } from "../lib/types";

/**
 * B222: laadbalk met echt percentage voor spraakdownloads (Whisper-modellen, stemmotor, stemmen).
 * De kern meet de gedownloade bytes; hier wordt alleen opgevraagd en getoond. Geen meting = bewegend
 * balkje zonder getal (nooit een verzonnen percentage).
 */
const MB = (b: number) => `${Math.round(b / 1_000_000)} MB`;

export function DownloadProgressLine({ items }: { items: DownloadProgress[] }) {
  const total = items.reduce((s, p) => s + p.total, 0);
  const done = items.reduce((s, p) => s + Math.min(p.done, p.total), 0);
  const pct = total > 0 ? Math.min(100, Math.floor((done / total) * 100)) : null;
  return (
    <span className="voice-dl" role="status">
      {pct === null ? (
        <span className="progress indeterminate" aria-label="Bezig met downloaden">
          <span className="progress-fill" />
        </span>
      ) : (
        <progress value={pct} max={100} aria-label={`Download ${pct}%`} />
      )}
      <small className="muted">{pct === null ? "Downloaden starten…" : `${MB(done)} van ${MB(total)} (${pct}%)`}</small>
    </span>
  );
}

export function VoiceDownloadBar() {
  const { backend } = useApp();
  const [items, setItems] = useState<DownloadProgress[]>([]);
  useEffect(() => {
    let stop = false;
    const tick = () =>
      backend
        .voiceDownloadProgress()
        .then((p) => {
          if (!stop) setItems(p);
        })
        .catch(() => undefined);
    void tick();
    const t = window.setInterval(tick, 400);
    return () => {
      stop = true;
      window.clearInterval(t);
    };
  }, [backend]);
  return <DownloadProgressLine items={items} />;
}
