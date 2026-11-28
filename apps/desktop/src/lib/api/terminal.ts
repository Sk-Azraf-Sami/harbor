import type { Session } from '@harbor/bindings';
import { Channel, invoke } from '@tauri-apps/api/core';

import type { NewSessionForm } from '../../features/new-session/form';

type TerminalEvent = { kind: 'output'; bytes: number[] } | { kind: 'exit' };

export interface TerminalHandle {
  write(data: string): void;
  resize(cols: number, rows: number): void;
  close(): void;
}

export interface TerminalHandlers {
  onOutput(bytes: Uint8Array): void;
  onExit(): void;
}

export type TerminalSize = { cols: number; rows: number };

/** Starts a terminal. Each kind of tab supplies its own. */
export type TerminalStarter = (size: TerminalSize, handlers: TerminalHandlers) => Promise<TerminalHandle>;

const inTauri = '__TAURI_INTERNALS__' in window;

async function start(command: string, args: Record<string, unknown>, banner: string, handlers: TerminalHandlers) {
  if (!inTauri) return sampleTerminal(banner, handlers);

  const events = new Channel<TerminalEvent>();
  events.onmessage = (event) =>
    event.kind === 'output' ? handlers.onOutput(new Uint8Array(event.bytes)) : handlers.onExit();

  const terminal = await invoke<number>(command, { ...args, events });
  return {
    write: (data: string) => void invoke('terminal_write', { terminal, data }),
    resize: (cols: number, rows: number) => void invoke('terminal_resize', { terminal, cols, rows }),
    close: () => void invoke('terminal_close', { terminal }),
  };
}

export const resumeSession =
  (session: Pick<Session, 'project' | 'id'>, fork = false): TerminalStarter =>
  (size, handlers) =>
    start(
      'resume_session',
      { project: session.project, id: session.id, fork, ...size },
      `$ claude --resume ${session.id}${fork ? ' --fork-session' : ''}`,
      handlers,
    );

export const startSession =
  (form: NewSessionForm): TerminalStarter =>
  (size, handlers) =>
    start('start_session', { form, ...size }, `$ cd ${form.cwd}\r\n$ claude`, handlers);

export const openShell =
  (cwd: string | null): TerminalStarter =>
  (size, handlers) =>
    start('open_shell', { cwd, ...size }, `$ cd ${cwd ?? '~'}`, handlers);

function sampleTerminal(banner: string, handlers: TerminalHandlers): TerminalHandle {
  const say = (text: string) => handlers.onOutput(new TextEncoder().encode(text));
  say(`${banner}\r\n\r\nSample terminal: the browser preview has no backend.\r\n> `);
  return { write: (data) => say(data === '\r' ? '\r\n> ' : data), resize: () => {}, close: () => {} };
}
