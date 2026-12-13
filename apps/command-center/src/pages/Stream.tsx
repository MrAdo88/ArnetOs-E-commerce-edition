import { useCallback, useState } from "react";
import { CalendarPlus, Flag, MessageCircleQuestion, PlugZap, Radio, RefreshCw, Scissors, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { ChatMessage, PlannedStream, StreamPlatform, StreamSession, VideoResult } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

export const PLATFORMS: { id: StreamPlatform; label: string }[] = [
  { id: "twitch", label: "Twitch" },
  { id: "youtube", label: "YouTube" },
  { id: "tiktok", label: "TikTok Live" },
  { id: "instagram", label: "Instagram Live" },
  { id: "anders", label: "Anders" },
];

const clock = (secs: number) => {
  const s = Math.floor(secs);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rest = String(s % 60).padStart(2, "0");
  return h ? `${h}:${String(m).padStart(2, "0")}:${rest}` : `${m}:${rest}`;
};

function PlanForm({ onDone }: { onDone: () => void }) {
  const { backend } = useApp();
  const [title, setTitle] = useState("");
  const [platform, setPlatform] = useState<StreamPlatform>("twitch");
  const [startsAt, setStartsAt] = useState("");
  const [duration, setDuration] = useState(60);
  const [error, setError] = useState<string | null>(null);
  const save = async () => {
    try {
      await backend.streamPlan({ title, platform, starts_at: startsAt, duration_mins: duration, notes: "" });
      setTitle("");
      setStartsAt("");
      setError(null);
      onDone();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <h3>Livestream plannen</h3>
      <div className="form-grid">
        <label className="field wide">
          <span>Titel</span>
          <input aria-label="Titel livestream" placeholder="bijv. Nieuwe collectie uitpakken" value={title} onChange={(e) => setTitle(e.target.value)} />
        </label>
        <label className="field">
          <span>Platform</span>
          <select aria-label="Platform" value={platform} onChange={(e) => setPlatform(e.target.value as StreamPlatform)}>
            {PLATFORMS.map((p) => (
              <option key={p.id} value={p.id}>
                {p.label}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Datum en tijd</span>
          <input aria-label="Datum en tijd" type="datetime-local" value={startsAt} onChange={(e) => setStartsAt(e.target.value)} />
        </label>
        <label className="field">
          <span>Duur (minuten)</span>
          <input aria-label="Duur (minuten)" type="number" min={10} max={720} value={duration} onChange={(e) => setDuration(Number(e.target.value))} />
        </label>
      </div>
      {error && <p className="error-text">{error}</p>}
      <button className="btn primary" onClick={save}>
        <CalendarPlus size={16} aria-hidden /> Plannen
      </button>
    </div>
  );
}

function PlannedCard({ s, onChanged }: { s: PlannedStream; onChanged: () => void }) {
  const { backend } = useApp();
  const [concept, setConcept] = useState<[string, string] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const act = (f: () => Promise<unknown>) => f().then(onChanged).catch((e) => setError(errorText(e)));
  const open = s.checklist.filter((c) => !c.done).length;
  return (
    <div className="card">
      <div className="row between">
        <div>
          <strong>{s.title}</strong>
          <span className="muted block">
            {formatDateTime(s.starts_at)} · {PLATFORMS.find((p) => p.id === s.platform)?.label} · {s.duration_mins} min ·{" "}
            {open ? `nog ${open} punt(en) open` : "checklist klaar"}
          </span>
        </div>
        <button className="btn ghost small" aria-label={`Schrappen ${s.title}`} onClick={() => act(() => backend.streamDelete(s.id))}>
          <Trash2 size={14} aria-hidden />
        </button>
      </div>
      <div className="checks">
        {s.checklist.map((c, i) => (
          <label key={c.text}>
            <input type="checkbox" checked={c.done} onChange={(e) => act(() => backend.streamSetCheck(s.id, i, e.target.checked))} />
            <span>{c.text}</span>
          </label>
        ))}
      </div>
      <button className="btn ghost small" onClick={() => backend.streamConcept(s.id).then(setConcept).catch((e) => setError(errorText(e)))}>
        Titel en beschrijving voorstellen
      </button>
      {concept && (
        <>
          <p>
            <strong>{concept[0]}</strong>
          </p>
          <textarea aria-label="Beschrijving livestream" rows={5} readOnly value={concept[1]} />
        </>
      )}
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}

function Sessions({ sessions, onDone }: { sessions: StreamSession[]; onDone: (r: VideoResult[]) => void }) {
  const { backend } = useApp();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const make = async (session: string, pick: boolean) => {
    setBusy(true);
    setError(null);
    try {
      let path: string | null = null;
      if (pick) {
        path = await backend.videoPickFile();
        if (!path) return;
      }
      onDone(await backend.streamMakeClips(session, path));
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  if (!sessions.length) return <p className="muted">Nog geen gemarkeerde momenten.</p>;
  return (
    <div className="stack">
      {sessions.map((s) => {
        const todo = s.markers.filter((m) => !m.clip_path).length;
        return (
          <div className="card" key={s.session}>
            <strong>Opname van {formatDateTime(s.session)}</strong>
            <ul className="steps">
              {s.markers.map((m) => (
                <li key={m.id}>
                  {clock(m.offset_secs)}
                  {m.label && ` — ${m.label}`}
                  {m.clip_path && <span className="muted"> · clip gemaakt</span>}
                </li>
              ))}
            </ul>
            {todo > 0 && (
              <div className="row">
                <button className="btn primary" disabled={busy} onClick={() => make(s.session, false)}>
                  <Scissors size={16} aria-hidden /> {todo} clip(s) maken
                </button>
                <button className="btn ghost" disabled={busy} onClick={() => make(s.session, true)}>
                  Opname zelf kiezen…
                </button>
              </div>
            )}
          </div>
        );
      })}
      {busy && <p className="muted">Clips maken… Dit duurt ongeveer een halve minuut per clip.</p>}
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}

function ChatList({ title, messages, empty }: { title: string; messages: ChatMessage[]; empty: string }) {
  return (
    <div className="card">
      <h3>{title}</h3>
      {messages.length ? (
        <ul className="steps">
          {messages.map((m) => (
            <li key={m.id}>
              <strong>{m.user}</strong>: {m.text} <span className="muted">· {formatDateTime(m.at)}</span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="muted">{empty}</p>
      )}
    </div>
  );
}

export function Stream() {
  const { backend, settings, navigate, reloadSettings } = useApp();
  const data = usePolled(useCallback(() => backend.streamOverview(), [backend]), 5000);
  const [label, setLabel] = useState("");
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [clips, setClips] = useState<VideoResult[] | null>(null);
  const [onlyOpenChecklist, setOnlyOpenChecklist] = useState(false);
  const o = data.data;
  const obs = o?.obs;
  const upcoming = o?.upcoming ?? [];
  const openChecklistStreams = upcoming.filter((s) => s.checklist.some((c) => !c.done));
  const totalOpenChecks = openChecklistStreams.reduce((n, s) => n + s.checklist.filter((c) => !c.done).length, 0);
  const visibleUpcoming = onlyOpenChecklist && openChecklistStreams.length > 0 ? openChecklistStreams : upcoming;

  const run = async (f: () => Promise<unknown>, ok: (r: never) => string) => {
    try {
      const r = await f();
      setFeedback({ ok: true, text: ok(r as never) });
      await data.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const obsText = !settings?.obs_enabled
    ? "OBS meelezen staat uit"
    : !obs?.connected
      ? obs?.last_error ?? "Nog niet verbonden"
      : `${obs.streaming ? `LIVE ${clock(obs.stream_secs)}` : "Niet live"} · ${obs.recording ? `opname ${clock(obs.record_secs)}` : "neemt niet op"}${
          obs.streaming ? ` · ${obs.dropped_pct.toFixed(1).replace(".", ",")}% beelden weggevallen` : ""
        }`;

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Stream-assistent <strong>plant</strong>,{" "}
        <strong>kijkt mee</strong> met OBS en <strong>leest</strong> de chat. Hij start of stopt niets in OBS, schrijft niets in de chat
        en verwijdert niemand.
      </p>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      <div className="grid two">
        <div className="card">
          <h3>
            <Radio size={16} aria-hidden className="inline-icon" /> OBS
          </h3>
          <p className={obs?.connected ? "" : "muted"}>{obsText}</p>
          {settings?.obs_enabled ? (
            <>
              <div className="row">
                <input className="small-input" aria-label="Omschrijving moment" placeholder="omschrijving (optioneel)" value={label} onChange={(e) => setLabel(e.target.value)} />
                <button
                  className="btn primary"
                  disabled={!obs?.recording}
                  onClick={() => run(() => backend.streamMark(label).then((m) => (setLabel(""), m)), (m: { offset_secs: number }) => `Moment gemarkeerd op ${clock(m.offset_secs)}`)}
                >
                  <Flag size={16} aria-hidden /> Markeer moment
                </button>
                <button className="btn ghost" onClick={() => run(() => backend.streamObsCheck(), () => "OBS gelezen")}>
                  <RefreshCw size={16} aria-hidden /> Nu controleren
                </button>
              </div>
              {!obs?.recording && <p className="muted">Markeren kan tijdens een opname in OBS.</p>}
            </>
          ) : (
            <>
              <p className="muted">
                ARNET zet de WebSocket-server van OBS voor je aan, met een sterk wachtwoord dat meteen in de keyring komt. Sluit OBS
                eerst.
              </p>
              <div className="row">
                <button
                  className="btn primary"
                  onClick={() => run(() => backend.streamObsAutoconnect().then(async (m) => (await reloadSettings(), m)), (m: string) => m)}
                >
                  <PlugZap size={16} aria-hidden /> OBS automatisch koppelen
                </button>
                <button className="link" onClick={() => navigate("settings", "livestream")}>
                  Zelf instellen bij Instellingen
                </button>
              </div>
            </>
          )}
        </div>
        <div className="card">
          <h3>
            <MessageCircleQuestion size={16} aria-hidden className="inline-icon" /> Chat
          </h3>
          {o?.chat.channel ? (
            <p>
              Twitch-kanaal <strong>{o.chat.channel}</strong> ·{" "}
              {o.chat.last_error ? <span className="error-text">{o.chat.last_error}</span> : o.chat.connected_at ? "meelezen actief" : "verbinden…"}
            </p>
          ) : (
            <p className="muted">
              Chat meelezen staat uit.{" "}
              <button className="link" onClick={() => navigate("settings", "livestream")}>
                Twitch-kanaal invullen bij Instellingen
              </button>
            </p>
          )}
          <p className="muted">De agent leest alleen mee; hij schrijft niets en verwijdert niemand.</p>
        </div>
      </div>

      {o?.chat.channel && (
        <div className="grid two">
          <ChatList title="Vragen uit de chat" messages={o.chat.messages.filter((m) => m.kind === "vraag")} empty="Nog geen vragen." />
          <ChatList
            title="Spam en ongepaste berichten"
            messages={o.chat.messages.filter((m) => m.kind === "spam" || m.kind === "ongepast")}
            empty="Niets gevonden."
          />
        </div>
      )}

      <section className="stack">
        <h2 className="section-title">Momenten en clips</h2>
        <Sessions
          sessions={o?.sessions ?? []}
          onDone={(r) => {
            setClips(r);
            void data.reload();
          }}
        />
        {clips && (
          <div className="card">
            <h3>Clips klaar</h3>
            <ul className="steps">
              {clips.map((c) => (
                <li key={c.path}>
                  <button className="link" onClick={() => backend.videoOpen(c.path)}>
                    {c.path.split("/").pop()}
                  </button>{" "}
                  <span className="muted">· {Math.round(c.seconds)} seconden</span>
                </li>
              ))}
            </ul>
            <p className="muted">Staand (9:16), in Video's/ARNET. Plaatsen doe je zelf.</p>
          </div>
        )}
      </section>

      <section className="stack">
        <h2 className="section-title">Planning</h2>
        {openChecklistStreams.length > 0 && (
          <div className="card warning stack" role="status" aria-label="Open livestream-checklists">
            <div className="row between wrap">
              <div>
                <strong>
                  {openChecklistStreams.length === 1
                    ? `1 geplande livestream heeft nog ${totalOpenChecks} open checklistpunt${totalOpenChecks === 1 ? "" : "en"}`
                    : `${openChecklistStreams.length} geplande livestreams hebben nog ${totalOpenChecks} open checklistpunten`}
                </strong>
                <p className="muted">
                  Vink de voorbereiding af voordat je live gaat. ARNET start nooit zelf een livestream of OBS.
                </p>
              </div>
              <button type="button" className="btn ghost" onClick={() => setOnlyOpenChecklist((v) => !v)}>
                {onlyOpenChecklist
                  ? "Alle geplande streams tonen"
                  : `Alleen met open checklist tonen (${openChecklistStreams.length})`}
              </button>
            </div>
          </div>
        )}
        {visibleUpcoming.map((s) => (
          <PlannedCard key={s.id} s={s} onChanged={() => void data.reload()} />
        ))}
        <PlanForm onDone={() => void data.reload()} />
        <p className="muted">Herinnering een uur en tien minuten vooraf (via Meldingen).</p>
      </section>
    </div>
  );
}
