import { describe, expect, it } from 'vitest';

import { matchShortcut } from './shortcuts';

const key = (key: string, mods: Partial<Record<'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey', boolean>> = {}) => ({
  key,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});

describe('matchShortcut', () => {
  it('matches Ctrl+Shift letters in either case', () => {
    expect(matchShortcut(key('P', { ctrlKey: true, shiftKey: true }))).toEqual({ id: 'palette' });
    expect(matchShortcut(key('b', { ctrlKey: true, shiftKey: true }))).toEqual({ id: 'sidebar' });
  });

  it('matches Alt+number as a tab', () => {
    expect(matchShortcut(key('3', { altKey: true }))).toEqual({ id: 'tab', index: 2 });
  });

  it('leaves plain Ctrl keys for the terminal', () => {
    expect(matchShortcut(key('b', { ctrlKey: true }))).toBeNull();
    expect(matchShortcut(key('c', { ctrlKey: true }))).toBeNull();
    expect(matchShortcut(key('p'))).toBeNull();
    expect(matchShortcut(key('x', { ctrlKey: true, shiftKey: true }))).toBeNull();
  });
});
