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
