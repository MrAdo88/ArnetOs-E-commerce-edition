// Antwoord per zin voorlezen (B162). De kern streamt al alleen hele, gecontroleerde zinnen (B90:
// beweringen zonder bewijs gaan eruit). Hier: welke zinnen zijn nieuw en mogen nu naar de stem,
// zonder dubbelingen, en wat er aan het eind nog ontbreekt.

const ABBREVIATIONS = ["bijv.", "bv.", "o.a.", "d.w.z.", "ca.", "nr.", "incl.", "excl.", "mr.", "dr.", "e.g.", "i.e.", "etc.", "enz.", "vs.", "t/m."];

/** Tekst opdelen in zinnen. Een zin eindigt op . ! ? of een nieuwe regel, niet op een afkorting of 3.5. */
export function splitSentences(text: string): string[] {
  const out: string[] = [];
  let cur = "";
  const flush = () => {
    const s = cur.trim();
    if (s) out.push(s);
    cur = "";
  };
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "\n") {
      flush();
      continue;
    }
    cur += c;
    if (c === "." || c === "!" || c === "?") {
      const next = text[i + 1];
      if (next !== undefined && !/\s/.test(next)) continue; // 3.5, e-mail.nl
      const lower = cur.trim().toLowerCase();
      if (c === "." && ABBREVIATIONS.some((a) => lower.endsWith(` ${a}`) || lower === a)) continue;
      flush();
    }
  }
  flush();
  // Heel korte brokjes ("-", "1.") bij de volgende zin voegen.
  const merged: string[] = [];
  for (const s of out) {
    if (merged.length && merged[merged.length - 1].length <= 3) merged[merged.length - 1] = `${merged[merged.length - 1]} ${s}`;
    else merged.push(s);
  }
  return merged;
}

const norm = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();

/** Houdt bij welke zinnen al naar de stem gingen. */
export class SentenceStream {
  private said = new Set<string>();

  /** Bij elke gestreamde tekst (de tot nu toe zichtbare, hele zinnen): de zinnen die nieuw zijn. */
  push(visible: string): string[] {
    return this.take(splitSentences(visible));
  }

  /** Aan het eind: de zinnen uit het definitieve antwoord die nog niet gezegd zijn, in volgorde. */
  finish(final: string): string[] {
    return this.take(splitSentences(final));
  }

  get count(): number {
    return this.said.size;
  }

  private take(list: string[]): string[] {
    const fresh: string[] = [];
    for (const s of list) {
      const k = norm(s);
      if (!k || this.said.has(k)) continue;
      this.said.add(k);
      fresh.push(s);
    }
    return fresh;
  }
}
