import type { Session } from '@harbor/bindings';
import { Channel, invoke } from '@tauri-apps/api/core';

type TerminalEvent = { kind: 'output'; bytes: number[] } | { kind: 'exit' };

export interface TerminalHandle {
  write(data: string): void;
  resize(cols: number, rows: number): void;
  close(): void;
}

interface Handlers {
  onOutput(bytes: Uint8Array): void;
  onExit(): void;
}

const inTauri = '__TAURI_INTERNALS__' in window;

export async function resumeSession(
  session: Pick<Session, 'project' | 'id'>,
  size: { cols: number; rows: number },
  handlers: Handlers,
): Promise<TerminalHandle> {
  if (!inTauri) return sampleTerminal(session, handlers);

  const events = new Channel<TerminalEvent>();
  events.onmessage = (event) =>
    event.kind === 'output' ? handlers.onOutput(new Uint8Array(event.bytes)) : handlers.onExit();

  const terminal = await invoke<number>('resume_session', { project: session.project, id: session.id, ...size, events });
  return {
    write: (data) => void invoke('terminal_write', { terminal, data }),
    resize: (cols, rows) => void invoke('terminal_resize', { terminal, cols, rows }),
    close: () => void invoke('terminal_close', { terminal }),
  };
}

function sampleTerminal(session: Pick<Session, 'id'>, handlers: Handlers): TerminalHandle {
  const say = (text: string) => handlers.onOutput(new TextEncoder().encode(text));
  say(`$ claude --resume ${session.id}\r\n\r\nSample terminal: the browser preview has no backend.\r\n> `);
  return { write: (data) => say(data === '\r' ? '\r\n> ' : data), resize: () => {}, close: () => {} };
}
