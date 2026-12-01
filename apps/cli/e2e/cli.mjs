// Runs the built `harbor` command against a made-up home folder full of awkward session files.
//   cargo build -p harbor-cli && node apps/cli/e2e/cli.mjs
// Set HARBOR_BIN to test another build, such as the installed one.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const bin = process.env.HARBOR_BIN ?? path.join(root, 'target/debug/harbor');
if (!fs.existsSync(bin)) {
  console.error(`${bin} not found. Build it with: cargo build -p harbor-cli`);
  process.exit(2);
}

const home = fs.mkdtempSync(path.join(os.tmpdir(), 'harbor-cli-e2e-'));
const projects = path.join(home, '.claude/projects');
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: path.join(home, '.config') };
const run = (args, input) => {
  const r = spawnSync(bin, args, { env, input, encoding: 'utf8', timeout: 20_000, maxBuffer: 64 * 1024 * 1024 });
  return { code: r.status, out: r.stdout ?? '', err: r.stderr ?? '' };
};

const user = (text, extra = {}) => ({ type: 'user', timestamp: '2026-11-30T10:00:00.000Z', cwd: '/work/shop', gitBranch: 'feat/SHOP-1-x', message: { content: text }, ...extra });
const reply = (id, text, extra = {}) => ({
  type: 'assistant',
  timestamp: '2026-11-30T10:01:00.000Z',
  message: { id, model: 'claude-opus-5-5', content: [{ type: 'text', text }], usage: { input_tokens: 10, output_tokens: 5, cache_read_input_tokens: 100, cache_creation_input_tokens: 2 } },
  ...extra,
});
const write = (file, lines) => {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, lines.map((l) => (typeof l === 'string' ? l : JSON.stringify(l)) + '\n').join(''));
};
const shop = path.join(projects, '-work-shop');
const FIRST = 'aaaa1111-0000-0000-0000-000000000001';
write(path.join(shop, `${FIRST}.jsonl`), [user('Fix the cart total'), reply('m1', 'Done **bold**'), reply('m1', 'same reply, second line'), { type: 'ai-title', aiTitle: 'Cart total' }]);
write(path.join(shop, 'aaaa1111-0000-0000-0000-000000000002.jsonl'), [user('second one about discount'), reply('m2', 'ok')]);
write(path.join(shop, 'broken.jsonl'), ['not json at all', '{"type":', '', user('after garbage: needle')]);
write(path.join(shop, 'unicode.jsonl'), [user('বাংলা 日本語 🚢 <script>alert(1)</script>'), reply('m5', 'before\u0000after')]);
write(path.join(shop, 'hidden.jsonl'), [user('<system-reminder>x</system-reminder>'), reply('m6', 'side', { isSidechain: true })]);
write(path.join(projects, '-work-empty/empty.jsonl'), []);
write(path.join(projects, '-work-odd name/weird id (1).jsonl'), [user('odd file name')]);
write(path.join(projects, '-work-big/big.jsonl'), [user('big'), reply('m9', 'y'.repeat(3_000_000)), ...Array.from({ length: 3000 }, (_, i) => user(`p${i}`))]);
fs.writeFileSync(path.join(home, 'outside.jsonl'), JSON.stringify(user('private text outside')) + '\n');
fs.symlinkSync(path.join(home, 'outside.jsonl'), path.join(shop, 'link.jsonl'));
fs.writeFileSync(path.join(shop, 'notes.txt'), 'not a session');

let failed = 0;
function check(name, fn) {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (e) {
    failed += 1;
    console.log(`FAIL ${name}\n       ${e.message.split('\n')[0]}`);
  }
}
const must = (cond, msg) => {
  if (!cond) throw new Error(msg);
};

check('ls lists real session files and nothing else', () => {
  const { code, out } = run(['ls']);
  must(code === 0, `exit ${code}`);
  const ids = out.split('\n').filter(Boolean).map((l) => l.slice(2).split('\t')[0]);
  must(ids.length === 8, `expected 8 sessions, got ${ids.length}: ${ids.join(', ')}`);
  must(!ids.includes('link') && !ids.includes('notes'), 'a link or a non-session file was listed');
});
check('ls --json is valid and counts one reply once', () => {
  const list = JSON.parse(run(['ls', '--json']).out);
  const first = list.find((s) => s.id === FIRST);
  must(first.title === 'Cart total', `title is ${first.title}`);
  must(first.messages === 2, `a reply written as two lines was counted ${first.messages - 1} times`);
  must(list.find((s) => s.id === 'hidden').messages === 0, 'hidden lines were counted as messages');
});
check('a 3 MB line and 3000 prompts are read quickly', () => {
  const start = Date.now();
  must(run(['ls']).code === 0, 'ls failed');
  must(Date.now() - start < 5000, `took ${Date.now() - start} ms`);
});
check('search finds text after unreadable lines', () => must(/after garbage: \[needle\]/.test(run(['search', 'needle']).out), 'no hit'));
check('search --regex works, and a bad pattern is an error', () => {
  must(/\[discount\]/.test(run(['search', 'disc(ount)?', '--regex']).out), 'no regex hit');
  const bad = run(['search', '(', '--regex']);
  must(bad.code === 1 && /not a valid pattern/.test(bad.err), `exit ${bad.code}: ${bad.err}`);
});
check('a pattern built to be slow still finishes', () => {
  const start = Date.now();
  run(['search', '(y+)+$', '--regex']);
  must(Date.now() - start < 5000, `took ${Date.now() - start} ms`);
});
check('a link to a file outside is never read', () => {
  must(!/private text outside/.test(run(['search', 'private']).out), 'text from outside the folder was found');
  must(run(['export', 'link']).code === 1, 'the link could be exported');
});
check('usage adds up tokens', () => must(/^8 sessions, \d+ new tokens/.test(run(['usage']).out), run(['usage']).out.split('\n')[0]));
check('export: markdown, json, html', () => {
  must(run(['export', FIRST]).out.startsWith('# Cart total'), 'markdown has no title');
  must(JSON.parse(run(['export', FIRST, '--format', 'json']).out).turns.length > 0, 'json has no turns');
  must(run(['export', FIRST, '--format', 'html']).out.startsWith('<!doctype html>'), 'html has no doctype');
});
check('export escapes markup and drops NUL characters', () => {
  const html = run(['export', 'unicode', '--format', 'html']).out;
  must(!html.includes('<script>alert') && html.includes('&lt;script&gt;'), 'script tag not escaped');
  must(!html.includes('\u0000') && !run(['export', 'unicode']).out.includes('\u0000'), 'NUL character kept');
});
check('export refuses an ambiguous, missing, empty or odd request', () => {
  must(/more than one/.test(run(['export', 'aaaa1111']).err), 'ambiguous id not reported');
  must(/not found/.test(run(['export', 'zzz']).err), 'missing id not reported');
  must(/not a valid session reference/.test(run(['export', '']).err), 'empty id not reported');
  must(run(['export', FIRST, '--format', 'pdf']).code === 2, 'unknown format accepted');
  must(run(['export', 'weird id']).out.startsWith('# odd file name'), 'file name with spaces not exported');
});
check('carries on when the database cannot be read', () => {
  const db = path.join(home, '.config/harbor/harbor.db');
  fs.writeFileSync(db, 'garbage');
  const r = run(['ls']);
  fs.rmSync(db);
  must(r.code === 0 && r.out.split('\n').filter(Boolean).length === 8, `exit ${r.code}`);
  must(/carrying on without/.test(r.err), 'no warning printed');
});
check('a missing sessions folder is an empty list', () => {
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), 'harbor-cli-empty-'));
  const r = spawnSync(bin, ['ls'], { env: { ...env, HOME: empty, XDG_CONFIG_HOME: path.join(empty, '.config') }, encoding: 'utf8' });
  fs.rmSync(empty, { recursive: true, force: true });
  must(r.status === 0 && r.stdout === '', `exit ${r.status}`);
});

const live = path.join(home, '.local/state/harbor/live');
const event = (id, extra = {}) => JSON.stringify({ session_id: id, cwd: '/work/shop', tool_input: { command: 'SECRET' }, ...extra });
const state = () => JSON.parse(fs.readFileSync(path.join(live, `${FIRST}.json`), 'utf8'));
check('hook records running, waiting and done', () => {
  must(run(['hook', 'UserPromptSubmit'], event(FIRST)).code === 0 && state().state === 'running', 'not running');
  run(['hook', 'Notification'], event(FIRST, { message: 'need permission' }));
  must(state().state === 'waiting' && state().message === 'need permission', 'not waiting with its message');
  run(['hook', 'Stop'], event(FIRST));
  must(state().state === 'done' && state().message === null, 'not done');
});
check('hook never stores tool input', () => must(!fs.readFileSync(path.join(live, `${FIRST}.json`), 'utf8').includes('SECRET'), 'tool input was written to disk'));
check('hook ignores bad input and never fails', () => {
  for (const [name, input] of [['Stop', 'not json'], ['Stop', event('../../x')], ['Bogus', event(FIRST)], ['Stop', 'a'.repeat(3_000_000)]]) {
    const r = run(['hook', name], input);
    must(r.code === 0 && r.out === '' && r.err === '', `${name} with odd input: exit ${r.code}, printed ${JSON.stringify(r.out + r.err).slice(0, 60)}`);
  }
  must(fs.readdirSync(live).length === 1 && state().state === 'done', 'odd input changed the recorded state');
});
check('hook removes the session when it ends', () => {
  run(['hook', 'SessionEnd'], event(FIRST));
  must(fs.readdirSync(live).length === 0, 'status file left behind');
});

fs.rmSync(home, { recursive: true, force: true });
console.log(`\n${failed ? `${failed} failed` : 'all passed'}`);
process.exit(failed ? 1 : 0);
