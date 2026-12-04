import { remember } from './persist';

const KEY = 'harbor.layout';

export type DetailsTab = 'usage' | 'changes' | 'prompts' | 'files' | 'commands' | 'tasks' | 'pasted';

export const EDITORS = { vscode: 'VS Code', zed: 'Zed', antigravity: 'Antigravity' } as const;
export const EDITOR_OPTIONS = (Object.keys(EDITORS) as (keyof typeof EDITORS)[]).map((id) => ({
  value: id,
  label: `Open in ${EDITORS[id]}`,
}));
export type EditorId = keyof typeof EDITORS;

export const LAYOUT_DEFAULTS = {
  listWidth: 300,
  detailsWidth: 280,
  previewWidth: 460,
  sidebarOpen: true,
  listOpen: true,
  detailsOpen: true,
  /** Hides everything but the tabs and the work area. The panels keep their own open state for afterwards. */
  focus: false,
  /** The middle area with tabs, transcript and terminal. With it closed the session list takes its room. */
  mainOpen: true,
  /** Sidebar sections the user has folded away. */
  collapsed: [] as string[],
  /** What the session list was showing: all sessions, a folder, a project and so on. */
  view: { kind: 'all' } as { kind: string; [key: string]: unknown },
  theme: 'harbor-dark',
  detailsTab: 'usage' as DetailsTab,
  diffMode: 'unified' as 'unified' | 'split',
  imageBackdrop: 'light' as 'light' | 'dark',
  terminalFontSize: 13,
  editor: 'vscode' as EditorId,
  /** Font family names typed by the user; empty means the bundled font. */
  uiFont: '',
  monoFont: '',
  /** Whole-window zoom in percent. */
  zoom: 100,
  density: 'comfortable' as 'comfortable' | 'compact',
};

export type Layout = typeof LAYOUT_DEFAULTS;

function load(): Layout {
  try {
    return { ...LAYOUT_DEFAULTS, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') };
  } catch {
    return { ...LAYOUT_DEFAULTS };
  }
}

export const layout = $state(load());

export function saveLayout(value: Layout) {
  remember(KEY, JSON.stringify(value));
}
