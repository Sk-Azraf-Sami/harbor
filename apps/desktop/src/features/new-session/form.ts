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

export const MODELS = [
  { value: '', label: 'Default' },
  { value: 'opus', label: 'Opus' },
  { value: 'sonnet', label: 'Sonnet' },
  { value: 'haiku', label: 'Haiku' },
];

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

export function problem(draft: Draft): string | null {
  if (!draft.cwd.trim()) return 'Choose a project folder.';
  if (draft.worktree && !draft.branch.trim()) return 'Give the new branch a name.';
  return null;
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
