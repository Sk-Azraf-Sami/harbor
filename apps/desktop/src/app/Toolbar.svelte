<script lang="ts">
  import themes from '@harbor/tokens/themes.json';

  import type { Snippet } from 'svelte';

  import { layout } from '../lib/stores/layout.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div class="toolbar">
  {#if layout.focus}
    <button class="leave" title="Show the panels again" onclick={() => (layout.focus = false)}>Exit focus</button>
  {/if}
  <button aria-pressed={layout.sidebarOpen} title="Sidebar" onclick={() => (layout.sidebarOpen = !layout.sidebarOpen)}>
    <svg viewBox="0 0 24 24" aria-hidden="true"
      ><path d="M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM9 3v18" /></svg
    >
    <span class="sr-only">Sidebar</span>
  </button>
  <button aria-pressed={layout.listOpen} title="Session list" onclick={() => (layout.listOpen = !layout.listOpen)}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 6h13M8 12h13M8 18h13M3.5 6h.01M3.5 12h.01M3.5 18h.01" /></svg>
    <span class="sr-only">Session list</span>
  </button>
  {@render children()}
  <label class="sr-only" for="theme">Theme</label>
  <select id="theme" bind:value={layout.theme}>
    {#each themes as theme (theme.id)}
      <option value={theme.id}>{theme.name}</option>
    {/each}
  </select>
  <button aria-pressed={layout.detailsOpen} title="Session details" onclick={() => (layout.detailsOpen = !layout.detailsOpen)}>
    <svg viewBox="0 0 24 24" aria-hidden="true"
      ><path d="M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM15 3v18" /></svg
    >
    <span class="sr-only">Session details</span>
  </button>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
    height: 38px;
    padding: 0 6px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .toolbar > button.leave {
    width: auto;
    padding: 0 8px;
    font-size: 12px;
    color: var(--accent-text);
  }

  .toolbar > button {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 26px;
    height: 26px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-3);
  }

  .toolbar > button:hover,
  .toolbar > button[aria-pressed='true'] {
    background: var(--surface-3);
    color: var(--text-1);
  }

  svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  select {
    height: 26px;
    padding: 0 6px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-0);
    color: var(--text-1);
    font: inherit;
    font-size: 12px;
  }
</style>
