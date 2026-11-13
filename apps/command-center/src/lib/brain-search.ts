/** Deterministic offline search ranking for the bundled public catalogue.
 * Keep this in sync with the Rust scorer in arnet-core/src/brain_shared.rs.
 * No remote lookup, model call or personal memory is used here.
 */
type Entry = {
  topic: string;
  title_nl: string;
  title_en: string;
  keywords: string;
  explanation_nl: string;
  explanation_en: string;
};

const FILLER = new Set([
  "a", "aan", "and", "de", "do", "does", "een", "en", "er", "for", "het",
  "hoe", "how", "in", "is", "of", "over", "the", "to", "van", "voor",
  "wat", "what", "welke", "werkt", "with", "zijn",
]);

function words(value: string): Set<string> {
  return new Set(value.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean));
}

function meaningfulTerms(query: string): string[] {
  return [...words(query)].filter((word) => !FILLER.has(word)).sort();
}

function scoreEntry(terms: string[], row: Entry): number {
  const titles = new Set([...words(row.title_nl), ...words(row.title_en)]);
  const aliases = words(row.keywords);
  const explanations = new Set([...words(row.explanation_nl), ...words(row.explanation_en)]);
  let score = 0;
  let matched = 0;
  for (const word of terms) {
    const scoreWord = titles.has(word) ? 100
      : aliases.has(word) ? 70
      : word.length >= 4 && [...titles].some((v) => v.length > word.length && v.startsWith(word)) ? 40
      : word.length >= 4 && [...aliases].some((v) => v.length > word.length && v.startsWith(word)) ? 30
      : explanations.has(word) ? 8 : 0;
    if (scoreWord > 0) { score += scoreWord; matched += 1; }
  }
  return matched ? score + 10 * matched * matched : 0;
}

/** Sort by search relevance, never by provenance or publisher authority. */
export function rankLocalKnowledge<T extends Entry>(rows: readonly T[], query: string): T[] {
  const browsing = !query.trim();
  const terms = meaningfulTerms(query);
  if (!browsing && !terms.length) return [];
  return rows
    .map((row) => ({ row, score: scoreEntry(terms, row) }))
    .filter((item) => browsing || item.score > 0)
    .sort((a, b) => b.score - a.score ||
      (a.row.topic < b.row.topic ? -1 : a.row.topic > b.row.topic ? 1 : 0))
    .slice(0, 25)
    .map(({ row }) => row);
}

/** V64: do not promote weak explanation-only matches into an answer.
 * This selects an existing public article, never generates response text.
 * The native Rust backend independently applies the same strong-match gate.
 */
export function selectOfflineKnowledgeAnswer<T extends Entry>(
  rows: readonly T[], question: string,
): T | null {
  const terms = meaningfulTerms(question);
  if (!terms.length) return null;
  const candidates = rankLocalKnowledge(rows, question);
  return candidates.find((row) => {
    const aliases = words(row.keywords);
    const titles = new Set([...words(row.title_nl), ...words(row.title_en)]);
    return terms.some((term) => titles.has(term) || aliases.has(term) ||
      (term.length >= 4 && [...titles, ...aliases].some(
        (candidate) => candidate.length > term.length && candidate.startsWith(term),
      )));
  }) ?? null;
}
