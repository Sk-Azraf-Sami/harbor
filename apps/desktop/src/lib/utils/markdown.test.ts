import { describe, expect, it } from 'vitest';

import { toBlocks, toSpans } from './markdown';

describe('toBlocks', () => {
  it('reads headings, bullets, paragraphs and fenced code', () => {
    const blocks = toBlocks(['# Title', '', 'First line', 'second line', '', '- one', '* two', '```', '# not a heading', '```', '#### Deep'].join('\n'));
    expect(blocks).toEqual([
      { kind: 'heading', level: 1, text: 'Title' },
      { kind: 'text', text: 'First line second line' },
      { kind: 'item', text: 'one', marker: '•' },
      { kind: 'item', text: 'two', marker: '•' },
      { kind: 'code', text: '# not a heading' },
      { kind: 'heading', level: 3, text: 'Deep' },
    ]);
  });

  it('keeps an unclosed code block', () => {
    expect(toBlocks('```\nlet x')).toEqual([{ kind: 'code', text: 'let x' }]);
  });
});

describe('numbered lists', () => {
  it('keeps the number as the marker', () => {
    expect(toBlocks('1. first\n2) second')).toEqual([
      { kind: 'item', text: 'first', marker: '1.' },
      { kind: 'item', text: 'second', marker: '2)' },
    ]);
  });
});

describe('toSpans', () => {
  it('reads bold, italic, code and links', () => {
    expect(toSpans('now **PREPROD** and *soon* `x*y*z` see [docs](https://x.test/a)')).toEqual([
      { kind: 'text', text: 'now ' },
      { kind: 'bold', text: 'PREPROD' },
      { kind: 'text', text: ' and ' },
      { kind: 'italic', text: 'soon' },
      { kind: 'text', text: ' ' },
      { kind: 'code', text: 'x*y*z' },
      { kind: 'text', text: ' see ' },
      { kind: 'link', text: 'docs', href: 'https://x.test/a' },
    ]);
  });

  it('leaves snake_case, lone stars and plain text alone', () => {
    for (const plain of ['use my_var_name here', '2 * 3 * 4', 'nothing special']) {
      expect(toSpans(plain)).toEqual([{ kind: 'text', text: plain }]);
    }
  });
});
