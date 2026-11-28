import { describe, expect, it } from 'vitest';

import { registerTerminal, sendToTerminal } from './terminals';

describe('terminals', () => {
  it('types into a registered terminal until it is removed', () => {
    const typed: string[] = [];
    const remove = registerTerminal('a', (data) => typed.push(data));
    expect(sendToTerminal('a', '/compact\r')).toBe(true);
    expect(sendToTerminal('b', 'x')).toBe(false);
    remove();
    expect(sendToTerminal('a', 'y')).toBe(false);
    expect(typed).toEqual(['/compact\r']);
  });

  it('an old terminal leaving does not remove its replacement', () => {
    const removeOld = registerTerminal('a', () => {});
    registerTerminal('a', () => {});
    removeOld();
    expect(sendToTerminal('a', 'x')).toBe(true);
  });
});
