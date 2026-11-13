import { useMemo } from "react";

/** Read-only, safe presentation of audited ARNET Business Brain drafts. */
const CURRENT_MARKER = "\n\nARNET AI ADVIES (niet uitgevoerd):\n";
const LEGACY_MARKER = "\n\nARNET LOCAL AI ADVIES (niet uitgevoerd):\n";
type Obj = Record<string, unknown>;
type Proof = { vraag: string; antwoord: string; bewijs: string; onzekerheid: string };
type Advice = {
  hypothese: string;
  zekerheid: "laag" | "middel" | "hoog";
  bewijs: string[];
  alternatieven: string[];
  aanbevelingen: string[];
};
export type ParsedBrainReport =
  | { kind: "plain"; source: string }
  | { kind: "invalid"; source: string }
  | {
      kind: "verified";
      source: string;
      advice: Advice;
      answers: Proof[];
      quality: { beoordeling: string; onderbouwende_toolbronnen: number; waarschuwingen: string[] };
      metrics: { elapsed_ms: number; input_tokens: number | null; output_tokens: number | null };
    };

const object = (x: unknown): x is Obj => x !== null && typeof x === "object" && !Array.isArray(x);
const text = (x: unknown): x is string => typeof x === "string" && x.trim().length > 0 && x.length <= 1000;
const many = (x: unknown, limit: number): x is string[] => Array.isArray(x) && x.length <= limit && x.every(text);
const integer = (x: unknown): x is number => typeof x === "number" && Number.isSafeInteger(x) && x >= 0;
const level = (x: unknown): x is Advice["zekerheid"] => x === "laag" || x === "middel" || x === "hoog";
const tokenCount = (x: unknown): x is number | null => x === null || integer(x);

export function parseBrainAdviceReport(result: string): ParsedBrainReport {
  const marker = result.includes(CURRENT_MARKER) ? CURRENT_MARKER : LEGACY_MARKER;
  const markerAt = result.indexOf(marker);
  if (markerAt < 0) {
    return /ARNET (?:LOCAL )?AI ADVIES/.test(result)
      ? { kind: "invalid", source: result.split(/ARNET (?:LOCAL )?AI ADVIES/)[0] }
      : { kind: "plain", source: result };
  }
  const source = result.slice(0, markerAt);
  const payload = result.slice(markerAt + marker.length);
  if (result.length > 50_000 || payload.length > 15_000 || payload.trim().length === 0) {
    return { kind: "invalid", source };
  }
  try {
    const doc: unknown = JSON.parse(payload);
    if (!object(doc) || !object(doc.analysis) || !object(doc.quality) || !object(doc.metrics)) {
      return { kind: "invalid", source };
    }
    const analysis = doc.analysis;
    const quality = doc.quality;
    const metrics = doc.metrics;
    if (!object(analysis.advies) || !Array.isArray(analysis.vragen)
      || !Array.isArray(analysis.antwoorden) || analysis.vragen.length < 1
      || analysis.vragen.length > 3 || analysis.antwoorden.length !== analysis.vragen.length
      || analysis.model_aanroepen !== 2) return { kind: "invalid", source };
    const advice = analysis.advies;
    if (!text(advice.hypothese) || !level(advice.zekerheid)
      || !many(advice.bewijs, 3) || advice.bewijs.length === 0
      || !many(advice.alternatieven, 3) || !many(advice.aanbevelingen, 3)
      || advice.aanbevelingen.length === 0 || !text(quality.beoordeling)
      || !integer(quality.onderbouwende_toolbronnen) || quality.onderbouwende_toolbronnen > 3
      || !many(quality.waarschuwingen, 20)
      || !integer(metrics.elapsed_ms) || !tokenCount(metrics.input_tokens)
      || !tokenCount(metrics.output_tokens)) return { kind: "invalid", source };

    const answers: Proof[] = [];
    for (let n=0; n < analysis.vragen.length; n++) {
      const q: unknown = analysis.vragen[n];
      const a: unknown = analysis.antwoorden[n];
      if (!object(q) || !object(a)
        || !text(q.vraag) || !text(q.bewijs) || !source.includes(q.bewijs)
        || !text(a.vraag) || a.vraag !== q.vraag || !text(a.antwoord)
        || !text(a.bewijs) || !source.includes(a.bewijs) || !level(a.onzekerheid)) {
        return { kind: "invalid", source };
      }
      answers.push({ vraag: a.vraag, antwoord: a.antwoord, bewijs: a.bewijs, onzekerheid: a.onzekerheid });
    }
    if (advice.bewijs.some((s: string) => !source.includes(s))) return { kind: "invalid", source };
    return {
      kind: "verified", source, answers,
      advice: { hypothese: advice.hypothese, zekerheid: advice.zekerheid,
        bewijs: advice.bewijs, alternatieven: advice.alternatieven,
        aanbevelingen: advice.aanbevelingen },
      quality: { beoordeling: quality.beoordeling,
        onderbouwende_toolbronnen: quality.onderbouwende_toolbronnen,
        waarschuwingen: quality.waarschuwingen },
      metrics: { elapsed_ms: metrics.elapsed_ms, input_tokens: metrics.input_tokens,
        output_tokens: metrics.output_tokens },
    };
  } catch {
    return { kind: "invalid", source };
  }
}

export function BrainAdviceReport({ result }: { result: string }) {
  const report = useMemo(() => parseBrainAdviceReport(result), [result]);
  if (report.kind === "plain") {
    return <div className="card-note" style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}>{report.source}</div>;
  }
  if (report.kind === "invalid") {
    return (
      <div role="alert" className="card-note">
        <strong>AI-advies kan niet veilig worden weergegeven.</strong>
        <p>De opgeslagen beoordeling is beschadigd of niet volledig. Gebruik dit niet voor beslissingen.</p>
        <details><summary>Oorspronkelijk onderzoeksrapport</summary>
          <pre style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}>{report.source}</pre>
        </details>
      </div>
    );
  }
  const { advice, quality, metrics } = report;
  return (
    <section className="card" aria-label="AI-conceptadvies" style={{ marginTop: 8, maxWidth: 650 }}>
      <div className="badge planned">AI-conceptadvies — niets uitgevoerd</div>
      <p><strong>Conclusie:</strong> {advice.hypothese}</p>
      <p className="muted">Modelzekerheid: {advice.zekerheid}. Dit is geen bewezen juistheid.</p>
      {quality.waarschuwingen.length > 0 ? (
        <div role="alert" className="error-banner">
          <strong>Controle vereist</strong>
          <ul>{quality.waarschuwingen.map((w, i) => <li key={i}>{w}</li>)}</ul>
        </div>
      ) : <p className="muted">{quality.beoordeling}</p>}
      <strong>Vervolgacties — alleen suggesties</strong>
      <ul>{advice.aanbevelingen.map((v, i) => <li key={i}>{v}</li>)}</ul>
      {advice.alternatieven.length > 0 && <details><summary>Alternatieven</summary>
        <ul>{advice.alternatieven.map((v, i) => <li key={i}>{v}</li>)}</ul>
      </details>}
      <details>
        <summary>Bronbewijs en beantwoorde onderzoeksvragen</summary>
        <ul>{advice.bewijs.map((b, i) => <li key={i}><code>{b}</code></li>)}</ul>
        {report.answers.map((v, i) => (
          <div key={i}><strong>{v.vraag}</strong><p>{v.antwoord} <span className="muted">(onzekerheid: {v.onzekerheid})</span></p>
            <p className="muted">Bron: <code>{v.bewijs}</code></p></div>
        ))}
      </details>
      <p className="muted">Direct ondersteunde bronnen: {quality.onderbouwende_toolbronnen};
        AI-aanroepen: 2; rekentijd: {(metrics.elapsed_ms / 1000).toFixed(1)} seconden.
        Tokens: {metrics.input_tokens === null || metrics.output_tokens === null
          ? "niet volledig gemeten" : String(metrics.input_tokens) + " invoer / " + String(metrics.output_tokens) + " uitvoer"}.</p>
      <details><summary>Oorspronkelijke onderzoeksgegevens</summary>
        <pre style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}>{report.source}</pre>
      </details>
    </section>
  );
}
