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
