import type { DiffLine } from '@harbor/bindings';
import { describe, expect, it } from 'vitest';

import { sideBySide } from './pairs';

const line = (kind: DiffLine['kind'], text: string): DiffLine => ({ kind, text, old: null, new: null });

describe('sideBySide', () => {
  it('pairs removed lines with the added lines that follow', () => {
    const rows = sideBySide([
      line('hunk', '@@'),
      line('context', 'a'),
      line('removed', 'old 1'),
      line('removed', 'old 2'),
      line('added', 'new 1'),
      line('context', 'b'),
      line('added', 'tail'),
    ]);
    const shape = rows.map((r) => ('hunk' in r ? 'hunk' : `${r.left?.text ?? '·'} | ${r.right?.text ?? '·'}`));
    expect(shape).toEqual(['hunk', 'a | a', 'old 1 | new 1', 'old 2 | ·', 'b | b', '· | tail']);
  });
});
