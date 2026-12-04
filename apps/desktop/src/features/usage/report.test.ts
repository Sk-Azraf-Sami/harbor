import { describe, expect, it } from 'vitest';

import { budgetState, lastDays, limitRows, tightest, tokensSince, tokensToday } from './report';

const usage = (input: number) => ({ input, output: 0, cacheRead: 999, cacheWrite: 0 });

describe('lastDays', () => {
  it('fills missing days with zero and ignores cached reads', () => {
    const days = [
      { day: '2026-11-26', usage: usage(10) },
      { day: '2026-11-28', usage: usage(30) },
      { day: '2026-10-01', usage: usage(500) },
    ];
    const bars = lastDays(days, 3, new Date(2026, 10, 28, 9));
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
    expect(tokensToday(sessions, new Date(2026, 10, 28, 23, 30))).toBe(15);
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

describe('limits', () => {
  const now = new Date(2026, 10, 28, 12, 30);
  const at = Math.floor(now.getTime() / 1000);
  const hour = (ago: number) => at - (at % 3600) - ago * 3600;
  const sessions = [
    {
      daily: [],
      hourly: [
        { hourUnix: hour(1), model: 'claude-opus-5-5', fresh: 100 },
        { hourUnix: hour(6), model: 'claude-fable-5-2', fresh: 40 },
        { hourUnix: hour(24 * 8), model: 'claude-fable-5-2', fresh: 999 },
      ],
    },
  ];

  it('adds up a window, for all models or one', () => {
    expect(tokensSince(sessions, at - 5 * 3600)).toBe(100);
    expect(tokensSince(sessions, at - 7 * 86_400)).toBe(140);
    expect(tokensSince(sessions, at - 7 * 86_400, 'fable')).toBe(40);
  });

  it('lists only the budgets that are set and picks the tightest', () => {
    const rows = limitRows(sessions, { daily: 0, fiveHour: 110, week: 1000, weekFable: 0 }, now);
    expect(rows.map((r) => [r.name, r.used, r.state])).toEqual([
      ['Last 5 hours', 100, 'near'],
      ['Last 7 days', 140, 'ok'],
    ]);
    expect(tightest(rows)?.name).toBe('Last 5 hours');
    expect(tightest([])).toBeNull();
  });
});
