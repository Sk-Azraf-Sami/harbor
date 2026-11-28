import type { Schedule } from '@harbor/bindings';

import { call } from './client';

const sample = (): Schedule[] => [
  {
    id: 1,
    name: 'Morning review',
    cwd: '/home/me/work/shop-api',
    prompt: 'Review what changed since yesterday and list anything risky.',
    model: null,
    nextUnix: Math.floor(Date.now() / 1000) + 3600 * 14,
    repeat: 'daily',
    enabled: true,
    lastRunUnix: Math.floor(Date.now() / 1000) - 3600 * 10,
  },
];

export const listSchedules = () => call<Schedule[]>('list_schedules', {}, sample);

export const saveSchedule = (schedule: Schedule) =>
  call<Schedule>('save_schedule', { schedule }, () => ({ ...schedule, id: schedule.id || Date.now() }));

export const deleteSchedule = (id: number) => call<void>('delete_schedule', { id }, () => undefined);

/** Schedules whose time has come. Each is handed out once. */
export const takeDueSchedules = () => call<Schedule[]>('take_due_schedules', {}, () => []);
