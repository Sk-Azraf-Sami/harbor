import { describe, expect, it } from 'vitest';

import { fromLocalInput, toLocalInput } from './when';

describe('schedule times', () => {
  it('round-trips through the date field to the minute', () => {
    const unix = Math.floor(new Date(2026, 10, 29, 9, 5).getTime() / 1000);
    expect(toLocalInput(unix)).toBe('2026-11-29T09:05');
    expect(fromLocalInput(toLocalInput(unix))).toBe(unix);
  });

  it('rejects an empty field', () => {
    expect(fromLocalInput('')).toBeNull();
  });
});
