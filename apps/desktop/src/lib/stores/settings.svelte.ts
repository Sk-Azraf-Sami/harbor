const KEY = 'harbor.settings';

export interface Template {
  id: string;
  name: string;
  prompt: string;
  /** Empty for Claude Code's default model. */
  model: string;
}

export const SETTINGS_DEFAULTS = {
  /** New tokens per day, counted in UTC days as the session files are. Zero means no budget. */
  dailyBudget: 0,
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
  localStorage.setItem(KEY, JSON.stringify(value));
}
