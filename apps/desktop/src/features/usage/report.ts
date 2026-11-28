import type { DailyUsage } from '@harbor/bindings';

import { freshTokens } from '../../lib/utils/format';

export interface DayBar {
  day: string;
  label: string;
  fresh: number;
}

const pad = (n: number) => String(n).padStart(2, '0');

/** The calendar day on this computer's clock, written the way the backend writes days. */
export const localDay = (date: Date) => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

/** The last `count` calendar days ending today, with zero for days that had no activity. */
export function lastDays(days: DailyUsage[], count: number, today: Date): DayBar[] {
  const byDay = new Map(days.map((d) => [d.day, freshTokens(d.usage)]));
  return Array.from({ length: count }, (_, i) => {
    // Noon keeps the step back from landing on the wrong day when clocks change.
    const date = new Date(today.getFullYear(), today.getMonth(), today.getDate() - (count - 1 - i), 12);
    const day = localDay(date);
    const label = date.toLocaleDateString(undefined, { weekday: 'short', day: 'numeric' });
    return { day, label, fresh: byDay.get(day) ?? 0 };
  });
}

/** New tokens used today, by this computer's clock, across every session. */
export function tokensToday(sessions: { daily: DailyUsage[] }[], today: Date): number {
  const day = localDay(today);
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
