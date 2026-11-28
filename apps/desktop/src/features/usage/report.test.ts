import { describe, expect, it } from 'vitest';

import { budgetState, lastDays, tokensToday } from './report';

const usage = (input: number) => ({ input, output: 0, cacheRead: 999, cacheWrite: 0 });

describe('lastDays', () => {
  it('fills missing days with zero and ignores cached reads', () => {
    const days = [
      { day: '2026-11-26', usage: usage(10) },
      { day: '2026-11-28', usage: usage(30) },
      { day: '2026-10-01', usage: usage(500) },
    ];
    const bars = lastDays(days, 3, new Date('2026-11-28T09:00:00Z'));
    expect(bars.map((b) => [b.day, b.fresh])).toEqual([
      ['2026-11-26', 10],
      ['2026-11-27', 0],
      ['2026-11-28', 30],
    ]);
  });
});

describe('tokensToday', () => {
  it('adds up only today across sessions', () => {
    const sessions = [
      { daily: [{ day: '2026-11-28', usage: usage(10) }, { day: '2026-11-27', usage: usage(99) }] },
      { daily: [{ day: '2026-11-28', usage: usage(5) }] },
    ];
    expect(tokensToday(sessions, new Date('2026-11-28T23:00:00Z'))).toBe(15);
  });
});

describe('budgetState', () => {
  it('is off without a budget and warns from 80%', () => {
    expect(budgetState(500, 0)).toBe('off');
    expect(budgetState(79, 100)).toBe('ok');
    expect(budgetState(80, 100)).toBe('near');
    expect(budgetState(100, 100)).toBe('over');
  });
});
