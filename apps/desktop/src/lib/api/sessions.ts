import type {
  Attachment,
  PastedImage,
  ClaudeConfig,
  Activity,
  FileDiff,
  GitStatus,
  ImagePreview,
  DataPaths,
  MemoryFile,
  SearchHit,
  Session,
  Turn,
  UsageReport,
} from '@harbor/bindings';

import { call } from './client';
import {
  sampleActivity,
  sampleDiff,
  sampleGitStatus,
  sampleImage,
  sampleMemory,
  sampleSearch,
  sampleSessions,
  sampleTranscript,
  sampleUsage,
} from './fixtures';

export const listSessions = () => call<Session[]>('list_sessions', {}, sampleSessions);

export const getTranscript = (session: Pick<Session, 'project' | 'id'>) =>
  call<Turn[]>('get_transcript', { project: session.project, id: session.id }, sampleTranscript);

export const getGitStatus = (session: Pick<Session, 'project' | 'id'>) =>
  call<GitStatus | null>('get_git_status', { project: session.project, id: session.id }, sampleGitStatus);

export const setPinned = (id: string, pinned: boolean) => call<void>('set_pinned', { id, pinned }, () => undefined);

export const getFileDiff = (session: Pick<Session, 'project' | 'id'>, file: string) =>
  call<FileDiff>('get_file_diff', { project: session.project, id: session.id, file }, sampleDiff);

export const searchSessions = (query: string, regex: boolean) =>
  call<SearchHit[]>('search_sessions', { query, regex }, sampleSearch);

export const getUsageReport = () => call<UsageReport>('get_usage_report', {}, sampleUsage);

export const getActivity = (session: Pick<Session, 'project' | 'id'>) =>
  call<Activity>('get_activity', { project: session.project, id: session.id }, sampleActivity);

export const getImagePreview = (session: Pick<Session, 'project' | 'id'>, file: string) =>
  call<ImagePreview>('get_image_preview', { project: session.project, id: session.id, file }, sampleImage);

export const getMemory = (session: Pick<Session, 'project' | 'id'> | null) =>
  call<MemoryFile[]>('get_memory', { project: session?.project ?? null, id: session?.id ?? null }, sampleMemory);

export const getDataPaths = () =>
  call<DataPaths>('get_data_paths', {}, () => ({
    sessions: '/home/me/.claude/projects',
    database: '/home/me/.config/harbor/harbor.db',
    database_saved: true,
    scripts: '/home/me/.config/harbor/scripts',
  }));

export const setArchived = (id: string, archived: boolean) => call<void>('set_archived', { id, archived }, () => undefined);

export const renameSession = (id: string, title: string) => call<void>('rename_session', { id, title }, () => undefined);

export const EXPORT_FORMATS = { markdown: 'Markdown', json: 'JSON', html: 'HTML page' } as const;
export type ExportFormat = keyof typeof EXPORT_FORMATS;

/** Returns the path of the file that was written. */
export const exportSession = (session: Pick<Session, 'project' | 'id'>, format: ExportFormat) =>
  call<string>('export_session', { project: session.project, id: session.id, format }, () => `/home/me/Downloads/session.${format}`);

/** Opens the session's folder, or one file inside it, in an editor on this computer. */
export const openInEditor = (editor: string, session: Pick<Session, 'project' | 'id'>, file: string | null = null) =>
  call<void>('open_in_editor', { editor, project: session.project, id: session.id, file }, () => undefined);

/** Opens the system's own terminal in the session's folder. */
export const openExternalTerminal = (session: Pick<Session, 'project' | 'id'>) =>
  call<void>('open_external_terminal', { project: session.project, id: session.id }, () => undefined);

export const getConfig = (session: Pick<Session, 'project' | 'id'> | null) =>
  call<ClaudeConfig>('get_config', { project: session?.project ?? null, id: session?.id ?? null }, () => ({
    mcp: [
      { scope: 'central', name: 'jira', transport: 'stdio', target: 'npx -y jira-mcp' },
      { scope: 'local', name: 'docs', transport: 'http', target: 'https://docs.example.test/mcp' },
    ],
    hooks: [{ scope: 'central', event: 'PreToolUse', matcher: 'Bash', command: '~/.claude/hooks/check-command.sh' }],
    permissions: [
      { scope: 'central', kind: 'allow', rule: 'Bash(git status)' },
      { scope: 'local', kind: 'ask', rule: 'Bash(npm publish:*)' },
      { scope: 'central', kind: 'deny', rule: 'Read(.env)' },
    ],
  }));

/** Moves the session's files to the desktop's trash. Refused while the session looks to be running. */
export const deleteSession = (session: Pick<Session, 'project' | 'id'>) =>
  call<void>('delete_session', { project: session.project, id: session.id }, () => undefined);

const SAMPLE_PIXEL = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';

export const getAttachments = (session: Pick<Session, 'project' | 'id'>) =>
  call<Attachment[]>('get_attachments', { project: session.project, id: session.id }, () => [
    { kind: 'image', number: 1, mime: 'image/png', text: null },
    { kind: 'text', number: 2, mime: null, text: 'Error: total is negative\n  at cartTotal (src/cart/total.ts:12)\n  at checkout (src/checkout.ts:40)' },
  ]);

export const getPastedImage = (session: Pick<Session, 'project' | 'id'>, number: number) =>
  call<PastedImage | null>('get_pasted_image', { project: session.project, id: session.id, number }, () => ({
    mime: 'image/png',
    data: SAMPLE_PIXEL,
  }));
