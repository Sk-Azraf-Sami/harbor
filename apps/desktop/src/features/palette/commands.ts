export interface Command {
  id: string;
  group: 'Sessions' | 'Actions' | 'Scripts' | 'Themes';
  label: string;
  hint?: string;
  run: () => void;
}

const LIMIT = 12;

/** Every word typed must appear in the label. With nothing typed, sessions and actions are offered. */
export function filterCommands(commands: Command[], query: string): Command[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) {
    const recent = commands.filter((c) => c.group === 'Sessions').slice(0, 5);
    return [...recent, ...commands.filter((c) => c.group === 'Actions')].slice(0, LIMIT);
  }
  return commands.filter((c) => words.every((w) => c.label.toLowerCase().includes(w))).slice(0, LIMIT);
}
