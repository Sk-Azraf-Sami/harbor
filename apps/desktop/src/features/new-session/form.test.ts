import { describe, expect, it } from 'vitest';

import { type Draft, preview, problem, toForm } from './form';

const draft = (over: Partial<Draft> = {}): Draft => ({
  cwd: '/home/me/app',
  model: '',
  prompt: '',
  addDirs: '',
  worktree: false,
  branch: '',
  ...over,
});

describe('new session form', () => {
  it('turns blanks into nothing and splits extra folders', () => {
    expect(toForm(draft({ addDirs: '../a, ../b  ../c', prompt: '  ' }))).toEqual({
      cwd: '/home/me/app',
      model: null,
      prompt: null,
      addDirs: ['../a', '../b', '../c'],
      worktreeBranch: null,
    });
  });

  it('ignores the branch unless a worktree is wanted', () => {
    expect(toForm(draft({ branch: 'feat/x' })).worktreeBranch).toBeNull();
    expect(toForm(draft({ branch: 'feat/x', worktree: true })).worktreeBranch).toBe('feat/x');
  });

  it('reports what is missing', () => {
    expect(problem(draft({ cwd: ' ' }))).toBe('Choose a project folder.');
    expect(problem(draft({ worktree: true }))).toBe('Give the new branch a name.');
    expect(problem(draft())).toBeNull();
  });

  it('previews the commands, quoting the prompt', () => {
    expect(preview(draft({ model: 'opus', prompt: "don't break it", worktree: true, branch: 'feat/x' }))).toBe(
      [
        'git -C /home/me/app worktree add -b feat/x /home/me/app-feat-x',
        'cd /home/me/app-feat-x',
        `claude --model opus 'don'\\''t break it'`,
      ].join('\n'),
    );
  });
});
