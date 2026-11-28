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

export type ShortcutId = keyof typeof NAMES;

/** The letter for each shortcut after the user's own choices; a choice that is not one free letter is ignored. */
export function keymap(overrides: Record<string, string> = {}): Record<string, ShortcutId> {
  const letters = new Map<ShortcutId, string>(Object.entries(WITH_CTRL_SHIFT).map(([key, id]) => [id, key]));
  for (const [id, key] of Object.entries(overrides)) {
    const letter = key.toLowerCase();
    const taken = [...letters].some(([other, used]) => other !== id && used === letter);
    if (id in NAMES && /^[a-z]$/.test(letter) && !taken) letters.set(id as ShortcutId, letter);
  }
  return Object.fromEntries([...letters].map(([id, key]) => [key, id]));
}

export function shortcutList(overrides: Record<string, string> = {}): { id: string; keys: string; letter: string; name: string }[] {
  return [
    ...Object.entries(keymap(overrides)).map(([key, id]) => ({
      id,
      keys: `Ctrl+Shift+${key.toUpperCase()}`,
      letter: key.toUpperCase(),
      name: NAMES[id],
    })),
    { id: 'tab', keys: 'Alt+1 … Alt+9', letter: '', name: 'Switch to that tab' },
  ];
}

type Keys = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey'>;

export function matchShortcut(event: Keys, overrides: Record<string, string> = {}): Shortcut | null {
  if (event.metaKey) return null;
  if (event.ctrlKey && event.shiftKey && !event.altKey) {
    const id = keymap(overrides)[event.key.toLowerCase()];
    return id ? { id } : null;
  }
  if (event.altKey && !event.ctrlKey && !event.shiftKey && /^[1-9]$/.test(event.key)) {
    return { id: 'tab', index: Number(event.key) - 1 };
  }
  return null;
}
