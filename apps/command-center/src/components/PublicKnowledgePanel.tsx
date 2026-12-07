import { useCallback, useEffect, useRef, useState } from "react";
import { BookOpen, Search } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { PublicKnowledgeHit } from "../lib/types";
import { PublicKnowledgeAnswer } from "./PublicKnowledgeAnswer";
import { PublicKnowledgePractice } from "./PublicKnowledgePractice";

/** V61: Offline public library, not an AI prompt or private agent memory. */
export function PublicKnowledgePanel() {
  const { backend } = useApp();
  const [query, setQuery] = useState("");
  const [activeQuery, setActiveQuery] = useState("");
  const [language, setLanguage] = useState<"nl" | "en">("nl");
  const [category, setCategory] = useState("alle");
  const [visibleCount, setVisibleCount] = useState(8);
  const [results, setResults] = useState<PublicKnowledgeHit[]>([]);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [searched, setSearched] = useState(false);
  const requestId = useRef(0);

  const search = useCallback(async (term: string, locale: "nl" | "en") => {
    const id = ++requestId.current;
    setLoading(true);
    setError("");
    try {
      const hits = await backend.brainSearch(term, locale);
      if (id === requestId.current) {
        setResults(hits);
        setActiveQuery(term);
        setVisibleCount(8);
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
    void search("", "nl");
    return () => { requestId.current += 1; };
  }, [search]);

  const filtered = results.filter((hit) => category === "alle" || hit.category === category);
  const visible = filtered.slice(0, visibleCount);
  const suggestions = language === "nl"
    ? ["roas", "brutomarge", "balans", "utm", "fotosynthese"]
    : ["roas", "margin", "balance", "utm", "photosynthesis"];
  const explore = (term: string) => {
    setCategory("alle");
    setQuery(term);
    void search(term, language);
  };
  const categoryName: Record<string, string> = {
    rekenen: "rekenen", natuur: "natuur", biologie: "biologie",
    technologie: "technologie", ecommerce: "e-commerce",
    administratie: "administratie", marketing: "marketing", openbaar: "openbare kennis",
  };

  return (
    <section className="card stack" aria-label="ARNET Brain algemene kennis">
      <h3 className="section-title"><BookOpen size={18} aria-hidden /> ARNET Brain · algemene kennis</h3>
      <p className="muted">
        Ontdek 55 meegeleverde kennisonderwerpen (waaronder e-commerce, administratie en marketing) in het Nederlands of Engels, gratis en offline. Dit gebruikt geen AI-tokens en leest geen privégeheugen van agents.
        Ondertekende openbare kennis verschijnt hier pas nadat de herkomstcontrole is geslaagd.
      </p>
      <PublicKnowledgeAnswer key={language} backend={backend} language={language} />
      <PublicKnowledgePractice backend={backend} language={language} />
      <div className="row">
        <input
          aria-label="Zoek in algemene kennis"
          placeholder="bijvoorbeeld procent, fotosynthese of waterkringloop"
          value={query}
          maxLength={200}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void search(query, language); }}
        />
        <button className="btn primary" disabled={loading} onClick={() => void search(query, language)}>
          <Search size={16} aria-hidden /> {loading ? "Zoeken…" : "Zoek kennis"}
        </button>
      </div>

      <div className="row">
        <label className="field">
          <span>Taal</span>
          <select aria-label="Taal van kennis" value={language} onChange={(e) => {
            const next = e.target.value as "nl" | "en";
            setLanguage(next);
            void search(query, next);
          }}>
            <option value="nl">Nederlands</option>
            <option value="en">English</option>
          </select>
        </label>
        <label className="field">
          <span>Onderwerp</span>
          <select aria-label="Kennisrubriek" value={category} onChange={(e) => {
            setCategory(e.target.value);
            setVisibleCount(8);
          }}>
            <option value="alle">Alle onderwerpen</option>
            <option value="rekenen">Rekenen</option>
            <option value="natuur">Natuurwetenschap</option>
            <option value="biologie">Biologie</option>
            <option value="technologie">Technologie</option>
            <option value="ecommerce">E-commerce & ondernemen</option>
            <option value="administratie">Administratie & financiën</option>
            <option value="marketing">Marketing & groei</option>
            <option value="openbaar">Ondertekende openbare kennis</option>
          </select>
        </label>
      </div>
      {error && <p className="error-text" role="alert">{error}</p>}
      {!error && searched && (
        <p className="muted" aria-live="polite" aria-atomic="true">
          {filtered.length} kennisitem(s) in deze rubriek.
          {activeQuery.trim() ? " Beste trefwoordovereenkomst eerst." : " Blader door de beschikbare onderwerpen."}
          {" "}Dit is geen live internetzoekopdracht.
        </p>
      )}
      {!loading && !error && searched && filtered.length === 0 && (
        <div className="stack">
          <p className="muted">Geen passende kennis gevonden. Probeer een korter woord of kies een voorbeeldonderwerp. Er is geen internet gezocht.</p>
        </div>
      )}
      {!loading && !error && searched && filtered.length === 0 && (
        <div className="row" role="group" aria-label="Voorbeeldonderwerpen">
          {suggestions.map((suggestion) => (
            <button key={suggestion} className="btn ghost" onClick={() => explore(suggestion)}>
              {suggestion}
            </button>
          ))}
        </div>
      )}
      {visible.length > 0 && (
        <ul className="stack">
          {visible.map((hit) => (
            <li key={hit.id} className="card stack">
              <div className="row">
                <strong>{hit.title}</strong>
                <span className="badge off">
                  {hit.origin === "bundled-starter" ? hit.category : "Ondertekende openbare kennis"}
                </span>
              </div>
              <p>{hit.explanation}</p>
              <div className="row">
                <button className="btn ghost" onClick={() => {
                  setCategory(hit.category);
                  setQuery("");
                  void search("", language);
                }}>
                  Ontdek meer over {categoryName[hit.category] ?? "dit onderwerp"}
                </button>
              </div>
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
      {filtered.length > visibleCount && (
        <button className="btn ghost" onClick={() => setVisibleCount((count) => count + 8)}>
          Toon meer kennis ({filtered.length - visibleCount} resterend)
        </button>
      )}
    </section>
  );
}
