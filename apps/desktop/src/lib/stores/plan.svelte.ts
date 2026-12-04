import type { LiveContext, PlanStatus, PlanWindow } from '@harbor/bindings';

/** What Claude Code last told the status line. Empty unless the user has switched that on. */
export const plan = $state({ status: { windows: [], updatedUnix: null, contexts: [] } as PlanStatus });

const NAMES: Record<string, string> = { five_hour: '5-hour limit', seven_day: 'Weekly limit', spend_limit: 'Spend limit' };

/** A readable name for a window; one Harbor has not seen before keeps Claude Code's own name, spaced out. */
export function windowName(window: PlanWindow): string {
  return NAMES[window.name] ?? window.name.replaceAll('_', ' ');
}

/** "in 2 h 10 min", "in 3 days", or the empty string when the time is unknown or past. */
export function resetsIn(window: PlanWindow, nowUnix: number): string {
  const left = (window.resetsAt ?? 0) - nowUnix;
  if (left <= 0) return '';
  if (left >= 2 * 86_400) return `in ${Math.round(left / 86_400)} days`;
  if (left >= 3600) return `in ${Math.floor(left / 3600)} h ${Math.round((left % 3600) / 60)} min`;
  return `in ${Math.max(1, Math.round(left / 60))} min`;
}

export type PlanLevel = 'ok' | 'near' | 'over';

export function planLevel(window: PlanWindow): PlanLevel {
  if (window.usedPercent >= 100) return 'over';
  return window.usedPercent >= 80 ? 'near' : 'ok';
}

/** The window closest to its limit. */
export function fullest(windows: PlanWindow[]): PlanWindow | null {
  return windows.reduce<PlanWindow | null>((worst, w) => (!worst || w.usedPercent > worst.usedPercent ? w : worst), null);
}

export function contextOf(sessionId: string): LiveContext | null {
  return plan.status.contexts.find((c) => c.sessionId === sessionId) ?? null;
}
