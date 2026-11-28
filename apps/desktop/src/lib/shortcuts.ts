export type Shortcut =
  | { id: 'palette' | 'new-session' | 'sidebar' | 'list' | 'details' | 'search' | 'shell' }
  | { id: 'tab'; index: number };

// Every shortcut needs Ctrl+Shift or Alt, so plain Ctrl keys always reach the terminal.
const WITH_CTRL_SHIFT: Record<string, Exclude<Shortcut, { id: 'tab' }>['id']> = {
  p: 'palette',
  n: 'new-session',
  b: 'sidebar',
  l: 'list',
  d: 'details',
  f: 'search',
  t: 'shell',
};

export const SHORTCUT_LABELS: Record<string, string> = {
  palette: 'Ctrl+Shift+P',
  'new-session': 'Ctrl+Shift+N',
  sidebar: 'Ctrl+Shift+B',
  list: 'Ctrl+Shift+L',
  details: 'Ctrl+Shift+D',
  search: 'Ctrl+Shift+F',
  shell: 'Ctrl+Shift+T',
};

type Keys = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey'>;

export function matchShortcut(event: Keys): Shortcut | null {
  if (event.metaKey) return null;
  if (event.ctrlKey && event.shiftKey && !event.altKey) {
    const id = WITH_CTRL_SHIFT[event.key.toLowerCase()];
    return id ? { id } : null;
  }
  if (event.altKey && !event.ctrlKey && !event.shiftKey && /^[1-9]$/.test(event.key)) {
    return { id: 'tab', index: Number(event.key) - 1 };
  }
  return null;
}
