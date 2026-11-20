import { useEffect, useState } from "react";
import { Download } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { trackDownload } from "../lib/downloads";
import { VoiceDownloadBar } from "./VoiceDownloadBar";
import type { ElevenUsage, SecretStatus, Settings, SpeechStatus } from "../lib/types";
import { SecretField } from "../pages/SettingsPage";

type Patch = Partial<Pick<Settings, "voice_stt_mode" | "voice_stt_model" | "voice_tts_provider" | "elevenlabs_ok" | "elevenlabs_voice_id" | "elevenlabs_max_chars" | "voice_stt_gpu">>;

/** Stemprofielen (B177). "Snel cloud" kan alleen als ElevenLabs al bevestigd, met sleutel en stem. */
const PROFILES: { id: string; label: string; uitleg: string; patch: Patch }[] = [
  { id: "lokaal", label: "Gratis lokaal", uitleg: "Snelst: base + Piper. Alles op deze computer.", patch: { voice_stt_mode: "snel", voice_stt_model: "base", voice_tts_provider: "lokaal" } },
  { id: "gebalanceerd", label: "Gebalanceerd", uitleg: "small (beter Nederlands) + Piper. Gratis, lokaal.", patch: { voice_stt_mode: "snel", voice_stt_model: "", voice_tts_provider: "lokaal" } },
  { id: "cloud", label: "Snel cloud", uitleg: "Verstaan lokaal, stem via ElevenLabs (betaald, binnen je maandgrens).", patch: { voice_stt_mode: "snel", voice_stt_model: "", voice_tts_provider: "elevenlabs" } },
];

function profileOf(s: Settings): string {
  const p = PROFILES.find((x) => Object.entries(x.patch).every(([k, v]) => (s as unknown as Record<string, unknown>)[k] === v));
  return p?.id ?? "eigen";
}

// Snelheid van gesprekken (B177): snel of nauwkeurig verstaan, en eventueel een vast taalmodel.
// De uitleg noemt alleen wat echt gemeten is (pc met 4 kernen, 10 Nederlandse vragen).

export function VoiceSpeed({ status, onChanged }: { status: SpeechStatus; onChanged: () => void }) {
  const { backend, settings, reloadSettings } = useApp();
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [hasKey, setHasKey] = useState<boolean | null>(null);
  const [keySlot, setKeySlot] = useState<SecretStatus | null>(null);
  const [keyRev, setKeyRev] = useState(0);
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
      })
      .catch(() => setHasKey(null));
    backend
      .elevenlabsUsage()
      .then(setUsage)
      .catch(() => setUsage(null));
  }, [backend, settings?.revision, keyRev]);
  if (!settings) return null;
  const installed = status.stt_models.filter((m) => m.installed);
  const small = status.stt_models.find((m) => m.id === "small");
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
              disabled={!!busy || (p.id === "cloud" && !elevenReady)}
              title={p.id === "cloud" && !elevenReady ? "Stel eerst ElevenLabs hieronder in (bevestiging, sleutel en stem)" : p.uitleg}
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
        Taalmodel
        <select value={settings.voice_stt_model ?? ""} disabled={!!busy} onChange={(e) => void save({ voice_stt_model: e.target.value })} aria-label="Taalmodel voor spraak">
          <option value="">Automatisch (bij de keuze hierboven)</option>
          {installed.map((m) => (
            <option key={m.id} value={m.id}>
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
          <input type="radio" name="tts" checked={settings.voice_tts_provider !== "elevenlabs"} disabled={!!busy} onChange={() => void save({ voice_tts_provider: "lokaal" })} /> <b>Lokaal</b> (Piper of
          Mac-stem, gratis)
          <small>Gemeten: een zin in 0,1 s zodra de stem geladen is.</small>
        </label>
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
