export interface SlashCommand {
  value: string;
  label: string;
  group: string;
  /** Asked about first, because it cannot be undone. */
  confirm?: string;
}

const LOOK = 'Look';
const CHANGE = 'Change the conversation';
const SET = 'Settings';

/** Claude Code commands worth a button. Each is typed into the session's terminal, followed by Enter. */
export const SLASH_COMMANDS: SlashCommand[] = [
  { value: '/context', label: '/context: what is using the context window', group: LOOK },
  { value: '/usage', label: '/usage: plan limits and when they reset', group: LOOK },
  { value: '/cost', label: '/cost: tokens and cost of this session', group: LOOK },
  { value: '/status', label: '/status: version, model and account', group: LOOK },
  { value: '/help', label: '/help: every command', group: LOOK },
  { value: '/compact', label: '/compact: shorten the conversation, keep a summary', group: CHANGE },
  { value: '/rewind', label: '/rewind: go back to an earlier point', group: CHANGE },
  {
    value: '/clear',
    label: '/clear: start over with an empty conversation',
    group: CHANGE,
    confirm: 'Claude will forget everything said in this session so far. The transcript on disk is kept.',
  },
  { value: '/model', label: '/model: switch model', group: SET },
  { value: '/memory', label: '/memory: edit memory files', group: SET },
  { value: '/permissions', label: '/permissions: what Claude may do without asking', group: SET },
  { value: '/mcp', label: '/mcp: connected tools', group: SET },
  { value: '/config', label: '/config: Claude Code settings', group: SET },
];
