export interface NewSessionForm {
  cwd: string;
  model: string | null;
  prompt: string | null;
  addDirs: string[];
  worktreeBranch: string | null;
}

export interface Draft {
  cwd: string;
  model: string;
  prompt: string;
  addDirs: string;
  worktree: boolean;
  branch: string;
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
