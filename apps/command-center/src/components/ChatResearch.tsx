import { ChevronRight, LoaderCircle, Search, TriangleAlert } from "lucide-react";
import { useEffect, useState } from "react";
import { backend } from "../lib/api";
import type { AriaResult, AriaStep } from "../lib/ariaActies";
import { ChatLink, linkify } from "./ChatLink";

/** B407: de domeinnaam van een adres zonder "www." ("https://www.tweakers.net/a" → "tweakers.net"). */
export function domainOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return url.replace(/^https?:\/\//, "").split(/[/?#]/)[0].replace(/^www\./, "");
  }
}

/** B407: alleen zoeken op internet en webpagina's lezen: dan toont het gesprek het onderzoek als werkstappen. */
export function isResearch(steps: AriaStep[] | undefined): boolean {
  return !!steps?.length && steps.every((s) => s.type === "webSearch" || s.type === "readUrl" || s.type === "webResearch");
}

// B412: één keer per site per sessie het logo vragen (ook "geen logo" onthouden).
const icons = new Map<string, Promise<string | null>>();

function useFavicon(host: string): string | null {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    let p = icons.get(host);
    if (!p) {
      p = Promise.resolve()
        .then(() => backend.ariaFavicon(host))
        .catch(() => null);
      icons.set(host, p);
    }
    void p.then((s) => {
      if (alive) setSrc(s ?? null);
    });
    return () => {
      alive = false;
    };
  }, [host]);
  return src;
}

/** B412: het logo van een site (via ARNET opgehaald, als data-adres); zonder logo de eerste letter. */
export function SiteIcon({ host }: { host: string }) {
  const src = useFavicon(host);
  const [broken, setBroken] = useState(false);
  if (src && !broken) return <img className="site-icon" src={src} alt="" aria-hidden onError={() => setBroken(true)} />;
  return (
    <span className="site-icon letter" aria-hidden>
      {host.charAt(0).toUpperCase()}
    </span>
  );
}

/** Eén bezochte site als kleine werkstap: logo, domein en (gedimd) de titel; klikbaar. */
function SiteStep({ url, title, live, failed }: { url: string; title?: string; live?: boolean; failed?: boolean }) {
  const host = domainOf(url);
  return (
    <div className={live ? "turn-step now research-step" : "turn-step done research-step"}>
      <SiteIcon host={host} />
      <span className={live ? "turn-shimmer" : undefined}>
        {live ? (
          `${host} lezen…`
        ) : failed ? (
          `${host} niet te lezen`
        ) : (
          <ChatLink url={url}>
            <span className="research-host">{host}</span>
          </ChatLink>
        )}
      </span>
      {!live && title && title !== url && <span className="research-title">{title}</span>}
    </div>
  );
}

/**
 * B412: wat ARIA op internet doet, als werkstappen in kleine tekst (zoals bij nadenken en redeneren, en zoals
 * ChatGPT en Grok): live welke zoekopdracht ze doet en welke site ze nu leest, met het logo van die site.
 * Klaar = ingeklapt tot één regel; uitklappen toont de stappen en de tekst die ze kreeg.
 */
export function ResearchCard({ steps, results, running }: { steps: AriaStep[]; results: AriaResult[] | null; running?: boolean }) {
  const [open, setOpen] = useState(false);
  const [readOpen, setReadOpen] = useState(false);
  const done = results ?? [];
  const next = running ? steps[done.length] : undefined;

  const lines = done.flatMap((r, i) => {
    const w = r.web;
    if (w?.kind === "search") {
      return [
        <div key={`s${i}`} className="turn-step done research-step">
          <Search size={13} aria-hidden /> <span>Gezocht op internet: “{w.query}”</span>
          <span className="research-title">
            {w.hits.length} {w.hits.length === 1 ? "treffer" : "treffers"}
          </span>
        </div>,
      ];
    }
    if (w?.kind === "page") return [<SiteStep key={`p${i}`} url={w.url} title={w.title} failed={r.outcome === "mislukt"} />];
    if (w?.kind === "research") {
      return [
        <div key={`r${i}`} className="turn-step done research-step">
          <Search size={13} aria-hidden /> <span>Opgezocht: “{w.query}”</span>
        </div>,
        ...w.pages.map((p, j) => <SiteStep key={`r${i}-${j}`} url={p.url} title={p.title} failed={!p.ok} />),
      ];
    }
    return r.outcome === "mislukt"
      ? [
          <div key={`f${i}`} className="turn-step research-step research-fail">
            <TriangleAlert size={13} aria-hidden /> <span>{r.message}</span>
          </div>,
        ]
      : [];
  });

  if (running) {
    const now =
      next?.type === "readUrl" ? (
        <SiteStep url={next.url} live />
      ) : (
        <div className="turn-step now research-step">
          <LoaderCircle size={13} aria-hidden className="turn-spin" />
          <span className="turn-shimmer">
            {next?.type === "webSearch" ? `Zoeken op internet naar “${next.query}”…` : next?.type === "webResearch" ? `Bronnen zoeken en lezen over “${next.query}”…` : "Onderzoeken…"}
          </span>
        </div>
      );
    return (
      <div className="turn-activity live research-process" role="status" aria-live="polite" aria-label="Onderzoek op internet">
        {lines}
        {now}
      </div>
    );
  }

  const hosts = [
    ...new Set(
      done.flatMap((r) =>
        r.web?.kind === "page" && r.outcome !== "mislukt" ? [domainOf(r.web.url)] : r.web?.kind === "research" ? r.web.pages.filter((p) => p.ok).map((p) => domainOf(p.url)) : [],
      ),
    ),
  ];
  const searched = done.some((r) => r.web?.kind === "search" || r.web?.kind === "research");
  const summary = hosts.length ? `${hosts.length} ${hosts.length === 1 ? "website" : "websites"} onderzocht` : searched ? "Gezocht op internet" : "Onderzoek op internet";
  return (
    <div className="turn-activity research-process" role="status" aria-label="Onderzoek op internet">
      <button type="button" className="turn-summary" aria-expanded={open} onClick={() => setOpen((o) => !o)}>
        <ChevronRight size={13} aria-hidden className={open ? "turn-chev open" : "turn-chev"} />
        {hosts.length > 0 && (
          <span className="site-icons" aria-hidden>
            {hosts.slice(0, 5).map((h) => (
              <SiteIcon key={h} host={h} />
            ))}
          </span>
        )}
        {summary}
      </button>
      {open && (
        <div className="turn-steps">
          {lines}
          {done.length > 0 && (
            <button type="button" className="turn-summary research-read" aria-expanded={readOpen} onClick={() => setReadOpen((o) => !o)}>
              <ChevronRight size={13} aria-hidden className={readOpen ? "turn-chev open" : "turn-chev"} /> Wat ARIA las
            </button>
          )}
          {readOpen && (
            <div className="research-detail">
              {done.map((r, i) => (
                <p key={i}>{linkify(r.record ?? r.message, `r${i}`)}</p>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
