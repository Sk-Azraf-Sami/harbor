// A small driver for Chrome's debugging port. No packages: it uses the WebSocket built into Node 22+.
export async function open(port = 9333) {
  const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' })).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, bad) => { ws.onopen = ok; ws.onerror = bad; });
  let id = 0; const waiting = new Map(); const logs = [];
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && waiting.has(msg.id)) { const { ok, bad } = waiting.get(msg.id); waiting.delete(msg.id); msg.error ? bad(new Error(msg.error.message)) : ok(msg.result); return; }
    if (msg.method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(msg.params.type)) logs.push({ type: msg.params.type, text: msg.params.args.map((a) => a.value ?? a.description ?? '').join(' ').slice(0, 300) });
    if (msg.method === 'Runtime.exceptionThrown') logs.push({ type: 'exception', text: (msg.params.exceptionDetails.exception?.description ?? msg.params.exceptionDetails.text).slice(0, 300) });
    if (msg.method === 'Log.entryAdded' && msg.params.entry.level === 'error') logs.push({ type: 'log', text: msg.params.entry.text.slice(0, 300) });
  };
  const send = (method, params = {}) => new Promise((ok, bad) => { waiting.set(++id, { ok, bad }); ws.send(JSON.stringify({ id, method, params })); });
  await send('Runtime.enable'); await send('Log.enable'); await send('Page.enable');
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const page = {
    logs, send, sleep,
    takeLogs() { return logs.splice(0); },
    async size(w, h) { await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false }); },
    // Waits for the app to be on the page, not for a fixed time, so a slow machine does not fail the run.
    async goto(url, settle = 500) {
      await send('Page.navigate', { url });
      if (url === 'about:blank') return sleep(100);
      for (let i = 0; i < 100; i++) {
        await sleep(100);
        const ready = await send('Runtime.evaluate', { expression: "!!document.querySelector('.app')", returnByValue: true }).catch(() => null);
        if (ready?.result?.value) break;
      }
      await sleep(settle);
    },
    async js(expr) {
      const r = await send('Runtime.evaluate', { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
      return r.result.value;
    },
    // Finds by aria-label, then by exact visible text, among things a person can click.
    find(what) { return `(() => { const w = ${JSON.stringify(what)}; const vis = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
      const all = [...document.querySelectorAll('button, [role=tab], [role=option], [role=radio], a, input, textarea, summary')].filter(vis);
      return all.find((e) => e.getAttribute('aria-label') === w) ?? all.find((e) => e.textContent.trim() === w) ?? all.find((e) => e.textContent.trim().startsWith(w)); })()`; },
    async exists(what) { return page.js(`return !!${page.find(what)};`); },
    async click(what) {
      const box = await page.js(`const e = ${page.find(what)}; if (!e) return null; e.scrollIntoView({ block: 'center', inline: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 };`);
      if (!box) throw new Error(`not found: ${what}`);
      await page.clickAt(box.x, box.y);
    },
    async clickAt(x, y) {
      for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
      await sleep(250);
    },
    async rightClick(what) {
      const box = await page.js(`const e = ${page.find(what)}; if (!e) return null; e.scrollIntoView({ block: 'center', inline: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 };`);
      if (!box) throw new Error(`not found: ${what}`);
      for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: box.x, y: box.y, button: 'right', clickCount: 1 });
      await sleep(250);
    },
    async clickSel(sel) {
      const box = await page.js(`const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 };`);
      if (!box) throw new Error(`not found: ${sel}`);
      await page.clickAt(box.x, box.y);
    },
    async type(text) { await send('Input.insertText', { text }); await sleep(150); },
    async key(key, mods = 0, code) {
      const vk = { Enter: 13, Escape: 27, ArrowDown: 40, ArrowUp: 38, Tab: 9, Backspace: 8, Home: 36, End: 35 }[key] ?? key.toUpperCase().charCodeAt(0);
      const base = { key, code: code ?? (key.length === 1 ? `Key${key.toUpperCase()}` : key), windowsVirtualKeyCode: vk, modifiers: mods };
      await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...base });
      if (key === 'Enter') await send('Input.dispatchKeyEvent', { type: 'char', text: '\r', ...base });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
      await sleep(200);
    },
    async clearField() { await page.js(`const e = document.activeElement; if (e && 'value' in e) { e.value = ''; e.dispatchEvent(new Event('input', { bubbles: true })); }`); },
    async text(sel = 'body') { return page.js(`return document.querySelector(${JSON.stringify(sel)})?.innerText ?? '';`); },
    async shot(file) { const r = await send('Page.captureScreenshot', { format: 'png' }); (await import('node:fs')).writeFileSync(file, Buffer.from(r.data, 'base64')); },
    close() { ws.close(); },
  };
  return page;
}
export const CTRL = 2, SHIFT = 8, ALT = 1;
