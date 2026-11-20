// ARIA-stemsignaal (B157): de stembalk meldt hier of ARIA luistert of spreekt en hoe luid,
// zodat het neurale web daarop kan reageren zonder de stem of de avatar opnieuw te bouwen.
// Geen opslag en geen opname: alleen de huidige toestand en het geluidsniveau (0–1).

import type { VoiceMode } from "./neural";

export interface AriaSignal {
  mode: VoiceMode;
  /** Echt geluidsniveau van microfoon of afspelen, 0–1. */
  level: number;
}

let current: AriaSignal = { mode: "stil", level: 0 };
const listeners = new Set<(s: AriaSignal) => void>();

export function publishAria(next: AriaSignal) {
  if (next.mode === current.mode && Math.abs(next.level - current.level) < 0.01) return;
  current = next;
  for (const l of listeners) l(current);
}

export function ariaSignal(): AriaSignal {
  return current;
}

/** Abonneren; geeft een functie terug die het abonnement opzegt. */
export function onAria(listener: (s: AriaSignal) => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
