// Stemdiagnose (B177): hoe lang elke stap van een gesproken vraag echt duurt, gemeten met een
// monotone klok (performance.now). Alleen tijden en motornamen; nooit wat er gezegd is.

export type VoiceStage =
  | "spraakEinde" // knop losgelaten, of stilte gevonden (Hey ARIA)
  | "sttStart" // opname gaat naar de spraakherkenning
  | "sttKlaar" // tekst terug
  | "vraagStart" // vraag gaat naar ARNET Brain
  | "eersteTekst" // eerste gestreamde tekst van de AI
  | "eersteZin" // eerste hele, gecontroleerde zin
  | "ttsStart" // stemmotor begint aan de eerste zin
  | "ttsKlaar" // eerste geluid gemaakt
  | "eersteGeluid"; // eerste geluid hoorbaar

export interface VoiceTurn {
  id: number;
  /** Tijdstip (performance.now) per stap; alleen de eerste keer telt. */
  t: Partial<Record<VoiceStage, number>>;
  /** Wanneer (gewone klok), voor de lijst. */
  at: number;
  stt?: string;
  sttMs?: number;
  tts?: string;
  ai?: string;
  error?: string;
  interrupted?: boolean;
  /** Hoe snel het voorlezen stopte na onderbreken (ms). */
  stopMs?: number;
  /** Hoe onderbreken met je stem tijdens dit antwoord werkte (B377), bijv. "spraakdetectie (echo-onderdrukking aan)". */
  barge?: string;
  /** Wat het onderbreken opmerkte: "spraakdetectie" of "geluidsniveau". */
  bargeVia?: string;
}

export interface Segment {
  key: string;
  label: string;
  ms: number | null;
}

const MAX = 50;
const KEY = "arnet.stemdiagnose";
let turns: VoiceTurn[] = load();
let active: VoiceTurn | null = null;
let seq = turns.reduce((m, t) => Math.max(m, t.id), 0);
const listeners = new Set<() => void>();
let coreReporter: ((step: string, ms: number, ok: boolean) => void) | null = null;
const now = () => (typeof performance !== "undefined" ? performance.now() : Date.now());

/** B433 (Harness 2.0): koppel de kern-opslag zodat voltooide/mislukte spraakbeurten ook in SQLite bewaard blijven. */
export function setCoreReporter(fn: ((step: string, ms: number, ok: boolean) => void) | null) {
  coreReporter = fn;
}

function load(): VoiceTurn[] {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? "[]") as VoiceTurn[];
    return Array.isArray(raw) ? raw.slice(-MAX) : [];
  } catch {
    return [];
  }
}

function changed() {
  try {
    localStorage.setItem(KEY, JSON.stringify(turns));
  } catch {
    /* geen opslag: dan alleen in deze sessie */
  }
  for (const l of [...listeners]) l();
}

/** Nieuwe gesproken vraag; de vorige (onafgemaakte) vervalt. */
export function beginTurn(meta: Partial<Pick<VoiceTurn, "stt" | "sttMs" | "tts" | "ai">> = {}, at = now()): number {
  if (active && !active.t.eersteGeluid && !active.error) active.interrupted = true;
  active = { id: ++seq, t: { spraakEinde: at }, at: Date.now(), ...meta };
  turns = [...turns, active].slice(-MAX);
  changed();
  return active.id;
}

/** Stap vastleggen voor de lopende vraag (eerste keer telt). Zonder lopende vraag: niets. */
export function mark(stage: VoiceStage, at = now(), turnId?: number) {
  const t = active;
  if (!t || (turnId !== undefined && t.id !== turnId) || t.t[stage] !== undefined) return;
  t.t[stage] = at;
  if (stage === "eersteGeluid" && coreReporter) {
    const tot = total(t);
    if (tot !== null) coreReporter("spraak.keten", Math.round(tot), true);
  }
  changed();
}

export function note(meta: Partial<Pick<VoiceTurn, "stt" | "sttMs" | "tts" | "ai" | "barge">>) {
  if (!active) return;
  Object.assign(active, meta);
  changed();
}

export function fail(message: string) {
  if (!active) return;
  if (!active.error && !active.t.eersteGeluid && coreReporter && active.t.spraakEinde !== undefined) {
    coreReporter("spraak.keten", Math.max(0, Math.round(now() - active.t.spraakEinde)), false);
  }
  active.error = message.slice(0, 160);
  changed();
}

/** Onderbroken door de gebruiker; `stopMs` = hoe snel het geluid stopte. */
export function interrupted(stopMs: number, via?: string) {
  if (!active) return;
  active.interrupted = true;
  active.stopMs = Math.round(stopMs);
  if (via) active.bargeVia = via;
  changed();
}

export function activeTurn(): number | null {
  return active?.id ?? null;
}

export function voiceTurns(): VoiceTurn[] {
  return turns;
}

export function onVoiceMetrics(fn: () => void): () => void {
  listeners.add(fn);
  return () => {
    listeners.delete(fn);
  };
}

export function clearVoiceMetrics() {
  turns = [];
  active = null;
  changed();
}

const d = (t: VoiceTurn, a: VoiceStage, b: VoiceStage) => (t.t[a] !== undefined && t.t[b] !== undefined ? Math.max(0, t.t[b]! - t.t[a]!) : null);

/** Duur per stap van één vraag; null = (nog) niet gemeten. */
export function segments(t: VoiceTurn): Segment[] {
  return [
    { key: "voorbereiden", label: "Opname klaarzetten", ms: d(t, "spraakEinde", "sttStart") },
    { key: "stt", label: `Spraakherkenning${t.stt ? ` (${t.stt})` : ""}`, ms: d(t, "sttStart", "sttKlaar") },
    { key: "naarAi", label: "Naar ARNET Brain", ms: d(t, "sttKlaar", "vraagStart") },
    { key: "aiEerste", label: "AI: eerste tekst", ms: d(t, "vraagStart", "eersteTekst") },
    { key: "aiZin", label: "AI: eerste hele zin", ms: d(t, "vraagStart", "eersteZin") },
    { key: "tts", label: `Stem maken${t.tts ? ` (${t.tts})` : ""}`, ms: d(t, "ttsStart", "ttsKlaar") },
    { key: "afspelen", label: "Afspelen starten", ms: d(t, "ttsKlaar", "eersteGeluid") },
  ];
}

/** Totale tijd tot het eerste hoorbare geluid; null als het (nog) niet zover kwam. */
export function total(t: VoiceTurn): number | null {
  return d(t, "spraakEinde", "eersteGeluid");
}

export function percentile(values: number[], p: number): number | null {
  if (values.length === 0) return null;
  const v = [...values].sort((a, b) => a - b);
  const k = (v.length - 1) * p;
  const f = Math.floor(k);
  const c = Math.min(f + 1, v.length - 1);
  return v[f] + (v[c] - v[f]) * (k - f);
}

export interface VoiceSummary {
  count: number;
  p50: number | null;
  p95: number | null;
  min: number | null;
  max: number | null;
  errors: number;
  interrupted: number;
}

/** Samenvatting van de afgemaakte vragen (met eerste geluid). */
export function summarize(list: VoiceTurn[]): VoiceSummary {
  const totals = list.map(total).filter((x): x is number => x !== null);
  return {
    count: totals.length,
    p50: percentile(totals, 0.5),
    p95: percentile(totals, 0.95),
    min: totals.length ? Math.min(...totals) : null,
    max: totals.length ? Math.max(...totals) : null,
    errors: list.filter((t) => t.error).length,
    interrupted: list.filter((t) => t.interrupted).length,
  };
}
