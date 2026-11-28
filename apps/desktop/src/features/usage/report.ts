import type { DailyUsage } from '@harbor/bindings';

import { freshTokens } from '../../lib/utils/format';

export interface DayBar {
  day: string;
  label: string;
  fresh: number;
}

/** The last `count` calendar days ending today, with zero for days that had no activity. */
export function lastDays(days: DailyUsage[], count: number, today: Date): DayBar[] {
  const byDay = new Map(days.map((d) => [d.day, freshTokens(d.usage)]));
  return Array.from({ length: count }, (_, i) => {
    const date = new Date(Date.UTC(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate() - (count - 1 - i)));
    const day = date.toISOString().slice(0, 10);
    const label = date.toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', timeZone: 'UTC' });
    return { day, label, fresh: byDay.get(day) ?? 0 };
  });
}

/** New tokens used today across every session. Days are UTC, as in the session files. */
export function tokensToday(sessions: { daily: DailyUsage[] }[], today: Date): number {
  const day = today.toISOString().slice(0, 10);
  let sum = 0;
  for (const s of sessions) for (const d of s.daily) if (d.day === day) sum += freshTokens(d.usage);
  return sum;
}

export type BudgetState = 'off' | 'ok' | 'near' | 'over';

const NEAR = 0.8;

/** A budget of zero means none was set. */
export function budgetState(used: number, budget: number): BudgetState {
  if (budget <= 0) return 'off';
  if (used >= budget) return 'over';
  return used >= budget * NEAR ? 'near' : 'ok';
}
