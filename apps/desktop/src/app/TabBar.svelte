<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { attention } from '../lib/stores/attention.svelte';
  import { openMenu } from '../lib/stores/menu.svelte';
  import { closeOthers, closeTab, moveTab, openShell, sessionOf, tabs, toggleBeside } from '../lib/stores/tabs.svelte';

  interface Props {
    sessions: Session[];
    shellFolder: string | null;
    onnew: () => void;
  }

  let { sessions, shellFolder, onnew }: Props = $props();

  let dragging = $state<string | null>(null);

  function tabMenu(event: MouseEvent, key: string, kind: string) {
    openMenu(event, [
      { label: 'Close', run: () => closeTab(key) },
      { label: 'Close the other tabs', run: () => closeOthers(key), disabled: tabs.items.length < 2 },
      ...(kind === 'page' || key === tabs.active
        ? []
        : [{ label: key === tabs.beside ? 'Stop showing beside' : 'Show beside the current tab', run: () => toggleBeside(key), divider: true }]),
      { label: 'New shell tab', run: () => openShell(shellFolder), divider: true },
    ]);
  }

  /** Brings the active tab into view when the row is scrolled away from it. */
  function reveal(node: HTMLElement, active: boolean) {
    const show = (on: boolean) => on && node.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    show(active);
    return { update: show };
  }

  const title = (sessionId: string) => sessions.find((s) => s.id === sessionId)?.title ?? 'Untitled session';
</script>

<div class="tabs" role="tablist" aria-label="Open tabs">
  {#each tabs.items as tab (tab.key)}
    {@const adopted = tab.kind === 'session' ? null : sessionOf(tab)}
    {@const name = tab.kind === 'session' ? title(tab.sessionId) : adopted ? title(adopted) : tab.title}
    <!-- Dragging a tab onto another puts it there. -->
    <div
      class="tab"
      class:active={tab.key === tabs.active}
      class:dragging={dragging === tab.key}
      role="presentation"
      draggable="true"
      use:reveal={tab.key === tabs.active}
      oncontextmenu={(e) => tabMenu(e, tab.key, tab.kind)}
      ondragstart={(e) => {
        dragging = tab.key;
        e.dataTransfer?.setData('text/plain', tab.key);
      }}
      ondragover={(e) => {
        if (!dragging || dragging === tab.key) return;
        e.preventDefault();
        moveTab(dragging, tab.key);
      }}
      ondragend={() => (dragging = null)}
    >
      <button role="tab" aria-selected={tab.key === tabs.active} onclick={() => (tabs.active = tab.key)}>
        {#if adopted || (tab.kind === 'session' && tabs.live.includes(tab.sessionId))}<span class="dot" title="Terminal running"></span>{/if}
        <span class="name">{name}</span>
        {#if attention.waiting.includes(tab.key)}<span class="dot waiting" title="Finished or waiting for you"></span>{/if}
      </button>
      {#if tab.kind !== 'page' && tab.key !== tabs.active}
        <button
          class="close beside"
          aria-pressed={tab.key === tabs.beside}
          title={tab.key === tabs.beside ? 'Stop showing beside the current tab' : 'Show beside the current tab'}
          aria-label="Show {name} beside the current tab"
          onclick={() => toggleBeside(tab.key)}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v14H4zM12 5v14" /></svg>
        </button>
      {/if}
      <button class="close" aria-label="Close {name}" onclick={() => closeTab(tab.key)}>×</button>
    </div>
  {/each}
  <button
    class="add"
    title="New session (right-click for a plain shell)"
    aria-label="New session tab"
    onclick={onnew}
    oncontextmenu={(e) => openMenu(e, [{ label: 'New session', run: onnew }, { label: 'New shell tab', run: () => openShell(shellFolder) }])}>+</button
  >
</div>

<style>
  /* Tabs keep a readable width and the row scrolls sideways once there are too many to fit. */
  .tabs {
    display: flex;
    align-items: center;
    gap: 2px;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .tab {
    display: flex;
    align-items: center;
    flex: 0 1 auto;
    min-width: 96px;
    max-width: 220px;
    height: 26px;
    border-radius: 6px;
    color: var(--text-3);
  }

  .tab.dragging {
    opacity: 0.5;
  }

  .tab:hover {
    background: var(--surface-2);
    color: var(--text-1);
  }

  .tab.active {
    background: var(--surface-3);
    color: var(--text-1);
  }

  button {
    border: 0;
    background: transparent;
    color: inherit;
  }

  [role='tab'] {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    height: 100%;
    padding: 0 2px 0 9px;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--success);
  }

  .dot.waiting {
    background: var(--warning);
  }

  .close,
  .add {
    flex: none;
    width: 20px;
    height: 20px;
    border-radius: 4px;
    line-height: 1;
  }

  .close {
    margin-right: 3px;
    opacity: 0;
  }

  .beside {
    display: grid;
    place-items: center;
    margin-right: 0;
  }

  .beside svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
  }

  .beside[aria-pressed='true'] {
    opacity: 1;
    color: var(--accent-text);
  }

  .tab:hover .close,
  .tab.active .close,
  .close:focus-visible {
    opacity: 1;
  }

  .close:hover,
  .add:hover {
    background: var(--surface-3);
  }

  .add {
    position: sticky;
    right: 0;
    background: var(--surface-0);
    width: 26px;
    height: 26px;
    color: var(--text-3);
  }
</style>
