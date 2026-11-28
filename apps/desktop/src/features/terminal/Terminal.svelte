<script lang="ts">
  import type { Session } from '@harbor/bindings';
  import { FitAddon } from '@xterm/addon-fit';
  import { Terminal } from '@xterm/xterm';
  import '@xterm/xterm/css/xterm.css';

  import { resumeSession, type TerminalHandle } from '../../lib/api/terminal';

  interface Props {
    session: Session;
    onexit: () => void;
  }

  let { session, onexit }: Props = $props();

  let host: HTMLDivElement;
  let error = $state('');

  const token = (name: string) => getComputedStyle(host).getPropertyValue(name).trim();

  $effect(() => {
    const term = new Terminal({
      fontFamily: token('--font-mono'),
      fontSize: 13,
      cursorBlink: true,
      theme: { background: token('--surface-0'), foreground: token('--text-1'), cursor: token('--text-1') },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(host);
    fit.fit();

    let handle: TerminalHandle | undefined;
    let closed = false;

    resumeSession(session, { cols: term.cols, rows: term.rows }, { onOutput: (bytes) => term.write(bytes), onExit: onexit })
      .then((opened) => {
        // The view may have been left while the terminal was still starting.
        if (closed) return opened.close();
        handle = opened;
        term.focus();
      })
      .catch((e) => (error = String(e)));

    const input = term.onData((data) => handle?.write(data));
    const resized = new ResizeObserver(() => {
      fit.fit();
      handle?.resize(term.cols, term.rows);
    });
    resized.observe(host);

    return () => {
      closed = true;
      resized.disconnect();
      input.dispose();
      handle?.close();
      term.dispose();
    };
  });
</script>

{#if error}<p role="alert">{error}</p>{/if}
<div class="host" bind:this={host}></div>

<style>
  .host {
    flex: 1;
    min-width: 0;
    min-height: 0;
    padding: 10px 6px 6px 14px;
  }

  [role='alert'] {
    margin: 0;
    padding: 10px 20px;
    color: var(--danger-text);
  }
</style>
