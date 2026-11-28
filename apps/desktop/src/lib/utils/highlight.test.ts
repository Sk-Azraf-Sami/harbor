import { describe, expect, it } from 'vitest';

import { languageOf, tokenize } from './highlight';

const kinds = (line: string, path: string) =>
  tokenize(line, languageOf(path))
    .filter((t) => t.kind)
    .map((t) => `${t.kind}:${t.text}`);

describe('tokenize', () => {
  it('colours keywords, calls, strings, numbers and comments', () => {
    expect(kinds(`const hits = search(tree, 'a // b', 3); // done`, 'a.ts')).toEqual([
      'kw:const',
      'fn:search',
      "str:'a // b'",
      'num:3',
      'com:// done',
    ]);
  });

  it('uses the right rules for each language', () => {
    expect(kinds('fn main() { let x = 1; } # no', 'a.rs')).toEqual(['kw:fn', 'fn:main', 'kw:let', 'num:1']);
    expect(kinds('def run(): # go', 'a.py')).toEqual(['kw:def', 'fn:run', 'com:# go']);
    expect(kinds('"name": true', 'a.json')).toEqual(['str:"name"', 'kw:true']);
  });

  it('keeps the text whole and leaves unknown files plain', () => {
    const line = '  if (a) return "x";';
    expect(tokenize(line, languageOf('a.tsx')).map((t) => t.text).join('')).toBe(line);
    expect(tokenize(line, languageOf('notes.txt'))).toEqual([{ kind: '', text: line }]);
  });
});
