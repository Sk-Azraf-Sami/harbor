export type Shortcut =
  | { id: 'palette' | 'new-session' | 'sidebar' | 'list' | 'details' | 'search' | 'shell' | 'focus' }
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
  z: 'focus',
};

const NAMES: Record<Exclude<Shortcut, { id: 'tab' }>['id'], string> = {
  palette: 'Command palette',
  'new-session': 'New session',
  sidebar: 'Show or hide the sidebar',
  list: 'Show or hide the session list',
  details: 'Show or hide session details',
  search: 'Search transcripts',
  shell: 'New shell tab',
  focus: 'Focus mode: hide every panel',
};

export const SHORTCUT_LIST: { id: string; keys: string; name: string }[] = [
  ...Object.entries(WITH_CTRL_SHIFT).map(([key, id]) => ({ id, keys: `Ctrl+Shift+${key.toUpperCase()}`, name: NAMES[id] })),
  { id: 'tab', keys: 'Alt+1 … Alt+9', name: 'Switch to that tab' },
];

export const SHORTCUT_LABELS: Record<string, string> = Object.fromEntries(
  SHORTCUT_LIST.filter((s) => s.id !== 'tab').map((s) => [s.id, s.keys]),
);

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
