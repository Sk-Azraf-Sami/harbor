import { describe, expect, it } from 'vitest';

import { type Command, filterCommands } from './commands';

const make = (group: Command['group'], label: string): Command => ({ id: label, group, label, run: () => {} });

const COMMANDS = [
  make('Sessions', 'Cart total ignores discount codes'),
  make('Sessions', 'Coupon rules for bundles'),
  make('Actions', 'New session'),
  make('Actions', 'Toggle sidebar'),
  make('Themes', 'Theme: Tokyo Night'),
];

describe('filterCommands', () => {
  it('offers sessions and actions before anything is typed', () => {
    expect(filterCommands(COMMANDS, '  ').map((c) => c.group)).toEqual(['Sessions', 'Sessions', 'Actions', 'Actions']);
  });

  it('needs every word, in any order, ignoring case', () => {
    expect(filterCommands(COMMANDS, 'RULES coupon').map((c) => c.label)).toEqual(['Coupon rules for bundles']);
    expect(filterCommands(COMMANDS, 'theme night').map((c) => c.label)).toEqual(['Theme: Tokyo Night']);
  });

  it('does not match letters scattered across the label', () => {
    expect(filterCommands(COMMANDS, 'rag')).toEqual([]);
  });
});
