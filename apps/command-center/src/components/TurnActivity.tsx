import { useEffect, useState } from "react";
import { ChatLink } from "./ChatLink";
import { domainOf, SiteIcon } from "./ChatResearch";
import { Brain, CheckCircle2, ChevronRight, Database, FileText, Globe, LoaderCircle, PenLine, Plug, ShieldCheck, Users, Zap } from "lucide-react";

/** Eén echte werkstap van een antwoord (B263): wat de kern meldde, met het tijdstip (ms sinds de start). */
export interface TurnStage {
  kind: string;
  detail: string;
  at: number;
}

export interface TurnRecord {
  stages: TurnStage[];
  thinking: string;
  ms: number;
}

const ICON: Record<string, typeof Brain> = {
  gegevens: Database,
  bijlagen: FileText,
  verbinden: Plug,
  schrijven: PenLine,
  ontvangen: CheckCircle2,
  controleren: ShieldCheck,
  // B535: bewijscontrole na onderzoek ("Voldoende bewezen …" of "Nog niet bewezen …; andere aanpak").
  bewijs: ShieldCheck,
  team: Users,
  onderzoek: Globe,
  cache: Zap,
  arnet: Zap,
};

/** Tekst bij een stap. `live` = dit is wat er nu gebeurt. */
function label(s: TurnStage, live: boolean): string {
  switch (s.kind) {
    case "gegevens":
      return live ? "Gegevens uit ARNET erbij pakken…" : "Gegevens uit ARNET erbij gepakt";
    case "bijlagen":
      return s.detail || "Bijlagen gelezen";
    case "verbinden":
      return live ? `Nadenken met ${s.detail}…` : `Verbonden met ${s.detail}`;
    case "schrijven":
      return live ? "Schrijven…" : "Antwoord geschreven";
    case "ontvangen":
      return "Antwoord ontvangen";
    case "controleren":
      return live ? "Antwoord controleren…" : "Antwoord gecontroleerd";
    case "team":
      return s.detail;
    case "onderzoek":
      // B407: eerste regel ("3 webpagina('s) gelezen:"), de sites staan eronder.
      return s.detail.split(/\r?\n/)[0];
    default:
      return s.detail || s.kind;
  }
}

/** B407/B412: de websites bij de stap "onderzoek" (regels "titel (adres)"): klein, met logo, klikbaar. */
function StageSites({ stage }: { stage: TurnStage }) {
  if (stage.kind !== "onderzoek") return null;
  const sites = stage.detail
    .split(/\r?\n/)
    .slice(1)
    .flatMap((line) => {
      const m = line.match(/^(.*?)\s*\(?(https?:\/\/[^\s)]+)\)?$/);
      return m ? [{ title: m[1].trim(), url: m[2] }] : [];
    });
  if (!sites.length) return null;
  return (
    <span className="stage-sites">
      {sites.map((x) => (
        <ChatLink key={x.url} url={x.url}>
          <span className="stage-site" title={x.title ? `${x.title} — ${x.url}` : x.url}>
            <SiteIcon host={domainOf(x.url)} />
            {domainOf(x.url)}
          </span>
        </ChatLink>
      ))}
    </span>
  );
}

const secs = (ms: number) => (ms < 1000 ? "<1 s" : `${Math.round(ms / 1000)} s`);

/**
 * Werkstappen en redenering bij een antwoord (B263, zoals bij ChatGPT/Claude/Grok), maar alleen echte stappen
 * uit de kern: nooit een animatie die doet alsof. Tijdens het antwoorden live met lopende tijd; daarna ingeklapt.
 * De redenering verschijnt alleen als het model die zelf meestuurt (denkende modellen).
 */
export function TurnActivity({ record, live = false, startedAt }: { record: TurnRecord; live?: boolean; startedAt?: number }) {
  const [now, setNow] = useState(() => Date.now());
  const [open, setOpen] = useState(false);
  const [thinkOpen, setThinkOpen] = useState(live);
  useEffect(() => {
    if (!live) return;
    const id = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(id);
  }, [live]);
  const elapsed = live && startedAt ? now - startedAt : record.ms;
  const current = record.stages[record.stages.length - 1];

  if (live) {
    const CurrentIcon = current ? ICON[current.kind] ?? LoaderCircle : LoaderCircle;
    return (
      <div className="turn-activity live" role="status" aria-live="polite" aria-label="Wat ARIA nu doet">
        {record.stages.slice(0, -1).map((s, i) => {
          const Icon = ICON[s.kind] ?? CheckCircle2;
          return (
            <div key={i} className="turn-step done">
              <Icon size={13} aria-hidden /> <span>{label(s, false)}</span>
              <StageSites stage={s} />
            </div>
          );
        })}
        <div className="turn-step now">
          <CurrentIcon size={13} aria-hidden className="turn-spin" /> <span className="turn-shimmer">{current ? label(current, true) : "Aan het starten…"}</span>
          <span className="turn-time">{secs(elapsed)}</span>
        </div>
        {record.thinking && (
          <details className="turn-thinking" open={thinkOpen} onToggle={(e) => setThinkOpen((e.target as HTMLDetailsElement).open)}>
            <summary>
              <Brain size={13} aria-hidden /> Redenering van het model
            </summary>
            <p>{record.thinking}</p>
          </details>
        )}
      </div>
    );
  }

  if (record.stages.length === 0 && !record.thinking) return null;
  return (
    <div className="turn-activity">
      <button type="button" className="turn-summary" aria-expanded={open} onClick={() => setOpen((o) => !o)}>
        <ChevronRight size={13} aria-hidden className={open ? "turn-chev open" : "turn-chev"} />
        {record.thinking ? `Nagedacht · klaar in ${secs(record.ms)}` : `Klaar in ${secs(record.ms)}`} · {record.stages.length} {record.stages.length === 1 ? "stap" : "stappen"}
      </button>
      {open && (
        <div className="turn-steps">
          {record.stages.map((s, i) => {
            const Icon = ICON[s.kind] ?? CheckCircle2;
            return (
              <div key={i} className="turn-step done">
                <Icon size={13} aria-hidden /> <span>{label(s, false)}</span>
                <span className="turn-time">{secs(s.at)}</span>
                <StageSites stage={s} />
              </div>
            );
          })}
          {record.thinking && (
            <details className="turn-thinking">
              <summary>
                <Brain size={13} aria-hidden /> Redenering van het model
              </summary>
              <p>{record.thinking}</p>
            </details>
          )}
        </div>
      )}
    </div>
  );
}
