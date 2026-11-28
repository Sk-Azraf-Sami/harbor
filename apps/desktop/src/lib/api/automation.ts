import { call } from './client';

export interface Context {
  session: string | null;
  cwd: string | null;
}

/** Runs the command typed into Settings for this event. An empty command does nothing. */
export const runAutomation = (command: string, event: 'start' | 'end', context: Context) =>
  command.trim() ? call<void>('run_automation', { command, event, ...context }, () => undefined) : Promise.resolve();

export const listScripts = () => call<string[]>('list_scripts', {}, () => ['notify.sh', 'open-pr']);

export const runScript = (name: string, context: Context) =>
  call<void>('run_script', { name, ...context }, () => undefined);
