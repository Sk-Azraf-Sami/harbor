import { invoke } from '@tauri-apps/api/core';

// Tests import the stores without a browser window.
const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
const PREFIX = 'harbor.';
const SAVE_DELAY_MS = 300;

let timer: ReturnType<typeof setTimeout> | undefined;

function everything(): string {
  const all: Record<string, string> = {};
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i);
    if (key?.startsWith(PREFIX)) all[key] = localStorage.getItem(key) ?? '';
  }
  return JSON.stringify(all);
}

/** Keeps a piece of window state. It goes to the browser store at once and to Harbor's own file a moment later. */
export function remember(key: string, json: string) {
  localStorage.setItem(key, json);
  if (!inTauri) return;
  clearTimeout(timer);
  timer = setTimeout(() => void invoke('save_ui_state', { state: everything() }).catch(() => {}), SAVE_DELAY_MS);
}

/** Brings back the state saved in Harbor's file. Run before anything reads the browser store. */
export async function restore() {
  if (!inTauri) return;
  try {
    const saved = await invoke<string | null>('load_ui_state');
    if (!saved) return;
    for (const [key, value] of Object.entries(JSON.parse(saved) as Record<string, unknown>)) {
      if (key.startsWith(PREFIX) && typeof value === 'string') localStorage.setItem(key, value);
    }
  } catch {
    // A missing or unreadable file only means starting from what the browser store has.
  }
}
