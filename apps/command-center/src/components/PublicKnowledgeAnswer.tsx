import { useEffect, useRef, useState } from "react";
import { BookOpen, Search } from "lucide-react";
import type { Backend } from "../lib/api";
import { errorText } from "../lib/api";
import type { PublicKnowledgeHit } from "../lib/types";

type Props = {
  backend: Pick<Backend, "brainAnswer">;
  language: "nl" | "en";
};

/** V64: answer only with a verbatim public excerpt, NEVER generated AI text. */
export function PublicKnowledgeAnswer({ backend, language }: Props) {
  const [question, setQuestion] = useState("");
  const [answer, setAnswer] = useState<PublicKnowledgeHit | null>(null);
  const [asked, setAsked] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const latestRequest = useRef(0);

  useEffect(() => () => { latestRequest.current += 1; }, []);

  const ask = async () => {
    const query = question.trim();
    if (!query) {
      setError(language === "nl" ? "Typ eerst een vraag." : "Please enter a question.");
      setAnswer(null);
      setAsked(false);
      return;
    }
    const requestId = ++latestRequest.current;
    setLoading(true);
    setError("");
    setAsked(false);
    setAnswer(null);
    try {
      const match = await backend.brainAnswer(query, language);
      if (requestId === latestRequest.current) {
        setAnswer(match);
        setAsked(true);
      }
    } catch (e) {
      if (requestId === latestRequest.current) {
        setError(errorText(e));
        setAnswer(null);
      }
    } finally {
      if (requestId === latestRequest.current) setLoading(false);
    }
  };

  return (
    <div className="card stack" role="region" aria-label="ARNET Brain offline vraag en antwoord">
      <h4 className="section-title"><BookOpen size={16} aria-hidden />
        {language === "nl" ? "Stel een vraag aan ARNET Brain" : "Ask ARNET Brain a question"}
      </h4>
      <p className="muted">
        {language === "nl"
          ? "ARNET zoekt uitsluitend in bestaande openbare kennis op dit apparaat. Geen AI-model, internet of betaalde tokens."
          : "ARNET searches only existing public knowledge on this device. No AI model, internet or paid tokens."}
      </p>
      <form className="row" onSubmit={(event) => { event.preventDefault(); void ask(); }}>
        <input
          type="text"
          value={question}
          aria-label="Vraag aan ARNET Brain"
          placeholder={language === "nl" ? "Bijvoorbeeld: Wat is fotosynthese?" : "For example: What is photosynthesis?"}
          maxLength={200}
          onChange={(event) => {
            latestRequest.current += 1;
            setQuestion(event.target.value);
            setAsked(false);
            setAnswer(null);
            setError("");
            setLoading(false);
          }}
        />
        <button className="btn primary" type="submit" disabled={loading}>
          <Search size={16} aria-hidden />
          {loading ? (language === "nl" ? "Zoeken…" : "Searching…")
            : (language === "nl" ? "Toon kennisfragment" : "Show knowledge excerpt")}
        </button>
      </form>
      {error && <p className="error-text" role="alert">{error}</p>}
      {asked && !error && !answer && (
        <p role="status" className="muted">
          {language === "nl"
            ? "ARNET heeft nog geen voldoende passend kennisitem voor deze vraag. Er is geen antwoord verzonnen."
            : "ARNET does not have a sufficiently matching knowledge item for this question. No answer was invented."}
        </p>
      )}
      {asked && !error && answer && (
        <div className="stack" role="status" aria-live="polite">
          <strong>{answer.title} · {answer.category}</strong>
          <p>{answer.explanation}</p>
          <p className="muted">
            {language === "nl"
              ? "Passend fragment uit bestaande kennis. Dit is geen door AI gegenereerd antwoord en hoeft je volledige vraag niet te beantwoorden."
              : "Matching excerpt from existing knowledge. Not an AI-generated answer; it may not fully answer your question."}
          </p>
          <p className="muted">
            {answer.origin === "bundled-starter"
              ? (language === "nl"
                ? "Bron: meegeleverde ARNET-basiskennis; niet onafhankelijk gecontroleerd op actualiteit."
                : "Source: bundled ARNET starter knowledge; not independently checked for freshness.")
              : (language === "nl"
                ? "Bron: ondertekende openbare kenniscache; authenticiteit bewijst geen feitelijke juistheid."
                : "Source: signed public knowledge cache; authenticity does not prove factual accuracy.")}
          </p>
          {answer.origin === "signed-public-cache" && answer.source_url && (
            <p className="muted">Bron-URL (alleen ter informatie): {answer.source_url}
              {answer.license ? " · " + answer.license : ""}
              {answer.reviewed_at ? " · " + answer.reviewed_at : ""}
            </p>
          )}
        </div>
      )}
    </div>
  );
}
