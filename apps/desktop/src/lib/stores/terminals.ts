/** Running terminals by tab key, so other parts of the window can type into one. */
const writers = new Map<string, (data: string) => void>();

export function registerTerminal(key: string, write: (data: string) => void): () => void {
  writers.set(key, write);
  return () => {
    if (writers.get(key) === write) writers.delete(key);
  };
}

/** False when that tab has no running terminal. */
export function sendToTerminal(key: string, data: string): boolean {
  const write = writers.get(key);
  write?.(data);
  return write !== undefined;
}
