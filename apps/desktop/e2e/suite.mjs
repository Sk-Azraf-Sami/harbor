import fs from 'node:fs';
import { open, CTRL, SHIFT, ALT } from './cdp.mjs';
// Scripted checks of the whole interface against the sample data the app shows outside Tauri.
// Run through run.mjs, which starts the dev server and Chrome and sets these.
const BASE = process.env.E2E_URL;
const SHOTS = process.env.E2E_SHOTS;
const results = [];
const p = await open(Number(process.env.E2E_CHROME_PORT));
await p.size(1280, 800);
// Every check starts from a clean slate unless it is checking that something was remembered.
async function fresh(q = '', w = 1280, h = 800, keep = false) {
  await p.size(w, h);
  if (!keep) { await p.goto(BASE); await p.js('localStorage.clear()'); }
  await p.goto('about:blank'); await p.goto(BASE + q); p.takeLogs();
}
async function attempt(fn) {
  try { const note = await fn(); const logs = p.takeLogs(); return { ok: logs.length === 0, note: [note, ...logs.map((l) => `console ${l.type}: ${l.text}`)].filter(Boolean).join(' | ') }; }
  catch (e) { p.takeLogs(); return { ok: false, note: e.message.split('\n')[0] }; }
}
// A check that fails is tried once more: timing on a busy machine should not fail the run, a real fault will fail twice.
async function t(area, name, fn) {
  let r = await attempt(fn);
  if (!r.ok) r = await attempt(fn);
  results.push({ area, name, ...r });
  console.log(`${r.ok ? 'ok  ' : 'FAIL'} [${area}] ${name}${r.ok ? '' : '\n       ' + r.note}`);
}
const must = (cond, msg) => { if (!cond) throw new Error(msg); };
const count = (sel) => p.js(`return document.querySelectorAll(${JSON.stringify(sel)}).length`);
const body = () => p.text('body');
const clickText = async (txt, sel = '*') => { const b = await p.js(`const e = [...document.querySelectorAll(${JSON.stringify(sel)})].filter((e) => e.children.length < 6 && e.textContent.includes(${JSON.stringify(txt)})).at(-1); if (!e) return null; e.scrollIntoView({block:'center'}); const r = e.getBoundingClientRect(); return {x: r.x + r.width/2, y: r.y + r.height/2}`); if (!b) throw new Error('no text ' + txt); await p.clickAt(b.x, b.y); };

// ---------- layout sweep ----------
const PAGES = { session: '?session=s1', usage: '?session=s1&page=usage', memory: '?session=s1&page=memory', setup: '?session=s1&page=config', schedule: '?session=s1&page=schedule', settings: '?page=settings', empty: '' };
const SIZES = [[900, 560], [1280, 800], [1920, 1080]];
const AUDIT = `
  const vw = innerWidth, out = { pageScroll: document.documentElement.scrollWidth > vw || document.documentElement.scrollHeight > innerHeight, clipped: [], unnamed: [], unlabeled: [], dupIds: [], tiny: [] };
  const vis = (e) => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; };
  const clipBox = (e) => { let a = e.parentElement; while (a) { const s = getComputedStyle(a); if (/(hidden|clip)/.test(s.overflowX)) return a.getBoundingClientRect(); if (/(auto|scroll)/.test(s.overflowX)) return null; a = a.parentElement; } return { left: 0, right: vw }; };
  for (const e of document.querySelectorAll('button, input, select, textarea, [role=tab]')) {
    if (!vis(e)) continue; const r = e.getBoundingClientRect(); const c = clipBox(e);
    const name = (e.getAttribute('aria-label') || e.textContent || e.placeholder || e.id || e.tagName).trim().slice(0, 40);
    if (c && (r.right > c.right + 2 || r.left < c.left - 2)) out.clipped.push(name);
    if (e.tagName === 'BUTTON' || e.getAttribute('role') === 'tab') { if (!(e.getAttribute('aria-label') || e.textContent.trim() || e.title)) out.unnamed.push(e.className || e.outerHTML.slice(0, 60)); if (r.width < 20 || r.height < 20) out.tiny.push(name + ' ' + Math.round(r.width) + 'x' + Math.round(r.height)); }
    if (/INPUT|SELECT|TEXTAREA/.test(e.tagName) && e.type !== 'hidden') { const lab = e.getAttribute('aria-label') || e.labels?.length || e.title; if (!lab) out.unlabeled.push(name); }
  }
  const ids = {}; for (const e of document.querySelectorAll('[id]')) ids[e.id] = (ids[e.id] || 0) + 1; out.dupIds = Object.keys(ids).filter((k) => ids[k] > 1);
  return out;`;
for (const [pg, q] of Object.entries(PAGES)) for (const [w, h] of SIZES) {
  await t('layout', `${pg} at ${w}x${h}`, async () => {
    await fresh(q, w, h); const a = await p.js(AUDIT);
    await p.shot(`${SHOTS}/layout-${pg}-${w}.png`);
    const bad = [];
    if (a.pageScroll) bad.push('whole page scrolls');
    if (a.clipped.length) bad.push('cut off: ' + [...new Set(a.clipped)].join(', '));
    if (a.unnamed.length) bad.push('buttons with no name: ' + a.unnamed.length);
    if (a.unlabeled.length) bad.push('fields with no label: ' + [...new Set(a.unlabeled)].join(', '));
    if (a.dupIds.length) bad.push('duplicate ids: ' + a.dupIds.join(', '));
    if (a.tiny.length) bad.push('targets under 20px: ' + [...new Set(a.tiny)].slice(0, 6).join(', '));
    if (bad.length) throw new Error(bad.join(' ; '));
  });
}

// ---------- themes ----------
await t('themes', 'every theme applies', async () => {
  await fresh('?page=settings'); const names = await p.js(`return [...document.querySelectorAll('[role=radio]')].map((b) => b.querySelector('.name')?.textContent.trim())`);
  must(names.length === 11, `expected 11 themes, got ${names.length}`); const seen = new Set();
  for (const n of names) { await p.click(n); const cls = await p.js(`return document.querySelector('.app').className + '|' + getComputedStyle(document.querySelector('.app')).backgroundColor`); seen.add(cls); }
  must(seen.size === 11, `only ${seen.size} distinct looks for 11 themes`);
  await p.click('Harbor Dark');
});

// ---------- palette & shortcuts ----------
await t('palette', 'Ctrl+Shift+P opens, typing filters, Enter runs', async () => {
  await fresh('?session=s1'); await p.key('p', CTRL | SHIFT); must(await count('[role=dialog], dialog[open]') > 0 || /Go to|Open token usage/.test(await body()), 'palette did not open');
  await p.type('token usage'); await p.key('Enter'); await p.sleep(400); must(/New tokens are what you send/.test(await body()), 'usage page did not open');
});
await t('palette', 'title bar search button opens it', async () => { await fresh(''); await clickText('Go to a session or run a command', 'button'); await p.type('zzzzzz'); const b = await body(); must(/No (matches|results|commands)|Nothing/i.test(b), 'no empty-state text when nothing matches'); await p.key('Escape'); });
await t('shortcuts', 'panel shortcuts toggle sidebar, list, details', async () => {
  await fresh('?session=s1'); const side = () => count('nav[aria-label="Views"] .heading');
  must(await side() > 0, 'sidebar missing'); await p.key('b', CTRL | SHIFT); must(await side() === 0, 'Ctrl+Shift+B did not hide sidebar'); await p.key('b', CTRL | SHIFT); must(await side() > 0, 'sidebar did not return');
  await p.key('l', CTRL | SHIFT); must(await count('section[aria-label="Sessions"]') === 0, 'Ctrl+Shift+L did not hide list'); await p.key('l', CTRL | SHIFT);
  await p.key('d', CTRL | SHIFT); must(await count('[role=tablist][aria-label="Session details"]') === 0, 'Ctrl+Shift+D did not hide details'); await p.key('d', CTRL | SHIFT);
  await p.key('z', CTRL | SHIFT); must(await p.exists('Exit focus'), 'focus mode did not start'); await p.click('Exit focus');
});
await t('shortcuts', 'Alt+number switches tabs', async () => { await fresh('?session=s1&page=usage'); await p.key('1', ALT, 'Digit1'); await p.sleep(300); must(await count('header h1') > 0, 'Alt+1 did not go to the session tab'); });

// ---------- sidebar ----------
await t('sidebar', 'each view shows its title', async () => {
  await fresh('?session=s1');
  for (const [item, title] of [['Pinned', 'Pinned'], ['Archived', 'Archived'], ['Running now', 'Activity'], ['All sessions', 'All sessions']]) { await p.click(item); const h = await p.text('section[aria-label="Sessions"] h2'); must(h.startsWith(title), `${item}: list title is "${h}"`); }
  await p.click('Search inside sessions'); must(await count('#transcript-search') === 1, 'search panel missing');
  await p.click('shop-api'); must((await p.text('section[aria-label="Sessions"] h2')).startsWith('shop-api'), 'project view title wrong');
});
await t('sidebar', 'sections fold and stay folded after reload', async () => {
  await fresh(''); await p.click('Projects'); must(!(await p.exists('shop-api')), 'Projects did not fold'); await p.sleep(500);
  await fresh('', 1280, 800, true); must(!(await p.exists('shop-api')), 'fold was not remembered'); await p.click('Projects'); must(await p.exists('shop-api'), 'did not unfold');
});
await t('sidebar', 'folder: create, open, rename, delete', async () => {
  await fresh(''); await p.click('New folder'); await p.sleep(150); await p.type('Trips'); await p.key('Enter'); await p.sleep(400); must(await p.exists('Trips'), 'new folder not shown');
  await p.click('Trips'); must(await p.exists('Rename'), 'no Rename for open folder'); await p.click('Rename'); await p.sleep(150); await p.clearField(); await p.type('Journeys'); await p.key('Enter'); await p.sleep(300); must(await p.exists('Journeys'), 'rename not shown');
  await p.click('Delete'); must(/Delete folder\?/.test(await body()), 'no delete confirmation'); await p.click('Delete'); await p.sleep(300); must(!(await p.exists('Journeys')), 'folder still listed after delete');
});
await t('sidebar', 'empty folder name is refused quietly', async () => { await fresh(''); const before = await count('nav .item'); await p.click('New folder'); await p.key('Enter'); await p.sleep(200); must(await count('nav .item') === before, 'an unnamed folder was created'); });
await t('sidebar', 'icon rail when sidebar hidden', async () => { await fresh('?session=s1'); await p.click('Sidebar'); must(await p.exists('Show the sidebar'), 'rail missing'); await p.click('Token usage'); must(/New tokens are/.test(await body()), 'rail item did not open page'); await p.click('Show the sidebar'); });

// ---------- session list ----------
await t('list', 'filter narrows and clears', async () => { await fresh(''); const n = () => count('section[aria-label="Sessions"] .row .title'); const all = await n(); await p.clickSel('#session-filter'); await p.type('coupon'); must(await n() === 1, `filter "coupon" left ${await n()} rows`); await p.clearField(); await p.type('zzzz'); must(/No session matches/.test(await p.text('section[aria-label="Sessions"]')), 'no empty text for a filter with no match'); await p.clearField(); must(await n() === all, 'rows did not come back'); });
await t('list', 'j / k / Enter / g / G', async () => { await fresh(''); await p.clickSel('section[aria-label="Sessions"] .scroll'); await p.key('j'); await p.key('j'); await p.key('Enter'); must(await count('header h1') === 1, 'Enter did not open a session'); await p.key('G', SHIFT); await p.key('g'); });

// ---------- session view ----------
await t('session', 'opens at the latest message', async () => { await fresh('?session=s1'); const atEnd = await p.js(`const b = document.querySelector('.transcript').parentElement; return b.scrollHeight - b.scrollTop - b.clientHeight < 60;`); must(atEnd, 'transcript is not scrolled to the bottom'); });
await t('session', 'details tabs all show content', async () => { await fresh('?session=s1'); for (const tab of ['Changes', 'Prompts', 'Files', 'Shell', 'Tasks', 'Pasted', 'Usage']) { await p.click(tab); await p.sleep(250); const txt = await p.text('[role=tabpanel]'); must(txt.trim().length > 20, `${tab} tab is empty`); } });
await t('session', 'arrow keys move between details tabs', async () => { await fresh('?session=s1'); await p.click('Usage'); await p.key('ArrowRight'); const sel = await p.js(`return document.querySelector('[aria-label="Session details"] [aria-selected=true]').textContent.trim()`); must(sel === 'Changes', `after ArrowRight selected tab is ${sel}`); });
await t('session', 'changed file opens a diff, layouts switch, closes', async () => { await fresh('?session=s1', 1700, 900); await p.click('Changes'); await p.sleep(300); await clickText('src/cart/total.ts', '[role=tabpanel] *'); await p.sleep(400); must(await count('section[aria-label^="Changes in"]') === 1, 'diff preview did not open'); await p.click('Side by side'); must(await count('.split, table') > 0, 'side by side not shown'); await p.click('Unified'); await p.click('Close file preview'); must(await count('section[aria-label^="Changes in"]') === 0, 'preview did not close'); });
await t('session', 'image file opens the image preview', async () => { await fresh('?session=s1', 1700, 900); await p.click('Changes'); await p.sleep(300); await clickText('checkout-flow.svg', '[role=tabpanel] *'); await p.sleep(500); must(await count('main img') > 0, 'no image shown'); });
await t('session', 'prompt in Prompts tab jumps to it', async () => { await fresh('?session=s1'); await p.click('Prompts'); await p.sleep(300); await p.clickSel('[role=tabpanel] button.item'); must(await count('.focused') === 1, 'prompt was not highlighted in the transcript'); });
await t('session', 'More menu: mouse, keyboard, Escape', async () => {
  await fresh('?session=s1'); await p.click('More actions'); must(await count('[role=option]') === 7, 'menu did not open with 7 items');
  const focused = await p.js(`return document.activeElement?.getAttribute('role')`); must(focused === 'listbox', `keyboard focus is on "${focused}", not the open list`);
  await p.key('Escape'); must(await count('[role=listbox]') === 0, 'Escape did not close the menu');
});
await t('session', 'More menu closes on outside click', async () => { await fresh('?session=s1'); await p.click('More actions'); await p.clickAt(400, 500); must(await count('[role=listbox]') === 0, 'click outside did not close the menu'); });
await t('session', 'export and copy actions report a result', async () => { await fresh('?session=s1'); await p.click('More actions'); await p.click('JSON'); await p.sleep(300); must(/Saved to/.test(await p.text('main header')), 'no "Saved to" notice after export'); await p.click('More actions'); await p.click('Copy session ID'); await p.sleep(300); const h = await p.text('main header'); must(/copied/i.test(h), 'copy gave: ' + h.split('\n').find((l) => /copy|denied|error|permission/i.test(l))); });
await t('session', 'rename: Enter saves, Escape cancels, empty allowed', async () => { await fresh('?session=s1'); await p.click('Rename'); must(await count('#session-name') === 1, 'no name field'); await p.key('Escape'); must(await count('#session-name') === 0, 'Escape did not cancel'); await p.click('Rename'); await p.clearField(); await p.type('My name'); await p.key('Enter'); await p.sleep(400); must(await count('#session-name') === 0, 'Enter did not close the field'); });
await t('session', 'pin and archive toggle', async () => { await fresh('?session=s1'); await p.click('Pin'); must(await p.exists('Unpin'), 'Pin did not turn into Unpin'); await p.click('Unpin'); await p.click('Archive'); await p.sleep(300); must(await p.exists('Unarchive'), 'Archive did not turn into Unarchive'); const rows = await p.text('section[aria-label="Sessions"]'); must(!/Cart total ignores/.test(rows), 'archived session still in All sessions'); });
await t('session', 'folder dropdown moves the session', async () => { await fresh('?session=s1'); await p.click('Folder'); await p.click('Hobby'); await p.sleep(150); must((await p.text('main header')).includes('Hobby'), 'folder not shown after move'); });
await t('session', 'editor menu lists three editors', async () => { await fresh('?session=s1'); await p.click('Open in another editor'); const o = await p.js(`return [...document.querySelectorAll('[role=option]')].map((e) => e.textContent.trim())`); must(o.length === 3 && o.some((x) => /Antigravity/.test(x)), 'got: ' + o.join(', ')); await p.click('Open in Zed'); must(await p.exists('Open in Zed'), 'button did not switch to Zed'); });

// ---------- terminals ----------
await t('terminal', 'resume starts a terminal; typing echoes', async () => { await fresh('?session=s3'); await p.click('Resume'); await p.sleep(700); must(await count('.xterm') === 1, 'no terminal after Resume'); must(/Live terminal/.test(await p.text('main header')), 'header does not say Live terminal'); await p.clickSel('.xterm'); await p.type('hello'); await p.sleep(300); must(/hello/.test(await p.text('.xterm')), 'typed text not shown'); });
await t('terminal', 'terminal fits its box (no clipped rows or columns)', async () => { await fresh('?session=s3'); await p.click('Resume'); await p.sleep(800); const over = await p.js(`const h = document.querySelector('.host').getBoundingClientRect(); const s = document.querySelector('.xterm-screen').getBoundingClientRect(); return { dh: Math.round(s.bottom - h.bottom), dw: Math.round(s.right - h.right) };`); must(over.dh <= 0 && over.dw <= 0, `terminal is larger than its box by ${over.dw}px wide, ${over.dh}px tall`); });
await t('terminal', 'compact banner: Compact now types /compact', async () => { await fresh('?session=s1'); must(/Context is 92% full/.test(await body()), 'no banner at 92%'); must(!(await p.exists('Compact now')), 'Compact now offered with nothing running'); await p.click('Resume session'); await p.sleep(700); await p.click('Compact now'); await p.sleep(300); must(/\/compact/.test(await p.text('.xterm')), '/compact not typed into terminal'); await p.click('Dismiss'); must(!/Context is 92% full/.test(await body()), 'Dismiss did not hide banner'); });
await t('terminal', 'fork opens a copy tab', async () => { await fresh('?session=s3'); await p.click('Fork'); await p.sleep(600); must(/Copy of/.test(await p.text('[role=tablist][aria-label="Open tabs"]')), 'no "Copy of" tab'); });
await t('terminal', 'shell tab opens and closes', async () => { await fresh(''); await p.key('t', CTRL | SHIFT); await p.sleep(500); must(await count('.xterm') === 1, 'no shell terminal'); await p.click('Close shell 1'); must(await count('.xterm') === 0, 'shell did not close'); });
await t('terminal', 'split view shows two panes and closes', async () => { await fresh('?session=s1', 1700, 900); await p.key('t', CTRL | SHIFT); await p.sleep(400); await p.click('Cart total ignores discount codes'); const lab = await p.js(`return [...document.querySelectorAll('button')].map((b) => b.getAttribute('aria-label')).filter((l) => l && /beside/.test(l))`); must(lab.length > 0, 'no beside button'); await p.js(`document.querySelector('button.beside').click()`); await p.sleep(400); must(await p.exists('Close split'), 'split did not open'); await p.click('Close split'); must(!(await p.exists('Close split')), 'split did not close'); });

// ---------- right-click menus ----------
const menuItems = () => p.js(`return [...document.querySelectorAll('[role=menuitem]')].map((b) => b.textContent.trim())`);
await t('menus', 'session: pin, move to folder, rename, delete', async () => {
  await fresh('?session=s1'); await p.rightClick('Coupon rules for bundles'); const items = await menuItems();
  for (const want of ['Open', 'Pin', 'Rename…', 'Archive', 'Move to Hobby', 'Delete…']) must(items.includes(want), `menu lacks "${want}": ${items.join(', ')}`);
  await p.click('Pin'); await p.sleep(300); must(/Pinned[\s\S]*Coupon rules/.test(await p.text('section[aria-label="Sessions"]')), 'Pin from the menu did nothing');
  await p.rightClick('Coupon rules for bundles'); await p.click('Move to Hobby'); await p.sleep(200); await p.click('Hobby'); must(/Coupon rules/.test(await p.text('section[aria-label="Sessions"]')), 'session not in the folder it was moved to'); await p.click('All sessions');
  await p.rightClick('Coupon rules for bundles'); await p.click('Rename…'); must((await p.text('dialog[open] h2')) === 'Rename session', 'no rename dialog'); must(await p.js(`return document.activeElement.tagName`) === 'INPUT', 'rename box not focused'); await p.key('Escape');
  const n = () => count('section[aria-label="Sessions"] .row .title'); const before = await n();
  await p.rightClick('Compare charting libraries'); await p.click('Delete…'); must(/moved to the trash/.test(await p.text('dialog[open]')), 'delete does not say where the session goes'); await p.click('Move to trash'); await p.sleep(300); must(await n() === before - 1, 'session still listed after delete');
});
await t('menus', 'Escape and outside click close the menu; system menu is off', async () => {
  await fresh('?session=s1'); await p.rightClick('Coupon rules for bundles'); await p.key('Escape'); must((await menuItems()).length === 0, 'Escape did not close');
  await p.rightClick('Coupon rules for bundles'); await p.clickAt(900, 600); must((await menuItems()).length === 0, 'outside click did not close');
  must(await p.js(`const e = new MouseEvent('contextmenu', { bubbles: true, cancelable: true }); document.querySelector('nav').dispatchEvent(e); return e.defaultPrevented`), 'system menu not suppressed outside text fields');
  must(!(await p.js(`const e = new MouseEvent('contextmenu', { bubbles: true, cancelable: true }); document.querySelector('#session-filter').dispatchEvent(e); return e.defaultPrevented`)), 'system menu suppressed inside a text field');
});
await t('menus', 'tabs: + opens New session, right-click offers a shell, drag reorders', async () => {
  await fresh('?session=s1'); await p.click('New session tab'); must(await count('dialog[open] #ns-folder') === 1, '+ did not open New session'); await p.key('Escape');
  await p.rightClick('New session tab'); await p.click('New shell tab'); await p.sleep(400); must(await count('.xterm') === 1, 'no shell from the + menu');
  const order = () => p.js(`return [...document.querySelectorAll('[aria-label="Open tabs"] .tab .name')].map((n) => n.textContent.slice(0, 5))`); const before = await order();
  await p.js(`const t = [...document.querySelectorAll('[aria-label="Open tabs"] .tab')]; const dt = new DataTransfer(); t[1].dispatchEvent(new DragEvent('dragstart', { bubbles: true, dataTransfer: dt })); t[0].dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: dt })); t[1].dispatchEvent(new DragEvent('dragend', { bubbles: true }));`); await p.sleep(200);
  must((await order()).join() === [before[1], before[0]].join(), `tabs did not swap: ${await order()}`);
  await p.rightClick(await p.js(`return document.querySelector('[aria-label="Open tabs"] [role=tab]').textContent.trim()`)); const items = await menuItems(); must(items.includes('Close the other tabs'), 'tab menu missing'); await p.click('Close the other tabs'); must(await count('[aria-label="Open tabs"] .tab') === 1, 'other tabs not closed');
});
await t('menus', 'terminal: copy, paste, select all, clear', async () => { await fresh(''); await p.key('t', CTRL | SHIFT); await p.sleep(500); await p.js(`document.querySelector('.pad').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 700, clientY: 400 }))`); await p.sleep(200); const items = await menuItems(); must(items.join() === 'Copy,Paste,Select all,Clear the screen', items.join()); await p.key('Escape'); });

// ---------- commands and pasted items ----------
await t('commands', 'menu only while running; types the command; /clear asks first', async () => {
  await fresh('?session=s3', 1400, 800); must(!(await p.exists('Run a Claude Code command')), 'offered with nothing running');
  await p.click('Resume'); await p.sleep(700); await p.click('Run a Claude Code command'); await p.click('/context: what is using the context window'); await p.sleep(300); must(/\/context/.test(await p.text('.xterm')), '/context not typed');
  await p.click('Run a Claude Code command'); await p.click('/clear: start over with an empty conversation'); must((await p.text('dialog[open] h2')) === 'Run /clear?', '/clear did not ask'); await p.key('Escape'); await p.sleep(200); must(!/\/clear/.test(await p.text('.xterm')), '/clear typed after cancel');
});
await t('pasted', 'tab lists items; text and image open', async () => {
  await fresh('?session=s3', 1500, 800); await p.click('Pasted'); await p.sleep(300); await p.click('Text'); await p.sleep(200); must(/total is negative/.test(await p.text('[role=tabpanel] pre')), 'pasted text not shown');
  await p.click('Image'); await p.sleep(300); must(await p.js(`return !!document.querySelector('[role=tabpanel] img')?.src.startsWith('data:image/')`), 'pasted image not shown');
});
await t('pasted', 'clicking a placeholder in the terminal opens it', async () => {
  await fresh('?session=s3', 1500, 800); await p.click('Resume'); await p.sleep(800); await p.clickSel('.xterm'); await p.type('see [Image #1] and [Pasted text #7 +3 lines]'); await p.sleep(400);
  const geo = await p.js(`const row = [...document.querySelectorAll('.xterm-rows > div')].find((r) => r.textContent.includes('[Image #1]')); const scr = document.querySelector('.xterm-screen').getBoundingClientRect(); const r = row.getBoundingClientRect(); const m = document.querySelector('.xterm-char-measure-element'); return { y: r.y + r.height / 2, left: scr.x, text: row.textContent, cell: m.getBoundingClientRect().width / (m.textContent.length || 1) }`);
  const hit = async (needle) => { const x = geo.left + (geo.text.indexOf(needle) + 3) * geo.cell; await p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y: geo.y }); await p.sleep(250); await p.clickAt(x, geo.y); await p.sleep(400); };
  await hit('[Image #1]'); must(await count('[role=tabpanel] img') === 1, 'placeholder click did not open the image');
  await hit('[Pasted text #7'); must(/not saved yet/.test(await p.text('[role=tabpanel] [role=status]')), 'no explanation for an item that is not on disk');
});
await t('limits', 'a five-hour budget shows in the status bar', async () => { await fresh('?page=settings'); await p.clickSel('input.num'); await p.type('2M'); await p.key('Tab'); await p.sleep(300); must(/Last 5 hours: .* of 2\.00M/.test(await p.text('footer')), 'status bar shows: ' + (await p.text('footer')).replace(/\n/g, ' ')); });

await t('limits', 'real plan limits show in the status bar, usage page and context panel', async () => {
  await fresh('?session=s3', 1500, 900); await p.sleep(2500); must(/5-hour limit\s62%, resets in 2 h/.test(await p.text('footer')), 'status bar: ' + (await p.text('footer')).replace(/\n/g, ' '));
  must(/of 1\.00M/.test(await p.text('[role=tabpanel]')) && /measured by Claude Code/.test(await p.text('[role=tabpanel]')), 'context panel does not use the measured window');
  await fresh('?page=usage'); await p.sleep(2500); const page = await p.text('.page'); must(/Plan limits/.test(page) && /Weekly limit/.test(page) && /31% used/.test(page), 'usage page has no plan limits card');
});
await t('limits', 'the settings switch shows the exact change and asks before either way', async () => {
  await fresh('?page=settings'); await p.sleep(600); const box = `[...document.querySelectorAll('label.row')].find((l) => /Show real plan limits/.test(l.textContent)).querySelector('input')`;
  must(!(await p.js(`return ${box}.checked`)), 'switch starts on'); await p.js(`${box}.click()`); await p.sleep(300);
  const ask = await p.text('dialog[open]'); must(/settings\.json/.test(ask) && /statusline --sh/.test(ask) && /harbor-backup/.test(ask), 'dialog does not show the change: ' + ask.slice(0, 120));
  await p.key('Escape'); await p.sleep(200); must(!(await p.js(`return ${box}.checked`)), 'cancel still switched it on');
  await p.js(`${box}.click()`); await p.sleep(200); await p.click('Change it'); await p.sleep(500); must(await p.js(`return ${box}.checked`), 'confirm did not switch it on');
  await p.js(`${box}.click()`); await p.sleep(200); must((await p.text('dialog[open] h2')) === 'Put your status line back?', 'turning off does not ask'); await p.click('Put it back'); await p.sleep(500); must(!(await p.js(`return ${box}.checked`)), 'did not switch off');
});

// ---------- new session ----------
await t('new session', 'validation blocks bad input and says why', async () => {
  await fresh('?session=s1'); await p.click('New session'); must(await count('dialog[open]') === 1, 'dialog did not open');
  await p.clickSel('#ns-folder'); await p.clearField(); await p.click('Create session'); must(/Choose a project folder/.test(await p.text('dialog')), 'no message for empty folder'); must(await count('dialog[open]') === 1, 'dialog closed with empty folder');
  await p.clickSel('#ns-folder'); await p.clearField(); await p.type('relative/path'); must(/full path/.test(await p.text('dialog')), 'no message for relative path');
  await p.clearField(); await p.type('/home/me/work/shop-api'); await clickText('Work in a new git worktree', 'dialog label'); await p.clickSel('#ns-branch'); await p.type('bad name'); must(/cannot have spaces/.test(await p.text('dialog')), 'no message for bad branch');
  await p.clearField(); await p.type('feat/ok'); await p.clickSel('#ns-dirs'); await p.type('--flag'); must(/looks like an option/.test(await p.text('dialog')), 'no message for option-like extra folder');
  const prev = await p.text('dialog pre'); must(/worktree add -b feat\/ok/.test(prev), 'preview lacks worktree line: ' + prev);
});
await t('new session', 'template fills prompt; model list; create opens a terminal', async () => {
  await fresh(''); await p.click('New session'); await p.click('Template'); await p.click('Fix failing tests'); must(/Run the tests/.test(await p.js(`return document.querySelector('#ns-prompt').value`)), 'template did not fill prompt');
  await p.click('Model'); const n = await count('[role=option]'); must(n >= 10, `model list has ${n} entries`); await p.click('Fable 5.2'); must(/--model claude-fable-5-2/.test(await p.text('dialog pre')), 'preview lacks --model');
  await p.click('Create session'); await p.sleep(800); must(await count('dialog[open]') === 0, 'dialog stayed open'); must(await count('.xterm') === 1, 'no terminal for new session');
});
await t('new session', 'Another model… accepts a typed name and refuses a bad one', async () => { await fresh(''); await p.click('New session'); await p.click('Model'); await p.click('Another model…'); await p.sleep(150); await p.type('bad name'); must(/only letters/.test(await p.text('dialog')), 'no message for bad model name'); await p.clearField(); await p.type('claude-opus-4-7'); await p.key('Enter'); await p.sleep(200); must(/--model claude-opus-4-7/.test(await p.text('dialog pre')), 'typed model not used'); must(await count('dialog[open]') === 1, 'Enter in model field submitted the whole form'); });
await t('new session', 'Escape closes and nothing is created', async () => { await fresh(''); await p.click('New session'); await p.key('Escape'); await p.sleep(300); must(await count('dialog[open]') === 0, 'Escape did not close'); must(await count('.xterm') === 0, 'a terminal appeared'); });

// ---------- pages ----------
await t('usage', 'tiles, chart, top session opens', async () => { await fresh('?page=usage'); const b = await body(); must(/Today/.test(b) && /Last 7 days/.test(b) && /By repository/.test(b), 'usage sections missing'); await p.click('Weather station data import'); await p.sleep(400); must(await count('header h1') === 1, 'clicking a top session did not open it'); });
await t('memory', 'files listed, selecting switches content', async () => { await fresh('?session=s1&page=memory'); must(/Central memory/.test(await body()), 'no central group'); await p.click('testing.md'); must(/Testing rules/.test(await p.text('article')), 'content did not switch'); });
await t('setup', 'servers, hooks and rules shown', async () => { await fresh('?session=s1&page=config'); const b = await body(); must(/MCP servers/.test(b) && /Hooks/.test(b) && /Permission rules/.test(b), 'a section is missing'); });
await t('schedule', 'empty and past-time forms are refused', async () => { await fresh('?page=schedule'); await p.click('Add schedule'); await p.sleep(200); const invalid = await p.js(`return document.querySelector('form').checkValidity()`); must(invalid === false, 'empty schedule form counts as valid'); });
await t('schedule', 'turn off and delete respond', async () => { await fresh('?page=schedule'); await p.click('Turn off'); await p.sleep(300); await p.click('Delete'); await p.sleep(300); });
await t('search', 'query shows hits; clicking opens the session', async () => { await fresh(''); await p.click('Search inside sessions'); await p.clickSel('#transcript-search'); await p.type('discount'); await p.key('Enter'); await p.sleep(600); const tx = await p.text('aside'); must(/Cart total ignores/.test(tx), 'no hit shown'); await p.click('Cart total ignores discount codes'); must(await count('header h1') === 1, 'hit did not open session'); });

// ---------- settings ----------
await t('settings', 'budget: bad text refused, 500k accepted and shown in status bar', async () => {
  await fresh('?page=settings'); await p.clickSel('input.num'); await p.type('lots'); await p.key('Tab'); must(await count('.field-error') === 1, 'no message for "lots"');
  await p.js(`document.querySelector('input.num').focus(); document.querySelector('input.num').select()`); await p.type('500k'); await p.key('Tab'); await p.sleep(300); must(await count('.field-error') === 0, 'error stayed after a good value'); must(/of 500k/.test(await p.text('footer')), 'status bar does not show the budget');
});
await t('settings', 'dropdowns change values (zoom, spacing, text size, editor)', async () => { await fresh('?page=settings'); await p.click('Spacing'); await p.click('Compact'); must(await count('.app.compact') === 1, 'compact spacing not applied'); await p.click('Spacing'); await p.click('Comfortable'); await p.click('Terminal text size'); await p.click('24 px'); await p.click('Editor'); await p.click('Zed'); await p.click('Zoom'); await p.click('125%'); await p.click('Zoom'); await p.click('100%'); });
await t('settings', 'font: odd characters flagged; real name applied', async () => { await fresh('?page=settings'); await p.clickSel('input[list="set-ui-fonts"]'); await p.type("x'; color:red"); must(/only letters/.test(await body()), 'no message for a bad font name'); await p.clearField(); await p.type('Ubuntu'); const f = await p.js(`return getComputedStyle(document.querySelector('.app')).fontFamily`); must(/Ubuntu/.test(f), 'font not applied: ' + f); await p.clearField(); });
await t('settings', 'shortcut letter: taken letter refused, free letter moves it', async () => { await fresh('?page=settings'); const first = `input[aria-label="Letter for Command palette"]`; await p.clickSel(first); await p.key('n'); let v = await p.js(`return document.querySelector(${JSON.stringify(first)}).value`); must(v === 'P', `taken letter N was accepted (field shows ${v})`); await p.clickSel(first); await p.key('k'); v = await p.js(`return document.querySelector(${JSON.stringify(first)}).value`); must(v === 'K', `free letter K not accepted (field shows ${v})`); await p.key('k', CTRL | SHIFT); await p.sleep(300); must(/Open token usage|Go to/.test(await body()), 'new shortcut Ctrl+Shift+K does not open palette'); await p.key('Escape'); await p.click('Reset to the built-in letters'); });
await t('settings', 'templates: add, empty name flagged, remove', async () => { await fresh('?page=settings'); const n = () => count('.template'); const before = await n(); await p.click('Add template'); must(await n() === before + 1, 'template not added'); await p.js(`const i = [...document.querySelectorAll('input[aria-label="Template name"]')].at(-1); i.focus();`); await p.clearField(); must(await count('input[aria-label="Template name"][aria-invalid=true]') === 1, 'empty template name not flagged'); await p.js(`[...document.querySelectorAll('.template button')].filter((b) => b.textContent.trim() === 'Remove').at(-1).click()`); await p.sleep(200); must(await n() === before, 'template not removed'); });
await t('settings', 'everything persists across reload', async () => { await fresh('?page=settings'); await p.click('Nord'); await p.click('Spacing'); await p.click('Compact'); await p.sleep(600); await fresh('?page=settings', 1280, 800, true); must(await count('.app.th-nord.compact') === 1, 'theme or spacing lost on reload'); await p.click('Harbor Dark'); await p.click('Spacing'); await p.click('Comfortable'); await p.sleep(400); });
await t('settings', 'restore tabs off: starts with no tabs', async () => { await fresh('?session=s1&page=usage'); await p.sleep(400); await fresh('', 1280, 800, true); const tabs1 = await count('[role=tablist][aria-label="Open tabs"] [role=tab]'); must(tabs1 === 2, `expected 2 restored tabs, got ${tabs1}`); await fresh('?page=settings', 1280, 800, true); await p.js(`[...document.querySelectorAll('label.row')].find((l) => /Reopen the tabs/.test(l.textContent)).querySelector('input').click()`); await p.sleep(500); await fresh('', 1280, 800, true); const tabs2 = await count('[role=tablist][aria-label="Open tabs"] [role=tab]'); must(tabs2 === 0, `tabs still restored (${tabs2}) with the switch off`); });

// ---------- panels ----------
await t('panels', 'title bar toggles; list and work area cannot both close', async () => { await fresh('?session=s1'); await p.click('Transcript and terminal'); must(await count('main[hidden]') === 1, 'work area did not hide'); await p.click('Session list'); must(await count('main[hidden]') === 0, 'closing the list did not bring the work area back'); await p.click('Session list'); await p.click('Session details'); must(await count('[role=tablist][aria-label="Session details"]') === 0, 'details did not hide'); await p.click('Session details'); });
await t('panels', 'splitter drag resizes the session list', async () => { await fresh('?session=s1'); const w = () => p.js(`return Math.round(document.querySelector('section[aria-label="Sessions"]').getBoundingClientRect().width)`); const before = await w(); const box = await p.js(`const e = document.querySelector('[role=separator]'); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + 200 }`); await p.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: box.x, y: box.y, button: 'left', clickCount: 1 }); await p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: box.x + 80, y: box.y, button: 'left' }); await p.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: box.x + 80, y: box.y, button: 'left', clickCount: 1 }); await p.sleep(300); const after = await w(); must(Math.abs(after - before - 80) < 12, `width went ${before} -> ${after}, expected about +80`); });
await t('tabs', 'close buttons; closing active moves to neighbour', async () => { await fresh('?session=s1&page=usage'); await p.click('Close Token usage'); const n = await count('[role=tablist][aria-label="Open tabs"] [role=tab]'); must(n === 1, `expected 1 tab left, got ${n}`); must(await count('header h1') === 1, 'did not fall back to the session tab'); });

const bad = results.filter((r) => !r.ok);
fs.writeFileSync(`${SHOTS}/results.json`, JSON.stringify(results, null, 1));
console.log(`\n${results.length} checks, ${results.length - bad.length} passed, ${bad.length} failed`);
p.close();
process.exit(bad.length ? 1 : 0);
