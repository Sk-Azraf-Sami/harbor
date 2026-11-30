import { modelProblem } from '../../lib/models';
import { branchProblem, extraFoldersProblem, folderPathProblem } from '../../lib/utils/validate';

const MAX_PROMPT_CHARS = 20_000;

export interface NewSessionForm {
  cwd: string;
  model: string | null;
  prompt: string | null;
  addDirs: string[];
  worktreeBranch: string | null;
  /** The Harbor folder to put the session in once Claude Code has created it. */
  folderId: number | null;
}

export interface Draft {
  cwd: string;
  model: string;
  prompt: string;
  addDirs: string;
  worktree: boolean;
  branch: string;
  folderId: number | null;
}

export function toForm(draft: Draft): NewSessionForm {
  return {
    cwd: draft.cwd.trim(),
    model: draft.model || null,
    prompt: draft.prompt.trim() || null,
    addDirs: draft.addDirs.split(/[\s,]+/).filter(Boolean),
    worktreeBranch: draft.worktree ? draft.branch.trim() || null : null,
    folderId: draft.folderId,
  };
}

/** What is wrong with each field, by field. An empty object means the form can be sent. */
export function problems(draft: Draft): Partial<Record<'cwd' | 'branch' | 'addDirs' | 'model' | 'prompt', string>> {
  const found = {
    cwd: folderPathProblem(draft.cwd),
    branch: draft.worktree ? branchProblem(draft.branch) : null,
    addDirs: extraFoldersProblem(draft.addDirs),
    model: modelProblem(draft.model),
    prompt: draft.prompt.length > MAX_PROMPT_CHARS ? `A starting prompt can be at most ${MAX_PROMPT_CHARS} characters.` : null,
  };
  return Object.fromEntries(Object.entries(found).filter(([, problem]) => problem !== null));
}

/** The first thing wrong, for callers that only need to know whether the form can be sent. */
export function problem(draft: Draft): string | null {
  return Object.values(problems(draft))[0] ?? null;
}

const quote = (text: string) => `'${text.replaceAll("'", `'\\''`)}'`;

/** What will run, written the way a person would type it. Shown for trust; the backend builds the real command. */
export function preview(draft: Draft): string {
  const form = toForm(draft);
  const cwd = form.cwd || '<folder>';
  const lines: string[] = [];
  let folder = cwd;
  if (form.worktreeBranch) {
    folder = `${cwd}-${form.worktreeBranch.replace(/[^a-zA-Z0-9]/g, '-')}`;
    lines.push(`git -C ${cwd} worktree add -b ${form.worktreeBranch} ${folder}`);
  }
  lines.push(`cd ${folder}`);
  const args = [
    ...(form.model ? ['--model', form.model] : []),
    ...form.addDirs.flatMap((dir) => ['--add-dir', dir]),
    ...(form.prompt ? [quote(form.prompt)] : []),
  ];
  lines.push(['claude', ...args].join(' '));
  return lines.join('\n');
}

/** The one session that appeared in `folder` (or its new worktree) since `before` was taken; null when unsure. */
export function createdSession<S extends { id: string; cwd: string | null }>(
  before: ReadonlySet<string>,
  after: S[],
  form: Pick<NewSessionForm, 'cwd' | 'worktreeBranch'>,
): S | null {
  const fresh = after.filter((s) => {
    if (before.has(s.id) || !s.cwd) return false;
    return form.worktreeBranch ? s.cwd.startsWith(`${form.cwd}-`) : s.cwd === form.cwd;
  });
  return fresh.length === 1 ? fresh[0] : null;
}
