import { useCallback, useEffect, useRef, useState } from "react";
import { VoiceSpeed } from "../components/VoiceSpeed";
import { VoiceWordList } from "../components/VoiceWordList";
import { trackDownload } from "../lib/downloads";
import { VoiceDownloadBar } from "../components/VoiceDownloadBar";
import { ChevronDown, Download, FolderOpen, Play, Save, ShieldCheck, Square, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { Agent, SpeechStatus, Weergave } from "../lib/types";
import { fromBase64, listMicrophones, MicError, micChoice, micHelp, playWav, QUIET_PEAK, setMicChoice, SILENT, startRecording, type Levels, type Microphone, type Playback } from "../lib/voice";
import { VoiceVisualizer } from "../components/VoiceVisualizer";
import { VoiceSetup } from "../components/VoicePanel";
import { MoreInfo } from "../components/MoreInfo";
import { hasOwnEngine, localEngineName } from "../lib/localVoices";

const MB = (b: number) => `${Math.round(b / 1_000_000)} MB`;
const MAX_VOICEOVER = 5000;

/** Speelt een tekst af met een stem; één afspeler tegelijk, met de meter op het echte geluid. */
function usePreview() {
  const { backend } = useApp();
  const [levels, setLevels] = useState<Levels>(SILENT);
  const [playing, setPlaying] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const cur = useRef<Playback | null>(null);
  useEffect(() => () => cur.current?.stop(), []);
  const stop = () => {
    cur.current?.stop();
    cur.current = null;
    setPlaying(null);
  };
  const play = async (key: string, text: string, voice: string, speed: number) => {
    stop();
    setError(null);
    setPlaying(key);
    try {
      const b64 = await backend.voiceSpeak(text, voice, speed);
      cur.current = await playWav(fromBase64(b64), setLevels);
      await cur.current.done;
    } catch (e) {
      setError(errorText(e));
    } finally {
      cur.current = null;
      setPlaying((p) => (p === key ? null : p));
    }
  };
  return { levels, playing, error, play, stop };
}

const TEST_SECONDS = 4;

/** Microfoon kiezen en testen (B94): laat zien welke microfoon ARNET echt gebruikt en hoe hard het binnenkomt. */
function MicrophoneCard() {
  const [mics, setMics] = useState<Microphone[]>([]);
  const [choice, setChoice] = useState(micChoice());
  const [levels, setLevels] = useState<Levels>(SILENT);
  const [testing, setTesting] = useState(false);
  const [result, setResult] = useState<{ ok: boolean; text: string } | null>(null);
  useEffect(() => {
    void listMicrophones().then(setMics);
  }, []);
  const choose = (id: string) => {
    setChoice(id);
    setMicChoice(id);
    setResult(null);
  };
  const test = async () => {
    setResult(null);
    setTesting(true);
    try {
      const rec = await startRecording(setLevels, choice);
      await new Promise((r) => setTimeout(r, TEST_SECONDS * 1000));
      const peak = rec.peak();
      const name = rec.label() || "de standaardmicrofoon";
      rec.cancel();
      const pct = Math.round(peak * 100);
      setResult(
        peak < QUIET_PEAK
          ? { ok: false, text: `Via "${name}" kwam (bijna) niets binnen (${pct}%). Kies hierboven een andere microfoon. ${micHelp()}` }
          : peak < QUIET_PEAK * 4
            ? { ok: true, text: `Via "${name}" komt geluid binnen, maar zacht (${pct}%). ARNET versterkt het; praat iets dichter bij de microfoon.` }
            : { ok: true, text: `Via "${name}" komt je stem goed binnen (${pct}%). Praten werkt.` },
      );
      setMics(await listMicrophones());
    } catch (e) {
      setResult({ ok: false, text: e instanceof MicError ? `${e.message}. ${micHelp()}` : errorText(e) });
    } finally {
      setTesting(false);
      setLevels(SILENT);
    }
  };
  return (
    <section className="card panel" aria-labelledby="vs-mic">
      <details className="fold">
        <summary className="fold-sum">
      <h2 id="vs-mic">Microfoon</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <div className="form-grid">
        <label className="field">
          <span>Welke microfoon</span>
          <select aria-label="Welke microfoon" value={choice} onChange={(e) => choose(e.target.value)}>
            <option value="">Standaardmicrofoon van de computer</option>
            {mics.map((m) => (
              <option key={m.id} value={m.id}>
                {m.label}
              </option>
            ))}
          </select>
        </label>
        <div>
          <button className="btn small" onClick={() => void test()} disabled={testing}>
            {testing ? `Praat nu… (${TEST_SECONDS} seconden)` : "Microfoon testen"}
          </button>
        </div>
      </div>
      {testing && <VoiceVisualizer levels={levels} state="luistert" label="Microfoontest" />}
      {result && (
        <p className={result.ok ? "ok-text" : "error-text"} role="status">
          {result.text}
        </p>
      )}
      <p className="muted small-text">De test neemt {TEST_SECONDS} seconden op, alleen om de sterkte te meten; er wordt niets bewaard of omgezet.</p>
      </details>
    </section>
  );
}

/**
 * Voice Studio (B83, fase D): praten met je agents, de spraakmodellen beheren, een eigen stem en
 * tempo per agent, en voice-overs maken. Alles lokaal en gratis; geen betaalde stemdienst en geen
 * nagemaakte stemmen van echte personen.
 */
export function VoiceStudio() {
  const { backend, weergave, setWeergave, navigate } = useApp();
  const [status, setStatus] = useState<SpeechStatus | null>(null);
  const [agents, setAgents] = useState<Agent[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const preview = usePreview();
  const [text, setText] = useState("");
  const [overVoice, setOverVoice] = useState(weergave.voice_id);
  const [overSpeed, setOverSpeed] = useState(weergave.voice_speed);
  const [saved, setSaved] = useState<string | null>(null);
  const [customId, setCustomId] = useState("");
  const [customOnnxUrl, setCustomOnnxUrl] = useState("");
  const [customJsonUrl, setCustomJsonUrl] = useState("");
  const [customAdded, setCustomAdded] = useState<string | null>(null);

  const refresh = useCallback(() => {
    backend
      .voiceStatus()
      .then(setStatus)
      .catch((e) => setError(errorText(e)));
  }, [backend]);
  useEffect(() => {
    refresh();
    backend
      .listAgents()
      .then(setAgents)
      .catch(() => setAgents([]));
  }, [backend, refresh]);

  const run = async (key: string, f: () => Promise<void>) => {
    setBusy(key);
    setError(null);
    try {
      await f();
      refresh();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(null);
    }
  };

  const installed = status?.voices.filter((v) => v.installed) ?? [];
  const setProfile = (id: string, patch: Partial<{ voice_id: string; speed: number }>) => {
    const cur = weergave.voice_profiles?.[id] ?? { voice_id: "", speed: weergave.voice_speed };
    const next: Weergave["voice_profiles"] = { ...weergave.voice_profiles, [id]: { ...cur, ...patch } };
    setWeergave({ voice_profiles: next });
  };
  const resetProfile = (id: string) => {
    const next = { ...weergave.voice_profiles };
    delete next[id];
    setWeergave({ voice_profiles: next });
  };
  const people = [{ id: "aria", name: weergave.assistant_name, role: "Je assistent, met het hele team" }, ...agents.map((a) => ({ id: a.id, name: a.name, role: a.role }))];

  const voiceSelect = (value: string, onChange: (v: string) => void, label: string, emptyLabel = "Standaardstem") => (
    <select aria-label={label} value={value} onChange={(e) => onChange(e.target.value)} disabled={!installed.length}>
      <option value="">{emptyLabel}</option>
      {installed.map((v) => (
        <option key={v.id} value={v.id}>
          {v.label}
        </option>
      ))}
    </select>
  );

  return (
    <div className="stack voice-studio">
      <p className="muted">Praat met ARIA en je agents, laat antwoorden voorlezen en maak voice-overs. Alles gebeurt op deze computer en is gratis.</p>
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}

      <section className="card panel" aria-labelledby="vs-praten">
        <details className="fold" open>
          <summary className="fold-sum">
        <h2 id="vs-praten">Praten</h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
        <p>
          Houd in de rechterbalk <b>"Houd in om te praten"</b> ingedrukt (of de spatiebalk op die knop), praat, en laat los. Je vraag gaat naar ARIA of naar de agent die je
          daar open hebt. Is voorlezen aan, dan hoor je het antwoord.
        </p>
        <div className="form-grid">
          <label className="field">
            <span>Taal van wat je zegt</span>
            <select value={weergave.voice_lang} onChange={(e) => setWeergave({ voice_lang: e.target.value as Weergave["voice_lang"] })}>
              <option value="auto">Automatisch (taal van ARNET, anders Nederlands)</option>
              <option value="nl">Nederlands</option>
              <option value="en">Engels</option>
              <option value="ar">Arabisch</option>
            </select>
          </label>
          <label className="toggle">
            <input type="checkbox" checked={weergave.voice_reply} onChange={(e) => setWeergave({ voice_reply: e.target.checked })} />
            <span>Antwoorden voorlezen na een gesproken vraag</span>
          </label>
          <label className="toggle">
            <input type="checkbox" checked={!!weergave.voice_barge_in} onChange={(e) => setWeergave({ voice_barge_in: e.target.checked })} />
            <span>Onderbreken met je stem: praat door ARIA heen en ze stopt meteen</span>
          </label>
        </div>
        <MoreInfo summary="De microfoon luistert alleen als jij hem gebruikt; er wordt niets bewaard.">
          <p className="muted small-text">
            De microfoon staat aan zolang je de knop ingedrukt houdt, of als je "Hey ARIA" aanzet. Zet je onderbreken met je stem aan, dan luistert de microfoon ook mee terwijl ARIA
            antwoordt (je ziet dan "Microfoon luistert mee"). De echo-onderdrukking van de webweergave staat dan aan, en ARIA leert hoeveel van haar eigen stem de microfoon terug
            hoort; pas als jij duidelijk harder praat dan die echo, stopt ze. Meldt de webweergave dat haar echo-onderdrukking aan staat (gemeld, niet gemeten) en is de spraakdetectie
            gedownload, dan luistert ook de spraakdetectie mee; dan kan ARIA ook stoppen als je niet harder praat dan haar echo. Op Linux staat dat nog uit. Wat er bij jou gebeurt, staat bij Stemprestaties onder "Onderbreken". Echo-onderdrukking per
            systeem: Windows (WebView2) heeft die van Chromium; op de Mac (WebKit) staat ze volgens Apple standaard aan; bij Linux (WebKitGTK) is het onzeker. Met een koptelefoon
            werkt dit het best. Er wordt niets bewaard. Voor Nederlands en Engels werken zowel
            Parakeet TDT v3 als Whisper; voor Arabisch verstaan kiest ARNET Whisper, en met Supertonic 3 kun je ook Arabisch lokaal laten voorlezen.
          </p>
        </MoreInfo>
        <button className="btn small" onClick={() => setWeergave({ rail_collapsed: false })}>
          Rechterbalk openen
        </button>
        </details>
      </section>

      <MicrophoneCard />

      <section className="card panel" aria-labelledby="vs-modellen">
        <details className="fold">
          <summary className="fold-sum">
        <h2 id="vs-modellen">Spraakmodellen</h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
        {!status ? (
          <p className="muted">Laden…</p>
        ) : (
          <>
            <VoiceSetup status={status} onChanged={refresh} />
            <div className="table-scroll"><table className="log-table">
              <caption className="sr-only">Wat er op deze computer staat</caption>
              <thead>
                <tr>
                  <th>Onderdeel</th>
                  <th>Waar</th>
                  <th>Kosten</th>
                  <th>Grootte</th>
                  <th>Stand</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {status.stt_models.map((m) => {
                  const isParakeet = m.id === "parakeet";
                  const canDownload = isParakeet || status.stt_program;
                  return (
                    <tr key={m.id}>
                      <td>Spraakherkenning · {m.label}</td>
                      <td>{isParakeet ? "Lokaal (Sherpa-ONNX)" : "Lokaal (Whisper)"}</td>
                      <td>gratis</td>
                      <td>{MB(m.size)}</td>
                      <td>{m.installed ? "geïnstalleerd" : canDownload ? "niet gedownload" : "programma ontbreekt"}</td>
                      <td>
                        {!m.installed && canDownload && (
                          <button
                            className="btn ghost small"
                            disabled={!!busy}
                            onClick={() =>
                              void run(`stt-${m.id}`, () =>
                                trackDownload(`stt-${m.id}`, isParakeet ? "Spraakherkenning Parakeet TDT v3" : `Spraakherkenning Whisper (${m.id})`, "voice", () => backend.voiceInstallStt(m.id)),
                              )
                            }
                          >
                            <Download size={14} aria-hidden /> {busy === `stt-${m.id}` ? "Bezig…" : "Downloaden"}
                          </button>
                        )}
                        {busy === `stt-${m.id}` && <VoiceDownloadBar />}
                      </td>
                    </tr>
                  );
                })}
                {status.voices.map((v) => {
                  const ownEngine = hasOwnEngine(v.id);
                  const canManage = ownEngine || status.tts_engine === "piper";
                  const canDownload = ownEngine || status.tts_engine_installed;
                  return (
                    <tr key={v.id}>
                      <td>
                        Stem · {v.label}
                        <br />
                        <small className="muted">Licentie: {v.license}</small>
                      </td>
                      <td>{`Lokaal (${localEngineName(v.id, status.tts_engine)})`}</td>
                      <td>gratis</td>
                      <td>{v.size ? MB(v.size) : "ingebouwd"}</td>
                      <td>{v.installed ? "geïnstalleerd" : "niet gedownload"}</td>
                      <td>
                        {canManage &&
                          (v.installed ? (
                            <button className="btn ghost small" disabled={!!busy} onClick={() => void run(`rm-${v.id}`, () => backend.voiceRemoveVoice(v.id))} aria-label={`${v.label} verwijderen`}>
                              <Trash2 size={14} aria-hidden /> Verwijderen
                            </button>
                          ) : (
                            <button
                              className="btn ghost small"
                              disabled={!!busy || !canDownload}
                              onClick={() => void run(`v-${v.id}`, () => trackDownload(`stem-${v.id}`, `Stem ${v.label}`, "voice", () => backend.voiceInstallVoice(v.id)))}
                              title={canDownload ? undefined : "Download eerst de stemmotor"}
                            >
                              <Download size={14} aria-hidden /> {busy === `v-${v.id}` ? "Bezig…" : "Downloaden"}
                            </button>
                          ))}
                        {busy === `v-${v.id}` && <VoiceDownloadBar />}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table></div>
            {status.tts_engine === "piper" && (
              <details className="mk-adv">
                <summary>Eigen Piper-stem toevoegen (bijv. van piperhub.org of Hugging Face)</summary>
                <div className="stack" style={{ marginTop: "0.75rem" }}>
                  <p className="muted small-text">
                    Wil je nog meer Piper-stemmen? Plak de directe <code>https://</code>-link naar een <code>.onnx</code>-bestand van{" "}
                    <b>piperhub.org</b>, <b>huggingface.co</b> of <b>github.com</b>. Het bijbehorende <code>.onnx.json</code>-bestand wordt automatisch afgeleid als je dat veld leeg laat.
                    Je kunt ook zelf een <code>.onnx</code> + <code>.onnx.json</code>-paar in de map <code>piper-stemmen</code> zetten; ARNET herkent die vanzelf.
                  </p>
                  <div className="form-grid">
                    <label className="field">
                      <span>Naam / ID (optioneel)</span>
                      <input
                        type="text"
                        value={customId}
                        onChange={(e) => setCustomId(e.target.value)}
                        placeholder="bijv. mijn-jarvis (leeg = bestandsnaam)"
                      />
                    </label>
                    <label className="field">
                      <span>URL naar .onnx-bestand</span>
                      <input
                        type="url"
                        value={customOnnxUrl}
                        onChange={(e) => setCustomOnnxUrl(e.target.value)}
                        placeholder="https://huggingface.co/.../model.onnx"
                      />
                    </label>
                    <label className="field">
                      <span>URL naar .onnx.json (optioneel)</span>
                      <input
                        type="url"
                        value={customJsonUrl}
                        onChange={(e) => setCustomJsonUrl(e.target.value)}
                        placeholder="leeg = automatisch <onnx-url>.json"
                      />
                    </label>
                  </div>
                  <div className="row-actions">
                    <button
                      className="btn small"
                      disabled={!!busy || !status.tts_engine_installed || !customOnnxUrl.trim()}
                      title={status.tts_engine_installed ? undefined : "Download eerst de stemmotor"}
                      onClick={() =>
                        void run("custom-voice", async () => {
                          setCustomAdded(null);
                          const info = await backend.voiceInstallCustom(customId, customOnnxUrl, customJsonUrl || undefined);
                          setCustomAdded(`Stem "${info.label}" geïnstalleerd en klaar voor gebruik.`);
                          setCustomId("");
                          setCustomOnnxUrl("");
                          setCustomJsonUrl("");
                        })
                      }
                    >
                      <Download size={14} aria-hidden /> {busy === "custom-voice" ? "Downloaden…" : "Eigen Piper-stem downloaden"}
                    </button>
                  </div>
                  {customAdded && (
                    <p className="ok-text" role="status">
                      {customAdded}
                    </p>
                  )}
                </div>
              </details>
            )}
            <MoreInfo summary="Alle stemmen draaien gratis en lokaal op deze computer (meestal 1–3 sec. per antwoord).">
              <p className="muted small-text">
                Online stemdiensten (betaald) zijn niet ingebouwd. ARNET gebruikt nooit vanzelf een betaalde dienst. Snelheid: een kort antwoord inspreken duurt op een gewone
                computer meestal 1 tot 3 seconden; spraakherkenning met het basismodel een paar seconden per zin.
              </p>
            </MoreInfo>
          </>
        )}
        </details>
      </section>

      {status && (
        <section className="card panel" aria-labelledby="vs-snelheid">
          <details className="fold" open>
            <summary className="fold-sum">
          <h2 id="vs-snelheid">Snelheid van gesprekken</h2>
              <ChevronDown size={18} aria-hidden className="fold-chev" />
            </summary>
          <VoiceSpeed status={status} onChanged={refresh} />
          </details>
        </section>
      )}

      {status && (
        <section className="card panel" aria-labelledby="vs-woorden">
          <details className="fold">
            <summary className="fold-sum">
              <h2 id="vs-woorden">Eigen woorden</h2>
              <ChevronDown size={18} aria-hidden className="fold-chev" />
            </summary>
            <VoiceWordList />
          </details>
        </section>
      )}

      <section className="card panel" aria-labelledby="vs-profielen">
        <details className="fold">
          <summary className="fold-sum">
        <h2 id="vs-profielen">Stem per agent</h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
        {!installed.length ? (
          <p className="muted">Download eerst een stem (hierboven) om per agent een stem te kiezen.</p>
        ) : (
          <>
            <div className="form-grid">
              <label className="field">
                <span>Standaardstem</span>
                {voiceSelect(weergave.voice_id, (v) => setWeergave({ voice_id: v }), "Standaardstem", "Automatisch (taal van het antwoord)")}
              </label>
              <label className="field">
                <span>Standaardtempo ({weergave.voice_speed.toFixed(1)}×)</span>
                <input type="range" min={0.5} max={2} step={0.1} value={weergave.voice_speed} onChange={(e) => setWeergave({ voice_speed: Number(e.target.value) })} />
              </label>
            </div>
            <ul className="voice-profiles">
              {people.map((p) => {
                const prof = weergave.voice_profiles?.[p.id];
                const voice = prof?.voice_id || weergave.voice_id;
                const speed = prof?.speed ?? weergave.voice_speed;
                return (
                  <li key={p.id}>
                    <span className="grow">
                      <b>{p.name}</b>
                      <small className="muted">{p.role}</small>
                    </span>
                    {voiceSelect(prof?.voice_id ?? "", (v) => setProfile(p.id, { voice_id: v }), `Stem voor ${p.name}`)}
                    <input
                      type="range"
                      min={0.5}
                      max={2}
                      step={0.1}
                      value={speed}
                      aria-label={`Tempo voor ${p.name}`}
                      onChange={(e) => setProfile(p.id, { speed: Number(e.target.value) })}
                    />
                    <button
                      className="btn ghost small"
                      onClick={() => (preview.playing === p.id ? preview.stop() : void preview.play(p.id, `Hallo, ik ben ${p.name}. Zo klink ik.`, voice, speed))}
                      aria-label={preview.playing === p.id ? "Stoppen" : `Proef ${p.name}`}
                    >
                      {preview.playing === p.id ? <Square size={13} aria-hidden /> : <Play size={13} aria-hidden />}
                    </button>
                    {prof && (
                      <button className="btn ghost small" onClick={() => resetProfile(p.id)} aria-label={`Standaard voor ${p.name}`}>
                        Standaard
                      </button>
                    )}
                  </li>
                );
              })}
            </ul>
          </>
        )}
        </details>
      </section>

      <section className="card panel" aria-labelledby="vs-voiceover">
        <details className="fold">
          <summary className="fold-sum">
        <h2 id="vs-voiceover">Voice-over maken</h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
        <p className="muted small-text">Tekst inspreken voor een video of advertentie. Het geluid wordt bewaard als WAV in je ARNET-videomap.</p>
        <label className="field">
          <span>Tekst ({text.length}/{MAX_VOICEOVER})</span>
          <textarea rows={5} value={text} maxLength={MAX_VOICEOVER} onChange={(e) => setText(e.target.value)} placeholder="Bijv.: Welkom bij onze winkel. Deze week alle zomerjurken met tien procent korting." />
        </label>
        <div className="form-grid">
          <label className="field">
            <span>Stem</span>
            {voiceSelect(overVoice, setOverVoice, "Stem voor de voice-over", "Automatisch")}
          </label>
          <label className="field">
            <span>Tempo ({overSpeed.toFixed(1)}×)</span>
            <input type="range" min={0.5} max={2} step={0.1} value={overSpeed} onChange={(e) => setOverSpeed(Number(e.target.value))} />
          </label>
        </div>
        <div className="voiceover-meter">
          <VoiceVisualizer levels={preview.levels} state={preview.playing === "over" ? "spreekt" : "stil"} label={preview.playing === "over" ? "Stemweergave: speelt af" : "Stemweergave: stil"} />
        </div>
        <div className="row-actions">
          <button
            className="btn small"
            disabled={!text.trim() || !status?.tts_ready}
            onClick={() => (preview.playing === "over" ? preview.stop() : void preview.play("over", text, overVoice, overSpeed))}
          >
            {preview.playing === "over" ? <Square size={14} aria-hidden /> : <Play size={14} aria-hidden />} {preview.playing === "over" ? "Stop" : "Beluisteren"}
          </button>
          <button
            className="btn primary small"
            disabled={!text.trim() || !status?.tts_ready || busy === "save"}
            onClick={() =>
              void run("save", async () => {
                setSaved(await backend.voiceSave(text, overVoice, overSpeed));
              })
            }
          >
            <Save size={14} aria-hidden /> {busy === "save" ? "Bezig…" : "Opslaan als WAV"}
          </button>
          <button className="btn ghost small" onClick={() => void backend.videoOpen(null).catch((e) => setError(errorText(e)))}>
            <FolderOpen size={14} aria-hidden /> Map openen
          </button>
        </div>
        {!status?.tts_ready && status && <p className="muted small-text">Download eerst de stemmotor en een stem (hierboven).</p>}
        {text.length > 1500 && <p className="muted small-text">Beluisteren speelt de eerste 1500 tekens; opslaan neemt de hele tekst.</p>}
        {preview.error && (
          <p className="error-text" role="alert">
            {preview.error}
          </p>
        )}
        {saved && (
          <p className="ok-text" role="status">
            Bewaard: {saved}{" "}
            <button className="link" onClick={() => void backend.videoOpen(saved).catch((e) => setError(errorText(e)))}>
              Openen
            </button>{" "}
            ·{" "}
            <button className="link" onClick={() => navigate("video")}>
              Naar Video
            </button>
          </p>
        )}
        </details>
      </section>

      <section className="card panel" aria-labelledby="vs-veilig">
        <details className="fold">
          <summary className="fold-sum">
        <h2 id="vs-veilig">
          <ShieldCheck size={18} aria-hidden /> Privacy en veiligheid
        </h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
        <ul className="plain-list">
          <li>De microfoon staat alleen aan zolang je de knop ingedrukt houdt; je ziet dan "Microfoon aan".</li>
          <li>Opnames en stemgeluid worden niet bewaard en gaan niet naar internet. Wat je zegt komt als tekst in het gesprek; dat gesprek kun je wissen.</li>
          <li>Alleen stemmen met een vrije licentie (CC0 of publiek domein). ARNET maakt geen nagemaakte stemmen van echte personen.</li>
          <li>Downloads (modellen, stemmotor, stemmen) starten alleen na jouw klik en worden gecontroleerd met een vingerafdruk (SHA-256).</li>
        </ul>
        </details>
      </section>
    </div>
  );
}
