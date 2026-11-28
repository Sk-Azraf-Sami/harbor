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
