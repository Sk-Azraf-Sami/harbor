import { remember } from './persist';

const KEY = 'harbor.settings';

export interface Template {
  id: string;
  name: string;
  prompt: string;
  /** Empty for Claude Code's default model. */
  model: string;
}

export interface ProjectDefaults {
  model: string;
  addDirs: string;
}

export const SETTINGS_DEFAULTS = {
  /** Desktop notification when a session needs you or finishes while Harbor is not the window in front. */
  notify: true,
  /** Shell commands run when a session's terminal starts and when it ends. Empty means none. */
  automations: { onStart: '', onEnd: '' },
  /** Reopen the session and page tabs that were open when Harbor was closed. */
  restoreTabs: true,
  /** Show a confirmation before the window closes. */
  confirmClose: true,
  /** What the New session dialog starts with for a project folder, by path. */
  projects: {} as Record<string, ProjectDefaults>,
  /** Letters chosen in place of the built-in ones, by shortcut id. Always used with Ctrl+Shift. */
  keys: {} as Record<string, string>,
  /** New tokens per calendar day. Zero means no budget. */
  dailyBudget: 0,
  /** Budgets over rolling windows, in new tokens as Harbor counts them. Zero means none. */
  fiveHourBudget: 0,
  weekBudget: 0,
  weekFableBudget: 0,
  /** Daily budgets for Harbor folders, by folder id. */
  folderBudgets: {} as Record<string, number>,
  templates: [
    { id: 'review', name: 'Review my changes', prompt: 'Review the uncommitted changes in this repository. List real problems first.', model: '' },
    { id: 'explain', name: 'Explain this project', prompt: 'Read this project and explain how it is organised and how to run it.', model: '' },
    { id: 'tests', name: 'Fix failing tests', prompt: 'Run the tests, find out why they fail, and fix the cause.', model: '' },
  ] as Template[],
};

export type Settings = typeof SETTINGS_DEFAULTS;

function load(): Settings {
  try {
    return { ...structuredClone(SETTINGS_DEFAULTS), ...JSON.parse(localStorage.getItem(KEY) ?? '{}') };
  } catch {
    return structuredClone(SETTINGS_DEFAULTS);
  }
}

export const settings = $state(load());

export function saveSettings(value: Settings) {
  remember(KEY, JSON.stringify(value));
}

/** The four overall budgets, in the shape the usage helpers take. */
export const limitsOf = (s: Settings) => ({ daily: s.dailyBudget, fiveHour: s.fiveHourBudget, week: s.weekBudget, weekFable: s.weekFableBudget });
