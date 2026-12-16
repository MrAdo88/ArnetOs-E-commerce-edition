import { useEffect, useState, useSyncExternalStore } from "react";
import { Gauge, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { ariaSignal, onAria } from "../lib/ariaSignal";
import { AI_PROVIDERS } from "../lib/rules";
import type { SpeechStatus } from "../lib/types";
import { clearVoiceMetrics, onVoiceMetrics, segments, summarize, total, voiceTurns, type VoiceTurn } from "../lib/voiceMetrics";
import { hasOwnEngine, localEngineName } from "../lib/localVoices";

// Stemprestaties op het dashboard (B177): echte metingen van gesproken vragen aan ARIA. Alleen zichtbaar
// als er minstens één gesproken vraag gemeten is; nooit wat er gezegd is, alleen tijden en motoren.

const sec = (ms: number | null) => (ms === null ? "–" : ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(2).replace(".", ",")} s`);

function useTurns(): VoiceTurn[] {
  return useSyncExternalStore(onVoiceMetrics, voiceTurns, voiceTurns);
}

const STAGE_TEXT: Record<string, string> = {
  luistert: "Luistert",
  verwerkt: "Verstaat of denkt na",
  spreekt: "Spreekt",
  stil: "Rust",
};

export function VoicePerformance() {
  const { backend, settings, weergave } = useApp();
  const turns = useTurns();
  const [status, setStatus] = useState<SpeechStatus | null>(null);
  const [stage, setStage] = useState(ariaSignal().mode);
  useEffect(() => onAria((s) => setStage(s.mode)), []);
  useEffect(() => {
    if (turns.length === 0) return;
    backend
      .voiceStatus()
      .then(setStatus)
      .catch(() => setStatus(null));
  }, [backend, turns.length > 0]); // eslint-disable-line react-hooks/exhaustive-deps
  if (turns.length === 0) return null;

  const last = [...turns].reverse().find((t) => total(t) !== null || t.error) ?? turns[turns.length - 1];
  const sum = summarize(turns);
  const lastTotal = total(last);
  const segs = segments(last).filter((s) => s.ms !== null);
  const widest = Math.max(1, ...segs.map((s) => s.ms ?? 0));
  const errors = turns.filter((t) => t.error).slice(-3).reverse();
  const provider = AI_PROVIDERS.find((p) => p.id === settings?.ai_provider);
  const local = settings?.ai_provider === "ollama";
  const voice = status?.voices.find((v) => v.id === weergave.voice_id && v.installed) ?? status?.voices.find((v) => v.installed);
  return (
    <section className="cw-card vp" aria-label="Stemprestaties">
      <div className="cw-card-hd">
        <h2>
          <Gauge size={22} color="#60a5fa" aria-hidden /> Stemprestaties
        </h2>
        <button className="cw-more" onClick={clearVoiceMetrics} title="Metingen wissen (alleen op deze computer bewaard)">
          <Trash2 size={14} aria-hidden /> Wissen
        </button>
      </div>
      <dl className="vp-engines">
        <dt>Spraak</dt>
        <dd>{last.stt ?? "–"} {settings ? `· ${settings.voice_stt_mode === "nauwkeurig" ? "nauwkeurig" : "snel"}` : ""}</dd>
        <dt>AI</dt>
        <dd>
          {provider?.label ?? settings?.ai_provider ?? "–"}
          {settings?.ai_model ? ` · ${settings.ai_model}` : ""}
        </dd>
        <dt>Stem</dt>
        <dd>{status ? (status.tts_ready ? `${voice && hasOwnEngine(voice.id) ? localEngineName(voice.id, status.tts_engine) : status.tts_engine === "macos" ? "Mac-stem" : "Piper"} · ${voice?.label ?? ""}` : "niet ingesteld") : "–"}</dd>
        {weergave.voice_barge_in && (
          <>
            <dt>Onderbreken</dt>
            <dd>
              {last.barge ?? "nog niet gebruikt"}
              {last.interrupted && last.bargeVia ? ` · laatst opgemerkt door ${last.bargeVia}` : ""}
            </dd>
          </>
        )}
        <dt>Verbinding</dt>
        <dd>{local ? "Alles op deze computer" : "AI via internet; spraak en stem lokaal"}</dd>
        <dt>Nu</dt>
        <dd>{STAGE_TEXT[stage] ?? stage}</dd>
        <dt>Kosten</dt>
        <dd>{local ? "€ 0 (alles lokaal)" : "Spraak en stem € 0; AI volgens je eigen abonnement"}</dd>
      </dl>
      <div className="vp-last">
        <b>
          Laatste vraag: {lastTotal !== null ? `${sec(lastTotal)} tot het eerste geluid` : last.error ? "mislukt" : last.interrupted ? "onderbroken" : "nog bezig"}
        </b>
        <ul>
          {segs.map((s) => (
            <li key={s.key}>
              <span>{s.label}</span>
              <i style={{ width: `${Math.max(2, ((s.ms ?? 0) / widest) * 100)}%` }} />
              <em>{sec(s.ms)}</em>
            </li>
          ))}
        </ul>
      </div>
      <p className="vp-sum">
        {sum.count > 0 ? (
          <>
            {sum.count} {sum.count === 1 ? "vraag" : "vragen"} gemeten · mediaan {sec(sum.p50)} · p95 {sec(sum.p95)} · snelste {sec(sum.min)} · traagste {sec(sum.max)}
          </>
        ) : (
          "Nog geen vraag tot het eerste geluid gemeten."
        )}
        {sum.interrupted > 0 && ` · ${sum.interrupted}× onderbroken`}
      </p>
      {errors.length > 0 && (
        <ul className="vp-errors" aria-label="Recente fouten">
          {errors.map((t) => (
            <li key={t.id}>
              <time>{new Date(t.at).toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" })}</time> {t.error}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
