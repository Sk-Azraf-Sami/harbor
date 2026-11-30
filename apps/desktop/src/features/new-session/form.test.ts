import { describe, expect, it } from 'vitest';

import { createdSession, type Draft, preview, problem, problems, toForm } from './form';

const draft = (over: Partial<Draft> = {}): Draft => ({
  cwd: '/home/me/app',
  model: '',
  prompt: '',
  addDirs: '',
  worktree: false,
  branch: '',
  folderId: null,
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
      folderId: null,
    });
  });

  it('ignores the branch unless a worktree is wanted', () => {
    expect(toForm(draft({ branch: 'feat/x' })).worktreeBranch).toBeNull();
    expect(toForm(draft({ branch: 'feat/x', worktree: true })).worktreeBranch).toBe('feat/x');
  });

  it('reports what is missing', () => {
    expect(problem(draft({ cwd: ' ' }))).toBe('Choose a project folder.');
    expect(problem(draft({ worktree: true }))).toBe('Give the new branch a name.');
    expect(problems(draft({ cwd: 'app', addDirs: '--x', model: 'bad model' }))).toMatchObject({
      cwd: expect.stringMatching(/full path/),
      addDirs: expect.stringMatching(/option/),
      model: expect.any(String),
    });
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

describe('createdSession', () => {
  const form = { cwd: '/w/app', worktreeBranch: null };
  const before = new Set(['old']);

  it('finds the one new session in the folder', () => {
    const after = [{ id: 'old', cwd: '/w/app' }, { id: 'new', cwd: '/w/app' }, { id: 'other', cwd: '/w/else' }];
    expect(createdSession(before, after, form)?.id).toBe('new');
  });

  it('gives up when none or several appeared', () => {
    expect(createdSession(before, [{ id: 'old', cwd: '/w/app' }], form)).toBeNull();
    const two = [{ id: 'a', cwd: '/w/app' }, { id: 'b', cwd: '/w/app' }];
    expect(createdSession(before, two, form)).toBeNull();
  });

  it('looks in the new worktree folder when one was made', () => {
    const after = [{ id: 'new', cwd: '/w/app-feat-x' }];
    expect(createdSession(before, after, { cwd: '/w/app', worktreeBranch: 'feat/x' })?.id).toBe('new');
  });
});
