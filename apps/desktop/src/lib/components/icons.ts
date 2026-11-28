/** Stroke paths on a 24-unit grid, shared by the sidebar, the icon rail and the title bar. */
export const ICONS = {
  all: 'M4 6h16M4 12h16M4 18h16',
  activity: 'M3 12h4l3-8 4 16 3-8h4',
  pinned: 'M12 17v5M8 3h8l-1 7 3 4H6l3-4z',
  archived: 'M4 5h16v4H4zM6 9v10h12V9M10 13h4',
  search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4',
  usage: 'M5 20V10M12 20V4M19 20v-7',
  memory: 'M6 3h9l4 4v14H6zM14 3v5h5M9 13h6M9 17h6',
  config: 'M9 3v5M15 3v5M6 8h12v4a6 6 0 0 1-12 0zM12 18v3',
  schedule: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 8v4l3 2',
  folder: 'M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
  project: 'M8 8l-4 4 4 4M16 8l4 4-4 4M13 5l-2 14',
  branch: 'M6 4v16M18 4v4c0 5-12 3-12 8',
  settings: 'M4 7h10M18 7h2M4 17h2M10 17h10M16 4v6M8 14v6',
  plus: 'M12 5v14M5 12h14',
  chevron: 'M9 6l6 6-6 6',
  panelLeft: 'M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM9 3v18',
  panelList: 'M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM7 8h4M7 12h4M7 16h4M14 3v18',
  panelMain: 'M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM8 10l3 2-3 2M13 15h3',
  panelRight: 'M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM15 3v18',
  focus: 'M4 9V5h4M20 9V5h-4M4 15v4h4M20 15v4h-4',
} as const;

export type IconName = keyof typeof ICONS;
