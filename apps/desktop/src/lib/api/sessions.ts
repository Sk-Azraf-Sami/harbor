import type { Session } from '@harbor/bindings';

import { call } from './client';
import { sampleSessions } from './fixtures';

export const listSessions = () => call<Session[]>('list_sessions', {}, sampleSessions);
