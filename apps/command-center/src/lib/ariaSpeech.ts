// Spraakkanaal (B167): Chat stuurt zinnen om voor te lezen, de stembalk leest ze voor. Elke gesproken
// vraag is een "beurt". Onderbreekt de gebruiker, dan wordt alles van die beurt (ook wat nog
// binnenkomt) niet meer uitgesproken: geen verouderde antwoorden na een onderbreking.

export type SpeechEvent = { kind: "zin"; turn: number; text: string } | { kind: "klaar"; turn: number } | { kind: "stop"; turn: number };

let turn = 0;
let silencedUpTo = 0;
const listeners = new Set<(e: SpeechEvent) => void>();

function emit(e: SpeechEvent) {
  for (const l of [...listeners]) l(e);
}

/** Nieuwe beurt (bij een nieuwe gesproken vraag of een actie van ARIA). */
export function newTurn(): number {
  return ++turn;
}

export function currentTurn(): number {
  return turn;
}

/** Mag deze beurt nog gesproken worden? */
export function isLive(t: number): boolean {
  return t > silencedUpTo;
}

/** Zin voorlezen; wordt genegeerd als de beurt al onderbroken is. */
export function say(t: number, text: string) {
  if (!isLive(t) || !text.trim()) return;
  emit({ kind: "zin", turn: t, text });
}

/** Er komt niets meer voor deze beurt. */
export function done(t: number) {
  if (isLive(t)) emit({ kind: "klaar", turn: t });
}

/** Onderbreken: de lopende en alle eerdere beurten zwijgen voortaan. */
export function interrupt() {
  silencedUpTo = turn;
  emit({ kind: "stop", turn });
}

export function onSpeech(fn: (e: SpeechEvent) => void): () => void {
  listeners.add(fn);
  return () => {
    listeners.delete(fn);
  };
}
