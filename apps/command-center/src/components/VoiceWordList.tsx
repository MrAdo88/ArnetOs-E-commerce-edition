import { useCallback, useEffect, useState } from "react";
import { Download, Plus, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { trackDownload } from "../lib/downloads";
import type { VoiceWords } from "../lib/types";

/**
 * Eigen woorden voor de spraakherkenning (B371): namen die ARIA beter moet verstaan. ARNET neemt zelf ook de
 * bedrijfsnaam, best verkopende producten en relaties mee; hier voegt de gebruiker eigen woorden toe.
 */
export function VoiceWordList() {
  const { backend } = useApp();
  const [data, setData] = useState<VoiceWords | null>(null);
  const [word, setWord] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = useCallback(() => {
    backend
      .voiceWords()
      .then(setData)
      .catch((e) => setError(errorText(e)));
  }, [backend]);
  useEffect(load, [load]);
  const run = (key: string, f: () => Promise<VoiceWords | void>) => {
    setBusy(key);
    setError(null);
    void f()
      .then((d) => (d ? setData(d) : load()))
      .catch((e) => setError(errorText(e)))
      .finally(() => setBusy(null));
  };
  if (!data) return error ? <p className="error-text">{error}</p> : null;
  return (
    <div className="voice-words" role="group" aria-label="Eigen woorden">
      <p className="small-text">
        Namen die ARIA goed moet verstaan: producten, merken, klanten of leveranciers. ARNET neemt zelf ook je bedrijfsnaam, je best verkopende producten en je relaties mee
        (hooguit 50 woorden per vraag). Alles blijft op deze computer.
      </p>
      <form
        className="row"
        onSubmit={(e) => {
          e.preventDefault();
          if (word.trim()) run("add", () => backend.voiceWordsAdd(word).then((d) => (setWord(""), d)));
        }}
      >
        <label className="grow">
          Nieuw woord
          <input value={word} maxLength={60} onChange={(e) => setWord(e.target.value)} placeholder="bijv. Lumora lamp" />
        </label>
        <button className="btn small" type="submit" disabled={!!busy || !word.trim()}>
          <Plus size={14} aria-hidden /> Toevoegen
        </button>
      </form>
      {data.own.length === 0 ? (
        <p className="muted small-text">Nog geen eigen woorden.</p>
      ) : (
        <ul className="voice-word-list" aria-label="Jouw woorden">
          {data.own.map((w) => (
            <li key={w}>
              {w}{" "}
              <button className="btn ghost small" aria-label={`${w} verwijderen`} disabled={!!busy} onClick={() => run(`rm-${w}`, () => backend.voiceWordsRemove(w))}>
                <Trash2 size={14} aria-hidden />
              </button>
            </li>
          ))}
        </ul>
      )}
      <label>
        <input
          type="checkbox"
          checked={data.relaties}
          disabled={!!busy}
          onChange={(e) => run("opt", () => backend.voiceWordsOptions(data.whisper_hint, e.target.checked))}
        />{" "}
        Namen van klanten en leveranciers meenemen
      </label>
      <label>
        <input
          type="checkbox"
          checked={data.whisper_hint}
          disabled={!!busy}
          onChange={(e) => run("opt", () => backend.voiceWordsOptions(e.target.checked, data.relaties))}
        />{" "}
        Woordenlijst meegeven aan Whisper (en aan online herkenning)
        <small>
          {" "}
          Alleen bij vragen van 3 seconden of langer, en als er eigen woorden of producten zijn. Namen worden daardoor beter verstaan; gewone korte zinnen soms iets
          slechter (gemeten). Parakeet gebruikt de lijst altijd, zonder dat nadeel. Let op: tijdens het verstaan staat de lijst in de opdrachtregel van het
          spraakprogramma, zichtbaar voor andere gebruikers op deze computer.
        </small>
      </label>
      <p className="muted small-text" aria-label="Woorden bij de volgende vraag">
        Bij de volgende vraag gaan mee: {data.used.length ? data.used.join(", ") : "geen"}.
      </p>
      {data.parakeet_installed && !data.parakeet_ready && (
        <p className="small-text">
          Parakeet kan deze woorden ook gebruiken met een klein extra bestand.{" "}
          <button
            className="btn ghost small"
            disabled={!!busy}
            onClick={() => run("tok", () => trackDownload("stt-woorden", "Eigen woorden voor Parakeet", "voice", () => backend.voiceInstallStt("parakeet-woorden")))}
          >
            <Download size={14} aria-hidden /> {busy === "tok" ? "Bezig…" : `Downloaden (${Math.max(1, Math.round(data.tokenizer_size / 1_000_000))} MB)`}
          </button>
        </p>
      )}
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
