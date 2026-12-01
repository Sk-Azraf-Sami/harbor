<script lang="ts">
  import Icon from '../lib/components/Icon.svelte';
  import type { IconName } from '../lib/components/icons';
  import { layout } from '../lib/stores/layout.svelte';

  interface Props {
    /** Shortcut text by action id, shown in tooltips. */
    keys: Record<string, string>;
    /** True when the details are switched on but hidden because the window is too narrow for them. */
    detailsCrowdedOut: boolean;
    onpalette: () => void;
  }

  let { keys, detailsCrowdedOut, onpalette }: Props = $props();

  // The session list and the work area cannot both be closed: there would be nothing left to look at.
  function toggleList() {
    layout.listOpen = !layout.listOpen;
    if (!layout.listOpen) layout.mainOpen = true;
  }

  function toggleMain() {
    layout.mainOpen = !layout.mainOpen;
    if (!layout.mainOpen) layout.listOpen = true;
  }

  const panels = $derived<{ icon: IconName; label: string; on: boolean; key?: string; note?: string; toggle: () => void }[]>([
    { icon: 'panelLeft', label: 'Sidebar', on: layout.sidebarOpen, key: keys.sidebar, toggle: () => (layout.sidebarOpen = !layout.sidebarOpen) },
    { icon: 'panelList', label: 'Session list', on: layout.listOpen, key: keys.list, toggle: toggleList },
    { icon: 'panelMain', label: 'Transcript and terminal', on: layout.mainOpen, toggle: toggleMain },
    { icon: 'panelRight', label: 'Session details', on: layout.detailsOpen, note: layout.detailsOpen && detailsCrowdedOut ? 'Session details are on, but the window is too narrow to show them' : undefined, key: keys.details, toggle: () => (layout.detailsOpen = !layout.detailsOpen) },
  ]);
</script>

<header>
  <!-- The window's own title bar already says Harbor. -->
  <span></span>

  <button class="find" onclick={onpalette}>
    <Icon name="search" size={13} />
    <span>Go to a session or run a command</span>
    {#if keys.palette}<kbd>{keys.palette}</kbd>{/if}
  </button>

  <div class="panels" role="group" aria-label="Show or hide panels">
    {#if layout.focus}
      <button class="leave" onclick={() => (layout.focus = false)}>Exit focus</button>
    {:else}
      {#each panels as panel (panel.label)}
        <button
          aria-pressed={panel.on && !panel.note}
          aria-label={panel.label}
          title="{panel.note ?? `${panel.on ? 'Hide' : 'Show'} ${panel.label.toLowerCase()}`}{panel.key ? ` (${panel.key})` : ''}"
          onclick={panel.toggle}
        >
          <Icon name={panel.icon} size={17} />
        </button>
      {/each}
      <button aria-label="Focus mode" title="Focus: hide every panel{keys.focus ? ` (${keys.focus})` : ''}" onclick={() => (layout.focus = true)}>
        <Icon name="focus" size={16} />
      </button>
    {/if}
  </div>
</header>

<style>
  header {
    display: grid;
    grid-template-columns: 1fr minmax(0, 460px) 1fr;
    align-items: center;
    gap: 12px;
    flex: none;
    height: 38px;
    padding: 0 8px 0 14px;
    background: var(--surface-1);
    border-bottom: 1px solid var(--border-subtle);
  }


  button {
    display: flex;
    align-items: center;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-3);
  }

  .find {
    gap: 8px;
    height: 26px;
    padding: 0 8px;
    border: 1px solid var(--border-subtle);
    background: var(--surface-inset);
    font-size: 12px;
  }

  .find span {
    flex: 1;
    overflow: hidden;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .find:hover {
    border-color: var(--border);
    color: var(--text-1);
  }

  kbd {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-3);
  }

  .panels {
    display: flex;
    justify-content: flex-end;
    gap: 2px;
  }

  .panels button {
    justify-content: center;
    width: 28px;
    height: 26px;
  }

  .panels button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  /* A shown panel is lit; a hidden one is dim. */
  .panels button[aria-pressed='true'] {
    color: var(--accent-text);
  }

  .panels .leave {
    width: auto;
    padding: 0 10px;
    font-size: 12px;
    color: var(--accent-text);
  }
</style>
