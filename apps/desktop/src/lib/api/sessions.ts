import type { Session, Turn } from '@harbor/bindings';

import { call } from './client';
import { sampleSessions, sampleTranscript } from './fixtures';

export const listSessions = () => call<Session[]>('list_sessions', {}, sampleSessions);

export const getTranscript = (session: Pick<Session, 'project' | 'id'>) =>
  call<Turn[]>('get_transcript', { project: session.project, id: session.id }, sampleTranscript);
