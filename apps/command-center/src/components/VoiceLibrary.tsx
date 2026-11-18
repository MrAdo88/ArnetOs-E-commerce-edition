import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { fromBase64, playWav } from "../lib/voice";
import { createPcmPlayer } from "../lib/pcmPlayer";
import { DEFAULT_LIBRARY_VOICE, DOCUMENTARY_TEST, LIB_PROFILES } from "../lib/voiceLibrary";
import type { Agent, DesignPreview, LibraryVoice, VoiceLibraryOverview, VoiceRoute } from "../lib/types";

/**
 * Voice Library (B178) in Instellingen: acht stemprofielen, per agent een stem, voorbeelden, instellingen.
 * Wie er echt spreekt, komt uit de kern (route per taal). Betaald (ElevenLabs) alleen na een klik met de
 * kosten erbij; anders de gratis lokale stem. Geen vaste of verzonnen voorbeeldaudio.
 */

const LANG: Record<string, string> = { nl: "Nederlands", en: "Engels", ar: "Arabisch" };
const SAMPLE: Record<string, string> = { nl: "Hallo, ik ben je assistent. Waar kan ik je vandaag mee helpen?", en: "Hello, I am your assistant. How can I help you today?", ar: "مرحبا، أنا مساعدك. كيف يمكنني مساعدتك اليوم؟" };

function RouteBadge({ r }: { r: VoiceRoute }) {
  const cls = r.provider === "elevenlabs" ? "via" : r.provider === "lokaal" ? "ok" : "off";
  const label = r.provider === "elevenlabs" ? `ElevenLabs · ${r.model}` : r.provider === "lokaal" ? `Gratis · ${r.voice}` : "Niet beschikbaar";
  return (
    <span className={`sw-st ${cls}`} title={r.reason}>
      {label}
    </span>
  );
}

export function VoiceLibrary() {
  const { backend, weergave, setWeergave } = useApp();
  const [ov, setOv] = useState<VoiceLibraryOverview | null>(null);
  const [agents, setAgents] = useState<Agent[]>([]);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [designs, setDesigns] = useState<{ profile: string; previews: DesignPreview[] } | null>(null);
  const [busy, setBusy] = useState(false);
  const reload = useCallback(() => void backend.voiceLibrary().then(setOv).catch((e) => setNote({ ok: false, text: errorText(e) })), [backend]);
  useEffect(reload, [reload, weergave.voice_library, weergave.voice_default]);
  useEffect(() => void backend.listAgents().then(setAgents).catch(() => setAgents([])), [backend]);

  const cfgOf = (id: string): LibraryVoice => ({ ...DEFAULT_LIBRARY_VOICE, ...(weergave.voice_library?.[id] ?? {}) });
  const setCfg = (id: string, patch: Partial<LibraryVoice>) => setWeergave({ voice_library: { ...weergave.voice_library, [id]: { ...cfgOf(id), ...patch } } });
  const setAgentProfile = (agent: string, library: string) => {
    const cur = weergave.voice_profiles?.[agent] ?? { voice_id: "", speed: weergave.voice_speed };
    setWeergave({ voice_profiles: { ...weergave.voice_profiles, [agent]: { ...cur, library } } });
  };

  /** Voorbeeld: gratis lokaal, of ElevenLabs na bevestiging met het aantal tekens. */
  const preview = async (id: string, lang: string, r: VoiceRoute) => {
    setNote(null);
    const text = id === "voice_01" && lang === "nl" ? DOCUMENTARY_TEST : SAMPLE[lang];
    try {
      if (r.provider === "lokaal") {
        const p = await playWav(fromBase64(await backend.voiceSpeak(text, r.voice, weergave.voice_speed)), () => undefined);
        await p.done;
      } else if (r.provider === "elevenlabs") {
        if (!window.confirm(`Voorbeeld via ElevenLabs: ${[...text].length} tekens van je tegoed (telt mee voor je maandgrens). Doorgaan?`)) return;
        const cfg = cfgOf(id);
        const player = createPcmPlayer(22050, () => undefined);
        await backend.voiceSpeakStream(text, lang, weergave.voice_speed, (b64) => player.push(fromBase64(b64)), {
          voice_id: cfg.elevenlabs_voice_id,
          model: r.model,
          stability: cfg.stability,
          similarity: cfg.similarity,
          style: cfg.style,
        });
        player.end();
        await player.done;
        reload();
      }
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };

  const design = async (id: string, name: string) => {
    if (!window.confirm(`Voice Design bij ElevenLabs voor "${name}" kost tegoed van je ElevenLabs-account (je krijgt een paar voorbeelden). ARNET maakt een eigen stem, geen kopie van een bestaand persoon. Doorgaan?`)) return;
    setBusy(true);
    setNote(null);
    try {
      setDesigns({ profile: id, previews: await backend.voiceDesign(id, id === "voice_01" ? DOCUMENTARY_TEST : "", true) });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="card stack" role="region" aria-label="Voice Library">
      <h2 className="section-title">Voice Library</h2>
      <p className="muted">
        Acht stemmen voor ARIA en je agents. Gratis spreekt de stem op je eigen computer; ElevenLabs (betaald, optioneel) alleen als je dat in Voice Studio aanzet en bevestigt,
        met een eigen sleutel en een maandgrens.
      </p>
      {note && (
        <p className={note.ok ? "cm-ok" : "error-banner"} role={note.ok ? "status" : "alert"}>
          {note.text}
        </p>
      )}
      {ov && (
        <div className="small stack">
          <p>
            <b>ElevenLabs:</b> {ov.elevenlabs_blocked ? `uit — ${ov.elevenlabs_blocked}` : "aan"} · deze maand {ov.month_chars} van {ov.max_chars} tekens · lokale stemmotor:{" "}
            {ov.local_engine === "geen" ? "nog niet geïnstalleerd (Voice Studio)" : ov.local_engine}
          </p>
          {ov.not_supported.map((t) => (
            <p key={t} className="muted">
              {t}
            </p>
          ))}
        </div>
      )}
      <div className="cm-row">
        <span>Standaardstem</span>
        <select aria-label="Standaard stemprofiel" value={weergave.voice_default ?? ""} onChange={(e) => setWeergave({ voice_default: e.target.value })}>
          <option value="">Zoals voorheen (gekozen lokale stem)</option>
          {LIB_PROFILES.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
            </option>
          ))}
        </select>
      </div>
      <div className="sw-scroll">
        <table className="sw-table" aria-label="Stem per agent">
          <thead>
            <tr>
              <th>Agent</th>
              <th>Stem</th>
            </tr>
          </thead>
          <tbody>
            {[{ id: "aria", name: "ARIA" }, ...agents].map((a) => (
              <tr key={a.id}>
                <td className="sw-name">{a.name}</td>
                <td>
                  <select aria-label={`Stem voor ${a.name}`} value={weergave.voice_profiles?.[a.id]?.library ?? ""} onChange={(e) => setAgentProfile(a.id, e.target.value)}>
                    <option value="">Standaard</option>
                    {LIB_PROFILES.map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.name}
                      </option>
                    ))}
                  </select>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {!ov && <p className="muted">Laden…</p>}
      <ul className="cm-list">
        {ov?.profiles.map(({ profile: p, routes, rights, design_prompt }) => {
          const cfg = cfgOf(p.id);
          const model = ov.models.find((m) => m.id === (cfg.model || p.model));
          return (
            <li key={p.id} className="cm-item" aria-label={p.name}>
              <div className="cm-item-head">
                <b>{p.name}</b>
                <span className="muted small">
                  {p.character} · {p.id}
                </span>
              </div>
              <div className="sw-scroll">
                <table className="sw-table" aria-label={`Talen van ${p.name}`}>
                  <tbody>
                    {routes.map(([lang, r]) => (
                      <tr key={lang}>
                        <td>{LANG[lang]}</td>
                        <td>
                          <RouteBadge r={r} />
                        </td>
                        <td className="small muted">{r.reason}</td>
                        <td>
                          <button className="btn small ghost" disabled={r.provider === "geen"} onClick={() => preview(p.id, lang, r)} aria-label={`Voorbeeld ${p.name} ${LANG[lang]}`}>
                            {r.provider === "elevenlabs" ? "Voorbeeld (betaald)" : "Voorbeeld"}
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <details>
                <summary className="small">Instellingen</summary>
                <div className="stack small">
                  <label className="cm-row">
                    <span>ElevenLabs-stem-ID</span>
                    <input type="text" aria-label={`ElevenLabs-stem-ID voor ${p.name}`} value={cfg.elevenlabs_voice_id} placeholder="bijv. uit je ElevenLabs-account" onChange={(e) => setCfg(p.id, { elevenlabs_voice_id: e.target.value.trim() })} />
                  </label>
                  <label className="cm-row">
                    <span>Model</span>
                    <select aria-label={`Model voor ${p.name}`} value={cfg.model || p.model} onChange={(e) => setCfg(p.id, { model: e.target.value })}>
                      {ov.models.map((m) => (
                        <option key={m.id} value={m.id}>
                          {m.name}
                          {m.realtime ? " (gesprekken)" : ""}
                        </option>
                      ))}
                    </select>
                  </label>
                  {model && <p className="muted">{model.note}</p>}
                  {(
                    [
                      ["stability", "Stability (stabiliteit)"],
                      ["similarity", "Similarity (gelijkenis)"],
                      ["style", "Expressiviteit (style; boven 0 iets trager)"],
                    ] as const
                  ).map(([k, label]) => (
                    <label key={k} className="cm-row">
                      <span>{label}</span>
                      <input type="range" min={0} max={1} step={0.05} aria-label={`${label} voor ${p.name}`} value={cfg[k]} onChange={(e) => setCfg(p.id, { [k]: Number(e.target.value) })} />
                      <span>{cfg[k].toFixed(2)}</span>
                    </label>
                  ))}
                  <p className="muted">Deze drie gelden alleen voor ElevenLabs. Spreeksnelheid stel je per agent in Voice Studio in. Toonhoogte: niet ondersteund.</p>
                  <p className="muted">Rechten: {rights}</p>
                  <details>
                    <summary>Ontwerpbeschrijving (Voice Design)</summary>
                    <p className="muted">{design_prompt}</p>
                  </details>
                  <div className="row">
                    <button className="btn small ghost" disabled={busy || !!ov.elevenlabs_blocked} onClick={() => design(p.id, p.name)}>
                      Ontwerp met ElevenLabs (betaald)
                    </button>
                    {ov.elevenlabs_blocked && <span className="muted">Kan nu niet: {ov.elevenlabs_blocked}</span>}
                  </div>
                </div>
              </details>
              {designs?.profile === p.id && (
                <div className="stack small" role="group" aria-label={`Ontwerpen voor ${p.name}`}>
                  {designs.previews.map((d, i) => (
                    <div key={d.generated_voice_id} className="row">
                      <span>Ontwerp {i + 1}</span>
                      <audio controls src={`data:${d.media_type};base64,${d.audio_base64}`} />
                      <button
                        className="btn small"
                        onClick={async () => {
                          try {
                            await backend.voiceDesignSave(p.id, d.generated_voice_id);
                            setDesigns(null);
                            setNote({ ok: true, text: `Stem bewaard in je ElevenLabs-account en gekoppeld aan ${p.name}.` });
                            reload();
                          } catch (e) {
                            setNote({ ok: false, text: errorText(e) });
                          }
                        }}
                      >
                        Kies deze
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </li>
          );
        })}
      </ul>
      <p className="muted small">De mond van de avatar volgt het echte geluid van elke stem (ook ElevenLabs). Onderbreken met de praatknop stopt ook een lopende ElevenLabs-stem.</p>
    </section>
  );
}
