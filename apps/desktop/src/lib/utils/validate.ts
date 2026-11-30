/** Each check returns a short sentence saying what is wrong, or null when the value is fine. */

export function folderPathProblem(path: string): string | null {
  const text = path.trim();
  if (!text) return 'Choose a project folder.';
  if (!text.startsWith('/')) return 'Give the full path, starting with /.';
  if (text.length > 1000) return 'That path is too long.';
  return null;
}

/** Git's own rules for a branch name, kept to the ones people actually trip over. */
export function branchProblem(name: string): string | null {
  const text = name.trim();
  if (!text) return 'Give the new branch a name.';
  if (text.length > 120) return 'That branch name is too long.';
  if (/[\s~^:?*[\\]/.test(text)) return 'A branch name cannot have spaces or any of ~ ^ : ? * [ \\';
  if (text.startsWith('-') || text.startsWith('/') || text.endsWith('/') || text.endsWith('.') || text.endsWith('.lock')) {
    return 'A branch name cannot start with - or /, or end with / or a dot.';
  }
  if (text.includes('..') || text.includes('//') || text.includes('@{')) return 'A branch name cannot contain .. or // or @{';
  return null;
}

/** Extra folders are typed as paths separated by spaces or commas. */
export function extraFoldersProblem(text: string): string | null {
  const paths = text.split(/[\s,]+/).filter(Boolean);
  if (paths.length > 20) return 'At most 20 extra folders.';
  const bad = paths.find((p) => p.startsWith('-'));
  return bad ? `“${bad}” looks like an option, not a folder.` : null;
}

export function requiredProblem(text: string, what: string, max: number): string | null {
  if (!text.trim()) return `${what} cannot be empty.`;
  return text.trim().length > max ? `${what} can be at most ${max} characters.` : null;
}

export interface Budget {
  /** Tokens; zero means no budget. */
  tokens: number;
  problem: string | null;
}

const MAX_BUDGET_TOKENS = 10_000_000_000;

/** A budget typed as a plain number of tokens, or with k or M: `500k`, `2.5M`, `750000`. Empty means none. */
export function parseBudget(text: string): Budget {
  const clean = text.trim().replaceAll(',', '').replaceAll(' ', '');
  if (clean === '') return { tokens: 0, problem: null };
  const parts = /^(\d+(?:\.\d+)?)([kKmM]?)$/.exec(clean);
  if (!parts) return { tokens: 0, problem: 'Type a number such as 500k, 2.5M or 750000.' };
  const scale = parts[2] === '' ? 1 : parts[2].toLowerCase() === 'k' ? 1_000 : 1_000_000;
  const tokens = Math.round(Number(parts[1]) * scale);
  if (tokens > MAX_BUDGET_TOKENS) return { tokens: 0, problem: 'That is more than any day could use.' };
  return { tokens, problem: null };
}

/** How a saved budget is written back into its field. */
export function formatBudget(tokens: number): string {
  if (!tokens) return '';
  if (tokens % 1_000_000 === 0) return `${tokens / 1_000_000}M`;
  if (tokens % 1_000 === 0) return `${tokens / 1_000}k`;
  return String(tokens);
}

/** A font name as CSS can take it. */
export function fontProblem(name: string): string | null {
  if (name.length > 60) return 'That font name is too long.';
  return /^[\p{L}\p{N} _-]*$/u.test(name) ? null : 'A font name has only letters, digits, spaces and dashes.';
}
