import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { CheckCircle2, ChevronLeft, ChevronRight, FileText, Globe, Hand, LoaderCircle, Newspaper, NotebookPen, Search, Sparkles } from "lucide-react";
import { useApp, type AriaFeedItem } from "../App";
import { usePolled } from "../lib/hooks";
import { formatDateTime } from "../lib/format";
import type { AriaWeather, WorkItem } from "../lib/types";

const DONE = ["COMPLETED"];
const STOPPED = ["FAILED", "CANCELLED"];
const WAITING = ["APPROVAL_REQUIRED", "BLOCKED"];

const time = (at: number) => new Date(at).toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" });
const nr = (n: number | null) => (n === null ? "–" : n.toLocaleString("nl-NL", { maximumFractionDigits: 0 }));

/** Soort lucht uit de echte omschrijving en regenkans (geen verzonnen weer). */
export function skyOf(w: AriaWeather): "zon" | "wolk" | "regen" | "onweer" | "sneeuw" | "mist" {
  const d = w.omschrijving.toLowerCase();
  if (/onweer|storm/.test(d)) return "onweer";
  if (/sneeuw|hagel/.test(d)) return "sneeuw";
  if (/mist|nevel/.test(d)) return "mist";
  if (/regen|bui|motregen/.test(d) || (w.regenkans ?? 0) >= 60) return "regen";
  if (/helder|zon/.test(d)) return "zon";
  return "wolk";
}

/** Bewegend weerbeeld (SVG + CSS): zon met draaiende stralen, drijvende wolken, vallende druppels of vlokken. */
function WeatherScene({ sky }: { sky: ReturnType<typeof skyOf> }) {
  const sun = sky === "zon" || sky === "wolk";
  const drops = sky === "regen" || sky === "onweer" ? "drop" : sky === "sneeuw" ? "flake" : null;
  return (
    <svg className={`wx-scene wx-${sky}`} viewBox="0 0 120 90" aria-hidden>
      {sun && (
        <g className="wx-sun" transform="translate(42 34)">
          <g className="wx-rays">
            {Array.from({ length: 8 }, (_, i) => (
              <rect key={i} x="-1.5" y="-26" width="3" height="8" rx="1.5" transform={`rotate(${i * 45})`} />
            ))}
          </g>
          <circle r="14" />
        </g>
      )}
      {sky !== "zon" && (
        <g className="wx-cloud">
          <path d="M30 62a14 14 0 0 1 3-27.7A19 19 0 0 1 69 30a15 15 0 0 1 21 13.5A10 10 0 0 1 88 62Z" />
        </g>
      )}
      {sky === "zon" && (
        <g className="wx-cloud small">
          <path d="M70 66a8 8 0 0 1 2-15.8A11 11 0 0 1 92 48a8.5 8.5 0 0 1 12 7.7A5.7 5.7 0 0 1 103 66Z" />
        </g>
      )}
      {drops &&
        Array.from({ length: 7 }, (_, i) => (
          <line key={i} className={`wx-${drops}`} x1={36 + i * 8} x2={drops === "drop" ? 33 + i * 8 : 36 + i * 8} y1="66" y2={drops === "drop" ? 74 : 67} style={{ animationDelay: `${(i % 4) * 0.22}s` }} />
        ))}
      {sky === "onweer" && <path className="wx-bolt" d="M62 62 54 76h7l-4 11 12-16h-7l4-9Z" />}
      {sky === "mist" && [64, 71, 78].map((y, i) => <line key={y} className="wx-fog" x1="26" x2="96" y1={y} y2={y} style={{ animationDelay: `${i * 0.4}s` }} />)}
    </svg>
  );
}

/** Ring met het aandeel klaar, bezig en wachtend (echte aantallen). */
function TaskRing({ busy, wait, done }: { busy: number; wait: number; done: number }) {
  const total = Math.max(1, busy + wait + done);
  const C = 2 * Math.PI * 30;
  const seg = (n: number) => (n / total) * C;
  let offset = 0;
  const arc = (n: number, cls: string) => {
    if (n === 0) return null;
    const el = <circle key={cls} className={`ring-${cls}`} r="30" cx="40" cy="40" strokeDasharray={`${seg(n)} ${C}`} strokeDashoffset={-offset} />;
    offset += seg(n);
    return el;
  };
  return (
    <svg className="task-ring" viewBox="0 0 80 80" aria-hidden>
      <circle className="ring-bg" r="30" cx="40" cy="40" />
      {arc(done, "done")}
      {arc(busy, "busy")}
      {arc(wait, "wait")}
      <text x="40" y="38" textAnchor="middle" className="ring-num">
        {busy + wait}
      </text>
      <text x="40" y="51" textAnchor="middle" className="ring-label">
        lopend
      </text>
    </svg>
  );
}

interface Slide {
  key: string;
  label: string;
  node: ReactNode;
}

/**
 * ARIA-uitvoer in de rechterbalk (B283): wat ARIA voor je heeft, als kaarten om doorheen te bladeren (pijltjes, vegen of
 * pijltoetsen). Weer, nieuws en zoekresultaten die ARIA net ophaalde, het kladblok met haar taken, links en documenten.
 * Alleen echte gegevens (werk.rs, de ARNET-map, uitkomsten uit de chat); beweging alleen als versiering, en niet bij
 * "minder beweging".
 */
export function AriaOutput() {
  const { backend, ariaFeed, navigate } = useApp();
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 8_000);
  const files = usePolled(useCallback(() => backend.filesList(), [backend]), 30_000);
  const [index, setIndex] = useState(0);
  const start = useRef<number | null>(null);

  const roots = (work.data ?? []).filter((w: WorkItem) => w.root_id === w.id || !w.parent_id);
  const busy = roots.filter((w) => !DONE.includes(w.state) && !STOPPED.includes(w.state) && !WAITING.includes(w.state));
  const waiting = roots.filter((w) => WAITING.includes(w.state));
  const done = roots.filter((w) => DONE.includes(w.state));
  const links = ariaFeed.filter((f) => f.kind === "link").slice(0, 5);
  const docs = (files.data?.files ?? []).slice(0, 4);

  const slides: Slide[] = [];
  const seen = new Set<string>();
  for (const f of ariaFeed) {
    if (f.kind === "link" || seen.has(f.kind)) continue;
    seen.add(f.kind);
    slides.push({ key: `${f.kind}-${f.at}`, label: f.title, node: <LiveCard item={f} /> });
  }
  slides.push({
    key: "kladblok",
    label: "Kladblok",
    node: (
      <div className="ao-card ao-notes">
        <header>
          <NotebookPen size={16} aria-hidden /> Kladblok
        </header>
        <div className="ao-notes-top">
          <TaskRing busy={busy.length} wait={waiting.length} done={done.length} />
          <ul className="ao-legend">
            <li className="busy">{busy.length} bezig</li>
            <li className="wait">{waiting.length} wacht op jou</li>
            <li className="done">{done.length} klaar</li>
          </ul>
        </div>
        {roots.length === 0 ? (
          <p className="muted small-text">Nog geen taken. Vraag ARIA iets te doen; het verschijnt hier.</p>
        ) : (
          <ul className="ao-tasks">
            {[...waiting, ...busy, ...done].slice(0, 4).map((w) => {
              const st = WAITING.includes(w.state) ? "wait" : DONE.includes(w.state) ? "done" : "busy";
              return (
                <li key={w.id} className={st}>
                  {st === "wait" ? <Hand size={13} aria-label="Wacht op jou" /> : st === "done" ? <CheckCircle2 size={13} aria-label="Klaar" /> : <LoaderCircle size={13} className="turn-spin" aria-label="Bezig" />}
                  <button type="button" aria-label={`Taak: ${w.title}`} onClick={() => navigate("workspace", w.agent_id)} title={`${w.agent_name}: ${w.title}`}>
                    {w.title}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    ),
  });
  if (links.length)
    slides.push({
      key: "links",
      label: "Links",
      node: (
        <div className="ao-card ao-links">
          <header>
            <Globe size={16} aria-hidden /> Links
          </header>
          <ul>
            {links.map((l) => (
              <li key={`${l.title}-${l.at}`}>
                <button type="button" onClick={() => void backend.browserOpen(l.url ?? l.title, false, "standaard").catch(() => undefined)} title={l.url ?? l.title}>
                  <span className="ao-favicon">{l.title.replace(/^Google: /, "G").charAt(0).toUpperCase()}</span>
                  <span className="ao-link-text">{l.title}</span>
                  <time>{time(l.at)}</time>
                </button>
              </li>
            ))}
          </ul>
        </div>
      ),
    });
  if (docs.length)
    slides.push({
      key: "docs",
      label: "Documenten",
      node: (
        <div className="ao-card ao-docs">
          <header>
            <FileText size={16} aria-hidden /> Documenten
          </header>
          <ul>
            {docs.map((f) => (
              <li key={f.path}>
                <button type="button" onClick={() => void backend.filesOpen(f.path).catch(() => undefined)} title={f.path}>
                  <FileText size={14} aria-hidden /> <span className="ao-link-text">{f.name}</span>
                  <time>{formatDateTime(f.modified)}</time>
                </button>
              </li>
            ))}
          </ul>
        </div>
      ),
    });

  const n = slides.length;
  const go = (i: number) => setIndex(Math.max(0, Math.min(n - 1, i)));
  // Iets nieuws opgehaald (weer, nieuws): meteen naar die kaart.
  const newest = ariaFeed.find((f) => f.kind !== "link")?.at ?? 0;
  useEffect(() => {
    if (newest) setIndex(0);
  }, [newest]);
  useEffect(() => {
    if (index > n - 1) setIndex(Math.max(0, n - 1));
  }, [index, n]);

  return (
    <section
      className="aria-out"
      aria-label="Wat ARIA voor je heeft"
      aria-roledescription="carrousel"
      onKeyDown={(e) => {
        if (e.key === "ArrowLeft") go(index - 1);
        if (e.key === "ArrowRight") go(index + 1);
      }}
    >
      <div className="ao-head">
        <h3>
          <Sparkles size={15} aria-hidden /> Wat ARIA voor je heeft
        </h3>
        <div className="ao-nav">
          <button type="button" className="icon-btn small" aria-label="Vorige kaart" disabled={index === 0} onClick={() => go(index - 1)}>
            <ChevronLeft size={16} aria-hidden />
          </button>
          <button type="button" className="icon-btn small" aria-label="Volgende kaart" disabled={index >= n - 1} onClick={() => go(index + 1)}>
            <ChevronRight size={16} aria-hidden />
          </button>
        </div>
      </div>
      <div
        className="ao-viewport"
        onPointerDown={(e) => {
          start.current = e.clientX;
        }}
        onPointerUp={(e) => {
          if (start.current === null) return;
          const dx = e.clientX - start.current;
          start.current = null;
          if (dx < -40) go(index + 1);
          else if (dx > 40) go(index - 1);
        }}
      >
        <div className="ao-track" style={{ transform: `translateX(-${index * 100}%)` }}>
          {slides.map((s, i) => (
            <div key={s.key} className={`ao-slide${i === index ? " on" : ""}`} role="group" aria-roledescription="kaart" aria-label={`${s.label} (${i + 1} van ${n})`} aria-hidden={i !== index}>
              {s.node}
            </div>
          ))}
        </div>
      </div>
      <div className="ao-dots" role="tablist" aria-label="Kaarten">
        {slides.map((s, i) => (
          <button key={s.key} type="button" role="tab" aria-selected={i === index} aria-label={s.label} className={i === index ? "on" : ""} onClick={() => go(i)} />
        ))}
      </div>
    </section>
  );
}

function LiveCard({ item }: { item: AriaFeedItem }) {
  if (item.kind === "weer" && item.weather) {
    const w = item.weather;
    const sky = skyOf(w);
    return (
      <div className={`ao-card ao-weather sky-${sky}`}>
        <WeatherScene sky={sky} />
        <div className="ao-wx-main">
          <span className="ao-wx-temp">{nr(w.temp_nu ?? w.temp_max)}°</span>
          <span className="ao-wx-place">{w.plaats}</span>
          <span className="ao-wx-desc">
            {w.dag ? "Morgen" : "Vandaag"}: {w.omschrijving}
          </span>
        </div>
        <div className="ao-wx-stats">
          <span>
            ↓ {nr(w.temp_min)}° ↑ {nr(w.temp_max)}°
          </span>
          {w.regenkans !== null && (
            <span className="ao-rain">
              <i style={{ width: `${w.regenkans}%` }} /> {w.regenkans}% regen
            </span>
          )}
        </div>
        <small className="ao-src">
          Bron: {w.bron} · {time(item.at)}
        </small>
      </div>
    );
  }
  if (item.kind === "nieuws" && item.news) {
    return (
      <div className="ao-card ao-news">
        <header>
          <Newspaper size={16} aria-hidden /> {item.title} <span className="ao-live-dot">live</span>
        </header>
        <ul>
          {item.news.berichten.slice(0, 3).map((b) => (
            <li key={b.link}>
              <b>{b.titel}</b>
              <small>{b.bron}</small>
            </li>
          ))}
        </ul>
        <small className="ao-src">Opgehaald om {time(item.at)}</small>
      </div>
    );
  }
  const Icon = item.kind === "zoeken" ? Search : Globe;
  return (
    <div className="ao-card ao-generic">
      <header>
        <Icon size={16} aria-hidden /> {item.title}
      </header>
      <p>{item.text.split("\n").slice(0, 4).join(" ").slice(0, 260)}</p>
      <small className="ao-src">{time(item.at)}</small>
    </div>
  );
}
