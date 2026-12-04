<script lang="ts">
  import { tick } from 'svelte';
  import { moveCursor } from '@harbor/ui/listbox';

  import { closeMenu, menu } from '../stores/menu.svelte';

  let box = $state<HTMLDivElement>();
  let cursor = $state(-1);
  let spot = $state({ left: 0, top: 0 });

  // Placed where the pointer was, then pulled back inside the window if it would hang over an edge.
  $effect(() => {
    if (menu.items.length === 0) return;
    cursor = -1;
    spot = { left: menu.x, top: menu.y };
    void tick().then(() => {
      if (!box) return;
      const r = box.getBoundingClientRect();
      spot = { left: Math.max(4, Math.min(menu.x, innerWidth - r.width - 4)), top: Math.max(4, Math.min(menu.y, innerHeight - r.height - 4)) };
      box.focus();
    });
  });

  function choose(index: number) {
    const item = menu.items[index];
    if (!item || item.disabled) return;
    closeMenu();
    item.run();
  }

  function key(event: KeyboardEvent) {
    const next = moveCursor(cursor, event.key, menu.items.length);
    if (next !== null) cursor = next;
    else if (event.key === 'Enter') choose(cursor);
    else if (event.key === 'Escape') closeMenu();
    else return;
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<svelte:window
  onpointerdown={(e) => menu.items.length && !(e.target instanceof Node && box?.contains(e.target)) && closeMenu()}
  onblur={closeMenu}
  onresize={closeMenu}
/>

{#if menu.items.length}
  <div bind:this={box} class="menu" role="menu" tabindex="-1" style:left="{spot.left}px" style:top="{spot.top}px" onkeydown={key}>
    {#each menu.items as item, i (i)}
      {#if item.divider}<hr />{/if}
      <button
        role="menuitem"
        class:on={i === cursor}
        class:danger={item.danger}
        disabled={item.disabled}
        onclick={() => choose(i)}
        onpointermove={() => (cursor = i)}
      >
        <span>{item.label}</span>{#if item.hint}<span class="hint">{item.hint}</span>{/if}
      </button>
    {/each}
  </div>
{/if}

<style>
  .menu {
    position: fixed;
    z-index: 60;
    display: flex;
    flex-direction: column;
    min-width: 190px;
    max-width: 320px;
    padding: 4px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface-2);
    box-shadow: 0 10px 30px rgb(0 0 0 / 35%);
    font-size: 13px;
    outline: none;
  }

  button {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 5px 8px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-1);
    text-align: left;
    white-space: nowrap;
  }

  button.on:not(:disabled) {
    background: var(--surface-3);
  }

  button:disabled {
    color: var(--text-3);
  }

  .danger {
    color: var(--danger-text);
  }

  .hint {
    overflow: hidden;
    color: var(--text-3);
    text-overflow: ellipsis;
  }

  hr {
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid var(--border-subtle);
  }
</style>
