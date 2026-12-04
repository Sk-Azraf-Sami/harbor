import { describe, expect, it } from 'vitest';

import { fullest, planLevel, resetsIn, windowName } from './plan.svelte';

const w = (name: string, usedPercent: number, resetsAt: number | null = null) => ({ name, usedPercent, resetsAt });

describe('plan limits', () => {
  it('names known windows and keeps unknown ones readable', () => {
    expect(windowName(w('five_hour', 1))).toBe('5-hour limit');
    expect(windowName(w('seven_day_special', 1))).toBe('seven day special');
  });

  it('says when a window resets', () => {
    expect(resetsIn(w('x', 1, 1000 + 2 * 3600 + 600), 1000)).toBe('in 2 h 10 min');
    expect(resetsIn(w('x', 1, 1000 + 3 * 86_400), 1000)).toBe('in 3 days');
    expect(resetsIn(w('x', 1, 1000 + 20), 1000)).toBe('in 1 min');
    expect(resetsIn(w('x', 1, 900), 1000)).toBe('');
    expect(resetsIn(w('x', 1), 1000)).toBe('');
  });

  it('grades a window and finds the fullest', () => {
    expect([planLevel(w('x', 79)), planLevel(w('x', 80)), planLevel(w('x', 100))]).toEqual(['ok', 'near', 'over']);
    expect(fullest([w('a', 31), w('b', 62)])?.name).toBe('b');
    expect(fullest([])).toBeNull();
  });
});
