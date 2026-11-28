import { describe, expect, it } from 'vitest';

import { fontStack } from './fonts';

describe('fontStack', () => {
  it('puts a typed family first', () => {
    expect(fontStack(' Fira Code ', 'monospace')).toBe("'Fira Code', monospace");
  });

  it('falls back when nothing usable was typed', () => {
    expect(fontStack('', 'sans-serif')).toBe('sans-serif');
    expect(fontStack("';}", 'sans-serif')).toBe('sans-serif');
  });

  it('drops anything that could end the value', () => {
    expect(fontStack("x'; color: red", 'serif')).toBe("'x color red', serif");
  });
});
