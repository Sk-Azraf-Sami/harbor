<script lang="ts">
  import type { View } from '../features/sessions/views';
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

  const VIEWS: { kind: 'all' | 'pinned' | 'search'; label: string; icon: string }[] = [
    { kind: 'all', label: 'All sessions', icon: 'M4 6h16M4 12h16M4 18h16' },
    { kind: 'pinned', label: 'Pinned', icon: 'M12 17v5M8 3h8l-1 7 3 4H6l3-4z' },
    { kind: 'search', label: 'Search transcripts', icon: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4' },
  ];
  const PAGES: { page: PageId; label: string; icon: string }[] = [
    { page: 'usage', label: 'Token usage', icon: 'M5 20V10M12 20V4M19 20v-7' },
    { page: 'memory', label: 'Memory', icon: 'M6 3h9l4 4v14H6zM14 3v5h5M9 13h6M9 17h6' },
    { page: 'schedule', label: 'Schedule', icon: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 8v4l3 2' },
    { page: 'config', label: 'Configuration', icon: 'M9 3v5M15 3v5M6 8h12v4a6 6 0 0 1-12 0zM12 18v3' },
  ];
</script>

{#snippet icon(path: string)}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
{/snippet}

<nav aria-label="Views">
  <button title="Show the sidebar" aria-label="Show the sidebar" onclick={onexpand}>
    {@render icon('M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM9 3v18')}
  </button>
  <button class="new" title="New session" aria-label="New session" onclick={onnew}>{@render icon('M12 5v14M5 12h14')}</button>
  {#each VIEWS as item (item.kind)}
    <button
      title={item.label}
      aria-label={item.label}
      aria-current={view.kind === item.kind}
      onclick={() => onview({ kind: item.kind })}
    >
      {@render icon(item.icon)}
    </button>
  {/each}
  {#each PAGES as item (item.page)}
    <button title={item.label} aria-label={item.label} aria-current={openPage === item.page} onclick={() => onpage(item.page)}>
      {@render icon(item.icon)}
    </button>
  {/each}
  <span class="gap"></span>
  <button title="Settings" aria-label="Settings" aria-current={openPage === 'settings'} onclick={() => onpage('settings')}>
    {@render icon('M4 7h10M18 7h2M4 17h2M10 17h10M16 4v6M8 14v6')}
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

  svg {
    width: 17px;
    height: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .gap {
    flex: 1;
  }
</style>
