import { describe, expect, it } from 'vitest';
import { summarizePractice } from './brain-learning-v66';

describe('V66 offline session learning summary', () => {
  it('returns zero progress for a fresh session', () => {
    expect(summarizePractice([])).toMatchObject({ answered: 0, correct: 0, percent: 0 });
  });

  it('counts distinct questions by difficulty and computes percentage', () => {
    const progress = summarizePractice([
      { questionId: 'q1', topic: 'math', difficulty: 'beginner', correct: true },
      { questionId: 'q2', topic: 'math', difficulty: 'advanced', correct: false },
      { questionId: 'q1', topic: 'math', difficulty: 'beginner', correct: true },
    ]);
    expect(progress).toMatchObject({
      answered: 2, correct: 1, percent: 50,
      byDifficulty: {
        beginner: { answered: 1, correct: 1 },
        intermediate: { answered: 0, correct: 0 },
        advanced: { answered: 1, correct: 0 },
      },
    });
  });

  it('does not mutate the input session', () => {
    const attempts = Object.freeze([
      Object.freeze({ questionId: 'q1', topic: 'biology', difficulty: 'intermediate' as const, correct: true }),
    ]);
    summarizePractice(attempts);
    expect(attempts).toHaveLength(1);
  });
});
