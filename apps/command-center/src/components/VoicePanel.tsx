import { LIB_MODELS, localFor, voiceOptsFor } from "../lib/voiceLibrary";
import type { VoiceOpts } from "../lib/types";
import { AriaAvatar } from "./AriaAvatar";
import { useCallback, useEffect, useRef, useState } from "react";
import { trackDownload } from "../lib/downloads";
import { VoiceDownloadBar } from "./VoiceDownloadBar";
import { Check, Download, Ear, MessagesSquare, Mic, MicOff, Square, Volume2, VolumeX } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { AI_PROVIDERS } from "../lib/rules";
import type { SpeechStatus } from "../lib/types";
import { fromBase64, MicError, micChoice, micHelp, playWav, QUIET_PEAK, SILENT, startRecording, toBase64, withTimeout, type Levels, type Playback, type Recording } from "../lib/voice";
import { publishAria } from "../lib/ariaSignal";
import type { AgentState } from "../lib/agentState";
import * as metrics from "../lib/voiceMetrics";
import { createPcmPlayer, type PcmPlayer } from "../lib/pcmPlayer";
import { currentTurn, done as speechDone, interrupt as speechInterrupt, isLive, newTurn, onSpeech, say as speechSay } from "../lib/ariaSpeech";
import { VOICE_STATE_TEXT, type VoiceState } from "./KittMeter";
import { VoiceVisualizer } from "./VoiceVisualizer";
import { createBargeIn } from "../lib/bargeIn";
import { createVadGate, noteBargeInterrupt, serialBarge, vadPlatformBlock, vadSessionOff } from "../lib/bargeVad";
import { createLiveTranscriber, createPauseCutter, type LiveTranscriber, type PauseCutter } from "../lib/liveStt";
import { createSegmenter, parseWake, WAKE_ARMED_MS, WAKE_IDLE_MS, WAKE_SILENCE_MS } from "../lib/wakeword";
import { translate } from "../i18n";
import { liveSttPieces, sttLang, sttStatusText, type SttUsed } from "../lib/sttMotor";
import { hasOwnEngine } from "../lib/localVoices";

const MB = (b: number) => `${Math.round(b / 1_000_000)} MB`;
/** Motornamen voor de stemdiagnose (B177). */
const ENGINE: Record<string, string> = { "whisper-server": "blijvend geladen", "whisper-server-gpu": "blijvend geladen, videokaart", "whisper-cli": "per vraag gestart", "sherpa-parakeet": "Parakeet TDT v3 (Sherpa-ONNX, per vraag geladen)", "sherpa-parakeet-blijvend": "Parakeet TDT v3 (blijvend geladen)", openai: "online via OpenAI", demo: "demo" };
/** Regel voor de stemdiagnose: model, motor en een eventuele terugval (B362). */
const sttNote = (t: { model: string; engine: string; fallback?: string; vad?: string; text?: string; corrected_from?: string }) =>
  `${t.model} · ${ENGINE[t.engine] ?? t.engine}${t.vad === "silero" ? " · spraakdetectie" : t.vad ? ` · spraakdetectie ${t.vad}` : ""}${t.fallback ? ` · terugval: ${t.fallback}` : ""}${
    t.corrected_from && t.text ? ` · verbeterd: "${t.corrected_from}" → "${t.text}"` : ""
  }`;
/** Langste opname in seconden: 115 s, net onder de grens van 2 minuten in de kern (MAX_RECORDING_BYTES). */
const MAX_SECONDS = 115;
/** Langste tijd (ms) voor het maken van de stem van één zin; daarna gaat ARIA door zonder die zin. */
const SPEAK_LIMIT_MS = 45_000;
/** Langste tijd (ms) voor het afspelen van één zin. */
const PLAY_LIMIT_MS = 120_000;
/** Vangnet: zo vaak (om de zoveel ms) "antwoord af en er speelt niets" voordat de balk terug naar stil gaat. */
const STUCK_CHECKS = 3;
/** Idem, maar terwijl er nog een zin wordt gemaakt: ruim boven de limiet van één zin (45 s). */
const STUCK_CHECKS_BUSY = 30;
const STUCK_CHECK_MS = 2000;
/** Gesprek (B239): na zoveel stilte (ms) is een vraag af. Ruimer dan bij "Hey ARIA": in een gesprek denk je soms even na. */
const GESPREK_SILENCE_MS = 1200;
/** Gesprek: zo lang (ms) niets gehoord na het openen van de microfoon = gesprek pauzeert. */
const GESPREK_IDLE_MS = 10_000;
/** Gesprek: even wachten (ms) na ARIA's laatste woord, zodat de microfoon haar staart niet opvangt. */
const GESPREK_GAP_MS = 400;

/**
 * Downloads voor spraak, elk pas na een klik (B83): taalmodel voor spraakherkenning, stemmotor en
 * een stem. Alles komt op deze computer; de grootte en licentie staan erbij.
 */
export function VoiceSetup({ status, onChanged }: { status: SpeechStatus; onChanged: () => void }) {
  const { backend } = useApp();
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [voice, setVoice] = useState(() => status.voices.find((v) => v.lang === "nl")?.id ?? status.voices[0]?.id ?? "");
  const run = async (key: string, f: () => Promise<void>) => {
    setBusy(key);
    setError(null);
    try {
      await f();
      onChanged();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(null);
    }
  };
  const base = status.stt_models.find((m) => m.id === "base");
  const turbo = status.stt_models.find((m) => m.id === "turbo");
  const parakeet = status.stt_models.find((m) => m.id === "parakeet");
  const sttDone = status.stt_models.some((m) => m.installed);
  const chosen = status.voices.find((v) => v.id === voice);
  return (
    <div className="voice-setup" role="group" aria-label="Spraak instellen">
      <p className="muted small-text">Downloads starten pas na jouw klik. Alles blijft op deze computer; er gaat geen geluid naar internet.</p>
      <ol className="voice-steps">
        <li>
          <span className="grow">
            <b>Spraakherkenning</b>
            <small>{status.stt_program || parakeet ? "Parakeet TDT v3 (sterkste NL/EN) of Whisper (lokaal, ook Arabisch)" : "Het spraakprogramma ontbreekt in deze versie van ARNET"}</small>
          </span>
          {sttDone ? (
            <span className="ok-text small-text">
              <Check size={14} aria-hidden /> klaar
            </span>
          ) : (
            <span className="voice-choice">
              {parakeet && (
                <button className="btn primary small" disabled={!!busy} onClick={() => void run("stt", () => trackDownload("stt-parakeet", "Spraakherkenning Parakeet TDT v3", "voice", () => backend.voiceInstallStt("parakeet")))}>
                  <Download size={14} aria-hidden /> {busy === "stt" ? "Bezig…" : `Parakeet v3 (${MB(parakeet.size)})`}
                </button>
              )}
              {turbo && (
                <button className="btn small" disabled={!status.stt_program || !!busy} onClick={() => void run("stt", () => trackDownload("stt-turbo", "Spraakherkenning Whisper (Beste)", "voice", () => backend.voiceInstallStt("turbo")))}>
                  <Download size={14} aria-hidden /> {busy === "stt" ? "Bezig…" : `Whisper Beste (${MB(turbo.size)})`}
                </button>
              )}
              {base && (
                <button className="btn small" disabled={!status.stt_program || !!busy} onClick={() => void run("stt", () => trackDownload("stt-base", "Spraakherkenning Whisper (Snel)", "voice", () => backend.voiceInstallStt("base")))}>
                  <Download size={14} aria-hidden /> {`Snel (${MB(base.size)})`}
                </button>
              )}
            </span>
          )}
        </li>
        <li>
          <span className="grow">
            <b>Stemmotor</b>
            <small>
              {status.tts_engine === "macos"
                ? "Ingebouwde Mac-stemmen (geen download)"
                : status.tts_engine === "piper"
                  ? `Piper (lokaal, MIT) · ${MB(status.tts_engine_size)}`
                  : "Op dit systeem nog niet beschikbaar"}
            </small>
          </span>
          {status.tts_engine_installed ? (
            <span className="ok-text small-text">
              <Check size={14} aria-hidden /> klaar
            </span>
          ) : (
            status.tts_engine === "piper" && (
              <button className="btn small" disabled={!!busy} onClick={() => void run("engine", () => trackDownload("tts-motor", "Stemmotor (Piper)", "voice", () => backend.voiceInstallEngine()))}>
                <Download size={14} aria-hidden /> {busy === "engine" ? "Bezig…" : "Downloaden"}
              </button>
            )
          )}
        </li>
        {status.tts_engine !== "geen" && status.voices.length > 0 && (
          <li>
            <span className="grow">
              <b>Stem</b>
              <select aria-label="Stem kiezen" value={voice} onChange={(e) => setVoice(e.target.value)}>
                {status.voices.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.label}
                    {v.installed ? " ✓" : v.size ? ` · ${MB(v.size)}` : ""}
                  </option>
                ))}
              </select>
              {chosen && <small>Licentie: {chosen.license}</small>}
            </span>
            {chosen && !chosen.installed && (
              <button className="btn small" disabled={!!busy || (!hasOwnEngine(chosen.id) && !status.tts_engine_installed)} onClick={() => void run("voice", () => trackDownload(`stem-${voice}`, `Stem ${voice}`, "voice", () => backend.voiceInstallVoice(voice)))}>
                <Download size={14} aria-hidden /> {busy === "voice" ? "Bezig…" : "Downloaden"}
              </button>
            )}
          </li>
        )}
      </ol>
      {busy && (
        <div className="small-text">
          <VoiceDownloadBar />
          <p className="muted">Na het downloaden controleert ARNET het bestand; dat duurt nog even.</p>
        </div>
      )}
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}

/**
 * ARNET Voice in de rechterbalk (B83, fase C): indrukken om te praten, het antwoord voorlezen,
 * en de drie KITT-kolommen op het echte geluid. `onSpoken` stuurt de herkende tekst naar het gesprek.
 */
export function VoicePanel({
  onSpoken,
  agentLabel,
  agentId,
  quick,
  ariaWork = null,
}: {
  /** Echte toestand van het werk dat ARIA heeft uitgezet (B228); stuurt alleen de avatar aan. */
  ariaWork?: AgentState | null;
  /** Snelknoppen naast "Praat" (Chat, Afbeelding, Video, Taken; B92). */
  quick?: React.ReactNode;
  /** "aria" of het id van de agent met wie je praat (voor het stemprofiel). */
  agentId: string;
  onSpoken: (text: string) => void;
  agentLabel: string;
}) {
  const { backend, settings, weergave, setWeergave, navigate } = useApp();
  useEffect(() => {
    metrics.setCoreReporter((step, ms, ok) => {
      void backend.recordSpeechTiming(step, ms, ok).catch(() => {});
    });
    return () => metrics.setCoreReporter(null);
  }, [backend]);
  const [status, setStatus] = useState<SpeechStatus | null>(null);
  const statusRef = useRef<SpeechStatus | null>(null);
  statusRef.current = status;
  /** Motor van de laatste herkenning, zoals de kern die meldt (B362). */
  const [lastStt, setLastStt] = useState<SttUsed | null>(null);
  const [state, setState] = useState<VoiceState>("niet_ingesteld");
  const [levels, setLevels] = useState<Levels>(SILENT);
  const [error, setError] = useState<string | null>(null);
  const [setup, setSetup] = useState(false);
  const [micHint, setMicHint] = useState(false);
  const rec = useRef<Recording | null>(null);
  // Meeschrijvende herkenning (B183): stukken bij pauzes al herkennen terwijl je praat.
  const live = useRef<{ tr: LiveTranscriber; cutter: PauseCutter; anchor: number; info: SttUsed | null } | null>(null);
  const [liveText, setLiveText] = useState("");
  const own = weergave.voice_profiles?.[agentId];
  // Voice Library (B178): een zelf gekozen lokale stem gaat voor; anders die van het stemprofiel (per taal).
  const replyLang = weergave.voice_lang === "en" || weergave.voice_lang === "ar" ? weergave.voice_lang : "nl";
  const profile = { voice_id: own?.voice_id || localFor(weergave, agentId, replyLang) || weergave.voice_id, speed: own?.speed ?? weergave.voice_speed };
  const libraryVoice = voiceOptsFor(weergave, agentId);
  const play = useRef<Playback | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const refresh = useCallback(() => {
    backend
      .voiceStatus()
      .then(setStatus)
      .catch(() => setStatus(null));
  }, [backend]);
  useEffect(refresh, [refresh]);

  const ready = !!status?.stt_ready;
  // Alles klaar: het instelpaneel gaat vanzelf dicht, zodat het gesprek de ruimte houdt.
  useEffect(() => {
    if (status?.stt_ready && (status.tts_ready || status.tts_engine === "geen")) setSetup(false);
  }, [status]);
  useEffect(() => {
    setState((s) => (s === "niet_ingesteld" || s === "stil" ? (ready ? "stil" : "niet_ingesteld") : s));
  }, [ready]);

  // Alles netjes opruimen als de balk verdwijnt.
  useEffect(
    () => () => {
      rec.current?.cancel();
      play.current?.stop();
      if (timer.current) clearTimeout(timer.current);
    },
    [],
  );

  const stopAll = () => {
    // Stop = alles stil, ook een lopend gesprek (B239).
    if (gesprekRef.current) {
      gesprekRef.current = false;
      setGesprek(false);
    }
    // Ook wat nog binnenkomt van dit antwoord niet meer uitspreken (B177).
    speechInterrupt();
    speakGen.current++;
    sttGen.current++;
    rec.current?.cancel();
    rec.current = null;
    live.current = null;
    stopKroko();
    setLiveText("");
    play.current?.stop();
    play.current = null;
    if (timer.current) clearTimeout(timer.current);
    setLevels(SILENT);
    setState(ready ? "stil" : "niet_ingesteld");
  };

  // ---- Meeschrijven met Kroko NL (B375): tussentekst tijdens het praten, alleen voor op het scherm. ----
  const krokoLive = useRef<{ sent: number; busy: boolean; iv: ReturnType<typeof setInterval> } | null>(null);
  /** Wat er met meeschrijven gebeurde, voor de stemdiagnose ("meeschrijven: Kroko NL" of "… mislukt: …"). */
  const krokoNote = useRef("");
  const stopKroko = () => {
    const k = krokoLive.current;
    krokoLive.current = null;
    if (k) {
      clearInterval(k.iv);
      void backend.voiceLiveEnd().catch(() => undefined);
    }
  };
  const startKroko = (r: Recording) => {
    krokoNote.current = "";
    if (!weergave.voice_live_kroko || !status?.kroko?.installed || !status.kroko_program) return;
    const gen = sttGen.current;
    const k = { sent: 0, busy: true, iv: setInterval(() => tick(), 400) };
    const fail = (e: unknown) => {
      if (krokoLive.current === k) {
        clearInterval(k.iv);
        krokoLive.current = null;
      }
      // Eerlijk in de diagnose; het gesprek gaat gewoon door, zonder tussentekst. Een late fout van een
      // vorige opname overschrijft de melding van de huidige niet.
      if (krokoLive.current !== k && krokoLive.current !== null) return;
      krokoNote.current = `meeschrijven mislukt: ${errorText(e)}`;
    };
    const tick = () => {
      if (k.busy || krokoLive.current !== k) return;
      const now = r.seconds();
      if (now - k.sent < 0.2) return;
      const wav = r.slice(k.sent, now);
      k.sent = now;
      k.busy = true;
      backend
        .voiceLivePush(toBase64(wav))
        .then((t) => {
          if (krokoLive.current === k && gen === sttGen.current && t) setLiveText(t);
        })
        .catch(fail)
        .finally(() => {
          k.busy = false;
        });
    };
    krokoLive.current = k;
    backend
      .voiceLiveBegin()
      .then(() => {
        k.busy = false;
        if (krokoLive.current === k) krokoNote.current = "meeschrijven: Kroko NL";
      })
      .catch(fail);
  };
  const krokoSuffix = () => (krokoNote.current ? ` · ${krokoNote.current}` : "");

  /** Meeschrijven starten voor deze opname (niet bij "nauwkeurig" of online herkenning: dan één keer het geheel). */
  const startLive = (r: Recording) => {
    if (!liveSttPieces(settings ?? null)) return;
    const gen = sttGen.current;
    const slot = {
      cutter: createPauseCutter(),
      anchor: performance.now() - r.seconds() * 1000,
      info: null as SttUsed | null,
      tr: null as unknown as LiveTranscriber,
    };
    slot.tr = createLiveTranscriber(
      (wav) =>
        backend.voiceTranscribeTimed(toBase64(wav), weergave.voice_lang).then((t) => {
          slot.info = { model: t.model, engine: t.engine, fallback: t.fallback, vad: t.vad, online: t.online };
          setLastStt(t);
          return t.text;
        }),
      (from, to) => r.slice(from, to),
      (sofar) => {
        // Met Kroko (B375) komt de tussentekst daarvandaan; deze stukken versnellen dan alleen de eindtekst.
        if (gen === sttGen.current && live.current === slot && !krokoLive.current) setLiveText(sofar);
      },
    );
    live.current = slot;
  };
  const feedLive = (l: Levels) => {
    const slot = live.current;
    if (!slot) return;
    const at = slot.cutter.feed(Math.max(l[0], l[1], l[2]), performance.now() - slot.anchor);
    if (at !== null) slot.tr.cut(at / 1000);
  };

  // ---- Gesprek (B239): doorpraten zonder knop. Alleen na een klik; ARIA praat altijd uit. ----
  /** Gesprek: van waar tot waar (seconden in de opname) de spreker praatte; alleen dat stuk wordt herkend. */
  const spoke = useRef<{ from: number; to: number | null } | null>(null);
  /** De spraakherkenning van een opname loopt nog (de balk staat dan terecht op "denkt"). */
  const sttBusy = useRef(false);
  const [gesprek, setGesprek] = useState(false);
  const gesprekRef = useRef(false);
  gesprekRef.current = gesprek;
  /** Niets gehoord in een gesprek: microfoon dicht en het gesprek pauzeert (niets bewaard). */
  const quietStop = () => {
    rec.current?.cancel();
    rec.current = null;
    live.current = null;
    stopKroko();
    if (timer.current) clearTimeout(timer.current);
    setLiveText("");
    setLevels(SILENT);
    setState("stil");
    if (gesprekRef.current) {
      gesprekRef.current = false;
      setGesprek(false);
      setHint("Gesprek gepauzeerd: ik hoorde even niets. Druk op Gesprek om verder te praten.");
    }
  };
  const [hint, setHint] = useState<string | null>(null);
  /** `auto` (gesprek, B239): de microfoon gaat vanzelf open en de vraag is af na een korte stilte. */
  const begin = async (auto = false) => {
    if (!ready || rec.current) return;
    // B239 (founder): ARIA praat altijd uit. Indrukken terwijl ze praat of nadenkt onderbreekt haar niet
    // meer; stoppen kan met de knop Stop. In een gesprek gaat de microfoon vanzelf open als ze klaar is.
    if (play.current || stream.current || outstanding.current > 0 || state === "verwerkt" || state === "spreekt") {
      setHint(gesprekRef.current ? "ARIA praat nog. Daarna luistert ze vanzelf weer." : "ARIA praat nog. Wacht tot ze klaar is, of druk op Stop.");
      return;
    }
    setHint(null);
    sttGen.current++;
    setError(null);
    setLiveText("");
    live.current = null;
    // focus: alleen de stem van de spreker volgen; een tv of muziek op de achtergrond houdt de vraag niet open.
    const seg = auto ? createSegmenter({ silenceMs: GESPREK_SILENCE_MS, maxMs: MAX_SECONDS * 1000, focus: true }) : null;
    let heard = false;
    spoke.current = null;
    const opened = performance.now();
    try {
      rec.current = await startRecording((l) => {
        setLevels(l);
        feedLive(l);
        if (!seg) return;
        const now = performance.now();
        const ev = seg.feed(Math.max(l[0], l[1], l[2]), now);
        if (ev === "start") {
          heard = true;
          // Alleen het stuk waarin de spreker praat gaat naar de spraakherkenning: een seconde ervoor erbij,
          // zodat een zacht begin niet wegvalt, maar niet de tv van de seconden daarvoor.
          spoke.current = { from: Math.max(0, (rec.current?.seconds() ?? 0) - 1), to: null };
        }
        if (ev === "end" && spoke.current) spoke.current.to = (rec.current?.seconds() ?? 0) - GESPREK_SILENCE_MS / 1000 + 0.4;
        if (ev === "end") void finishRef.current();
        else if (!heard && now - opened > GESPREK_IDLE_MS) quietStop();
      });
      startLive(rec.current);
      startKroko(rec.current);
      setState("luistert");
      timer.current = setTimeout(() => void finish(), MAX_SECONDS * 1000);
    } catch (e) {
      rec.current = null;
      if (e instanceof MicError) {
        setState(e.kind);
      } else {
        setError(errorText(e));
        setState("stil");
      }
    }
  };

  const finish = async () => {
    if (timer.current) clearTimeout(timer.current);
    const r = rec.current;
    rec.current = null;
    if (!r) return;
    const lv = live.current;
    live.current = null;
    stopKroko();
    const whole = r.stop();
    // Gesprek: alleen het gesproken stuk (zie `spoke`); anders de hele opname.
    const part = spoke.current;
    spoke.current = null;
    const wav = part ? r.slice(part.from, part.to !== null && part.to > part.from + 0.3 ? part.to : undefined) : whole;
    const ended = performance.now();
    // Bijna niets binnengekomen (verkeerde of gedempte microfoon): meteen zeggen welke microfoon het
    // was en wat je kunt doen, in plaats van een stille opname te versturen.
    if (r.seconds() >= 0.5 && r.peak() < QUIET_PEAK) {
      const mic = r.label() ? `"${r.label()}"` : "de standaardmicrofoon";
      setError(`Ik hoorde (bijna) niets via ${mic}. Kies bij Voice Studio → Microfoon de juiste microfoon en test hem. ${micHelp()}`);
      setMicHint(true);
      setState("stil");
      return;
    }
    setMicHint(false);
    setState("verwerkt");
    // Zolang de spraakherkenning loopt, is "denkt" terecht: het vangnet hieronder blijft dan af.
    sttBusy.current = true;
    const gen = ++sttGen.current;
    metrics.beginTurn({ ai: `${settings?.ai_provider ?? "?"}${settings?.ai_model ? ` · ${settings.ai_model}` : ""}` }, ended);
    metrics.mark("sttStart");
    try {
      // Meeschrijvend: de stukken zijn (meestal) al herkend; alleen het laatste stukje nog.
      let text: string | null = null;
      if (lv && lv.tr.parts() > 0) {
        const t0 = performance.now();
        const n = lv.tr.parts() + 1;
        text = await lv.tr.finish();
        if (gen !== sttGen.current) return;
        if (text && lv.info) metrics.note({ stt: `${sttNote(lv.info)} · meeschrijvend (${n} stukken)${krokoSuffix()}`, sttMs: Math.round(performance.now() - t0) });
      }
      if (!text) {
        const t = await backend.voiceTranscribeTimed(toBase64(wav), weergave.voice_lang);
        if (gen !== sttGen.current) return; // intussen opnieuw ingedrukt of gestopt: verouderd
        setLastStt(t);
        metrics.note({ stt: `${sttNote(t)}${krokoSuffix()}`, sttMs: t.ms });
        text = t.text;
      }
      setLiveText("");
      metrics.mark("sttKlaar");
      if (!text.trim()) {
        // Niets verstaan (bijv. alleen achtergrondgeluid): terug naar stil, zodat de microfoon weer werkt.
        setError("Ik heb niets verstaan. Praat iets dichter bij de microfoon en probeer het opnieuw.");
        setState("stil");
        return;
      }
      // Blijft "verwerkt" (ARIA denkt) tot het eerste geluid of tot het antwoord klaar is.
      onSpoken(text);
    } catch (e) {
      if (gen !== sttGen.current) return;
      setError(errorText(e));
      metrics.fail(errorText(e));
      setState("stil");
    } finally {
      sttBusy.current = false;
    }
  };

  const finishRef = useRef(finish);
  finishRef.current = finish;
  const beginRef = useRef(begin);
  beginRef.current = begin;

  // Gesprek: is ARIA klaar met antwoorden (en praten), dan gaat de microfoon vanzelf weer open.
  useEffect(() => {
    if (!gesprek || state !== "stil" || !ready) return;
    const id = setTimeout(() => {
      if (!gesprekRef.current || rec.current || play.current || stream.current || outstanding.current > 0) return;
      void beginRef.current(true);
    }, GESPREK_GAP_MS);
    return () => clearTimeout(id);
  }, [gesprek, state, ready]);
  // B280: de microfoonknop in het invoervak van de chat zet hetzelfde gesprek aan of uit.
  const { mic, reportMic } = useApp();
  const micSeen = useRef(mic.request);
  useEffect(() => {
    reportMic({ available: true });
    return () => reportMic({ available: false, on: false });
  }, [reportMic]);
  useEffect(() => reportMic({ on: gesprek }), [gesprek, reportMic]);
  useEffect(() => {
    if (mic.request === micSeen.current) return;
    micSeen.current = mic.request;
    if (!ready) setSetup(true);
    else toggleGesprekRef.current();
  }, [mic.request, ready]);
  const toggleGesprek = () => {
    if (gesprekRef.current) {
      gesprekRef.current = false;
      setGesprek(false);
      setHint(null);
      if (rec.current) quietStop();
      return;
    }
    if (wakeOn.current) stopWake();
    setHint(null);
    gesprekRef.current = true;
    setGesprek(true);
  };
  const toggleGesprekRef = useRef(toggleGesprek);
  toggleGesprekRef.current = toggleGesprek;

  // Antwoord voorlezen per zin (B177). Chat stuurt elke hele, gecontroleerde zin zodra die binnen is;
  // de stem van zin 2 wordt al gemaakt terwijl zin 1 speelt (één stemmotor tegelijk), afspelen gaat
  // op volgorde. Onderbroken beurten (isLive) worden nooit meer uitgesproken.
  const speakGen = useRef(0);
  const sttGen = useRef(0);
  const outstanding = useRef(0);
  const doneTurn = useRef(0);
  const synthChain = useRef<Promise<unknown>>(Promise.resolve());
  const playChain = useRef<Promise<void>>(Promise.resolve());
  const latest = useRef<{ reply: boolean; ttsReady: boolean; voice: string; speed: number; eleven: boolean; lang: string; libraryVoice: VoiceOpts | null }>({ reply: false, ttsReady: false, voice: profile.voice_id, speed: profile.speed, eleven: false, lang: "nl", libraryVoice: null });
  latest.current = {
    reply: weergave.voice_reply,
    ttsReady: !!status?.tts_ready,
    voice: profile.voice_id,
    speed: profile.speed,
    eleven: settings?.voice_tts_provider === "elevenlabs",
    libraryVoice,
    lang: weergave.voice_lang === "en" || weergave.voice_lang === "ar" ? weergave.voice_lang : "nl",
  };
  const stream = useRef<PcmPlayer | null>(null);
  const playLvl = useRef(0);
  const settle = useCallback((turn: number) => {
    if (outstanding.current > 0 || play.current) return;
    // Klaar met spreken: stil als het antwoord af is, anders "denkt" tot de volgende zin.
    setState((s) => (s === "spreekt" || s === "verwerkt" ? (doneTurn.current >= turn ? "stil" : "verwerkt") : s));
  }, []);
  useEffect(() => {
    // Afspeelniveau apart bijhouden: de echo-detector (B183) vergelijkt de microfoon hiermee.
    const onPlay = (l: Levels) => {
      playLvl.current = Math.max(l[0], l[1], l[2]);
      setLevels(l);
    };
    /** WAV (Piper of Mac-stem) afspelen; `true` als het gespeeld is. */
    const playWavFor = async (b64: string, gen: number, turn: number) => {
      if (gen !== speakGen.current || !isLive(turn) || rec.current) return;
      setState("spreekt");
      const p = await playWav(fromBase64(b64), onPlay);
      if (gen !== speakGen.current) {
        p.stop();
        return;
      }
      play.current = p;
      metrics.mark("eersteGeluid");
      try {
        // Eén zin duurt nooit minuten: blijft het afspelen hangen, dan stopt deze zin en gaat ARIA door.
        await withTimeout(p.done, PLAY_LIMIT_MS, "Het afspelen van de stem bleef hangen", () => p.stop());
      } finally {
        if (play.current === p) play.current = null;
      }
    };
    /** ElevenLabs: streamen en meteen afspelen. Fout = Piper neemt deze zin over (gratis). */
    const streamEleven = async (text: string, gen: number, turn: number, L: typeof latest.current) => {
      const modelId = L.libraryVoice?.model ?? "eleven_flash_v2_5";
      metrics.note({ tts: `ElevenLabs ${LIB_MODELS.find((m) => m.id === modelId)?.name ?? modelId}` });
      const player = createPcmPlayer(22050, onPlay);
      stream.current = player;
      let first = true;
      void player.started.then(() => {
        if (gen === speakGen.current && !first) metrics.mark("eersteGeluid");
      });
      try {
        await backend.voiceSpeakStream(text, L.lang, L.speed, (b64) => {
          if (gen !== speakGen.current) return;
          if (first) {
            first = false;
            metrics.mark("ttsKlaar");
            setState("spreekt");
          }
          player.push(fromBase64(b64));
        }, L.libraryVoice);
        player.end();
        await player.done;
      } catch (err) {
        player.stop();
        if (gen !== speakGen.current || !isLive(turn)) return;
        metrics.note({ tts: `Piper (ElevenLabs: ${errorText(err).slice(0, 80)})` });
        const b64 = await backend.voiceSpeak(text, L.voice, L.speed);
        metrics.mark("ttsKlaar");
        await playWavFor(b64, gen, turn);
      } finally {
        if (stream.current === player) stream.current = null;
      }
    };
    return onSpeech((e) => {
      if (e.kind === "stop") {
        speakGen.current++;
        outstanding.current = 0;
        play.current?.stop();
        play.current = null;
        stream.current?.stop();
        stream.current = null;
        // Ook de wachtrijen leeg: een zin die bleef hangen mag de volgende beurt niet tegenhouden.
        synthChain.current = Promise.resolve(null);
        playChain.current = Promise.resolve();
        if (latest.current.eleven) void backend.voiceSpeakCancel().catch(() => undefined);
        setLevels(SILENT);
        setState((s) => (s === "spreekt" || s === "verwerkt" ? "stil" : s));
        return;
      }
      if (e.kind === "klaar") {
        doneTurn.current = Math.max(doneTurn.current, e.turn);
        settle(e.turn);
        return;
      }
      const L = latest.current;
      if (!L.reply || (!L.ttsReady && !L.eleven) || rec.current) return;
      const gen = speakGen.current;
      outstanding.current++;
      metrics.mark("ttsStart");
      // Lokaal: de stem van deze zin wordt al gemaakt terwijl de vorige nog speelt (één tegelijk).
      const job = L.eleven
        ? null
        : synthChain.current.then(async () => {
            if (gen !== speakGen.current || !isLive(e.turn)) return null;
            metrics.note({ tts: "Piper (lokaal)" });
            const b64 = await withTimeout(backend.voiceSpeak(e.text, L.voice, L.speed), SPEAK_LIMIT_MS, "De stem reageerde niet op tijd");
            metrics.mark("ttsKlaar");
            return b64;
          });
      if (job) synthChain.current = job.catch(() => null);
      playChain.current = playChain.current
        .then(async () => {
          if (gen !== speakGen.current || !isLive(e.turn) || rec.current) return;
          if (!job) return streamEleven(e.text, gen, e.turn, L);
          let b64: string | null;
          try {
            b64 = await job;
          } catch (err) {
            if (gen === speakGen.current) {
              setError(errorText(err));
              metrics.fail(errorText(err));
            }
            return;
          }
          if (b64) await playWavFor(b64, gen, e.turn);
        })
        .catch((err) => {
          if (gen === speakGen.current) setError(errorText(err));
        })
        .then(() => {
          if (gen === speakGen.current) outstanding.current = Math.max(0, outstanding.current - 1);
          settle(e.turn);
        });
    });
  }, [backend, settle]);
  // Vangnet (22-11): het antwoord is af, er speelt niets, en toch staat de balk nog op "denkt" of
  // "praat" (bijv. omdat het maken van een zin bleef hangen). In die stand doet de microfoonknop bewust
  // niets, dus zonder vangnet leek ARIA dood tot een herstart. Na een paar tellen: terug naar stil.
  useEffect(() => {
    if (state !== "verwerkt" && state !== "spreekt") return;
    let idle = 0;
    const id = setInterval(() => {
      const finished = doneTurn.current >= currentTurn() && !sttBusy.current;
      idle = finished && !play.current && !stream.current ? idle + 1 : 0;
      // Wordt er nog een zin gemaakt (lang antwoord, trage computer), dan is even niets horen normaal: pas
      // ingrijpen als dat langer duurt dan de tijdslimiet van één zin.
      if (idle < (outstanding.current > 0 ? STUCK_CHECKS_BUSY : STUCK_CHECKS)) return;
      speakGen.current++;
      outstanding.current = 0;
      synthChain.current = Promise.resolve(null);
      playChain.current = Promise.resolve();
      setLevels(SILENT);
      setState("stil");
    }, STUCK_CHECK_MS);
    return () => clearInterval(id);
  }, [state]);
  /** Losse zin uitspreken buiten een gesprek om (bijv. "Ja?" na Hey ARIA). */
  const say = useCallback((text: string) => {
    const t = newTurn();
    speechSay(t, text);
    speechDone(t);
  }, []);

  // ---- "Hey ARIA" handsfree (fase B, B127). Alleen na een klik, nooit vanzelf; niet bewaard. ----
  const [wake, setWake] = useState(false);
  const [wakeNote, setWakeNote] = useState<string | null>(null);
  // Neuraal web (B157): de echte stemtoestand van ARIA doorgeven (luistert/spreekt + geluidsniveau).
  useEffect(() => {
    if (agentId !== "aria") return;
    const mode = state === "spreekt" ? "spreekt" : state === "luistert" || wake ? "luistert" : state === "verwerkt" ? "verwerkt" : "stil";
    publishAria({ mode, level: mode === "stil" ? 0 : Math.min(1, Math.max(levels[0], levels[1], levels[2])) });
  }, [agentId, state, wake, levels]);
  useEffect(() => () => publishAria({ mode: "stil", level: 0 }), []);

  // ---- Onderbreken met je stem (B183). Alleen als de gebruiker het aanzette (Voice Studio). ----
  // Terwijl ARIA antwoordt luistert de microfoon mee, met de echo-onderdrukking van het systeem aan.
  // Hoort de detector duidelijk meer dan ARIA's eigen echo, dan stopt ARIA meteen en wordt wat je
  // zegt de nieuwe vraag (klaar na een korte stilte, zonder knop). Niets wordt bewaard: van het
  // meeluisteren blijft alleen de laatste anderhalve seconde in het geheugen.
  const bargeOn = !!weergave.voice_barge_in && weergave.voice_mic_ok && ready && !wake && !gesprek;
  const bargeRef = useRef(false);
  bargeRef.current = !!weergave.voice_barge_in && weergave.voice_mic_ok;
  const [bargeLive, setBargeLive] = useState(false);
  const bargeLiveRef = useRef(false);
  bargeLiveRef.current = bargeLive;
  const wantMonitor = bargeOn && (state === "spreekt" || (state === "verwerkt" && bargeLiveRef.current));
  useEffect(() => {
    if (!wantMonitor) return;
    let cancelled = false;
    let mine: Recording | null = null;
    let seg: ReturnType<typeof createSegmenter> | null = null;
    const det = createBargeIn();
    let trimmed = performance.now();
    // Onderbreken op spraakdetectie in de kern (B377), naast de niveaudetector. Alleen als de webweergave meldt
    // dat haar echo-onderdrukking aan staat (gemeld, niet gemeten): zonder die onderdrukking hoort de detectie ARIA's
    // eigen echo als spraak. Vangnetten (bargeVad.ts): niet in de eerste 0,5 s, twee stukken "spraak" achter elkaar,
    // uit op Linux, en uit voor de sessie als ARIA zich twee keer vlak na het begin liet onderbreken.
    const started = performance.now();
    let vad: { sent: number; busy: boolean; iv: ReturnType<typeof setInterval>; open: boolean } | null = null;
    let heard = false;
    const gate = createVadGate();
    const endVad = () => void serialBarge(() => backend.voiceBargeEnd()).catch(() => undefined);
    const stopVad = () => {
      const v = vad;
      vad = null;
      if (!v) return;
      clearInterval(v.iv);
      if (v.open) endVad();
    };
    const startVad = (r: Recording) => {
      const off = (why: string) => metrics.note({ barge: `alleen geluidsniveau: ${why}` });
      const platform = vadPlatformBlock(typeof navigator !== "undefined" ? navigator.userAgent : "");
      if (platform) return off(platform);
      if (vadSessionOff()) return off("spraakdetectie uit voor deze sessie (ARIA werd twee keer vlak na het begin onderbroken, mogelijk door haar eigen echo)");
      const aec = r.echoCancellation();
      if (aec !== true) return off(`echo-onderdrukking ${aec === false ? "staat uit" : "niet gemeld"} door de webweergave`);
      if (!statusRef.current?.barge_vad) return off("spraakdetectie niet beschikbaar");
      const v = { sent: r.seconds(), busy: true, iv: setInterval(() => tick(), 100), open: false };
      vad = v;
      const fail = (e: unknown) => {
        if (vad !== v) return;
        clearInterval(v.iv);
        vad = null;
        if (v.open) endVad();
        // Eerlijk in de diagnose; de niveaudetector werkt gewoon door.
        off(`spraakdetectie mislukt (${errorText(e)})`);
      };
      const tick = () => {
        if (v.busy || vad !== v || cancelled || seg) return;
        const now = r.seconds();
        if (now - v.sent < 0.08) return;
        const wav = r.slice(v.sent, now);
        v.sent = now;
        v.busy = true;
        serialBarge(() => backend.voiceBargePush(toBase64(wav)))
          .then((speech) => {
            if (vad === v && gate.feed(speech, performance.now() - started)) heard = true;
          })
          .catch(fail)
          .finally(() => {
            v.busy = false;
          });
      };
      serialBarge(() => backend.voiceBargeBegin())
        .then(() => {
          v.open = true;
          if (vad !== v) {
            endVad();
            return;
          }
          v.sent = r.seconds();
          v.busy = false;
          metrics.note({ barge: "spraakdetectie + geluidsniveau (echo-onderdrukking aan volgens de webweergave, niet gemeten)" });
        })
        .catch(fail);
    };
    void startRecording(
      (l) => {
        const mic = Math.max(l[0], l[1], l[2]);
        const now = performance.now();
        if (seg) {
          // Na het onderbreken: dit is gewoon een opname; klaar na een korte stilte.
          if (rec.current !== mine) return;
          setLevels(l);
          feedLive(l);
          if (seg.feed(mic, now) === "end") void finishRef.current();
          return;
        }
        if (!mine || cancelled) return;
        if (now - trimmed > 1000) {
          mine.trim(1.5);
          trimmed = now;
        }
        // De niveaudetector leert altijd mee; de spraakdetectie meldt zich via `heard`.
        const byLevel = det.feed(mic, playLvl.current, now);
        if (rec.current) {
          // Er loopt al een andere opname (bijv. de knop): een oude melding mag straks niet alsnog onderbreken.
          heard = false;
          return;
        }
        if (!(byLevel || heard)) return;
        stopVad();
        const t0 = performance.now();
        const via = byLevel ? "geluidsniveau" : "spraakdetectie";
        noteBargeInterrupt(via, t0 - started);
        speechInterrupt();
        metrics.interrupted(performance.now() - t0, via);
        sttGen.current++;
        // Het begin van wat je zei (de detector wacht ±0,2 s) hoort bij de vraag; de echo daarvoor niet.
        mine.trim(0.6);
        seg = createSegmenter({ maxMs: MAX_SECONDS * 1000, focus: true });
        // Je praatte al minstens de wachttijd van de detector: dat telt als begonnen spraak.
        seg.feed(1, now - 300);
        seg.feed(1, now);
        rec.current = mine;
        setLiveText("");
        startLive(mine);
        setError(null);
        setState("luistert");
        setLevels(l);
        if (timer.current) clearTimeout(timer.current);
        timer.current = setTimeout(() => void finishRef.current(), MAX_SECONDS * 1000);
      },
      micChoice(),
      { echoCancellation: true },
    )
      .then((r) => {
        if (cancelled) r.cancel();
        else {
          mine = r;
          setBargeLive(true);
          startVad(r);
        }
      })
      // Geen microfoon of toestemming: onderbreken met de knop blijft gewoon werken.
      .catch(() => undefined);
    return () => {
      cancelled = true;
      stopVad();
      if (mine && rec.current !== mine) mine.cancel();
      setBargeLive(false);
    };
  }, [wantMonitor]);
  const wakeRec = useRef<Recording | null>(null);
  const wakeOn = useRef(false);
  const armedUntil = useRef(0);
  const idle = useRef<ReturnType<typeof setTimeout> | null>(null);
  const purge = useRef<ReturnType<typeof setInterval> | null>(null);
  const lang = (weergave.voice_lang === "en" ? "en" : weergave.voice_lang === "ar" ? "ar" : "nl") as "nl" | "en" | "ar";

  const stopWake = useCallback((note: string | null = null) => {
    wakeOn.current = false;
    wakeRec.current?.cancel();
    wakeRec.current = null;
    if (idle.current) clearTimeout(idle.current);
    if (purge.current) clearInterval(purge.current);
    setWake(false);
    setWakeNote(note);
    setLevels(SILENT);
  }, []);

  const resetIdle = useCallback(() => {
    if (idle.current) clearTimeout(idle.current);
    idle.current = setTimeout(() => stopWake(translate(lang, "aria.wakeOff")), WAKE_IDLE_MS);
  }, [lang, stopWake]);

  const handleSegment = useCallback(
    async (r: Recording) => {
      const wav = r.stop();
      if (r.seconds() < 0.4 || r.peak() < QUIET_PEAK) return;
      // De spreker was al WAKE_SILENCE_MS stil toen de stilte werd vastgesteld: dat telt mee.
      const ended = performance.now() - WAKE_SILENCE_MS;
      let text = "";
      let sttInfo = "";
      let sttMs = 0;
      try {
        // B388: "Hey ARIA" luistert naar elk luid stukje in de kamer: dat blijft altijd op deze computer.
        const t = await backend.voiceTranscribeTimed(toBase64(wav), weergave.voice_lang, true);
        text = t.text;
        setLastStt(t);
        sttInfo = sttNote(t);
        sttMs = t.ms;
      } catch {
        return;
      }
      const heard = performance.now();
      // Alleen een echte vraag telt als meting (niet elk stukje dat op "Hey ARIA" gecontroleerd wordt).
      const measure = () => {
        metrics.beginTurn({ ai: `${settings?.ai_provider ?? "?"}${settings?.ai_model ? ` · ${settings.ai_model}` : ""}`, stt: sttInfo, sttMs }, ended);
        metrics.mark("sttStart", ended + WAKE_SILENCE_MS);
        metrics.mark("sttKlaar", heard);
        setState("verwerkt");
      };
      if (!wakeOn.current) return;
      const w = parseWake(text);
      if (w) {
        resetIdle();
        if (w.rest) {
          measure();
          onSpoken(w.rest);
        }
        else {
          armedUntil.current = Date.now() + WAKE_ARMED_MS;
          say(translate(lang, "aria.wakeAck"));
        }
      } else if (armedUntil.current > Date.now() && text.trim()) {
        armedUntil.current = 0;
        resetIdle();
        measure();
        onSpoken(text.trim());
      }
      // Alles wat niet met "Hey ARIA" begint, wordt genegeerd en niet bewaard.
    },
    [backend, weergave.voice_lang, onSpoken, resetIdle, say, lang, settings?.ai_provider, settings?.ai_model],
  );

  const listenNext = useCallback(async () => {
    if (!wakeOn.current) return;
    const seg = createSegmenter();
    const det = createBargeIn();
    // Het geluidsniveau kan al binnenkomen voordat startRecording klaar is: daarom een losse verwijzing.
    let self: Recording | null = null;
    try {
      const r = await startRecording(
        (l) => {
        setLevels(l);
        // Terwijl ARIA zelf praat niet luisteren (anders hoort ARIA zichzelf), behalve als
        // onderbreken met je stem aan staat (B183): dan beslist de echo-detector.
        if (play.current || stream.current) {
          if (bargeRef.current && self && det.feed(Math.max(l[0], l[1], l[2]), playLvl.current, performance.now())) {
            speechInterrupt();
            det.reset();
            self.trim(0.6);
            // Wat je nu zegt is de opdracht, ook zonder "Hey ARIA" ervoor.
            armedUntil.current = Date.now() + WAKE_ARMED_MS;
          } else {
            seg.reset();
            return;
          }
        }
        if (seg.feed(Math.max(l[0], l[1], l[2]), performance.now()) === "end" && self && wakeRec.current === self) {
          const done = self;
          wakeRec.current = null;
          void listenNext();
          void handleSegment(done);
        }
        },
        micChoice(),
        { echoCancellation: bargeRef.current },
      );
      if (!wakeOn.current) {
        r.cancel();
        return;
      }
      self = r;
      wakeRec.current = r;
    } catch (e) {
      stopWake(e instanceof MicError ? micHelp() : errorText(e));
    }
  }, [handleSegment, stopWake]);

  const toggleWake = () => {
    if (wakeOn.current) {
      stopWake();
      return;
    }
    stopAll();
    wakeOn.current = true;
    setWake(true);
    setWakeNote(null);
    resetIdle();
    // Lange stilte: oude opname weggooien en opnieuw beginnen (niets bewaren).
    purge.current = setInterval(() => {
      const r = wakeRec.current;
      if (r && r.seconds() > 20) {
        wakeRec.current = null;
        r.cancel();
        void listenNext();
      }
    }, 5000);
    void listenNext();
  };
  useEffect(() => () => stopWake(), [stopWake]);
  // Meeschrijven (B375) niet laten doorlopen als het paneel verdwijnt.
  useEffect(() => () => stopKroko(), []);

  const provider = AI_PROVIDERS.find((p) => p.id === settings?.ai_provider)?.label ?? settings?.ai_provider ?? "onbekend";
  const chosenVoice = status?.voices.find((v) => v.id === profile.voice_id && v.installed) ?? status?.voices.find((v) => v.installed);
  const sttText = sttStatusText(status, settings ?? null, sttLang(weergave), lastStt);
  const ttsText = !status
    ? "controleren…"
    : status.tts_ready
      ? `${status.tts_engine === "macos" ? "Mac-stem" : "Piper"} (lokaal) · ${chosenVoice?.label ?? ""}`
      : status.tts_engine === "geen"
        ? "niet beschikbaar op dit systeem"
        : "nog in te stellen";
  const consent = ready && !weergave.voice_mic_ok;
  const active = state === "luistert" || state === "spreekt";
  const keyDown = (e: React.KeyboardEvent) => {
    if ((e.key === " " || e.key === "Enter") && !e.repeat) {
      e.preventDefault();
      void begin();
    }
  };
  const keyUp = (e: React.KeyboardEvent) => {
    if (e.key === " " || e.key === "Enter") {
      e.preventDefault();
      void finish();
    }
  };

  return (
    <section className="rail-voice" aria-label="ARNET Voice">
      {agentId === "aria" && <AriaAvatar state={state} levels={levels} work={ariaWork} />}
      <VoiceVisualizer levels={levels} state={state} label={`Stemweergave: ${VOICE_STATE_TEXT[state]}`} />
      <div className="rail-voice-state" aria-live="polite">
        <span>
          {state === "luistert" ? <Mic size={13} aria-hidden /> : <MicOff size={13} aria-hidden />} {VOICE_STATE_TEXT[state]}
          {state === "luistert" ? ` · praat met ${agentLabel}` : ""}
        </span>
        {state === "luistert" && (
          <span className="mic-live" role="status">
            <span className="mic-dot" aria-hidden /> Microfoon aan
          </span>
        )}
        {bargeLive && state !== "luistert" && (
          <span className="mic-live" role="status" title="Praat erdoorheen om ARIA te onderbreken">
            <span className="mic-dot" aria-hidden /> Microfoon luistert mee
          </span>
        )}
        {(active || state === "verwerkt") && (
          <button className="btn ghost small" onClick={stopAll} aria-label="Stoppen">
            <Square size={13} aria-hidden /> Stop
          </button>
        )}
        <button
          className="icon-btn small"
          onClick={() => setWeergave({ voice_reply: !weergave.voice_reply })}
          aria-pressed={weergave.voice_reply}
          aria-label={weergave.voice_reply ? "Voorlezen staat aan" : "Voorlezen staat uit"}
          title={weergave.voice_reply ? "Antwoorden worden voorgelezen na een gesproken vraag" : "Antwoorden worden niet voorgelezen"}
        >
          {weergave.voice_reply ? <Volume2 size={15} aria-hidden /> : <VolumeX size={15} aria-hidden />}
        </button>
      </div>
      {state === "luistert" && liveText && (
        <p className="muted small-text voice-live-text" aria-live="polite" aria-label="Voorlopig verstaan">
          Voorlopig: {liveText}…
        </p>
      )}
      {error && (
        <p className="error-text small-text" role="alert">
          {error}
        </p>
      )}
      {error && micHint && (
        <button className="btn ghost small" onClick={() => navigate("voice")}>
          Microfoon kiezen en testen
        </button>
      )}
      {consent && (
        <div className="voice-consent">
          <p className="small-text">
            De microfoon gaat <b>alleen aan zolang je de knop ingedrukt houdt</b> (je ziet dan "Microfoon aan"). Wat je zegt wordt op deze computer omgezet naar tekst en
            niet bewaard of verstuurd.
          </p>
          <button className="btn primary small" onClick={() => setWeergave({ voice_mic_ok: true })}>
            Begrepen, microfoon gebruiken
          </button>
        </div>
      )}
      {/* B386 (gebouwd door ARIA, B385): de spraakknoppen onder één uitklapknop, standaard dicht. */}
      <details className="quick-actions-fold">
        <summary className="qa spraak-toggle" title={translate(lang, "aria.voiceFoldHint")}>
          <Mic size={22} aria-hidden />
          <span>{translate(lang, "aria.voiceFold")}</span>
        </summary>
      <div className="quick-actions">
        {ready && !consent ? (
          <button
            className={`qa ptt${state === "luistert" ? " on" : ""}`}
            disabled={wake || state === "geen_toestemming" || state === "geen_microfoon"}
            onPointerDown={(e) => {
              e.currentTarget.setPointerCapture?.(e.pointerId);
              void begin();
            }}
            onPointerUp={() => void finish()}
            onPointerCancel={() => void finish()}
            onKeyDown={keyDown}
            onKeyUp={keyUp}
            aria-pressed={state === "luistert"}
            aria-label={state === "luistert" ? "Laat los om te versturen" : "Houd in om te praten"}
            title="Houd ingedrukt (muis of spatiebalk) en praat; laat los om te versturen"
          >
            <Mic size={24} aria-hidden />
            <span>{state === "luistert" ? "Laat los" : "Praat"}</span>
          </button>
        ) : (
          <button className="qa ptt" onClick={() => setSetup((v) => !v)} aria-expanded={setup} aria-label="Spraak instellen" disabled={consent}>
            <Mic size={24} aria-hidden />
            <span>Praat</span>
          </button>
        )}
        {ready && !consent && (
          <button
            className={`qa${gesprek ? " on" : ""}`}
            onClick={toggleGesprek}
            aria-pressed={gesprek}
            aria-label={gesprek ? "Gesprek staat aan" : "Gesprek starten"}
            title="Doorpraten zonder knop: na elk antwoord luistert ARIA vanzelf weer. Je vraag gaat weg na een korte stilte."
          >
            <MessagesSquare size={22} aria-hidden />
            <span>Gesprek</span>
          </button>
        )}
        {ready && !consent && (
          <button
            className={`qa${wake ? " on" : ""}`}
            disabled={gesprek}
            onClick={toggleWake}
            aria-pressed={wake}
            aria-label={wake ? "Hey ARIA staat aan" : "Hey ARIA aanzetten"}
            title={translate(lang, "aria.wakeOn")}
          >
            <Ear size={22} aria-hidden />
            <span>{translate(lang, "aria.wake")}</span>
          </button>
        )}
        {quick}
      </div>
      </details>
      {wake && (
        <p className="mic-live small-text" role="status">
          <span className="mic-dot" aria-hidden /> {translate(lang, "aria.wakeOn")}
        </p>
      )}
      {wakeNote && !wake && <p className="muted small-text" role="status">{wakeNote}</p>}
      {gesprek && (
        <p className="mic-live small-text" role="status" aria-label="Gesprek">
          <span className="mic-dot" aria-hidden /> Gesprek aan: {state === "luistert" ? "ik luister, praat maar" : state === "spreekt" ? "ARIA praat uit, daarna luistert ze weer" : state === "verwerkt" ? "ARIA denkt na" : "zo luister ik weer"}
        </p>
      )}
      {hint && <p className="muted small-text" role="status" aria-label="Spraakhint">{hint}</p>}
      <dl className="rail-voice-info" hidden={!setup}>
        <dt>Spraak</dt>
        <dd>{sttText}</dd>
        <dt>Stem</dt>
        <dd>{ttsText}</dd>
        <dt>Denkmodel</dt>
        <dd>
          {provider}
          {settings?.ai_model ? ` · ${settings.ai_model}` : ""}
        </dd>
      </dl>
      {ready && status && !status.tts_ready && status.tts_engine !== "geen" && !setup && (
        <button className="link small-text" onClick={() => setSetup(true)}>
          Stem instellen om antwoorden te laten voorlezen
        </button>
      )}
      {setup && status && (
        <>
          <VoiceSetup status={status} onChanged={refresh} />
          <button className="btn ghost small" onClick={() => navigate("voice")}>
            Voice Studio
          </button>
        </>
      )}
    </section>
  );
}
