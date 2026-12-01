<script lang="ts">
  import type { Folder, Session } from '@harbor/bindings';

  import Icon from '../../lib/components/Icon.svelte';
  import { focusWhenShown } from '../../lib/utils/focus';

  interface Props {
    folders: Folder[];
    sessions: Session[];
    currentId: number | null;
    onopen: (id: number) => void;
    oncreate: (name: string) => void;
    onrename: (id: number, name: string) => void;
    ondelete: (id: number) => void;
    /** Set by the sidebar's + button to open the name box for a new folder. */
    adding?: boolean;
  }

  let { folders, sessions, currentId, onopen, oncreate, onrename, ondelete, adding = $bindable(false) }: Props = $props();

  /** What the single text box is for: a new folder, or a new name for an existing one. */
  let editing = $state<'new' | number | null>(null);
  let draft = $state('');
  let confirming = $state(false);

  const counts = $derived.by(() => {
    const map = new Map<number, number>();
    for (const s of sessions) if (s.folderId !== null && !s.archived) map.set(s.folderId, (map.get(s.folderId) ?? 0) + 1);
    return map;
  });

  $effect(() => {
    void currentId;
    confirming = false;
  });

  $effect(() => {
    if (!adding) return;
    begin('new');
    adding = false;
  });

  function begin(target: 'new' | number, text = '') {
    editing = target;
    draft = text;
    confirming = false;
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    const name = draft.trim();
    if (!name || editing === null) editing = null;
    else if (editing === 'new') oncreate(name);
    else onrename(editing, name);
    editing = null;
  }
</script>

{#snippet nameBox(label: string)}
  <form onsubmit={save}>
    <input
      use:focusWhenShown
      aria-label={label}
      maxlength="60"
      placeholder="Folder name"
      bind:value={draft}
      onkeydown={(e) => e.key === 'Escape' && (editing = null)}
      onblur={() => (editing = null)}
    />
  </form>
{/snippet}

{#if editing === 'new'}{@render nameBox('New folder name')}{/if}
{#each folders as folder (folder.id)}
  {#if editing === folder.id}
    {@render nameBox(`New name for ${folder.name}`)}
  {:else}
    <button aria-current={currentId === folder.id} onclick={() => onopen(folder.id)}>
      <Icon name="folder" />
      <span class="name">{folder.name}</span><span class="count">{counts.get(folder.id) ?? 0}</span>
    </button>
    {#if currentId === folder.id}
      <div class="tools">
        {#if confirming}
          <span>Delete folder? Sessions stay.</span>
          <button onclick={() => ondelete(folder.id)}>Delete</button>
          <button onclick={() => (confirming = false)}>Keep</button>
        {:else}
          <button onclick={() => begin(folder.id, folder.name)}>Rename</button>
          <button onclick={() => (confirming = true)}>Delete</button>
        {/if}
      </div>
    {/if}
  {/if}
{:else}
  {#if editing !== 'new'}<p class="empty">None yet. Press + to group sessions your own way.</p>{/if}
{/each}

<style>
  button {
    display: flex;
    align-items: center;
    gap: 9px;
    flex: none;
    width: 100%;
    height: var(--nav-h, 28px);
    padding: 0 8px 0 10px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  button:hover,
  button[aria-current='true'] {
    background: var(--surface-3);
    color: var(--text-1);
  }

  button[aria-current='true'] {
    font-weight: 500;
  }

  .tools button {
    width: auto;
    height: 22px;
    padding: 0 6px;
    font-size: 11.5px;
    color: var(--text-3);
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px;
    flex: none;
    padding: 0 2px 4px 10px;
    font-size: 11.5px;
    color: var(--text-3);
  }

  .tools span {
    flex-basis: 100%;
    padding: 2px 6px;
  }

  form {
    flex: none;
    padding: 2px 0;
  }

  input {
    width: 100%;
    height: 26px;
    padding: 0 8px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: var(--surface-inset);
    color: var(--text-1);
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    flex: none;
    min-width: 20px;
    padding: 0 6px;
    border-radius: 9px;
    background: var(--surface-2);
    font-size: 11px;
    line-height: 18px;
    color: var(--text-3);
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  button :global(svg) {
    color: var(--text-3);
  }

  button[aria-current='true'] :global(svg) {
    color: var(--accent-text);
  }

  .empty {
    flex: none;
    margin: 0;
    padding: 2px 8px;
    font-size: 12px;
    color: var(--text-3);
  }
</style>
