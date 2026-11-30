import { describe, expect, it } from 'vitest';

import { branchProblem, extraFoldersProblem, folderPathProblem, fontProblem, formatBudget, parseBudget, requiredProblem } from './validate';

describe('validate', () => {
  it('wants a full folder path', () => {
    expect(folderPathProblem('/home/me/app')).toBeNull();
    expect(folderPathProblem('  ')).toBe('Choose a project folder.');
    expect(folderPathProblem('app')).toMatch(/full path/);
  });

  it('applies git branch rules', () => {
    for (const ok of ['feat/cart-total', 'fix-57', 'release/1.2']) expect(branchProblem(ok)).toBeNull();
    for (const bad of ['', 'two words', '-x', 'a..b', 'end/', 'x.lock', 'a:b']) expect(branchProblem(bad)).not.toBeNull();
  });

  it('refuses options in the extra folders', () => {
    expect(extraFoldersProblem('../shared, /tmp/x')).toBeNull();
    expect(extraFoldersProblem('../shared --dangerous')).toMatch(/option/);
  });

  it('reads budgets with k and M and writes them back the same way', () => {
    expect(parseBudget('500k')).toEqual({ tokens: 500_000, problem: null });
    expect(parseBudget(' 2.5 M ')).toEqual({ tokens: 2_500_000, problem: null });
    expect(parseBudget('750,000').tokens).toBe(750_000);
    expect(parseBudget('')).toEqual({ tokens: 0, problem: null });
    expect(parseBudget('lots').problem).not.toBeNull();
    expect(parseBudget('-5').problem).not.toBeNull();
    expect(formatBudget(500_000)).toBe('500k');
    expect(formatBudget(2_000_000)).toBe('2M');
    expect(formatBudget(1234)).toBe('1234');
    expect(formatBudget(0)).toBe('');
  });

  it('checks required text and font names', () => {
    expect(requiredProblem(' ', 'A name', 10)).toBe('A name cannot be empty.');
    expect(requiredProblem('x'.repeat(11), 'A name', 10)).toMatch(/at most 10/);
    expect(fontProblem('Fira Code')).toBeNull();
    expect(fontProblem("x'; color: red")).not.toBeNull();
  });
});
