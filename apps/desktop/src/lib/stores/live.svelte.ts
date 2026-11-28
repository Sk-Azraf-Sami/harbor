import type { LiveStatus } from '@harbor/bindings';

export const LIVE_LABELS = { running: 'Working', waiting: 'Needs you', done: 'Finished' } as const;

/** Live status by session id. Empty unless Harbor's Claude Code plugin is installed. */
export const live = $state({ bySession: {} as Record<string, LiveStatus> });

/** A session that has just started needing the user or just finished; these are worth a notification. */
export function turnedToUser(before: Record<string, LiveStatus>, after: LiveStatus[]): LiveStatus[] {
  return after.filter((now) => now.state !== 'running' && before[now.sessionId]?.state === 'running');
}

export function setLive(list: LiveStatus[]): LiveStatus[] {
  const changed = turnedToUser(live.bySession, list);
  live.bySession = Object.fromEntries(list.map((s) => [s.sessionId, s]));
  return changed;
}
