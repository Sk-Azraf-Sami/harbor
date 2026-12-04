import type { NewSessionForm } from '../../features/new-session/form';
import { remember } from './persist';
import { settings } from './settings.svelte';

export type Tab =
  | { key: string; kind: 'session'; sessionId: string }
  | { key: string; kind: 'shell'; title: string; cwd: string | null }
  // `adopted` is the session Claude Code created for this terminal, once its file has appeared.
  | { key: string; kind: 'launch'; title: string; form: NewSessionForm; adopted?: string }
  | { key: string; kind: 'fork'; title: string; sessionId: string; adopted?: string }
  | { key: string; kind: 'page'; page: PageId; title: string };

export type PageId = 'usage' | 'memory' | 'config' | 'schedule' | 'settings';

const PAGE_TITLES: Record<PageId, string> = { usage: 'Token usage', memory: 'Memory', config: 'Configuration', schedule: 'Schedule', settings: 'Settings' };

const KEY = 'harbor.tabs';

/** Terminals cannot outlive the app, so only tabs that can be reopened from disk are kept. */
export function savedTabs(items: Tab[], active: string | null): { items: Tab[]; active: string | null } {
  const kept = items.filter((t) => t.kind === 'session' || t.kind === 'page');
  return { items: kept, active: kept.some((t) => t.key === active) ? active : (kept.at(-1)?.key ?? null) };
}

function load(): { items: Tab[]; active: string | null } {
  try {
    if (!settings.restoreTabs) return { items: [], active: null };
    const saved = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    return Array.isArray(saved?.items) ? savedTabs(saved.items, saved.active ?? null) : { items: [], active: null };
  } catch {
    return { items: [], active: null };
  }
}

export function saveTabs(items: Tab[], active: string | null) {
  remember(KEY, JSON.stringify(savedTabs(items, active)));
}

const restored = load();

export const tabs = $state({
  items: restored.items,
  active: restored.active,
  /** Session ids whose terminal is running. */
  live: [] as string[],
  shells: 0,
  /** Key of a second tab shown beside the active one. Pages cannot be shown this way. */
  beside: null as string | null,
});

const sessionKey = (id: string) => `session:${id}`;

/** The session a tab is showing: its own, or the one a new or forked terminal turned into. */
export function sessionOf(tab: Tab | null | undefined): string | null {
  if (!tab) return null;
  if (tab.kind === 'session') return tab.sessionId;
  return tab.kind === 'launch' || tab.kind === 'fork' ? (tab.adopted ?? null) : null;
}

export function openSession(id: string) {
  // A session still running in the terminal that created it is shown there, not in a second tab.
  const running = tabs.items.find((t) => t.kind !== 'session' && sessionOf(t) === id);
  if (running) {
    tabs.active = running.key;
    return;
  }
  const key = sessionKey(id);
  if (!tabs.items.some((t) => t.key === key)) tabs.items.push({ key, kind: 'session', sessionId: id });
  tabs.active = key;
}

export function openShell(cwd: string | null) {
  tabs.shells += 1;
  const key = `shell:${tabs.shells}`;
  tabs.items.push({ key, kind: 'shell', title: `shell ${tabs.shells}`, cwd });
  tabs.active = key;
}

export function openLaunch(form: NewSessionForm, title = 'New session') {
  tabs.shells += 1;
  const key = `launch:${tabs.shells}`;
  tabs.items.push({ key, kind: 'launch', title, form });
  tabs.active = key;
}

/** A copy of a session, continued in its own terminal. The original is left as it is. */
export function openFork(sessionId: string, title: string) {
  tabs.shells += 1;
  const key = `fork:${tabs.shells}`;
  tabs.items.push({ key, kind: 'fork', title: `Copy of ${title}`, sessionId });
  tabs.active = key;
}

export function openPage(page: PageId) {
  const key = `page:${page}`;
  if (!tabs.items.some((t) => t.key === key)) tabs.items.push({ key, kind: 'page', page, title: PAGE_TITLES[page] });
  tabs.active = key;
}

/** Shows a tab beside the active one, or stops doing so when it is already there. */
export function toggleBeside(key: string) {
  const tab = tabs.items.find((t) => t.key === key);
  tabs.beside = !tab || tab.kind === 'page' || tabs.beside === key ? null : key;
}

/** Puts one tab where another is; the rest shuffle along. */
export function moveTab(key: string, ontoKey: string) {
  const from = tabs.items.findIndex((t) => t.key === key);
  const to = tabs.items.findIndex((t) => t.key === ontoKey);
  if (from < 0 || to < 0 || from === to) return;
  const [tab] = tabs.items.splice(from, 1);
  tabs.items.splice(to, 0, tab);
}

export function closeOthers(key: string) {
  for (const tab of tabs.items.filter((t) => t.key !== key)) closeTab(tab.key);
}

export function closeTab(key: string) {
  const index = tabs.items.findIndex((t) => t.key === key);
  if (index < 0) return;
  if (tabs.beside === key) tabs.beside = null;
  const [closed] = tabs.items.splice(index, 1);
  if (closed.kind === 'session') endSession(closed.sessionId);
  if (tabs.active === key) tabs.active = (tabs.items[index] ?? tabs.items[index - 1])?.key ?? null;
}

export function resume(sessionId: string) {
  if (!tabs.live.includes(sessionId)) tabs.live.push(sessionId);
}

export function endSession(sessionId: string) {
  tabs.live = tabs.live.filter((id) => id !== sessionId);
}

export function resetTabs() {
  tabs.items = [];
  tabs.active = null;
  tabs.live = [];
  tabs.shells = 0;
  tabs.beside = null;
}
