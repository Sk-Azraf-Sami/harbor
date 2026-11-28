<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { closeTab, openShell, tabs } from '../lib/stores/tabs.svelte';

  interface Props {
    sessions: Session[];
    shellFolder: string | null;
  }

  let { sessions, shellFolder }: Props = $props();

  const title = (sessionId: string) => sessions.find((s) => s.id === sessionId)?.title ?? 'Untitled session';
</script>

<div class="tabs" role="tablist" aria-label="Open tabs">
  {#each tabs.items as tab (tab.key)}
    {@const name = tab.kind === 'session' ? title(tab.sessionId) : tab.title}
    <div class="tab" class:active={tab.key === tabs.active}>
      <button role="tab" aria-selected={tab.key === tabs.active} onclick={() => (tabs.active = tab.key)}>
        {#if tab.kind === 'session' && tabs.live.includes(tab.sessionId)}<span class="dot" title="Terminal running"></span>{/if}
        <span class="name">{name}</span>
      </button>
      <button class="close" aria-label="Close {name}" onclick={() => closeTab(tab.key)}>×</button>
    </div>
  {/each}
  <button class="add" title="Plain shell tab" aria-label="New shell tab" onclick={() => openShell(shellFolder)}>+</button>
</div>

<style>
  .tabs {
    display: flex;
    align-items: center;
    gap: 2px;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }

  .tab {
    display: flex;
    align-items: center;
    min-width: 0;
    max-width: 220px;
    height: 26px;
    border-radius: 6px;
    color: var(--text-3);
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
    width: 26px;
    height: 26px;
    color: var(--text-3);
  }
</style>
