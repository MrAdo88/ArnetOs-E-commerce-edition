import { useCallback, useEffect, useRef, useState } from "react";
import { BookOpen, Search } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { PublicKnowledgeHit } from "../lib/types";

/** V61: Offline public library, not an AI prompt or private agent memory. */
export function PublicKnowledgePanel() {
  const { backend } = useApp();
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<PublicKnowledgeHit[]>([]);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [searched, setSearched] = useState(false);
  const requestId = useRef(0);

  const search = useCallback(async (term: string) => {
    const id = ++requestId.current;
    setLoading(true);
    setError("");
    try {
      const hits = await backend.brainSearch(term);
      if (id === requestId.current) {
        setResults(hits);
        setSearched(true);
      }
    } catch (e) {
      if (id === requestId.current) {
        setResults([]);
        setError(errorText(e));
        setSearched(true);
      }
    } finally {
      if (id === requestId.current) setLoading(false);
    }
  }, [backend]);

  useEffect(() => {
    void search("");
    return () => { requestId.current += 1; };
  }, [search]);

  return (
    <section className="card stack" aria-label="ARNET Brain algemene kennis">
      <h3 className="section-title"><BookOpen size={18} aria-hidden /> ARNET Brain · algemene kennis</h3>
      <p className="muted">
        Doorzoek de meegeleverde kennis, gratis en offline. Dit gebruikt geen AI-tokens en leest geen privégeheugen van agents.
        Ondertekende openbare kennis verschijnt hier pas nadat de herkomstcontrole is geslaagd.
      </p>
      <div className="row">
        <input
          aria-label="Zoek in algemene kennis"
          placeholder="bijvoorbeeld procent, fotosynthese of waterkringloop"
          value={query}
          maxLength={200}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void search(query); }}
        />
        <button className="btn primary" disabled={loading} onClick={() => void search(query)}>
          <Search size={16} aria-hidden /> {loading ? "Zoeken…" : "Zoek kennis"}
        </button>
      </div>
      {error && <p className="error-text" role="alert">{error}</p>}
      {!error && searched && (
        <p className="muted" aria-live="polite" aria-atomic="true">
          {results.length} kennisitem(s) gevonden. Dit is geen live internetzoekopdracht.
        </p>
      )}
      {!loading && !error && searched && results.length === 0 && (
        <p className="muted">Geen passende kennis gevonden. Probeer een ander woord. Het aantal onderwerpen wordt later uitgebreid.</p>
      )}
      {results.length > 0 && (
        <ul className="stack">
          {results.map((hit) => (
            <li key={hit.id} className="card stack">
              <div className="row">
                <strong>{hit.topic.replaceAll("-", " ")}</strong>
                <span className="badge off">
                  {hit.origin === "bundled-starter" ? "Meegeleverde basiskennis" : "Ondertekende openbare kennis"}
                </span>
              </div>
              <p>{hit.explanation}</p>
              <p className="muted">
                {hit.origin === "bundled-starter"
                  ? "Bron: ingebouwd in ARNET OS · niet onafhankelijk op actualiteit gecontroleerd"
                  : "Herkomst: ondertekende publieke kennis · handtekening is geen garantie dat de inhoud waar is"}
              </p>
              {hit.source_url && (
                <p className="muted">
                  Externe bron: <a href={hit.source_url} target="_blank" rel="noopener noreferrer">{hit.source_url}</a>
                  {hit.license ? ` · licentie: ${hit.license}` : ""}
                  {hit.release_id ? ` · release: ${hit.release_id}` : ""}
                  {hit.revision !== null ? ` · versie: ${hit.revision}` : ""}
                </p>
              )}
              {hit.reviewed_at && <p className="muted">Bron beoordeeld op: {hit.reviewed_at}</p>}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
