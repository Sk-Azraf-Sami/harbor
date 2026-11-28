// Mirrors harbor-domain by hand until scripts/gen-bindings exists; then this file is generated.
export interface TokenUsage {
  input: number;
  output: number;
  cacheRead: number;
  cacheWrite: number;
}

export interface Session {
  id: string;
  project: string;
  updatedUnix: number | null;
  pinned: boolean;
  title: string | null;
  cwd: string | null;
  gitBranch: string | null;
  model: string | null;
  permissionMode: string | null;
  messages: number;
  usage: TokenUsage;
  contextTokens: number;
}

export interface Turn {
  role: 'user' | 'assistant';
  text: string;
  tools: string[];
}

export type FileState = 'modified' | 'added' | 'deleted' | 'renamed' | 'untracked' | 'conflicted';

export interface ChangedFile {
  path: string;
  state: FileState;
}

export interface GitStatus {
  branch: string | null;
  ahead: number;
  behind: number;
  files: ChangedFile[];
}

export interface DiffLine {
  kind: 'context' | 'added' | 'removed' | 'hunk';
  old: number | null;
  new: number | null;
  text: string;
}

export interface FileDiff {
  lines: DiffLine[];
  added: number;
  removed: number;
  binary: boolean;
  truncated: boolean;
}

export interface SearchMatch {
  role: 'user' | 'assistant';
  before: string;
  hit: string;
  after: string;
}

export interface SearchHit {
  sessionId: string;
  title: string | null;
  matches: SearchMatch[];
  total: number;
}
