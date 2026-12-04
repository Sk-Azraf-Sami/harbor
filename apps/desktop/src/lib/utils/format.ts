const STANDARD_WINDOW = 200_000;
const LARGE_WINDOW = 1_000_000;

type Sized = { contextTokens: number; peakContextTokens?: number; model?: string | null };

/**
 * Session files do not record the window size. A session that has ever held more than the standard
 * window must be on the large one, and stays there after compacting brings it back under the line.
 */
export function contextWindow(session: Sized): number {
  const most = Math.max(session.contextTokens, session.peakContextTokens ?? 0);
  return most > STANDARD_WINDOW || session.model?.includes('[1m]') ? LARGE_WINDOW : STANDARD_WINDOW;
}

export function formatTokens(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(2)}M`;
  if (n >= 1_000) return `${Math.round(n / 1_000)}k`;
  return String(n);
}

/** Tokens sent or written for the first time; cached reads are the cheap remainder. */
export function freshTokens(usage: { input: number; output: number; cacheWrite: number }): number {
  return usage.input + usage.output + usage.cacheWrite;
}

export function contextPercent(session: Sized): number {
  return Math.min(100, Math.round((session.contextTokens / contextWindow(session)) * 100));
}

export type ContextLevel = 'ok' | 'high' | 'crit';

export function contextLevel(percent: number): ContextLevel {
  if (percent >= 90) return 'crit';
  return percent >= 75 ? 'high' : 'ok';
}

const IMAGE = /\.(png|jpe?g|gif|webp|avif|svg)$/i;

export const isImage = (path: string) => IMAGE.test(path);

export function repoName(cwd: string | null): string {
  if (!cwd) return 'Unknown folder';
  const home = /^\/(home|Users)\/[^/]+\/?$/.test(cwd);
  return home ? 'Home folder' : (cwd.split('/').filter(Boolean).pop() ?? cwd);
}

/** `feat/SHOP-128-x` → `SHOP-128`, `feat/57-coupon-rules` → `#57`. */
export function ticketOf(branch: string | null): string | null {
  if (!branch) return null;
  const key = /([A-Z]{2,}-\d+)/.exec(branch);
  if (key) return key[1];
  const num = /(?:^|\/)(\d+)-/.exec(branch);
  return num ? `#${num[1]}` : null;
}

const DAY = 86_400;

function startOfDay(unix: number): number {
  const d = new Date(unix * 1000);
  d.setHours(0, 0, 0, 0);
  return d.getTime() / 1000;
}

export type DayGroup = 'Today' | 'Yesterday' | 'This week' | 'Older';

export function dayGroup(unix: number | null, now: number): DayGroup {
  if (unix === null) return 'Older';
  const days = Math.round((startOfDay(now) - startOfDay(unix)) / DAY);
  if (days <= 0) return 'Today';
  if (days === 1) return 'Yesterday';
  return days < 7 ? 'This week' : 'Older';
}

export function relativeTime(unix: number | null, now: number): string {
  if (unix === null) return '';
  const s = Math.max(0, now - unix);
  if (s < 60) return 'Just now';
  if (s < 3600) return `${Math.floor(s / 60)} min ago`;
  if (s < DAY && dayGroup(unix, now) === 'Today') return `${Math.floor(s / 3600)} h ago`;
  if (dayGroup(unix, now) === 'Yesterday') return 'Yesterday';
  return new Date(unix * 1000).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
}
