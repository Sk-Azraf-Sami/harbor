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

type Hourly = { hourly: { hourUnix: number; model: string; fresh: number }[] };

/** New tokens since `sinceUnix`, optionally only for models whose name contains `model`. Counted by whole clock hours. */
export function tokensSince(sessions: Hourly[], sinceUnix: number, model?: string): number {
  let sum = 0;
  for (const s of sessions) {
    for (const h of s.hourly) if (h.hourUnix + 3600 > sinceUnix && (!model || h.model.includes(model))) sum += h.fresh;
  }
  return sum;
}

export interface LimitRow {
  name: string;
  used: number;
  budget: number;
  state: BudgetState;
}

export interface Limits {
  daily: number;
  fiveHour: number;
  week: number;
  weekFable: number;
}

/** Every budget that has been set, with what has been used against it. */
export function limitRows(sessions: (Hourly & { daily: DailyUsage[] })[], limits: Limits, now: Date): LimitRow[] {
  const at = Math.floor(now.getTime() / 1000);
  const rows: [string, number, number][] = [
    ['Last 5 hours', tokensSince(sessions, at - 5 * 3600), limits.fiveHour],
    ['Today', tokensToday(sessions, now), limits.daily],
    ['Last 7 days', tokensSince(sessions, at - 7 * 86_400), limits.week],
    ['Fable, last 7 days', tokensSince(sessions, at - 7 * 86_400, 'fable'), limits.weekFable],
  ];
  return rows.filter(([, , budget]) => budget > 0).map(([name, used, budget]) => ({ name, used, budget, state: budgetState(used, budget) }));
}

/** The budget closest to, or furthest past, its limit; null when none is set. */
export function tightest(rows: LimitRow[]): LimitRow | null {
  return rows.reduce<LimitRow | null>((worst, row) => (!worst || row.used / row.budget > worst.used / worst.budget ? row : worst), null);
}
