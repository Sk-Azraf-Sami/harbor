import type { Folder, Session } from '@harbor/bindings';

import { repoName } from '../../lib/utils/format';

export type View =
  | { kind: 'all' }
  | { kind: 'pinned' }
  | { kind: 'archived' }
  | { kind: 'activity' }
  | { kind: 'folder'; id: number }
  | { kind: 'repo'; cwd: string; branch?: string }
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
  if (view.kind === 'repo') {
    return kept.filter((s) => s.cwd === view.cwd && (view.branch === undefined || s.gitBranch === view.branch));
  }
  return kept;
}

export function viewTitle(view: View, folders: Folder[] = []): string {
  if (view.kind === 'folder') return folders.find((f) => f.id === view.id)?.name ?? 'Folder';
  if (view.kind === 'pinned') return 'Pinned';
  if (view.kind === 'archived') return 'Archived';
  if (view.kind === 'activity') return 'Activity';
  if (view.kind === 'search') return 'Search';
  if (view.kind === 'repo') return view.branch ? `${repoName(view.cwd)} ⎇ ${view.branch}` : repoName(view.cwd);
  return 'All sessions';
}

/** One entry per start folder, busiest first. Archived sessions and ones with no known folder are left out. */
export function repositories(sessions: Session[]): Repository[] {
  const counts = new Map<string, number>();
  for (const { cwd, archived } of sessions) if (cwd && !archived) counts.set(cwd, (counts.get(cwd) ?? 0) + 1);
  return [...counts]
    .map(([cwd, count]) => ({ cwd, name: repoName(cwd), count }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
}

/** Branches the sessions of one start folder were on, busiest first. Sessions with no recorded branch are left out. */
export function branches(sessions: Session[], cwd: string): { name: string; count: number }[] {
  const counts = new Map<string, number>();
  for (const s of sessions) {
    if (s.cwd === cwd && !s.archived && s.gitBranch) counts.set(s.gitBranch, (counts.get(s.gitBranch) ?? 0) + 1);
  }
  return [...counts].map(([name, count]) => ({ name, count })).sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
}

const URGENCY = { waiting: 0, running: 1, done: 2 } as const;

/** Sessions that have reported a live state, the ones needing the user first. */
export function activity<S extends { id: string }>(
  sessions: S[],
  live: Record<string, { state: keyof typeof URGENCY; updatedUnix: number }>,
): S[] {
  return sessions
    .filter((s) => live[s.id])
    .sort((a, b) => URGENCY[live[a.id].state] - URGENCY[live[b.id].state] || live[b.id].updatedUnix - live[a.id].updatedUnix);
}

/**
 * A freshly read list, but with the old object kept for every session that has not changed.
 * Panels re-read their data when their session object changes, so this keeps a refresh from disturbing the rest.
 */
export function mergeSessions<S extends { id: string }>(old: S[], fresh: S[]): S[] {
  const before = new Map(old.map((s) => [s.id, s]));
  let same = old.length === fresh.length;
  const merged = fresh.map((next, i) => {
    const prev = before.get(next.id);
    const kept = prev && JSON.stringify(prev) === JSON.stringify(next) ? prev : next;
    if (kept !== old[i]) same = false;
    return kept;
  });
  return same ? old : merged;
}
