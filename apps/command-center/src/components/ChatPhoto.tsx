import { ImageOff } from "lucide-react";
import { useEffect, useState } from "react";
import { backend } from "../lib/api";
import { openLink } from "./ChatLink";

/** B418: markdown-afbeelding `![omschrijving](https://…)`. */
export const IMAGE_RE = /!\[([^\]\n]{0,200})\]\((https?:\/\/[^\s)]+)\)/g;
/** Een regel met alleen afbeeldingen (één of meer naast elkaar). */
export const IMAGE_LINE_RE = /^(?:\s*!\[[^\]\n]{0,200}\]\(https?:\/\/[^\s)]+\)\s*)+$/;

export function imagesIn(line: string): { alt: string; url: string }[] {
  return [...line.matchAll(IMAGE_RE)].map((m) => ({ alt: m[1].trim(), url: m[2] }));
}

// Eén keer per adres per sessie ophalen (ook "lukte niet" onthouden).
const photos = new Map<string, Promise<string | null>>();

function usePhoto(url: string): string | null | undefined {
  const [src, setSrc] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    let alive = true;
    let p = photos.get(url);
    if (!p) {
      p = Promise.resolve()
        .then(() => backend.ariaImage(url))
        .catch(() => null);
      photos.set(url, p);
    }
    void p.then((s) => {
      if (alive) setSrc(s ?? null);
    });
    return () => {
      alive = false;
    };
  }, [url]);
  return src;
}

/**
 * B418: een foto in ARIA's antwoord (bijv. van een product dat ze aanraadt). De app laadt zelf niets van buiten:
 * ARNET haalt de foto op (alleen openbare adressen, alleen echte foto's) en geeft hem als data-adres. Klik = de foto
 * openen in de ARNET Browser. Lukt ophalen niet, dan een klein kaartje met de omschrijving en de link.
 */
export function ChatPhoto({ url, alt }: { url: string; alt: string }) {
  const src = usePhoto(url);
  const [broken, setBroken] = useState(false);
  const label = alt || "Afbeelding";
  if (src === undefined) {
    return (
      <span className="chat-photo loading" role="img" aria-label={`${label} (laden…)`}>
        <span className="chat-photo-alt">{label}</span>
      </span>
    );
  }
  if (!src || broken) {
    return (
      <button type="button" className="chat-photo missing" onClick={() => openLink(url)} title={`${url} — opent in de ARNET Browser`}>
        <ImageOff size={16} aria-hidden /> <span className="chat-photo-alt">{label}</span>
      </button>
    );
  }
  return (
    <button type="button" className="chat-photo" onClick={() => openLink(url)} title={`${label} — klik om de foto te openen`}>
      <img src={src} alt={label} onError={() => setBroken(true)} />
    </button>
  );
}

/** B418: een of meer foto's naast elkaar (een regel met alleen afbeeldingen). */
export function ChatPhotos({ images }: { images: { alt: string; url: string }[] }) {
  return (
    <div className="chat-photos">
      {images.map((im, i) => (
        <ChatPhoto key={`${im.url}-${i}`} url={im.url} alt={im.alt} />
      ))}
    </div>
  );
}
