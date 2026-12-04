<script lang="ts">
  import { untrack } from 'svelte';
  import { FitAddon } from '@xterm/addon-fit';
  import { WebLinksAddon } from '@xterm/addon-web-links';
  import { Terminal } from '@xterm/xterm';
  import '@xterm/xterm/css/xterm.css';

  import { openUrl } from '../../lib/api/client';
  import type { TerminalHandle, TerminalStarter } from '../../lib/api/terminal';
  import { layout } from '../../lib/stores/layout.svelte';
  import { forget, noteOutput } from '../../lib/stores/attention.svelte';
  import { openMenu } from '../../lib/stores/menu.svelte';
  import { registerTerminal } from '../../lib/stores/terminals';

  interface Props {
    start: TerminalStarter;
    /** The tab's key, under which other parts of the window can type into this terminal. */
    name: string;
    active: boolean;
    onexit: () => void;
    /** A `[Image #3]` or `[Pasted text #2]` placeholder was clicked. */
    onpasted?: (kind: 'image' | 'text', number: number) => void;
  }

  let { start, name, active, onexit, onpasted }: Props = $props();

  let host: HTMLDivElement;
  let term: Terminal | undefined;
  let refit: (() => void) | undefined;
  let error = $state('');

  let type: ((data: string) => void) | undefined;

  function terminalMenu(event: MouseEvent) {
    const picked = term?.getSelection() ?? '';
    openMenu(event, [
      { label: 'Copy', disabled: !picked, run: () => void navigator.clipboard.writeText(picked).catch(() => {}) },
      {
        label: 'Paste',
        run: () =>
          void navigator.clipboard
            .readText()
            .then((text) => type?.(text))
            .catch(() => (error = 'The system did not allow reading the clipboard. Use Ctrl+Shift+V.')),
      },
      { label: 'Select all', run: () => term?.selectAll(), divider: true },
      { label: 'Clear the screen', run: () => term?.clear() },
    ]);
  }

  const follow = (uri: string) => void openUrl(uri).catch((e) => (error = String(e)));

  const token = (name: string) => getComputedStyle(host).getPropertyValue(name).trim();

  $effect(() => {
    const created = new Terminal({
      fontFamily: token('--font-mono'),
      fontSize: untrack(() => layout.terminalFontSize),
      cursorBlink: true,
      // Without this the terminal asks with a browser dialog and then tries to load the link inside Harbor.
      linkHandler: { activate: (_event, uri) => follow(uri) },
      theme: { background: token('--surface-0'), foreground: token('--text-1'), cursor: token('--text-1') },
    });
    term = created;
    const fit = new FitAddon();
    created.loadAddon(fit);
    created.loadAddon(new WebLinksAddon((_event, uri) => follow(uri)));
    // Claude Code shows a pasted image or block of text only as a placeholder; clicking it opens the real thing.
    const placeholders = created.registerLinkProvider({
      provideLinks(row, done) {
        const text = created.buffer.active.getLine(row - 1)?.translateToString(true) ?? '';
        const links = [...text.matchAll(/\[(Image|Pasted text) #(\d+)[^\]]*\]/g)].map((m) => ({
          range: { start: { x: m.index + 1, y: row }, end: { x: m.index + m[0].length, y: row } },
          text: m[0],
          activate: () => untrack(() => onpasted)?.(m[1] === 'Image' ? 'image' : 'text', Number(m[2])),
        }));
        done(links.length ? links : undefined);
      },
    });
    created.open(host);
    fit.fit();

    let handle: TerminalHandle | undefined;
    let closed = false;

    // The parent passes a new starter on every render; reading it tracked would restart the program each time.
    untrack(() => start)({ cols: created.cols, rows: created.rows }, { onOutput: (bytes) => (noteOutput(untrack(() => name)), created.write(bytes)), onExit: () => untrack(() => onexit)() })
      .then((opened) => {
        // The tab may have been closed while the terminal was still starting.
        if (closed) return opened.close();
        handle = opened;
      })
      .catch((e) => (error = String(e)));

    const input = created.onData((data) => handle?.write(data));
    type = (data) => handle?.write(data);
    const unregister = registerTerminal(
      untrack(() => name),
      (data) => handle?.write(data),
    );
    refit = () => {
      // A hidden tab has no size; fitting then would shrink the program's screen to nothing.
      if (host.offsetWidth === 0) return;
      fit.fit();
      handle?.resize(created.cols, created.rows);
    };
    const resized = new ResizeObserver(refit);
    resized.observe(host);

    return () => {
      closed = true;
      unregister();
      placeholders.dispose();
      forget(untrack(() => name));
      resized.disconnect();
      input.dispose();
      handle?.close();
      created.dispose();
    };
  });

  $effect(() => {
    if (active) term?.focus();
  });

  $effect(() => {
    const size = layout.terminalFontSize;
    if (!term || term.options.fontSize === size) return;
    term.options.fontSize = size;
    refit?.();
  });

  $effect(() => {
    void layout.monoFont;
    if (!term) return;
    term.options.fontFamily = token('--font-mono');
    refit?.();
  });
</script>

{#if error}<p role="alert">{error}</p>{/if}
<div class="pad" role="presentation" oncontextmenu={terminalMenu}><div class="host" bind:this={host}></div></div>

<style>
  /* The padding sits on a wrapper: the fit add-on measures .host and would count padding as room for text,
     pushing the last row out of sight. */
  .pad {
    display: flex;
    flex: 1;
    min-width: 0;
    min-height: 0;
    padding: 10px 6px 6px 14px;
  }

  .host {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  [role='alert'] {
    margin: 0;
    padding: 10px 20px;
    color: var(--danger-text);
  }
</style>
