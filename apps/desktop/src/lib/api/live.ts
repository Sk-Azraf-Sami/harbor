import type { LiveStatus } from '@harbor/bindings';

import { call } from './client';

const now = () => Math.floor(Date.now() / 1000);

export const getLiveStatus = () =>
  call<LiveStatus[]>('get_live_status', {}, () => [
    { sessionId: 's1', state: 'waiting', message: 'Claude needs your permission to use Bash', cwd: null, updatedUnix: now() - 40 },
    { sessionId: 's3', state: 'running', message: null, cwd: null, updatedUnix: now() - 5 },
    { sessionId: 's5', state: 'done', message: null, cwd: null, updatedUnix: now() - 600 },
  ]);

export const notify = (title: string, body: string) => call<void>('notify', { title, body }, () => undefined);
