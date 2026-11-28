const KEY = 'harbor.layout';

export const LAYOUT_DEFAULTS = {
  listWidth: 300,
  detailsWidth: 280,
  previewWidth: 460,
  sidebarOpen: true,
  listOpen: true,
  detailsOpen: true,
  theme: 'harbor-dark',
  diffMode: 'unified' as 'unified' | 'split',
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
