/** V66: deterministic, offline, session-only learning progress. No persistence or AI calls. */
export type PracticeDifficulty = 'beginner' | 'intermediate' | 'advanced';
export type PracticeAttempt = Readonly<{
  questionId: string;
  topic: string;
  difficulty: PracticeDifficulty;
  correct: boolean;
}>;

export type PracticeProgress = Readonly<{
  answered: number;
  correct: number;
  percent: number;
  byDifficulty: Readonly<Record<PracticeDifficulty, { answered: number; correct: number }>>;
}>;

/** Pure projection: callers own the in-memory attempts and discard them on reset. */
export function summarizePractice(attempts: readonly PracticeAttempt[]): PracticeProgress {
  const byDifficulty = {
    beginner: { answered: 0, correct: 0 },
    intermediate: { answered: 0, correct: 0 },
    advanced: { answered: 0, correct: 0 },
  };
  const seen = new Set<string>();
  let correct = 0;
  for (const attempt of attempts) {
    if (!attempt.questionId || seen.has(attempt.questionId)) continue;
    seen.add(attempt.questionId);
    const bucket = byDifficulty[attempt.difficulty];
    if (!bucket) continue;
    bucket.answered++;
    if (attempt.correct) { bucket.correct++; correct++; }
  }
  const answered = Object.values(byDifficulty).reduce((sum, bucket) => sum + bucket.answered, 0);
  return { answered, correct, percent: answered ? Math.round(correct * 100 / answered) : 0, byDifficulty };
}
