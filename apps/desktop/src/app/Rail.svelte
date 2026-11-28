<script lang="ts">
  import type { View } from '../features/sessions/views';
  import Icon from '../lib/components/Icon.svelte';
  import type { IconName } from '../lib/components/icons';
  import type { PageId } from '../lib/stores/tabs.svelte';

  interface Props {
    view: View;
    openPage: PageId | null;
    onview: (view: View) => void;
    onpage: (page: PageId) => void;
    onnew: () => void;
    onexpand: () => void;
  }

  let { view, openPage, onview, onpage, onnew, onexpand }: Props = $props();

  const VIEWS: { kind: 'all' | 'pinned' | 'search'; label: string; icon: IconName }[] = [
    { kind: 'all', label: 'All sessions', icon: 'all' },
    { kind: 'pinned', label: 'Pinned', icon: 'pinned' },
    { kind: 'search', label: 'Search transcripts', icon: 'search' },
  ];
  const PAGES: { page: PageId; label: string; icon: IconName }[] = [
    { page: 'usage', label: 'Token usage', icon: 'usage' },
    { page: 'memory', label: 'Memory', icon: 'memory' },
    { page: 'schedule', label: 'Schedule', icon: 'schedule' },
    { page: 'config', label: 'Configuration', icon: 'config' },
  ];
</script>

<nav aria-label="Views">
  <button title="Show the sidebar" aria-label="Show the sidebar" onclick={onexpand}>
    <Icon name="panelLeft" size={17} />
  </button>
  <button class="new" title="New session" aria-label="New session" onclick={onnew}><Icon name="plus" size={17} /></button>
  {#each VIEWS as item (item.kind)}
    <button
      title={item.label}
      aria-label={item.label}
      aria-current={view.kind === item.kind}
      onclick={() => onview({ kind: item.kind })}
    >
      <Icon name={item.icon} size={17} />
    </button>
  {/each}
  {#each PAGES as item (item.page)}
    <button title={item.label} aria-label={item.label} aria-current={openPage === item.page} onclick={() => onpage(item.page)}>
      <Icon name={item.icon} size={17} />
    </button>
  {/each}
  <span class="gap"></span>
  <button title="Settings" aria-label="Settings" aria-current={openPage === 'settings'} onclick={() => onpage('settings')}>
    <Icon name="settings" size={17} />
  </button>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    width: 48px;
    flex: none;
    padding: 6px 0 10px;
    background: var(--surface-1);
    border-right: 1px solid var(--border-subtle);
  }

  button {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text-3);
  }

  button:hover,
  button[aria-current='true'] {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .new {
    background: var(--accent);
    color: var(--on-accent);
  }

  .new:hover {
    background: var(--accent-hover);
    color: var(--on-accent);
  }


  .gap {
    flex: 1;
  }
</style>
