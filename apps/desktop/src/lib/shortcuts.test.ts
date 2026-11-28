import { describe, expect, it } from 'vitest';

import { keymap, matchShortcut, shortcutList } from './shortcuts';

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

describe('custom letters', () => {
  const mods = { ctrlKey: true, shiftKey: true };

  it('moves a shortcut to a free letter and frees the old one', () => {
    const keys = { palette: 'k' };
    expect(matchShortcut(key('K', mods), keys)).toEqual({ id: 'palette' });
    expect(matchShortcut(key('p', mods), keys)).toBeNull();
    expect(shortcutList(keys).find((s) => s.id === 'palette')?.keys).toBe('Ctrl+Shift+K');
  });

  it('ignores a letter already in use, or anything that is not one letter', () => {
    expect(keymap({ palette: 'n' }).p).toBe('palette');
    expect(keymap({ palette: 'ab', sidebar: '1', nothing: 'q' })).toEqual(keymap());
  });
});
