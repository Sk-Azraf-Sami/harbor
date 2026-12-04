import { invoke } from '@tauri-apps/api/core';

const inTauri = '__TAURI_INTERNALS__' in window;

/** Calls `open` with a session id for the link Harbor was started with and for each link opened later. */
export async function onSessionLink(open: (sessionId: string) => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { listen } = await import('@tauri-apps/api/event');
  const stop = await listen<string>('open-session', (event) => open(event.payload));
  const first = await invoke<string | null>('initial_session');
  if (first) open(first);
  return stop;
}

/** Zooms the whole window. A plain browser has its own zoom, so nothing happens there. */
export async function setZoom(percent: number) {
  if (!inTauri) return;
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  await getCurrentWebview().setZoom(percent / 100);
}

/** Calls a backend command. In a plain browser during development it returns sample data instead. */
export async function call<T>(command: string, args: Record<string, unknown>, sample: () => T): Promise<T> {
  if (inTauri) return invoke<T>(command, args);
  if (import.meta.env.DEV) return sample();
  throw new Error('Harbor backend is not available');
}

/** Opens a web link in the user's browser. Anything that is not http or https is refused by the backend. */
export async function openUrl(url: string) {
  if (inTauri) await invoke('open_url', { url });
  else window.open(url, '_blank', 'noopener');
}

/** Calls `ask` when the user tries to close the window; the window stays until `closeWindow` is called. */
export async function onCloseRequest(ask: () => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  return getCurrentWindow().onCloseRequested((event) => {
    event.preventDefault();
    ask();
  });
}

export async function closeWindow() {
  if (!inTauri) return;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow().destroy();
}

/** Shows the desktop's folder chooser. Null when cancelled, or in a plain browser. */
export async function pickFolder(start: string | null): Promise<string | null> {
  if (!inTauri) return null;
  return invoke<string | null>('pick_folder', { start });
}

export interface FolderCheck {
  exists: boolean;
  isFolder: boolean;
  isGit: boolean;
}

/** What a typed path points at. A plain browser cannot look, so it says everything is fine. */
export async function checkFolder(path: string): Promise<FolderCheck> {
  if (!inTauri) return { exists: true, isFolder: true, isGit: true };
  return invoke<FolderCheck>('check_folder', { path });
}

export const canPickFolder = inTauri || import.meta.env.DEV;

/** Tells the desktop which way Harbor's theme leans, so menus and dialogs the system draws match it. */
export async function setSystemTheme(mode: 'light' | 'dark') {
  if (!inTauri) return;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow().setTheme(mode);
}
