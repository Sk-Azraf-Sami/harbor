import type { Session } from '@harbor/bindings';
import { describe, expect, it } from 'vitest';

import { applyView, repositories, viewTitle } from './views';

const session = (id: string, cwd: string | null, pinned = false) => ({ id, cwd, pinned }) as Session;

const SESSIONS = [
  session('a', '/home/me/work/shop-api', true),
  session('b', '/home/me/work/shop-api'),
  session('c', '/home/me/work/shop-web'),
  session('d', null),
];

describe('views', () => {
  it('filters by pin and by folder', () => {
    expect(applyView(SESSIONS, { kind: 'all' })).toHaveLength(4);
    expect(applyView(SESSIONS, { kind: 'pinned' }).map((s) => s.id)).toEqual(['a']);
    expect(applyView(SESSIONS, { kind: 'repo', cwd: '/home/me/work/shop-api' }).map((s) => s.id)).toEqual(['a', 'b']);
  });

  it('hides archived sessions everywhere but the Archived view', () => {
    const list = [...SESSIONS, { ...session('e', '/home/me/work/shop-api', true), archived: true }];
    expect(applyView(list, { kind: 'all' })).toHaveLength(4);
    expect(applyView(list, { kind: 'pinned' }).map((s) => s.id)).toEqual(['a']);
    expect(applyView(list, { kind: 'archived' }).map((s) => s.id)).toEqual(['e']);
    expect(repositories(list)[0].count).toBe(2);
  });

  it('shows the sessions of one folder', () => {
    const list = [{ ...session('f', null), folderId: 3 }, { ...session('g', null), folderId: 4 }];
    expect(applyView(list, { kind: 'folder', id: 3 }).map((s) => s.id)).toEqual(['f']);
    expect(viewTitle({ kind: 'folder', id: 3 }, [{ id: 3, name: 'Shop' }])).toBe('Shop');
    expect(viewTitle({ kind: 'folder', id: 9 }, [])).toBe('Folder');
  });

  it('names each view', () => {
    expect(viewTitle({ kind: 'all' })).toBe('All sessions');
    expect(viewTitle({ kind: 'repo', cwd: '/home/me/work/shop-api' })).toBe('shop-api');
  });

  it('lists folders busiest first and skips unknown ones', () => {
    expect(repositories(SESSIONS)).toEqual([
      { cwd: '/home/me/work/shop-api', name: 'shop-api', count: 2 },
      { cwd: '/home/me/work/shop-web', name: 'shop-web', count: 1 },
    ]);
  });
});
