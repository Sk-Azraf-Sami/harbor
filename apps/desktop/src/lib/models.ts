export interface ModelChoice {
  value: string;
  label: string;
  group?: string;
}

const NEWEST = 'Always the newest version';
const EXACT = 'One exact version';
const USED = 'Used in your sessions';

/** What Claude Code's `--model` flag is given. Empty leaves the flag out. */
export const BUILT_IN: ModelChoice[] = [
  { value: '', label: 'Not set: use Claude Code’s own setting' },
  { value: 'fable', label: 'Fable (newest)', group: NEWEST },
  { value: 'opus', label: 'Opus (newest)', group: NEWEST },
  { value: 'sonnet', label: 'Sonnet (newest)', group: NEWEST },
  { value: 'haiku', label: 'Haiku (newest)', group: NEWEST },
  { value: 'claude-fable-5-2', label: 'Fable 5.2', group: EXACT },
  { value: 'claude-opus-5-5', label: 'Opus 5.5', group: EXACT },
  { value: 'claude-sonnet-5-5', label: 'Sonnet 5.5', group: EXACT },
  { value: 'claude-haiku-5-5', label: 'Haiku 5.5', group: EXACT },
];

/** `claude-opus-4-7` or `claude-opus-4-7-20260101` as "Opus 4.7"; anything else as it is. */
export function modelName(id: string): string {
  const parts = /^claude-([a-z]+)-(\d+)(?:-(\d{1,2}))?(?:-\d{6,})?(\[.*\])?$/.exec(id);
  if (!parts) return id;
  const family = parts[1][0].toUpperCase() + parts[1].slice(1);
  return `${family} ${parts[2]}${parts[3] ? `.${parts[3]}` : ''}${parts[4] ? ` ${parts[4]}` : ''}`;
}

/** The built-in choices, then models seen in the user's own sessions, then the current value if it is neither. */
export function modelChoices(used: string[], current = ''): ModelChoice[] {
  const known = new Set(BUILT_IN.map((m) => m.value));
  const extra: ModelChoice[] = [];
  for (const id of [...used].sort()) {
    if (!id || known.has(id) || id.startsWith('<')) continue;
    known.add(id);
    const name = modelName(id);
    extra.push({ value: id, label: name === id ? id : `${name}  ·  ${id}`, group: USED });
  }
  if (!known.has(current)) extra.push({ value: current, label: current, group: 'Typed by you' });
  return [...BUILT_IN, ...extra];
}

/** A model id as Claude Code accepts it: letters, digits and a few marks. */
export function modelProblem(id: string): string | null {
  if (id === '') return null;
  if (id.length > 80) return 'That model name is too long.';
  return /^[A-Za-z0-9][A-Za-z0-9._:[\]-]*$/.test(id) ? null : 'A model name has only letters, digits, dots and dashes.';
}
