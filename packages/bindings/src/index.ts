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
  archived: boolean;
  /** True when the title is one typed in Harbor. */
  renamed: boolean;
  folderId: number | null;
  title: string | null;
  cwd: string | null;
  gitBranch: string | null;
  model: string | null;
  permissionMode: string | null;
  messages: number;
  usage: TokenUsage;
  contextTokens: number;
  /** The most context the session has ever held. */
  peakContextTokens: number;
  /** New tokens by clock hour and model, for the last eight days. */
  hourly: { hourUnix: number; model: string; fresh: number }[];
  daily: DailyUsage[];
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

export interface DailyUsage {
  day: string;
  usage: TokenUsage;
}

export interface UsageBucket {
  name: string;
  usage: TokenUsage;
}

export interface SessionUsage {
  sessionId: string;
  title: string | null;
  repo: string;
  usage: TokenUsage;
}

export interface UsageReport {
  total: TokenUsage;
  sessions: number;
  days: DailyUsage[];
  byRepo: UsageBucket[];
  byModel: UsageBucket[];
  topSessions: SessionUsage[];
}

export interface BackgroundTask {
  kind: 'shell' | 'agent';
  label: string;
}

export interface FileTouch {
  path: string;
  op: 'read' | 'edited' | 'written';
  times: number;
}

export interface Activity {
  prompts: string[];
  files: FileTouch[];
  commands: string[];
  tasks: BackgroundTask[];
}

export interface ImagePreview {
  mime: string;
  before: string | null;
  after: string | null;
}

/** A group the user made in Harbor; unrelated to folders on disk. */
export interface Folder {
  id: number;
  name: string;
}

export interface DataPaths {
  sessions: string;
  database: string;
  database_saved: boolean;
  scripts: string;
}

export interface MemoryFile {
  scope: 'central' | 'local';
  name: string;
  path: string;
  content: string;
  tokens: number;
}

export type Scope = 'central' | 'local';

export interface ClaudeConfig {
  mcp: { scope: Scope; name: string; transport: string; target: string }[];
  hooks: { scope: Scope; event: string; matcher: string | null; command: string }[];
  permissions: { scope: Scope; kind: 'allow' | 'ask' | 'deny'; rule: string }[];
}

/** A prompt to start in a project folder at a set time. */
export interface Schedule {
  /** Zero until it has been saved. */
  id: number;
  name: string;
  cwd: string;
  prompt: string;
  model: string | null;
  nextUnix: number;
  repeat: 'once' | 'daily';
  enabled: boolean;
  lastRunUnix: number | null;
}

/** What a running session last reported through Harbor's Claude Code plugin. */
export interface LiveStatus {
  sessionId: string;
  state: 'running' | 'waiting' | 'done';
  message: string | null;
  cwd: string | null;
  updatedUnix: number;
}

/** Something pasted into a prompt, shown in the terminal only as `[Image #3]` or `[Pasted text #2]`. */
export interface Attachment {
  kind: 'image' | 'text';
  number: number;
  mime: string | null;
  text: string | null;
}

export interface PastedImage {
  mime: string;
  data: string;
}

/** One of the plan's usage windows, as Claude Code reports it to the status line. */
export interface PlanWindow {
  name: string;
  usedPercent: number;
  resetsAt: number | null;
}

export interface LiveContext {
  sessionId: string;
  size: number;
  usedPercent: number;
  updatedUnix: number;
}

export interface PlanStatus {
  windows: PlanWindow[];
  updatedUnix: number | null;
  contexts: LiveContext[];
}

export interface PlanSetup {
  enabled: boolean;
  current: string | null;
  proposed: string;
  settingsFile: string;
}
