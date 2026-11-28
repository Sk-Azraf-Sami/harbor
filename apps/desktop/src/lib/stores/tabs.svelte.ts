import type { NewSessionForm } from '../../features/new-session/form';

export type Tab =
  | { key: string; kind: 'session'; sessionId: string }
  | { key: string; kind: 'shell'; title: string; cwd: string | null }
  | { key: string; kind: 'launch'; title: string; form: NewSessionForm }
  | { key: string; kind: 'page'; page: PageId; title: string };

export type PageId = 'usage';

const PAGE_TITLES: Record<PageId, string> = { usage: 'Token usage' };

export const tabs = $state({
  items: [] as Tab[],
  active: null as string | null,
  /** Session ids whose terminal is running. */
  live: [] as string[],
  shells: 0,
});

const sessionKey = (id: string) => `session:${id}`;

export function openSession(id: string) {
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

export function openLaunch(form: NewSessionForm) {
  tabs.shells += 1;
  const key = `launch:${tabs.shells}`;
  tabs.items.push({ key, kind: 'launch', title: 'New session', form });
  tabs.active = key;
}

export function openPage(page: PageId) {
  const key = `page:${page}`;
  if (!tabs.items.some((t) => t.key === key)) tabs.items.push({ key, kind: 'page', page, title: PAGE_TITLES[page] });
  tabs.active = key;
}

export function closeTab(key: string) {
  const index = tabs.items.findIndex((t) => t.key === key);
  if (index < 0) return;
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
}
