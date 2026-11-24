import { useEffect, useRef, useState } from "react";

/** Milliseconden tussen twee stappen van het schrijven. */
export const TYPE_TICK_MS = 28;

/**
 * Hoeveel tekens er bij de volgende stap bij komen (B279): steeds tot en met het volgende woord, en bij een grote
 * achterstand meer woorden tegelijk, zodat het tempo het echte antwoord nooit lang achterna loopt.
 */
export function nextShown(target: string, shown: number): number {
  if (shown >= target.length) return target.length;
  const backlogWords = target.slice(shown).split(/\s+/).filter(Boolean).length;
  const words = backlogWords > 120 ? 6 : backlogWords > 60 ? 3 : backlogWords > 25 ? 2 : 1;
  let i = shown;
  for (let w = 0; w < words && i < target.length; w++) {
    while (i < target.length && /\s/.test(target[i])) i++;
    while (i < target.length && !/\s/.test(target[i])) i++;
  }
  return i;
}

function reducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/**
 * Laat `target` woord voor woord verschijnen, zoals bij ChatGPT en Claude (B279). Het is alleen de weergave van
 * tekst die de kern al heeft vrijgegeven: er komt nooit iets bij dat niet in `target` staat. Groeit `target` (meer
 * tekst binnen), dan schrijft hij gewoon verder; verandert hij helemaal, dan begint hij opnieuw. `startAt` = zoveel
 * tekens staan al in beeld (vervolg op het meeschrijvende antwoord). Bij "minder beweging" meteen alles.
 */
export function useTypewriter(target: string, enabled = true, startAt = 0): { text: string; done: boolean } {
  const still = !enabled || reducedMotion();
  const [shown, setShown] = useState(() => (still ? target.length : Math.min(startAt, target.length)));
  const prev = useRef(target);
  useEffect(() => {
    if (!target.startsWith(prev.current.slice(0, Math.min(shown, prev.current.length)))) setShown(0);
    prev.current = target;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [target]);
  useEffect(() => {
    if (still || shown >= target.length) return;
    const id = setTimeout(() => setShown((s) => nextShown(target, s)), TYPE_TICK_MS);
    return () => clearTimeout(id);
  }, [still, shown, target]);
  const n = still ? target.length : Math.min(shown, target.length);
  return { text: target.slice(0, n), done: n >= target.length };
}
