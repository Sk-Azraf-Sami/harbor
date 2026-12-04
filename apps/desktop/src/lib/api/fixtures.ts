import { localDay } from '../../features/usage/report';
import type {
  Activity,
  FileDiff,
  GitStatus,
  ImagePreview,
  MemoryFile,
  SearchHit,
  Session,
  TokenUsage,
  Turn,
  UsageReport,
} from '@harbor/bindings';

const now = Math.floor(Date.now() / 1000);

const make = (id: string, title: string, cwd: string, gitBranch: string | null, ago: number, context: number, total: number): Session => ({
  id,
  project: cwd.replaceAll('/', '-'),
  updatedUnix: now - ago,
  pinned: id === 's4',
  archived: false,
  renamed: false,
  folderId: id === 's1' || id === 's2' ? 1 : null,
  title,
  cwd,
  gitBranch,
  model: 'claude-opus-5-5',
  permissionMode: 'default',
  messages: 40,
  usage: { input: total * 0.02, output: total * 0.05, cacheRead: total * 0.82, cacheWrite: total * 0.11 },
  contextTokens: context,
  peakContextTokens: context,
  hourly: [{ hourUnix: now - (now % 3600), model: id === 's4' ? 'claude-fable-5-2' : 'claude-opus-5-5', fresh: Math.round(total * 0.02) }],
  daily: [],
});

export const sampleSessions = (): Session[] => [
  make('s1', 'Cart total ignores discount codes', '/home/me/work/shop-api', 'feat/SHOP-128-cart-total', 240, 184_000, 1_480_000),
  make('s3', 'Coupon rules for bundles', '/home/me/work/shop-web', 'feat/57-coupon-rules', 30, 76_000, 310_000),
  make('s10', 'Dark mode for the docs site', '/home/me/apps/docs-site', 'main', 3_600, 62_000, 240_000),
  make('s7', 'Rename holiday photos by date', '/home/me', null, 9_000, 44_000, 190_000),
  make('s4', 'Weather station data import', '/home/me/hobby/weather', 'main', 86_400, 162_000, 2_260_000),
  make('s5', 'Recipe scaler: metric and cups', '/home/me/hobby/recipes', 'main', 3 * 86_400, 94_000, 430_000),
  make('s6', 'Compare charting libraries', '/home/me/side/charts', 'main', 9 * 86_400, 132_000, 980_000),
];

export const sampleTranscript = (): Turn[] => [
  { role: 'user', text: 'Why is the cart total wrong when a discount code is used?', tools: [] },
  {
    role: 'assistant',
    text: 'The total is worked out **before the discount is applied**, so the code changes nothing.\n\n1. `cartTotal()` adds up the items\n2. The discount is taken off *after* the total is saved\n\n```ts\nconst total = items.reduce((sum, i) => sum + i.price, 0);\n```',
    tools: ['Read  src/cart/total.ts'],
  },
  { role: 'user', text: 'Apply the discount before saving the total, and never let it go below zero.', tools: [] },
  {
    role: 'assistant',
    text: 'I will apply the discount inside cartTotal() and clamp the result at zero.',
    tools: ['Edit  src/cart/total.ts', 'Bash  npm test -- cartTotal'],
  },
];

export const sampleGitStatus = (): GitStatus => ({
  branch: 'feat/SHOP-128-cart-total',
  ahead: 2,
  behind: 0,
  files: [
    { path: 'src/cart/total.ts', state: 'modified' },
    { path: 'docs/checkout-flow.svg', state: 'modified' },
    { path: 'test/cartTotal.discount.test.ts', state: 'untracked' },
  ],
});

export const sampleDiff = (): FileDiff => ({
  added: 3,
  removed: 1,
  binary: false,
  truncated: false,
  lines: [
    { kind: 'hunk', old: null, new: null, text: '@@ -7,4 +7,6 @@ export function cartTotal(' },
    { kind: 'context', old: 7, new: 7, text: '  const sum = addUp(items);' },
    { kind: 'removed', old: 8, new: null, text: '  return sum;' },
    { kind: 'added', old: null, new: 8, text: '  if (!code) return sum;' },
    { kind: 'added', old: null, new: 9, text: '  // A discount larger than the cart must not make the total negative.' },
    { kind: 'added', old: null, new: 10, text: '  return Math.max(0, sum - discountFor(code, sum));' },
    { kind: 'context', old: 9, new: 11, text: '}' },
  ],
});

export const sampleSearch = (): SearchHit[] => [
  {
    sessionId: 's1',
    title: 'Cart total ignores discount codes',
    total: 3,
    matches: [
      { role: 'assistant', before: 'I will apply the ', hit: 'discount', after: ' inside cartTotal() and clamp the result…' },
      { role: 'user', before: 'Add a test for a ', hit: 'discount', after: ' larger than the cart.' },
    ],
  },
];

const usage = (fresh: number): TokenUsage => ({ input: fresh * 0.2, output: fresh * 0.5, cacheWrite: fresh * 0.3, cacheRead: fresh * 4.5 });

export function sampleUsage(): UsageReport {
  const perDay = [420, 610, 380, 890, 240, 1310, 760].map((k) => k * 1000);
  const days = perDay.map((fresh, i) => {
    const date = new Date(Date.now() - (perDay.length - 1 - i) * 86_400_000);
    return { day: localDay(date), usage: usage(fresh) };
  });
  return {
    total: usage(4_610_000),
    sessions: 7,
    days,
    byRepo: [
      { name: 'weather', usage: usage(1_900_000) },
      { name: 'shop-api', usage: usage(1_500_000) },
      { name: 'charts', usage: usage(800_000) },
      { name: 'Home folder', usage: usage(410_000) },
    ],
    byModel: [
      { name: 'claude-opus-5-5', usage: usage(3_300_000) },
      { name: 'claude-sonnet-5-5', usage: usage(1_310_000) },
    ],
    topSessions: [
      { sessionId: 's4', title: 'Weather station data import', repo: 'weather', usage: usage(1_900_000) },
      { sessionId: 's1', title: 'Cart total ignores discount codes', repo: 'shop-api', usage: usage(1_240_000) },
      { sessionId: 's6', title: 'Compare charting libraries', repo: 'charts', usage: usage(800_000) },
    ],
  };
}

export const sampleActivity = (): Activity => ({
  prompts: [
    'Why is the cart total wrong when a discount code is used?',
    'Apply the discount before saving the total, and never let it go below zero.',
  ],
  files: [
    { path: 'test/cartTotal.discount.test.ts', op: 'written', times: 1 },
    { path: 'src/cart/total.ts', op: 'edited', times: 3 },
    { path: 'src/cart/discounts.ts', op: 'read', times: 1 },
  ],
  commands: ['npm test -- cartTotal', 'npx tsc --noEmit'],
  tasks: [
    { kind: 'shell', label: 'npm run dev' },
    { kind: 'agent', label: 'Find every caller of cartTotal' },
  ],
});

const svg = (extra: string) =>
  btoa(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 372 64" font-family="sans-serif" font-size="12">` +
      `<rect x="4" y="16" width="100" height="32" rx="6" fill="#eeeffc" stroke="#5e6ad2"/><text x="54" y="36" text-anchor="middle">Cart</text>` +
      `<rect x="134" y="16" width="100" height="32" rx="6" fill="#eeeffc" stroke="#5e6ad2"/><text x="184" y="36" text-anchor="middle">Add up items</text>${extra}</svg>`,
  );

export const sampleImage = (): ImagePreview => ({
  mime: 'image/svg+xml',
  before: svg(''),
  after: svg(
    `<rect x="264" y="16" width="104" height="32" rx="6" fill="#e6f6ec" stroke="#16a34a"/><text x="316" y="36" text-anchor="middle">Apply discount</text>`,
  ),
});

export const sampleMemory = (): MemoryFile[] => [
  {
    scope: 'central',
    name: 'CLAUDE.md',
    path: '/home/me/.claude/CLAUDE.md',
    tokens: 1100,
    content: '# Global rules\n\n## Commits\n- Keep commits small\n- Write the subject as a short sentence\n\n## Tests\nRun them before saying a change is done.\n\n```\nnpm test\n```\n',
  },
  { scope: 'local', name: 'CLAUDE.md', path: '/home/me/work/shop-api/CLAUDE.md', tokens: 2400, content: '# Shop API\n\n- npm run dev starts the API\n' },
  { scope: 'local', name: 'testing.md', path: '/home/me/work/shop-api/.claude/rules/testing.md', tokens: 500, content: '# Testing rules\n\n- One behaviour per test\n' },
];
