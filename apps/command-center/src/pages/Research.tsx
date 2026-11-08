import { useState } from "react";
import { BookOpen } from "lucide-react";
import { PublicKnowledgePanel } from "../components/PublicKnowledgePanel";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { FlashCard, ResearchAnswer, ResearchSource } from "../lib/types";

// Bronnen zoeken (K7, docs/KOPPELINGEN.md): OpenAlex, Crossref en arXiv, gratis en zonder sleutel.
// Bewaren als BibTeX (Zotero), een antwoord met bronvermelding en flashcards voor Anki.

const ORIGINS: [string, string][] = [
  ["openalex", "OpenAlex"],
  ["crossref", "Crossref"],
  ["arxiv", "arXiv"],
];
const ORIGIN_NAME: Record<string, string> = Object.fromEntries(ORIGINS);

type Note = { ok: boolean; text: string } | null;

function Cards() {
  const { backend } = useApp();
  const [text, setText] = useState("");
  const [cards, setCards] = useState<FlashCard[]>([]);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<Note>(null);
  const act = async (f: () => Promise<void>) => {
    setBusy(true);
    setNote(null);
    try {
      await f();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="card stack" role="region" aria-label="Flashcards">
      <div className="card-label">Flashcards voor Anki</div>
      <textarea aria-label="Lesstof voor flashcards" rows={4} placeholder="Plak hier lesstof of een samenvatting (minstens 50 tekens)" value={text} onChange={(e) => setText(e.target.value)} />
      <div className="row">
        <button className="btn" disabled={busy} onClick={() => void act(async () => setCards(await backend.researchCards(text)))}>
          {busy ? "Bezig…" : "Maak flashcards"}
        </button>
        {cards.length > 0 && (
          <button
            className="btn ghost"
            disabled={busy}
            onClick={() =>
              void act(async () => {
                const r = await backend.researchSaveAnki(cards);
                setNote({ ok: true, text: `${cards.length} kaart(en) bewaard: ${r.path.split(/[\\/]/).pop()} in Lessen/Hand-outs. In Anki: Bestand → Importeren.` });
              })
            }
          >
            Bewaar voor Anki
          </button>
        )}
      </div>
      {cards.length > 0 && (
        <table className="log-table">
          <tbody>
            {cards.map((c, i) => (
              <tr key={i}>
                <td>{c.front}</td>
                <td className="muted">{c.back}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
    </div>
  );
}

export function Research() {
  const { backend } = useApp();
  const [query, setQuery] = useState("");
  const [origins, setOrigins] = useState<string[]>(["openalex", "crossref", "arxiv"]);
  const [sources, setSources] = useState<ResearchSource[]>([]);
  const [chosen, setChosen] = useState<boolean[]>([]);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [question, setQuestion] = useState("");
  const [answer, setAnswer] = useState<ResearchAnswer | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<Note>(null);
  const picked = sources.filter((_, i) => chosen[i]);

  const act = async (key: string, f: () => Promise<void>) => {
    setBusy(key);
    setNote(null);
    try {
      await f();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  const search = () =>
    act("zoek", async () => {
      const r = await backend.researchSearch(query, origins);
      setSources(r.sources);
      setChosen(r.sources.map(() => true));
      setWarnings(r.warnings);
      setAnswer(null);
      if (!r.sources.length) setNote({ ok: false, text: "Niets gevonden. Probeer andere woorden (Engels vindt vaak meer)." });
    });

  return (
    <section>
      <h2 className="section-title">
        <BookOpen size={18} aria-hidden /> Bronnen zoeken
      </h2>
      <PublicKnowledgePanel />
      <div className="grid two">
        <div className="card stack" role="region" aria-label="Bronnen">
          <p className="muted">Wetenschappelijke artikelen uit OpenAlex, Crossref en arXiv: gratis, zonder account. ARNET leest alleen.</p>
          <div className="row">
            <input aria-label="Zoekwoorden" placeholder="bijv. fotosynthese of photosynthesis" value={query} onChange={(e) => setQuery(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void search()} />
            <button className="btn primary" disabled={busy !== null} onClick={() => void search()}>
              {busy === "zoek" ? "Zoeken…" : "Zoeken"}
            </button>
          </div>
          <div className="row" role="group" aria-label="Bronnen om te doorzoeken">
            {ORIGINS.map(([id, name]) => (
              <label key={id} className="row">
                <input type="checkbox" checked={origins.includes(id)} onChange={() => setOrigins((o) => (o.includes(id) ? o.filter((x) => x !== id) : [...o, id]))} /> {name}
              </label>
            ))}
          </div>
          {warnings.map((w) => (
            <p key={w} className="muted" role="note">
              Niet meegedaan: {w}
            </p>
          ))}
          {sources.length > 0 && (
            <>
              <ol className="stack">
                {sources.map((s, i) => (
                  <li key={`${s.origin}-${i}`}>
                    <label className="row">
                      <input type="checkbox" aria-label={`Gebruik ${s.title}`} checked={chosen[i] ?? false} onChange={() => setChosen((c) => c.map((v, j) => (j === i ? !v : v)))} />
                      <span>
                        <strong>{s.title}</strong>
                        <span className="muted block">
                          {s.authors.slice(0, 3).join(", ")}
                          {s.authors.length > 3 ? " e.a." : ""} · {s.year ?? "jaar onbekend"} · {s.venue || ORIGIN_NAME[s.origin]}
                          {s.doi ? ` · doi ${s.doi}` : ""}
                          {s.open_access ? " · gratis te lezen" : ""}
                        </span>
                      </span>
                    </label>
                  </li>
                ))}
              </ol>
              <div className="row">
                <button
                  className="btn ghost"
                  disabled={busy !== null || !picked.length}
                  onClick={() =>
                    void act("bib", async () => {
                      const r = await backend.researchSaveBibtex(picked);
                      setNote({ ok: true, text: `${picked.length} bron(nen) bewaard: ${r.path.split(/[\\/]/).pop()} in Lessen/Hand-outs (te openen in Zotero of JabRef).` });
                    })
                  }
                >
                  Bewaar als BibTeX (Zotero)
                </button>
              </div>
              <label className="field">
                <span>Vraag aan de Assistent (alleen op basis van de aangevinkte bronnen)</span>
                <input aria-label="Vraag over de bronnen" value={question} onChange={(e) => setQuestion(e.target.value)} />
              </label>
              <div className="row">
                <button className="btn" disabled={busy !== null || !picked.length} onClick={() => void act("vraag", async () => setAnswer(await backend.researchAnswer(question, picked)))}>
                  {busy === "vraag" ? "Bezig…" : "Antwoord met bronnen"}
                </button>
              </div>
            </>
          )}
          {answer && (
            <div className="stack">
              <pre className="concept">{answer.text}</pre>
              {answer.unknown_refs.length > 0 ? (
                <p className="error-text" role="status">
                  Let op: het antwoord verwijst naar bron {answer.unknown_refs.join(", ")}, maar die staat niet in de lijst. Controleer dit deel zelf.
                </p>
              ) : answer.cited.length === 0 ? (
                <p className="error-text" role="status">
                  Let op: het antwoord verwijst naar geen enkele bron. Gebruik het niet zonder het zelf na te kijken.
                </p>
              ) : (
                <p className="muted">
                  Gebruikte bronnen: {answer.cited.map((n) => `[${n}]`).join(" ")} (nummers volgen de aangevinkte bronnen). Een samenvatting is niet het hele artikel: kijk
                  belangrijke punten na.
                </p>
              )}
            </div>
          )}
          {note && (
            <p className={note.ok ? "ok-text" : "error-text"} role="status">
              {note.text}
            </p>
          )}
        </div>
        <Cards />
      </div>
    </section>
  );
}
