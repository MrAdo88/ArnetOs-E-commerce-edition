import { ChevronRight, Globe, LoaderCircle, Search } from "lucide-react";
import { useState } from "react";
import type { AriaResult, AriaStep } from "../lib/ariaActies";
import type { MessageSource } from "../lib/types";
import { ChatLink, linkify } from "./ChatLink";

/** B407: de domeinnaam van een adres zonder "www." ("https://www.tweakers.net/a" → "tweakers.net"). */
export function domainOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return url.replace(/^https?:\/\//, "").split(/[/?#]/)[0].replace(/^www\./, "");
  }
}

/** B407: alleen zoeken op internet en webpagina's lezen: dan toont het gesprek een onderzoekskaart. */
export function isResearch(steps: AriaStep[] | undefined): boolean {
  return !!steps?.length && steps.every((s) => s.type === "webSearch" || s.type === "readUrl" || s.type === "webResearch");
}

function Site({ url, title }: { url: string; title?: string }) {
  const host = domainOf(url);
  return (
    <ChatLink url={url}>
      <span className="research-site" title={title ? `${title} — ${url}` : url}>
        <span className="research-site-dot" aria-hidden>
          {host.charAt(0).toUpperCase()}
        </span>
        <span className="research-site-host">{host}</span>
        {title && <span className="research-site-title">{title}</span>}
      </span>
    </ChatLink>
  );
}

/**
 * B407: wat ARIA op internet zocht en las, zoals bij ChatGPT en Grok: de zoekopdracht, de sites die ze opende
 * (klikbaar), live tijdens het lezen. De volledige tekst die ze kreeg staat ingeklapt eronder.
 */
export function ResearchCard({ steps, results, running }: { steps: AriaStep[]; results: AriaResult[] | null; running?: boolean }) {
  const [open, setOpen] = useState(false);
  const done = results ?? [];
  // B410: opzoeken in één stap telt als zoekopdracht én als gelezen pagina's (alleen die echt gelezen zijn).
  const searches = done.flatMap((r) =>
    r.web?.kind === "search" ? [r.web] : r.web?.kind === "research" ? [{ query: r.web.query, provider: r.web.provider, hits: r.web.pages.map((p) => ({ title: p.title, url: p.url })) }] : [],
  );
  const pages = done.flatMap((r) =>
    r.web?.kind === "page" ? [{ ...r.web, ok: r.outcome === "gelukt" }] : r.web?.kind === "research" ? r.web.pages.filter((p) => p.ok) : [],
  );
  const failed = done.filter((r) => r.outcome === "mislukt");
  const next = running ? steps[done.length] : undefined;
  const hits = searches.reduce((n, s) => n + s.hits.length, 0);
  const title = running
    ? next?.type === "webSearch"
      ? `Zoeken op internet naar “${next.query}”…`
      : next?.type === "readUrl"
        ? `${domainOf(next.url)} lezen…`
        : next?.type === "webResearch"
          ? `Opzoeken op internet: “${next.query}”…`
          : "Onderzoeken…"
    : pages.length
      ? `${pages.length} ${pages.length === 1 ? "website" : "websites"} gelezen`
      : searches.length
        ? `Gezocht op internet · ${hits} ${hits === 1 ? "treffer" : "treffers"}`
        : "Onderzoek";
  return (
    <div className={running ? "research-card live" : "research-card"} role="status" aria-label="Onderzoek op internet">
      <div className="research-head">
        {running ? <LoaderCircle size={14} aria-hidden className="turn-spin" /> : <Globe size={14} aria-hidden />}
        <span className={running ? "turn-shimmer" : undefined}>{title}</span>
      </div>
      {searches.map((s, i) => (
        <div key={`q${i}`} className="research-query">
          <Search size={12} aria-hidden /> <span>“{s.query}”</span>
          <span className="muted small"> via {s.provider}</span>
        </div>
      ))}
      {pages.length > 0 && (
        <div className="research-sites" aria-label="Gelezen websites">
          {pages.map((p) => (
            <Site key={p.url} url={p.url} title={p.title !== p.url ? p.title : undefined} />
          ))}
        </div>
      )}
      {!pages.length && searches.some((s) => s.hits.length > 0) && (
        <div className="research-sites" aria-label="Gevonden websites">
          {searches.flatMap((s) => s.hits.slice(0, 6)).map((h) => (
            <Site key={h.url} url={h.url} title={h.title} />
          ))}
        </div>
      )}
      {failed.map((r, i) => (
        <p key={`f${i}`} className="research-fail">
          ⚠ {r.message}
        </p>
      ))}
      {done.length > 0 && (
        <>
          <button type="button" className="turn-summary" aria-expanded={open} onClick={() => setOpen((o) => !o)}>
            <ChevronRight size={13} aria-hidden className={open ? "turn-chev open" : "turn-chev"} /> Wat ARIA las
          </button>
          {open && (
            <div className="research-detail">
              {done.map((r, i) => (
                <p key={i}>{linkify(r.record ?? r.message, `r${i}`)}</p>
              ))}
            </div>
          )}
        </>
      )}
    </div>
  );
}

/** B407: bronnen van internet (`detail` = "titel — adres") als klikbare sites onder het antwoord. */
export function SourceSites({ items }: { items: MessageSource[] }) {
  const sites = items.flatMap((b) => {
    if (b.soort !== "internet") return [];
    const m = b.detail.match(/(https?:\/\/\S+)\s*$/);
    if (!m) return [];
    const title = b.detail.slice(0, m.index).replace(/\s*—\s*$/, "").trim();
    return [{ url: m[1], title }];
  });
  if (!sites.length) return null;
  return (
    <div className="research-sites sources" aria-label="Websites die ARIA gebruikte">
      {sites.map((s) => (
        <Site key={s.url} url={s.url} title={s.title || undefined} />
      ))}
    </div>
  );
}
