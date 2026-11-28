import { describe, expect, it } from 'vitest';

import { toBlocks } from './markdown';

describe('toBlocks', () => {
  it('reads headings, bullets, paragraphs and fenced code', () => {
    const blocks = toBlocks(['# Title', '', 'First line', 'second line', '', '- one', '* two', '```', '# not a heading', '```', '#### Deep'].join('\n'));
    expect(blocks).toEqual([
      { kind: 'heading', level: 1, text: 'Title' },
      { kind: 'text', text: 'First line second line' },
      { kind: 'item', text: 'one' },
      { kind: 'item', text: 'two' },
      { kind: 'code', text: '# not a heading' },
      { kind: 'heading', level: 3, text: 'Deep' },
    ]);
  });

  it('keeps an unclosed code block', () => {
    expect(toBlocks('```\nlet x')).toEqual([{ kind: 'code', text: 'let x' }]);
  });
});
