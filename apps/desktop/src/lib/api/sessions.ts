import type { GitStatus, Session, Turn } from '@harbor/bindings';

import { call } from './client';
import { sampleGitStatus, sampleSessions, sampleTranscript } from './fixtures';

export const listSessions = () => call<Session[]>('list_sessions', {}, sampleSessions);

export const getTranscript = (session: Pick<Session, 'project' | 'id'>) =>
  call<Turn[]>('get_transcript', { project: session.project, id: session.id }, sampleTranscript);

export const getGitStatus = (session: Pick<Session, 'project' | 'id'>) =>
  call<GitStatus | null>('get_git_status', { project: session.project, id: session.id }, sampleGitStatus);

export const setPinned = (id: string, pinned: boolean) => call<void>('set_pinned', { id, pinned }, () => undefined);
