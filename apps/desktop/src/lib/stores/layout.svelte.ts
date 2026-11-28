const KEY = 'harbor.layout';

export type DetailsTab = 'usage' | 'changes' | 'prompts' | 'files' | 'commands';

export const LAYOUT_DEFAULTS = {
  listWidth: 300,
  detailsWidth: 280,
  previewWidth: 460,
  sidebarOpen: true,
  listOpen: true,
  detailsOpen: true,
  theme: 'harbor-dark',
  detailsTab: 'usage' as DetailsTab,
  diffMode: 'unified' as 'unified' | 'split',
  imageBackdrop: 'light' as 'light' | 'dark',
  terminalFontSize: 13,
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
  localStorage.setItem(KEY, JSON.stringify(value));
}
