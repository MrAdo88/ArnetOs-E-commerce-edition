import { useCallback, useState } from "react";
import { CheckCircle2, CloudSun, ExternalLink, FileText, Globe, Hand, LoaderCircle, Newspaper, NotebookPen, Search } from "lucide-react";
import { useApp, type AriaFeedItem } from "../App";
import { usePolled } from "../lib/hooks";
import { formatDateTime } from "../lib/format";
import type { WorkItem } from "../lib/types";

const DONE = ["COMPLETED"];
const STOPPED = ["FAILED", "CANCELLED"];
const WAITING = ["APPROVAL_REQUIRED", "BLOCKED"];

const FEED_ICON: Record<AriaFeedItem["kind"], typeof Globe> = { weer: CloudSun, nieuws: Newspaper, zoeken: Search, link: Globe };

/** Kort: de eerste regel van een uitkomst (de volledige tekst staat in de chat). */
const firstLine = (s: string) => s.split("\n")[0].replace(/\s*Bron:.*$/, "").slice(0, 160);

/**
 * ARIA-uitvoer in de rechterbalk (B280): wat ARIA voor je heeft, dynamisch. Een kladblok met de taken die ARIA uitzette
 * (bezig, wacht op jou, klaar), wat ze net ophaalde (weer, nieuws, zoekresultaten), documenten die ARNET maakte en links
 * die ze opende. Alleen echte gegevens: werk uit werk.rs, bestanden uit de ARNET-map, uitkomsten uit de chat.
 */
export function AriaOutput() {
  const { backend, ariaFeed, navigate } = useApp();
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 8_000);
  const files = usePolled(useCallback(() => backend.filesList(), [backend]), 30_000);
  const [showDone, setShowDone] = useState(false);

  // Alleen hoofdtaken die ARIA (of jij via ARIA) uitzette; deeltaken zitten erin.
  const roots = (work.data ?? []).filter((w: WorkItem) => w.root_id === w.id || !w.parent_id);
  const open = roots.filter((w) => !DONE.includes(w.state) && !STOPPED.includes(w.state));
  const done = roots.filter((w) => DONE.includes(w.state)).slice(0, showDone ? 8 : 3);
  const live = ariaFeed.filter((f) => f.kind !== "link").slice(0, 2);
  const links = ariaFeed.filter((f) => f.kind === "link").slice(0, 4);
  const docs = (files.data?.files ?? []).slice(0, 3);

  return (
    <section className="aria-out" aria-label="Wat ARIA voor je heeft">
      <h3>
        <NotebookPen size={16} aria-hidden /> Wat ARIA voor je heeft
      </h3>

      {live.map((f) => {
        const Icon = FEED_ICON[f.kind];
        return (
          <article key={`${f.kind}-${f.at}`} className={`aria-out-live ${f.kind}`}>
            <Icon size={20} aria-hidden />
            <div>
              <b>{f.title}</b>
              <p>{firstLine(f.text)}</p>
              <time>{new Date(f.at).toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" })}</time>
            </div>
          </article>
        );
      })}

      <div className="aria-out-block" aria-label="Kladblok">
        <h4>Kladblok</h4>
        {open.length === 0 && done.length === 0 && <p className="muted small-text">Nog geen taken. Vraag ARIA iets te doen; het verschijnt hier.</p>}
        <ul className="aria-out-tasks">
          {open.map((w) => (
            <li key={w.id} className={WAITING.includes(w.state) ? "wait" : "busy"}>
              {WAITING.includes(w.state) ? <Hand size={14} aria-label="Wacht op jou" /> : <LoaderCircle size={14} className="turn-spin" aria-label="Bezig" />}
              <button type="button" onClick={() => navigate("workspace", w.agent_id)} title={`${w.agent_name}: ${w.title}`}>
                {w.title}
              </button>
              <small>{WAITING.includes(w.state) ? "wacht op jou" : w.agent_name}</small>
            </li>
          ))}
          {done.map((w) => (
            <li key={w.id} className="done">
              <CheckCircle2 size={14} aria-label="Klaar" />
              <button type="button" onClick={() => navigate("workspace", w.agent_id)} title={`${w.agent_name}: ${w.title}`}>
                {w.title}
              </button>
              <small>klaar</small>
            </li>
          ))}
        </ul>
        {roots.some((w) => DONE.includes(w.state)) && (
          <button type="button" className="link small-text" onClick={() => setShowDone((v) => !v)}>
            {showDone ? "Minder tonen" : "Meer afgerond tonen"}
          </button>
        )}
      </div>

      {docs.length > 0 && (
        <div className="aria-out-block" aria-label="Documenten">
          <h4>Documenten</h4>
          <ul className="aria-out-list">
            {docs.map((f) => (
              <li key={f.path}>
                <FileText size={14} aria-hidden />
                <button type="button" onClick={() => void backend.filesOpen(f.path).catch(() => undefined)} title={f.path}>
                  {f.name}
                </button>
                <small>{formatDateTime(f.modified)}</small>
              </li>
            ))}
          </ul>
        </div>
      )}

      {links.length > 0 && (
        <div className="aria-out-block" aria-label="Links">
          <h4>Links</h4>
          <ul className="aria-out-list">
            {links.map((l) => (
              <li key={`${l.title}-${l.at}`}>
                <ExternalLink size={14} aria-hidden />
                <button type="button" onClick={() => void backend.browserOpen(l.url ?? l.title, false, "standaard").catch(() => undefined)} title={l.url ?? l.title}>
                  {l.title}
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
