import type { Folder, Session } from '@harbor/bindings';

import { repoName } from '../../lib/utils/format';

export type View =
  | { kind: 'all' }
  | { kind: 'pinned' }
  | { kind: 'archived' }
  | { kind: 'folder'; id: number }
  | { kind: 'repo'; cwd: string }
  | { kind: 'search' };

export interface Repository {
  cwd: string;
  name: string;
  count: number;
}

export function applyView(sessions: Session[], view: View): Session[] {
  if (view.kind === 'archived') return sessions.filter((s) => s.archived);
  // Archiving hides a session everywhere except the Archived view.
  const kept = sessions.filter((s) => !s.archived);
  if (view.kind === 'pinned') return kept.filter((s) => s.pinned);
  if (view.kind === 'folder') return kept.filter((s) => s.folderId === view.id);
  if (view.kind === 'repo') return kept.filter((s) => s.cwd === view.cwd);
  return kept;
}

export function viewTitle(view: View, folders: Folder[] = []): string {
  if (view.kind === 'folder') return folders.find((f) => f.id === view.id)?.name ?? 'Folder';
  if (view.kind === 'pinned') return 'Pinned';
  if (view.kind === 'archived') return 'Archived';
  if (view.kind === 'search') return 'Search';
  return view.kind === 'repo' ? repoName(view.cwd) : 'All sessions';
}

/** One entry per start folder, busiest first. Archived sessions and ones with no known folder are left out. */
export function repositories(sessions: Session[]): Repository[] {
  const counts = new Map<string, number>();
  for (const { cwd, archived } of sessions) if (cwd && !archived) counts.set(cwd, (counts.get(cwd) ?? 0) + 1);
  return [...counts]
    .map(([cwd, count]) => ({ cwd, name: repoName(cwd), count }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
}
