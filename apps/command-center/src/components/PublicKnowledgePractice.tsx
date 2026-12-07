import { useEffect, useRef, useState } from "react";
import { BookOpen } from "lucide-react";
import type { Backend } from "../lib/api";
import { errorText } from "../lib/api";
import type { PublicPracticeQuestion } from "../lib/types";
import { summarizePractice, type PracticeAttempt } from "../lib/brain-learning-v66";

type Props = {
  backend: Pick<Backend, "brainPractice">;
  language: "nl" | "en";
};

const categories = [
  ["alle", "Alle onderwerpen", "All topics"],
  ["rekenen", "Rekenen", "Math"],
  ["biologie", "Biologie", "Biology"],
  ["natuur", "Natuurwetenschap", "Science"],
  ["technologie", "Technologie", "Technology"],
  ["ecommerce", "E-commerce & ondernemen", "E-commerce & business"],
  ["administratie", "Administratie & financiën", "Administration & finance"],
  ["marketing", "Marketing & groei", "Marketing & growth"],
] as const;

/** V65: session-only, no-model self-test using reviewed-bounded public facts. */
export function PublicKnowledgePractice({ backend, language }: Props) {
  const [category, setCategory] = useState("alle");
  const [questions, setQuestions] = useState<PublicPracticeQuestion[]>([]);
  const [current, setCurrent] = useState<number | null>(null);
  const [selected, setSelected] = useState<number | null>(null);
  const [score, setScore] = useState(0);
  const [attempts, setAttempts] = useState<PracticeAttempt[]>([]);
  const progress = summarizePractice(attempts);
  const [complete, setComplete] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const request = useRef(0);

  useEffect(() => {
    const id = ++request.current;
    setLoading(true);
    setError("");
    setQuestions([]);
    setCurrent(null);
    setSelected(null);
    setScore(0);
    setAttempts([]);
    setComplete(false);
    void backend.brainPractice(language, category).then((data) => {
      if (id === request.current) setQuestions(data);
    }).catch((cause) => {
      if (id === request.current) setError(errorText(cause));
    }).finally(() => {
      if (id === request.current) setLoading(false);
    });
    return () => { request.current += 1; };
  }, [backend, category, language]);

  const begin = () => {
    setCurrent(0);
    setSelected(null);
    setScore(0);
    setAttempts([]);
    setComplete(false);
  };
  const active = current === null ? null : questions[current] ?? null;
  const choose = (index: number) => {
    if (!active || selected !== null) return;
    setSelected(index);
    setAttempts((previous) => [...previous, {
      questionId: active.id,
      topic: active.topic,
      // Difficulty labels require reviewed question metadata in a later step.
      difficulty: "beginner",
      correct: index === active.correct_index,
    }]);
    if (index === active.correct_index) setScore((value) => value + 1);
  };
  const next = () => {
    if (current === null || selected === null) return;
    if (current + 1 >= questions.length) {
      setCurrent(null);
      setComplete(true);
    } else {
      setCurrent(current + 1);
      setSelected(null);
    }
  };
  const nl = language === "nl";

  return (
    <div className="card stack" role="region" aria-label="ARNET Brain kennisoefening">
      <h4 className="section-title">
        <BookOpen size={16} aria-hidden /> {nl ? "Test je kennis" : "Practice your knowledge"}
      </h4>
      <p className="muted">
        {nl
          ? "Oefen gratis met openbare ARNET-basiskennis. Geen AI-tokens, internet of opgeslagen scores."
          : "Practice with bundled public ARNET knowledge, for free. No AI tokens, internet or saved scores."}
      </p>
      <label className="field">
        <span>{nl ? "Kies een onderwerp" : "Choose a topic"}</span>
        <select aria-label="Oefencategorie" value={category} disabled={loading} onChange={(event) => setCategory(event.target.value)}>
          {categories.map(([key, dutch, english]) => (
            <option key={key} value={key}>{nl ? dutch : english}</option>
          ))}
        </select>
      </label>
      {loading && <p className="muted" role="status">{nl ? "Vragen laden…" : "Loading questions…"}</p>}
      {error && <p className="error-text" role="alert">{error}</p>}
      {!loading && !error && questions.length === 0 && (
        <p className="muted" role="status">
          {nl ? "Er zijn nog geen oefenvragen voor deze rubriek." : "There are no questions for this topic yet."}
        </p>
      )}
      {!loading && !error && questions.length > 0 && current === null && !complete && (
        <div className="row">
          <p className="muted">{questions.length} {nl ? "vragen beschikbaar" : "questions available"}</p>
          <button className="btn primary" onClick={begin}>
            {nl ? "Start oefenen" : "Start practice"}
          </button>
        </div>
      )}
      {active && (
        <div className="stack">
          <p className="muted">
            {nl ? "Vraag" : "Question"} {current! + 1} {nl ? "van" : "of"} {questions.length}
            {" · "}{nl ? "Goed" : "Correct"}: {score}
            {" · "}{nl ? "Voortgang" : "Progress"}: {progress.answered}/{questions.length}
          </p>
          <strong>{active.question}</strong>
          <div className="stack" role="group" aria-label={nl ? "Kies een antwoord" : "Choose an answer"}>
            {active.options.map((option, index) => (
              <button key={index} type="button" className="btn ghost" disabled={selected !== null}
                aria-label={`Antwoord ${index + 1}: ${option}`} onClick={() => choose(index)}>
                {index + 1}. {option}
              </button>
            ))}
          </div>
          {selected !== null && (
            <>
              <p role="status" className={selected === active.correct_index ? "ok-text" : "error-text"}>
                {selected === active.correct_index
                  ? (nl ? "Goed gedaan!" : "Correct!")
                  : (nl ? "Niet helemaal. Juiste antwoord: " : "Not quite. Correct answer: ") +
                    active.options[active.correct_index]}
              </p>
              <p>{active.explanation}</p>
              <p className="muted">
                {nl ? "Uitleg uit meegeleverde ARNET-basiskennis, niet onafhankelijk gecontroleerd."
                  : "Explanation from bundled ARNET starter knowledge, not independently verified."}
              </p>
              <button className="btn primary" type="button" onClick={next}>
                {current! + 1 >= questions.length
                  ? (nl ? "Bekijk resultaat" : "View result")
                  : (nl ? "Volgende vraag" : "Next question")}
              </button>
            </>
          )}
        </div>
      )}
      {complete && (
        <div className="stack">
          <p role="status" className="ok-text">
            {nl ? "Je score" : "Your score"}: {score} {nl ? "van" : "out of"} {questions.length} ({progress.percent}%).
          </p>
          <p className="muted">{nl
            ? "Dit resultaat blijft alleen in dit venster en wordt niet opgeslagen."
            : "This result stays in this window and is not saved."}</p>
          <button className="btn primary" onClick={begin}>
            {nl ? "Opnieuw oefenen" : "Practice again"}
          </button>
        </div>
      )}
    </div>
  );
}
