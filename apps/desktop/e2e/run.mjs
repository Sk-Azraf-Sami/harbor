// Starts the dev server and a headless Chrome, runs suite.mjs against them, and stops both.
//   pnpm --filter @harbor/desktop e2e
// Set CHROME to the browser to use when it is not `google-chrome` or `chromium`.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const app = path.dirname(here);
const VITE_PORT = 1439;
const CHROME_PORT = 9339;
const out = path.join(here, 'out');

const chrome =
  process.env.CHROME ??
  ['google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser'].find((name) => spawnSync('which', [name]).status === 0);
if (!chrome) {
  console.error('No Chrome or Chromium found. Set CHROME to its path.');
  process.exit(2);
}

fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'harbor-e2e-'));

const started = [];
const start = (command, args, options = {}) => {
  const child = spawn(command, args, { stdio: 'ignore', detached: true, ...options });
  started.push(child);
  return child;
};
// Each helper is started in its own process group so its children go with it.
const stopAll = () => {
  for (const child of started) {
    try {
      process.kill(-child.pid, 'SIGKILL');
    } catch {
      // Already gone.
    }
  }
  fs.rmSync(profile, { recursive: true, force: true });
};
process.on('exit', stopAll);
process.on('SIGINT', () => process.exit(130));

async function waitFor(url, what) {
  for (let i = 0; i < 150; i++) {
    try {
      if ((await fetch(url)).ok) return;
    } catch {
      // Not up yet.
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  console.error(`${what} did not start`);
  process.exit(2);
}

start('pnpm', ['exec', 'vite', '--port', String(VITE_PORT), '--strictPort'], { cwd: app });
// --no-sandbox is needed inside CI containers; the browser only ever loads the local dev server.
start(chrome, [
  '--headless=new',
  '--disable-gpu',
  ...(process.env.CI ? ['--no-sandbox'] : []),
  `--remote-debugging-port=${CHROME_PORT}`,
  `--user-data-dir=${profile}`,
  '--window-size=1280,800',
  'about:blank',
]);
await waitFor(`http://localhost:${VITE_PORT}/`, 'The dev server');
await waitFor(`http://127.0.0.1:${CHROME_PORT}/json/version`, 'Chrome');

const suite = spawnSync(process.execPath, [path.join(here, 'suite.mjs')], {
  stdio: 'inherit',
  env: { ...process.env, E2E_URL: `http://localhost:${VITE_PORT}/`, E2E_CHROME_PORT: String(CHROME_PORT), E2E_SHOTS: out },
});
process.exit(suite.status ?? 1);
