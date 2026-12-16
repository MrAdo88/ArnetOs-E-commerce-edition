import { useEffect, useState } from "react";
import { Download } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { trackDownload } from "../lib/downloads";
import { VoiceDownloadBar } from "./VoiceDownloadBar";
import type { ElevenUsage, OnlineSttUsage, SecretStatus, Settings, SpeechStatus } from "../lib/types";
import { SecretField } from "../pages/SettingsPage";
import { useT } from "../i18n";
import { hasOwnEngine, isVoxtreamVoice } from "../lib/localVoices";

type Patch = Partial<Pick<Settings, "voice_stt_mode" | "voice_stt_model" | "voice_tts_provider" | "elevenlabs_ok" | "elevenlabs_voice_id" | "elevenlabs_max_chars" | "voice_stt_gpu" | "voice_stt_online" | "voice_stt_online_model" | "voice_stt_online_max_min">>;

/** Transcriptiemodellen van OpenAI die de kern kent (`spraak_online::MODELS`). */
const ONLINE_MODELS = ["gpt-4o-mini-transcribe", "gpt-4o-transcribe", "whisper-1"];

/** Stemprofielen (B177). "Snel cloud" kan alleen als ElevenLabs al bevestigd, met sleutel en stem. */
const PROFILES: { id: string; label: string; uitleg: string; patch: Patch }[] = [
  { id: "lokaal", label: "Gratis lokaal", uitleg: "Snelst: base + Piper. Alles op deze computer.", patch: { voice_stt_mode: "snel", voice_stt_model: "base", voice_tts_provider: "lokaal", voice_stt_online: false } },
  { id: "gebalanceerd", label: "Gebalanceerd", uitleg: "small (beter Nederlands) + lokale stem. Gratis, lokaal.", patch: { voice_stt_mode: "snel", voice_stt_model: "", voice_tts_provider: "lokaal", voice_stt_online: false } },
  { id: "sterk", label: "Sterk lokaal", uitleg: "Parakeet TDT v3 (verstaan) + Supertonic 3 / lokale stem. Gratis, lokaal.", patch: { voice_stt_mode: "snel", voice_stt_model: "parakeet", voice_tts_provider: "lokaal", voice_stt_online: false } },
  { id: "cloud", label: "Snel cloud", uitleg: "Verstaan lokaal, stem via ElevenLabs (betaald, binnen je maandgrens).", patch: { voice_stt_mode: "snel", voice_stt_model: "", voice_tts_provider: "elevenlabs", voice_stt_online: false } },
];

function profileOf(s: Settings): string {
  // Een ontbrekend aan/uit-veld (oudere instellingen) telt als uit.
  const p = PROFILES.find((x) => Object.entries(x.patch).every(([k, v]) => ((s as unknown as Record<string, unknown>)[k] ?? (typeof v === "boolean" ? false : undefined)) === v));
  return p?.id ?? "eigen";
}

// Snelheid van gesprekken (B177): snel of nauwkeurig verstaan, en eventueel een vast taalmodel.
// De uitleg noemt alleen wat echt gemeten is (pc met 4 kernen, 10 Nederlandse vragen).

export function VoiceSpeed({ status, onChanged }: { status: SpeechStatus; onChanged: () => void }) {
  const { backend, settings, reloadSettings, weergave, setWeergave } = useApp();
  const { t } = useT();
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [hasKey, setHasKey] = useState<boolean | null>(null);
  const [keySlot, setKeySlot] = useState<SecretStatus | null>(null);
  const [keyRev, setKeyRev] = useState(0);
  const [openaiSlot, setOpenaiSlot] = useState<SecretStatus | null>(null);
  const [onlineUsage, setOnlineUsage] = useState<OnlineSttUsage | null>(null);
  const [onlineLimit, setOnlineLimit] = useState(String(settings?.voice_stt_online_max_min ?? 60));
  const [usage, setUsage] = useState<ElevenUsage | null>(null);
  const [voiceId, setVoiceId] = useState(settings?.elevenlabs_voice_id ?? "");
  const [limit, setLimit] = useState(String(settings?.elevenlabs_max_chars ?? 10000));
  useEffect(() => {
    backend
      .secretStatus()
      .then((all) => {
        const slot = all.find((x) => x.name === "elevenlabs_api_key") ?? null;
        setKeySlot(slot);
        setHasKey(!!slot?.stored);
        setOpenaiSlot(all.find((x) => x.name === "openai_api_key") ?? null);
      })
      .catch(() => setHasKey(null));
    backend
      .voiceOnlineUsage()
      .then(setOnlineUsage)
      .catch(() => setOnlineUsage(null));
    backend
      .elevenlabsUsage()
      .then(setUsage)
      .catch(() => setUsage(null));
  }, [backend, settings?.revision, keyRev]);
  if (!settings) return null;
  const installed = status.stt_models.filter((m) => m.installed);
  const small = status.stt_models.find((m) => m.id === "small");
  const parakeet = status.stt_models.find((m) => m.id === "parakeet");
  const installedVoices = status.voices.filter((v) => v.installed);
  const supertonicInstalled = installedVoices.some((v) => v.id.startsWith("supertonic-"));
  const supertonicAvailable = status.voices.some((v) => v.id.startsWith("supertonic-"));
  const supertonicVoices = installedVoices.filter((v) => v.id.startsWith("supertonic-"));
  const voxtreamVoices = installedVoices.filter((v) => isVoxtreamVoice(v.id));
  const voxtreamInstalled = voxtreamVoices.length > 0;
  const voxtreamAvailable = status.voices.some((v) => isVoxtreamVoice(v.id));
  const otherVoices = installedVoices.filter((v) => !hasOwnEngine(v.id));
  const save = async (patch: Patch) => {
    setBusy("instelling");
    setError(null);
    try {
      // Alleen deze velden wijzigen; met het actuele versienummer, zodat snel na elkaar klikken werkt.
      const fresh = await backend.getSettings();
      await backend.patchSettings({ revision: fresh.revision ?? "", ...patch });
      await reloadSettings();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(null);
    }
  };
  const mode = settings.voice_stt_mode ?? "snel";
  const onlineOn = !!settings.voice_stt_online;
  const openaiKey = !!openaiSlot?.stored;
  const current = profileOf(settings);
  const voiceOk = /^[A-Za-z0-9]{10,40}$/.test(settings.elevenlabs_voice_id);
  const elevenReady = !!hasKey && settings.elevenlabs_ok && voiceOk;
  // Wat er nog ontbreekt om ElevenLabs te kunnen kiezen (de keuze staat tot dan uit).
  const elevenMissing = [
    !hasKey && "sleutel opslaan",
    !voiceOk && (voiceId && voiceId !== settings.elevenlabs_voice_id ? "stem-ID opslaan (knop hieronder)" : "stem-ID invullen en opslaan"),
    !settings.elevenlabs_ok && "vinkje \"kost geld\" aanzetten",
  ].filter(Boolean) as string[];
  return (
    <div className="voice-speed" role="group" aria-label="Snelheid van gesprekken">
      <fieldset>
        <legend>Stemprofiel</legend>
        <div className="stem-profielen">
          {PROFILES.map((p) => (
            <button
              key={p.id}
              className={`btn small${current === p.id ? " primary" : " ghost"}`}
              aria-pressed={current === p.id}
              disabled={!!busy || (p.id === "cloud" && !elevenReady) || (p.id === "sterk" && !parakeet?.installed)}
              title={
                p.id === "cloud" && !elevenReady
                  ? "Stel eerst ElevenLabs hieronder in (bevestiging, sleutel en stem)"
                  : p.id === "sterk" && !parakeet?.installed
                    ? "Download eerst Parakeet TDT v3 hieronder"
                    : p.uitleg
              }
              onClick={() => void save(p.patch)}
            >
              {p.label}
            </button>
          ))}
          <span className={`btn small ghost${current === "eigen" ? " on" : ""}`} aria-current={current === "eigen"}>
            Eigen
          </span>
        </div>
        <small>{PROFILES.find((p) => p.id === current)?.uitleg ?? "Eigen combinatie (zie hieronder)."} ARNET schakelt nooit vanzelf over naar een betaalde dienst.</small>
      </fieldset>
      <fieldset>
        <legend>Verstaan</legend>
        <label>
          <input type="radio" name="stt-mode" checked={mode === "snel"} disabled={!!busy} onChange={() => void save({ voice_stt_mode: "snel" })} /> <b>Snel</b> (aanbevolen voor gesprekken)
          <small>Kiest small of base en rekent alleen de lengte van je vraag door. Gemeten: small 1,2 s per vraag in plaats van 4,3 s.</small>
        </label>
        <label>
          <input type="radio" name="stt-mode" checked={mode === "nauwkeurig"} disabled={!!busy} onChange={() => void save({ voice_stt_mode: "nauwkeurig" })} /> <b>Nauwkeurig</b>
          <small>Het zwaarste model dat er is. Met "Beste" (turbo) gemeten: 20 s per vraag op een pc met 4 kernen; op een snelle pc minder.</small>
        </label>
      </fieldset>
      <label className="voice-speed-model">
        Taalmodel (spraakherkenning)
        <select value={settings.voice_stt_model ?? ""} disabled={!!busy} onChange={(e) => void save({ voice_stt_model: e.target.value })} aria-label="Taalmodel voor spraak">
          <option value="">Automatisch (Parakeet v3 als geïnstalleerd, anders Whisper)</option>
          {installed.map((m) => (
            <option key={m.id} value={m.id}>
              {m.id === "parakeet" ? "Parakeet TDT v3 · " : "Whisper · "}
              {m.label}
            </option>
          ))}
        </select>
      </label>
      <label className="voice-speed-gpu">
        <input type="checkbox" checked={!!settings.voice_stt_gpu} disabled={!!busy} onChange={(e) => void save({ voice_stt_gpu: e.target.checked })} /> Videokaart gebruiken voor verstaan
        <small>
          Op een Mac met Apple-chip (Metal) en op Windows/Linux met een Vulkan-stuurprogramma. Is er geen videokaart, of start het niet, dan rekent de processor zoals nu. Nog
          niet op een echte videokaart getest; bij Stemprestaties zie je of de videokaart echt meedeed.
        </small>
      </label>
      {/* B388 (spraakplan fase 7): online herkenning via OpenAI. Standaard uit; aanzetten alleen met een OpenAI-sleutel. */}
      <fieldset className="voice-online" aria-label={t("voice.online.title")}>
        <legend>{t("voice.online.title")}</legend>
        <p className="small-text">{t("voice.online.warning")}</p>
        <label className="toggle">
          <input
            type="checkbox"
            checked={onlineOn}
            disabled={!!busy || (!onlineOn && !openaiKey)}
            onChange={(e) => void save({ voice_stt_online: e.target.checked })}
          />{" "}
          <span>{t("voice.online.toggle")}</span>
        </label>
        {!onlineOn && !openaiKey && <small className="voice-eleven-todo">{t("voice.online.needKey")}</small>}
        {settings.ai_local_only && <small className="voice-eleven-todo">{t("voice.online.localOnly")}</small>}
        <label className="voice-speed-model">
          {t("voice.online.model")}
          <select
            aria-label={t("voice.online.model")}
            value={settings.voice_stt_online_model || ONLINE_MODELS[0]}
            disabled={!!busy}
            onChange={(e) => void save({ voice_stt_online_model: e.target.value === ONLINE_MODELS[0] ? "" : e.target.value })}
          >
            {ONLINE_MODELS.map((m) => (
              <option key={m} value={m}>
                {m}
              </option>
            ))}
          </select>
        </label>
        <label className="voice-speed-model">
          {t("voice.online.limit")}
          <input type="number" min={0} max={10000} value={onlineLimit} onChange={(e) => setOnlineLimit(e.target.value)} aria-label={t("voice.online.limit")} />
        </label>
        <button className="btn small" disabled={!!busy} onClick={() => void save({ voice_stt_online_max_min: Math.max(0, Math.min(10_000, Math.round(Number(onlineLimit) || 0))) })}>
          {t("voice.online.limitSave")}
        </button>
        <small role="status" aria-label={t("voice.online.usedLabel")}>
          {onlineUsage
            ? t("voice.online.used", { used: (onlineUsage.seconds / 60).toFixed(1).replace(".", ","), max: settings.voice_stt_online_max_min ?? 60 })
            : t("voice.online.usedUnknown")}
        </small>
        {/* Dezelfde sleutel als bij Instellingen → AI; gaat alleen naar de keyring van deze computer. */}
        {openaiSlot && <SecretField status={openaiSlot} onChanged={() => setKeyRev((n) => n + 1)} />}
        <small>{openaiKey ? t("voice.online.keyStored") : t("voice.online.keyMissing")}</small>
      </fieldset>
      {parakeet && !parakeet.installed && (
        <p className="small-text">
          Tip: <b>Parakeet TDT v3</b> verstaat Nederlands en Engels scherper en zet zelf leestekens (via Sherpa-ONNX, lokaal).{" "}
          <button
            className="btn ghost small"
            disabled={!!busy}
            onClick={() => {
              setBusy("parakeet");
              void trackDownload("stt-parakeet", "Spraakherkenning Parakeet TDT v3", "voice", () => backend.voiceInstallStt("parakeet"))
                .then(onChanged)
                .catch((e) => setError(errorText(e)))
                .finally(() => setBusy(null));
            }}
          >
            <Download size={14} aria-hidden /> {busy === "parakeet" ? "Bezig…" : "Parakeet TDT v3 downloaden (487 MB)"}
          </button>
          {busy === "parakeet" && <VoiceDownloadBar />}
        </p>
      )}
      {status.kroko && (
        <div className="small-text" role="group" aria-label="Meeschrijven">
          <b>Meeschrijven</b> (Kroko-ASR NL): terwijl je praat zie je al wat ARIA verstaat. De eindtekst blijft van Parakeet of Whisper, met je eigen woorden.
          {status.kroko.installed ? (
            <label className="toggle">
              <input
                type="checkbox"
                checked={!!weergave.voice_live_kroko}
                disabled={!status.kroko_program}
                onChange={(e) => setWeergave({ voice_live_kroko: e.target.checked })}
              />{" "}
              <span>Meeschrijven aan</span>
            </label>
          ) : (
            status.kroko_program && <button
              className="btn ghost small"
              disabled={!!busy}
              onClick={() => {
                setBusy("kroko");
                void trackDownload("stt-kroko", "Meeschrijven: Kroko-ASR NL", "voice", () => backend.voiceInstallStt("kroko"))
                  .then(onChanged)
                  .catch((e) => setError(errorText(e)))
                  .finally(() => setBusy(null));
              }}
            >
              <Download size={14} aria-hidden />{" "}
              {busy === "kroko" ? "Bezig…" : `Kroko NL downloaden (${Math.round(status.kroko.size / 1_000_000)} MB${status.kroko.size > 160_000_000 ? ", met Sherpa-ONNX" : ""})`}
            </button>
          )}
          {!status.kroko_program && <small> Het meeschrijfprogramma zit nog niet in deze versie van ARNET.</small>}
          <small> Model: Kroko-ASR NL Community © Banafo, licentie CC-BY-SA (huggingface.co/Banafo/Kroko-ASR). Alles blijft op deze computer.</small>
        </div>
      )}
      {status.vad && !status.vad.installed && (
        <p className="small-text">
          Tip: <b>spraakdetectie</b> (Silero VAD) luistert eerst of je echt iets zegt. Zonder spraak (stilte, tikken, ruis) wordt
          niets herkend en verzint ARIA geen tekst; met spraak gaat de hele opname naar de spraakherkenning. Gepraat van anderen op
          de achtergrond telt wel als spraak.{" "}
          <button
            className="btn ghost small"
            disabled={!!busy}
            onClick={() => {
              setBusy("vad");
              void trackDownload("stt-vad", "Spraakdetectie Silero VAD", "voice", () => backend.voiceInstallStt("vad"))
                .then(onChanged)
                .catch((e) => setError(errorText(e)))
                .finally(() => setBusy(null));
            }}
          >
            <Download size={14} aria-hidden /> {busy === "vad" ? "Bezig…" : `Spraakdetectie downloaden (${Math.max(1, Math.round(status.vad.size / 1_000_000))} MB${status.vad.size > 5_000_000 ? ", met Sherpa-ONNX" : ""})`}
          </button>
        </p>
      )}
      {mode === "snel" && small && !small.installed && status.stt_program && (
        <p className="small-text">
          Tip: <b>small</b> verstaat Nederlands beter dan base en is met "Snel" nog steeds vlot.{" "}
          <button
            className="btn ghost small"
            disabled={!!busy}
            onClick={() => {
              setBusy("small");
              void trackDownload("stt-small", "Spraakherkenning Whisper (small)", "voice", () => backend.voiceInstallStt("small"))
                .then(onChanged)
                .catch((e) => setError(errorText(e)))
                .finally(() => setBusy(null));
            }}
          >
            <Download size={14} aria-hidden /> {busy === "small" ? "Bezig…" : "small downloaden (488 MB)"}
          </button>
          {busy === "small" && <VoiceDownloadBar />}
        </p>
      )}
      <fieldset>
        <legend>Stem</legend>
        <label>
          <input type="radio" name="tts" checked={settings.voice_tts_provider !== "elevenlabs"} disabled={!!busy} onChange={() => void save({ voice_tts_provider: "lokaal" })} /> <b>Lokaal</b> (Supertonic 3, Piper of
          Mac-stem, gratis)
          <small>Kies hieronder welke lokale stem ARIA standaard gebruikt. Supertonic 3 klinkt natuurlijker en spreekt NL, EN en AR; Piper is het snelst op lichte laptops.</small>
        </label>
        <label className="voice-speed-model">
          Lokale stem (keuzelijst)
          <select
            aria-label="Lokale stem kiezen"
            value={weergave.voice_id}
            disabled={!!busy || !installedVoices.length}
            onChange={(e) => setWeergave({ voice_id: e.target.value })}
          >
            <option value="">Automatisch (op basis van de taal)</option>
            {supertonicVoices.length > 0 && (
              <optgroup label="Supertonic 3 (NL / EN / AR)">
                {supertonicVoices.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.label}
                  </option>
                ))}
              </optgroup>
            )}
            {voxtreamVoices.length > 0 && (
              <optgroup label="VoXtream3 (80 talen, niet-commercieel)">
                {voxtreamVoices.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.label}
                  </option>
                ))}
              </optgroup>
            )}
            {otherVoices.length > 0 && (
              <optgroup label={status.tts_engine === "macos" ? "macOS-stemmen" : "Piper-stemmen"}>
                {otherVoices.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.label}
                  </option>
                ))}
              </optgroup>
            )}
          </select>
        </label>
        {supertonicAvailable && !supertonicInstalled && (
          <p className="small-text">
            Tip: <b>Supertonic 3</b> geeft 6 natuurlijkere lokale stemmen (vrouw en man) in Nederlands, Engels én Arabisch (één pakket van 129 MB).{" "}
            <button
              className="btn ghost small"
              disabled={!!busy}
              onClick={() => {
                setBusy("supertonic");
                void trackDownload("stem-supertonic-3", "Stemmodel Supertonic 3", "voice", () => backend.voiceInstallVoice("supertonic-f1"))
                  .then(onChanged)
                  .catch((e) => setError(errorText(e)))
                  .finally(() => setBusy(null));
              }}
            >
              <Download size={14} aria-hidden /> {busy === "supertonic" ? "Bezig…" : "Supertonic 3 downloaden (129 MB)"}
            </button>
            {busy === "supertonic" && <VoiceDownloadBar />}
          </p>
        )}
        {voxtreamAvailable && !voxtreamInstalled && (
          <p className="small-text">
            Ook mogelijk: <b>VoXtream3</b>, een stem die 80 talen spreekt (Nederlandse vrouw en man). Licentie CC BY-NC 4.0: alleen voor niet-commercieel gebruik. Het
            installeren duurt lang (ongeveer 3 GB, Python 3.10 tot en met 3.13 nodig) en VoXtream3 is op de processor trager dan Supertonic 3.{" "}
            <button
              className="btn ghost small"
              disabled={!!busy}
              onClick={() => {
                setBusy("voxtream");
                void trackDownload("stem-voxtream3", "Stemmodel VoXtream3", "voice", () => backend.voiceInstallVoice("voxtream3-nl-vrouw"))
                  .then(onChanged)
                  .catch((e) => setError(errorText(e)))
                  .finally(() => setBusy(null));
              }}
            >
              <Download size={14} aria-hidden /> {busy === "voxtream" ? "Bezig…" : "VoXtream3 installeren (± 3 GB, niet-commercieel)"}
            </button>
            {busy === "voxtream" && <VoiceDownloadBar />}
          </p>
        )}
        <label>
          <input
            type="radio"
            name="tts"
            checked={settings.voice_tts_provider === "elevenlabs"}
            disabled={!!busy || !elevenReady}
            onChange={() => void save({ voice_tts_provider: "elevenlabs" })}
          />{" "}
          <b>ElevenLabs</b> (betaald, optioneel)
          <small>Natuurlijker stem via internet. Alleen met jouw sleutel en bevestiging; boven je maandgrens leest Piper voor.</small>
          {!elevenReady && elevenMissing.length > 0 && (
            <small className="voice-eleven-todo" role="note">
              Nog nodig om ElevenLabs te kiezen: {elevenMissing.join(", ")}.
            </small>
          )}
        </label>
        <div className="voice-eleven">
          <label>
            Stem-ID
            <input value={voiceId} onChange={(e) => setVoiceId(e.target.value.trim())} placeholder="[stem-ID uit je ElevenLabs-account]" aria-label="ElevenLabs stem-ID" />
          </label>
          <label>
            Maandgrens (tekens)
            <input type="number" min={0} max={1000000} value={limit} onChange={(e) => setLimit(e.target.value)} aria-label="ElevenLabs maandgrens in tekens" />
          </label>
          <label className="voice-eleven-ok">
            <input type="checkbox" checked={settings.elevenlabs_ok} disabled={!!busy} onChange={(e) => void save({ elevenlabs_ok: e.target.checked, ...(e.target.checked ? {} : { voice_tts_provider: "lokaal" }) })} />{" "}
            Ik begrijp dat ElevenLabs per teken geld kost. ARNET stopt bij de maandgrens en gebruikt dan Piper.
          </label>
          <button className="btn small" disabled={!!busy} onClick={() => void save({ elevenlabs_voice_id: voiceId, elevenlabs_max_chars: Math.max(0, Math.min(1_000_000, Number(limit) || 0)) })}>
            Stem-ID en grens opslaan
          </button>
          {/* Sleutel (B183): hier invullen; gaat alleen naar de keyring van deze computer, nooit in een bestand of het logboek. */}
          {keySlot && <SecretField status={keySlot} onChanged={() => setKeyRev((n) => n + 1)} />}
          <small>
            Sleutel: {hasKey === null ? "onbekend" : hasKey ? "staat in de keyring" : "nog niet ingesteld (hierboven invullen)"}
            {usage && ` · deze maand ${usage.chars.toLocaleString("nl-NL")} van ${settings.elevenlabs_max_chars.toLocaleString("nl-NL")} tekens`}
          </small>
        </div>
      </fieldset>
      {error && (
        <p className="error-text small-text" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
