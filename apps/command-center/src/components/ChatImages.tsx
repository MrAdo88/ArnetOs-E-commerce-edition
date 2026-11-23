import { useEffect, useState } from "react";
import { ImageIcon, TriangleAlert } from "lucide-react";
import { useApp } from "../App";
import type { Backend } from "../lib/api";
import type { AssistantImage } from "../lib/types";

/** Studio-standen die niet meer veranderen. */
export const IMAGE_DONE = ["klaar", "mislukt", "geannuleerd"];

const pct = (p: number) => `${Math.round(Math.max(0, Math.min(1, p)) * 100)}%`;

function Preview({ backend, path, alt }: { backend: Backend; path: string; alt: string }) {
  const { navigate } = useApp();
  const [src, setSrc] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let alive = true;
    backend
      .creativePreview(path)
      .then((s) => alive && setSrc(s))
      .catch(() => alive && setFailed(true));
    return () => {
      alive = false;
    };
  }, [backend, path]);
  if (failed) return <span className="muted small-text">Voorbeeld niet beschikbaar; bekijk het in de Studio.</span>;
  if (!src) return <div className="chat-image-frame loading" aria-label="Voorbeeld laden" />;
  return (
    <button type="button" className="chat-image-frame" onClick={() => navigate("creative")} title="Openen in de Studio">
      <img src={src} alt={alt} />
    </button>
  );
}

/**
 * Beelden die het team vanuit dit gesprek in de Studio maakt (B271), zoals "afbeelding maken" bij ChatGPT of Grok,
 * maar alleen met de echte stand van de Studio-opdracht: wachtrij, voortgang, klaar of mislukt. Nooit een
 * voorbeeldplaatje dat doet alsof; het beeld verschijnt pas als het bestand er echt is.
 */
export function ChatImages({ images, backend }: { images: AssistantImage[]; backend: Backend }) {
  return (
    <div className="chat-images">
      {images.map((im) => {
        const what = im.kind === "video" ? "Video" : im.kind === "opschalen" ? "Vergroting" : "Afbeelding";
        if (im.state === "klaar" && im.outputs.length > 0) {
          return (
            <figure key={im.job_id} className="chat-image done">
              <div className="chat-image-grid">
                {im.outputs
                  .filter((o) => /\.png$/i.test(o))
                  .map((o) => (
                    <Preview key={o} backend={backend} path={o} alt={im.prompt || what} />
                  ))}
              </div>
              {im.prompt && <figcaption className="muted small-text">{im.prompt}</figcaption>}
              {im.outputs.some((o) => !/\.png$/i.test(o)) && <span className="muted small-text">{what} klaar: bekijk hem in de Studio.</span>}
            </figure>
          );
        }
        if (IMAGE_DONE.includes(im.state)) {
          const text = im.state === "geannuleerd" ? `${what} geannuleerd` : im.state === "klaar" ? `${what} klaar, maar er is geen bestand` : `${what} mislukt${im.message ? `: ${im.message}` : ""}`;
          return (
            <div key={im.job_id} className="chat-image failed" role="status">
              <TriangleAlert size={14} aria-hidden /> <span>{text}</span>
            </div>
          );
        }
        const waiting = im.state === "wachtrij";
        return (
          <div key={im.job_id} className="chat-image busy" role="status" aria-live="polite">
            <div className="chat-image-canvas" aria-hidden>
              <ImageIcon size={22} />
            </div>
            <div className="chat-image-meta">
              <span className="turn-shimmer">{waiting ? `${what} staat in de wachtrij…` : `${what} maken… ${pct(im.progress)}`}</span>
              {im.prompt && <span className="muted small-text">{im.prompt}</span>}
              <div className="chat-image-bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(im.progress * 100)}>
                <span style={{ width: waiting ? "0%" : pct(im.progress) }} />
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
