import type { Session } from '@harbor/bindings';

import { repoName } from '../../lib/utils/format';

export type View = { kind: 'all' } | { kind: 'pinned' } | { kind: 'repo'; cwd: string } | { kind: 'search' };

export interface Repository {
  cwd: string;
  name: string;
  count: number;
}

export function applyView(sessions: Session[], view: View): Session[] {
  if (view.kind === 'pinned') return sessions.filter((s) => s.pinned);
  if (view.kind === 'repo') return sessions.filter((s) => s.cwd === view.cwd);
  return sessions;
}

export function viewTitle(view: View): string {
  if (view.kind === 'pinned') return 'Pinned';
  if (view.kind === 'search') return 'Search';
  return view.kind === 'repo' ? repoName(view.cwd) : 'All sessions';
}

/** One entry per start folder, busiest first. Sessions with no known folder are left out. */
export function repositories(sessions: Session[]): Repository[] {
  const counts = new Map<string, number>();
  for (const { cwd } of sessions) if (cwd) counts.set(cwd, (counts.get(cwd) ?? 0) + 1);
  return [...counts]
    .map(([cwd, count]) => ({ cwd, name: repoName(cwd), count }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
}
