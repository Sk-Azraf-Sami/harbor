import { invoke } from '@tauri-apps/api/core';

const inTauri = '__TAURI_INTERNALS__' in window;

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
