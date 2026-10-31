import { useCallback, useEffect, useState } from "react";
import { CalendarDays } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { CONTENT_CHANNELS, mondayOf } from "../lib/rules";
import type { ContentPost } from "../lib/types";

// Contentkalender (B69, Sintra-benchmark fase 3): de Marketing-agent schrijft een week aan posts per
// kanaal. Alles blijft concept: ARNET plaatst niets; de gebruiker kopieert en zet een post op "gebruikt".

const DAYS = ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"];
const channelName = (id: string) => CONTENT_CHANNELS.find(([c]) => c === id)?.[1] ?? id;

function PostCard({ post, onSaved }: { post: ContentPost; onSaved: (p: ContentPost) => void }) {
  const { backend } = useApp();
  const [editing, setEditing] = useState(false);
  const [text, setText] = useState(post.text);
  const [tags, setTags] = useState(post.hashtags.join(" "));
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const label = `${channelName(post.channel)} ${DAYS[post.day - 1]}`;
  const full = `${post.text}${post.hashtags.length ? `\n\n${post.hashtags.join(" ")}` : ""}`;
  const act = (p: Promise<ContentPost>) =>
    p.then((saved) => (setError(null), setEditing(false), onSaved(saved))).catch((e) => setError(errorText(e)));
  return (
    <div className={`card stack${post.status === "gebruikt" ? " muted" : ""}`} role="group" aria-label={`Post ${label}`}>
      <div className="row between">
        <strong>
          {DAYS[post.day - 1][0].toUpperCase() + DAYS[post.day - 1].slice(1)}
        </strong>
        <span className="badge">{post.status === "gebruikt" ? "Gebruikt" : "Concept"}</span>
      </div>
      {editing ? (
        <>
          <textarea aria-label={`Tekst ${label}`} rows={5} value={text} onChange={(e) => setText(e.target.value)} />
          <input aria-label={`Hashtags ${label}`} value={tags} onChange={(e) => setTags(e.target.value)} />
          <div className="row">
            <button className="btn primary" onClick={() => act(backend.contentUpdate(post.id, text, tags.split(/[\s,]+/).filter(Boolean)))}>
              Opslaan
            </button>
            <button className="btn ghost" onClick={() => (setEditing(false), setText(post.text), setTags(post.hashtags.join(" ")))}>
              Annuleren
            </button>
          </div>
        </>
      ) : (
        <>
          <p style={{ whiteSpace: "pre-wrap" }}>{post.text}</p>
          {post.hashtags.length > 0 && <p className="muted">{post.hashtags.join(" ")}</p>}
          {post.image_idea && <p className="muted">Beeldidee: {post.image_idea}</p>}
          <div className="row">
            <button
              className="btn"
              aria-label={`Kopieer ${label}`}
              onClick={() => void navigator.clipboard?.writeText(full).then(() => setCopied(true), () => setCopied(false))}
            >
              {copied ? "Gekopieerd" : "Kopiëren"}
            </button>
            <button className="btn ghost" aria-label={`Bewerk ${label}`} onClick={() => setEditing(true)}>
              Bewerken
            </button>
            <button
              className="btn ghost"
              aria-label={post.status === "gebruikt" ? `Terug naar concept ${label}` : `Gebruikt ${label}`}
              onClick={() => act(backend.contentStatus(post.id, post.status === "gebruikt" ? "concept" : "gebruikt"))}
            >
              {post.status === "gebruikt" ? "Terug naar concept" : "Zelf geplaatst"}
            </button>
          </div>
        </>
      )}
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </div>
  );
}

export function ContentCalendar() {
  const { backend, edition, navigate } = useApp();
  const [date, setDate] = useState(() => mondayOf(new Date()));
  const [topic, setTopic] = useState("");
  const [audience, setAudience] = useState("");
  const [channels, setChannels] = useState<string[]>(["instagram"]);
  const [posts, setPosts] = useState<ContentPost[]>([]);
  const [weeks, setWeeks] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);

  const load = useCallback(
    async (d: string) => {
      setPosts(await backend.contentWeek(d));
      setWeeks(await backend.contentWeeks());
    },
    [backend],
  );
  useEffect(() => {
    load(date).catch((e) => setNote({ ok: false, text: errorText(e) }));
  }, [load, date]);

  const make = async () => {
    setBusy(true);
    setNote(null);
    try {
      const made = await backend.contentMake(date, topic, audience, channels);
      setPosts(made);
      setWeeks(await backend.contentWeeks());
      setNote({ ok: true, text: `${made.length} concept(en) klaar. Er is niets geplaatst: kopieer een post en plaats hem zelf.` });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const toggle = (id: string) => setChannels((c) => (c.includes(id) ? c.filter((x) => x !== id) : [...c, id]));
  const shown = [...new Set(posts.map((p) => p.channel))];

  return (
    <section className="card stack">
      <h2 className="section-title">
        <CalendarDays size={18} aria-hidden /> Contentkalender
      </h2>
      <p className="muted">
        De Marketing-agent schrijft een week aan posts (tekst, hashtags en een beeldidee) voor 1 tot 3 kanalen. Het blijven concepten:
        ARNET plaatst niets.
      </p>
      <div className="row">
        <label className="field">
          <span>Week van</span>
          <input type="date" aria-label="Week van" value={date} onChange={(e) => e.target.value && setDate(e.target.value)} />
        </label>
        {weeks.length > 0 && (
          <label className="field">
            <span>Eerdere weken</span>
            <select aria-label="Eerdere weken" value={weeks.includes(date) ? date : ""} onChange={(e) => e.target.value && setDate(e.target.value)}>
              <option value="">Kies…</option>
              {weeks.map((w) => (
                <option key={w} value={w}>
                  {w}
                </option>
              ))}
            </select>
          </label>
        )}
      </div>
      <label className="field">
        <span>Onderwerp van de week</span>
        <input aria-label="Onderwerp van de week" placeholder="bijv. onze nieuwe bamboe tandenborstel" value={topic} onChange={(e) => setTopic(e.target.value)} />
      </label>
      <label className="field">
        <span>Doelgroep (optioneel)</span>
        <input aria-label="Doelgroep (optioneel)" placeholder="bijv. jonge gezinnen" value={audience} onChange={(e) => setAudience(e.target.value)} />
      </label>
      <div className="row" role="group" aria-label="Kanalen">
        {CONTENT_CHANNELS.map(([id, name]) => (
          <label key={id} className="row">
            <input type="checkbox" checked={channels.includes(id)} onChange={() => toggle(id)} /> {name}
          </label>
        ))}
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={() => void make()}>
          {busy ? "Bezig…" : "Maak week"}
        </button>
        {posts.length > 0 && (
          <button
            className="btn ghost"
            onClick={() =>
              backend
                .contentDeleteWeek(posts[0].week)
                .then(() => load(date))
                .then(() => setNote({ ok: true, text: "Week gewist." }))
                .catch((e) => setNote({ ok: false, text: errorText(e) }))
            }
          >
            Week wissen
          </button>
        )}
        {edition?.pages.includes("creative") && posts.length > 0 && (
          <button className="btn ghost" onClick={() => navigate("creative")}>
            Beelden maken in Creative Studio
          </button>
        )}
      </div>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {shown.map((c) => (
        <div key={c} className="stack" role="region" aria-label={`Kalender ${channelName(c)}`}>
          <h3>{channelName(c)}</h3>
          <div className="grid three">
            {posts
              .filter((p) => p.channel === c)
              .map((p) => (
                <PostCard key={`${p.id}-${p.updated_at}`} post={p} onSaved={(saved) => setPosts((all) => all.map((x) => (x.id === saved.id ? saved : x)))} />
              ))}
          </div>
        </div>
      ))}
    </section>
  );
}
