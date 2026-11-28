import type { LiveStatus } from '@harbor/bindings';
import { describe, expect, it } from 'vitest';

import { live, setLive, turnedToUser } from './live.svelte';

const status = (sessionId: string, state: LiveStatus['state']): LiveStatus => ({
  sessionId,
  state,
  message: null,
  cwd: null,
  updatedUnix: 0,
});

describe('live status', () => {
  it('reports only sessions that went from working to needing the user', () => {
    const before = { a: status('a', 'running'), b: status('b', 'running'), c: status('c', 'done') };
    const after = [status('a', 'waiting'), status('b', 'running'), status('c', 'done'), status('d', 'done')];
    expect(turnedToUser(before, after).map((s) => s.sessionId)).toEqual(['a']);
  });

  it('replaces the whole set, so an ended session disappears', () => {
    setLive([status('a', 'running'), status('b', 'running')]);
    const changed = setLive([status('a', 'done')]);
    expect(changed.map((s) => s.sessionId)).toEqual(['a']);
    expect(Object.keys(live.bySession)).toEqual(['a']);
  });
});
