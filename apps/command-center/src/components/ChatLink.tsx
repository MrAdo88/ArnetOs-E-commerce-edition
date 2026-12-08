import { Fragment, type ReactNode } from "react";
import { backend } from "../lib/api";

/**
 * Klikbare links in het gesprek met ARIA. In de desktop-app doet een gewone `<a target="_blank">` niets
 * (de app-webweergave opent geen nieuwe vensters), dus een klik opent het adres in de ARNET Browser. Daar
 * werken downloads gewoon en is de voortgang te zien in Activiteit. Lukt dat niet, dan de standaardbrowser.
 */

// Markdown-link [tekst](https://…) of een los adres (http(s)://… of www.…).
const LINK_RE = /\[([^\]\n]{1,200})\]\((https?:\/\/[^\s)]+)\)|(https?:\/\/[^\s<>"'`]+|www\.[a-z0-9-]+(?:\.[a-z0-9-]+)+[^\s<>"'`]*)/gi;
// Leestekens aan het eind horen bij de zin, niet bij het adres.
const TRAILING_RE = /[.,;:!?'"»”’]+$/;

/** Los adres opschonen: leestekens eraf en een ")" alleen houden als er ook een "(" in staat. */
export function cleanUrl(raw: string): { url: string; rest: string } {
  let url = raw.replace(TRAILING_RE, "");
  while (url.endsWith(")") && (url.match(/\(/g)?.length ?? 0) < (url.match(/\)/g)?.length ?? 0)) {
    url = url.slice(0, -1).replace(TRAILING_RE, "");
  }
  return { url, rest: raw.slice(url.length) };
}

export function hrefFor(url: string): string {
  return /^https?:\/\//i.test(url) ? url : `https://${url}`;
}

export function openLink(url: string): void {
  const href = hrefFor(url);
  backend.browserOpen(href, false, "standaard").catch(() => backend.browserExternalOpen(href).catch(() => undefined));
}

export function ChatLink({ url, children }: { url: string; children?: ReactNode }) {
  const href = hrefFor(url);
  return (
    <a
      href={href}
      className="rt-link"
      title={`${href} — opent in de ARNET Browser`}
      onClick={(e) => {
        e.preventDefault();
        openLink(href);
      }}
    >
      {children ?? url}
    </a>
  );
}

/** Tekst met adressen erin → tekst met klikbare links (geen HTML ingevoegd). */
export function linkify(text: string, keyPrefix = "l"): ReactNode[] {
  const out: ReactNode[] = [];
  let last = 0;
  let n = 0;
  for (const m of text.matchAll(LINK_RE)) {
    const start = m.index ?? 0;
    if (start > last) out.push(<Fragment key={`${keyPrefix}t${n++}`}>{text.slice(last, start)}</Fragment>);
    if (m[1] && m[2]) {
      out.push(
        <ChatLink key={`${keyPrefix}a${n++}`} url={m[2]}>
          {m[1]}
        </ChatLink>,
      );
    } else {
      const { url, rest } = cleanUrl(m[3]);
      out.push(<ChatLink key={`${keyPrefix}a${n++}`} url={url} />);
      if (rest) out.push(<Fragment key={`${keyPrefix}t${n++}`}>{rest}</Fragment>);
    }
    last = start + m[0].length;
  }
  if (last < text.length) out.push(<Fragment key={`${keyPrefix}t${n++}`}>{text.slice(last)}</Fragment>);
  return out;
}
