import { describe, expect, it } from 'vitest';

import { contextLevel, contextPercent, dayGroup, formatTokens, relativeTime, repoName, ticketOf } from './format';

const at = (iso: string) => new Date(iso).getTime() / 1000;
const NOW = at('2026-11-28T12:00:00');

describe('formatTokens', () => {
  it('scales to k and M', () => {
    expect(formatTokens(950)).toBe('950');
    expect(formatTokens(184_000)).toBe('184k');
    expect(formatTokens(1_480_000)).toBe('1.48M');
  });
});

describe('context', () => {
  it('uses the large window once the standard one is exceeded', () => {
    expect(contextPercent({ contextTokens: 100_000 })).toBe(50);
    expect(contextPercent({ contextTokens: 300_000 })).toBe(30);
    // After compacting, a session that once held 300k is still on the large window.
    expect(contextPercent({ contextTokens: 100_000, peakContextTokens: 300_000 })).toBe(10);
    expect(contextPercent({ contextTokens: 100_000, model: 'claude-opus-5-5[1m]' })).toBe(10);
    expect(contextLevel(74)).toBe('ok');
    expect(contextLevel(75)).toBe('high');
    expect(contextLevel(90)).toBe('crit');
  });
});

describe('repoName', () => {
  it('uses the last folder, and names the home folder', () => {
    expect(repoName('/home/me/work/shop-api')).toBe('shop-api');
    expect(repoName('/home/me')).toBe('Home folder');
    expect(repoName(null)).toBe('Unknown folder');
  });
});

describe('ticketOf', () => {
  it('finds tracker keys and issue numbers', () => {
    expect(ticketOf('feat/SHOP-128-cart-total')).toBe('SHOP-128');
    expect(ticketOf('feat/57-coupon-rules')).toBe('#57');
    expect(ticketOf('main')).toBeNull();
  });
});

describe('dates', () => {
  it('groups by calendar day, not by 24 hours', () => {
    expect(dayGroup(at('2026-11-28T00:05:00'), NOW)).toBe('Today');
    expect(dayGroup(at('2026-11-27T23:55:00'), NOW)).toBe('Yesterday');
    expect(dayGroup(at('2026-11-24T10:00:00'), NOW)).toBe('This week');
    expect(dayGroup(at('2026-11-01T10:00:00'), NOW)).toBe('Older');
  });

  it('writes short relative times', () => {
    expect(relativeTime(NOW - 30, NOW)).toBe('Just now');
    expect(relativeTime(NOW - 240, NOW)).toBe('4 min ago');
    expect(relativeTime(NOW - 7200, NOW)).toBe('2 h ago');
    expect(relativeTime(at('2026-11-27T20:00:00'), NOW)).toBe('Yesterday');
  });
});
