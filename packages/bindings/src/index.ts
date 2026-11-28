// Mirrors harbor-domain by hand until scripts/gen-bindings exists; then this file is generated.
export interface Session {
  id: string;
  project: string;
  updatedUnix: number | null;
}

export interface TokenUsage {
  input: number;
  output: number;
  cacheRead: number;
  cacheWrite: number;
}
