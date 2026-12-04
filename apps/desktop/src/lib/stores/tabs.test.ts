import { beforeEach, describe, expect, it } from 'vitest';

import {
  closeOthers,
  closeTab,
  moveTab,
  openFork,
  openPage,
  openSession,
  openShell,
  resetTabs,
  resume,
  savedTabs,
  sessionOf,
  tabs,
  toggleBeside,
} from './tabs.svelte';

beforeEach(resetTabs);

describe('tabs', () => {
  it('opens a session once and activates it', () => {
    openSession('a');
    openSession('b');
    openSession('a');
    expect(tabs.items.map((t) => t.key)).toEqual(['session:a', 'session:b']);
    expect(tabs.active).toBe('session:a');
  });

  it('closing the active tab moves to its neighbour', () => {
    openSession('a');
    openSession('b');
    openSession('c');
    closeTab('session:c');
    expect(tabs.active).toBe('session:b');
    closeTab('session:a');
    expect(tabs.active).toBe('session:b');
    closeTab('session:b');
    expect(tabs.active).toBeNull();
  });

  it('shows a tab beside the active one until toggled off or closed', () => {
    openSession('a');
    openSession('b');
    openPage('usage');
    toggleBeside('session:a');
    expect(tabs.beside).toBe('session:a');
    toggleBeside('page:usage');
    expect(tabs.beside).toBeNull();
    toggleBeside('session:a');
    closeTab('session:a');
    expect(tabs.beside).toBeNull();
  });

  it('a fork opens in its own tab and is not kept for the next start', () => {
    openSession('a');
    openFork('a', 'Fix login');
    expect(tabs.items.at(-1)).toMatchObject({ kind: 'fork', title: 'Copy of Fix login', sessionId: 'a' });
    expect(savedTabs(tabs.items, tabs.active).items.map((t) => t.kind)).toEqual(['session']);
  });

  it('tabs can be reordered and the others closed', () => {
    openSession('a');
    openSession('b');
    openSession('c');
    moveTab('session:c', 'session:a');
    expect(tabs.items.map((t) => t.key)).toEqual(['session:c', 'session:a', 'session:b']);
    moveTab('session:c', 'session:b');
    expect(tabs.items.map((t) => t.key)).toEqual(['session:a', 'session:b', 'session:c']);
    closeOthers('session:b');
    expect(tabs.items.map((t) => t.key)).toEqual(['session:b']);
    expect(tabs.active).toBe('session:b');
  });

  it('a session running in the terminal that created it is shown there', () => {
    openFork('a', 'Fix login');
    const fork = tabs.items[0];
    expect(sessionOf(fork)).toBeNull();
    if (fork.kind === 'fork') fork.adopted = 'new';
    expect(sessionOf(fork)).toBe('new');
    openSession('b');
    openSession('new');
    expect(tabs.items).toHaveLength(2);
    expect(tabs.active).toBe(fork.key);
  });

  it('closing a session tab ends its terminal', () => {
    openSession('a');
    resume('a');
    closeTab('session:a');
    expect(tabs.live).toEqual([]);
  });

  it('opens a page once', () => {
    openPage('usage');
    openSession('a');
    openPage('usage');
    expect(tabs.items.map((t) => t.key)).toEqual(['page:usage', 'session:a']);
    expect(tabs.active).toBe('page:usage');
  });

  it('saves only tabs that can be reopened', () => {
    openSession('a');
    openShell('/tmp');
    const saved = savedTabs(tabs.items, tabs.active);
    expect(saved.items.map((t) => t.key)).toEqual(['session:a']);
    expect(saved.active).toBe('session:a');
  });

  it('numbers shell tabs', () => {
    openShell('/tmp');
    openShell(null);
    expect(tabs.items.map((t) => t.kind === 'shell' && t.title)).toEqual(['shell 1', 'shell 2']);
  });
});
