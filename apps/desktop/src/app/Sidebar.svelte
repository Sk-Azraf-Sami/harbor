<script lang="ts">
  import type { Folder, Session } from '@harbor/bindings';

  import FolderList from '../features/folders/FolderList.svelte';
  import { branches, repositories, type View } from '../features/sessions/views';
  import Icon from '../lib/components/Icon.svelte';
  import type { IconName } from '../lib/components/icons';
  import { layout } from '../lib/stores/layout.svelte';
  import { live } from '../lib/stores/live.svelte';
  import type { PageId } from '../lib/stores/tabs.svelte';

  interface Props {
    sessions: Session[];
    folders: Folder[];
    view: View;
    onview: (view: View) => void;
    onpage: (page: PageId) => void;
    openPage: PageId | null;
    onnew: () => void;
    oncreatefolder: (name: string) => void;
    onrenamefolder: (id: number, name: string) => void;
    ondeletefolder: (id: number) => void;
  }

  let { sessions, folders, view, onview, onpage, openPage, onnew, oncreatefolder, onrenamefolder, ondeletefolder }: Props =
    $props();

  const repos = $derived(repositories(sessions));
  const active = $derived(sessions.filter((s) => !s.archived));
  const pinned = $derived(active.filter((s) => s.pinned).length);
  const archived = $derived(sessions.length - active.length);
  const liveCount = $derived(sessions.filter((s) => live.bySession[s.id]).length);
  const needsYou = $derived(sessions.filter((s) => live.bySession[s.id]?.state === 'waiting').length);

  let addingFolder = $state(false);

  type Section = 'sessions' | 'tools' | 'folders' | 'projects';
  const isOpen = (section: Section) => !layout.collapsed.includes(section);
  function toggle(section: Section) {
    layout.collapsed = isOpen(section) ? [...layout.collapsed, section] : layout.collapsed.filter((s) => s !== section);
  }

  const TOOLS: { page: PageId; label: string; icon: IconName }[] = [
    { page: 'usage', label: 'Token usage', icon: 'usage' },
    { page: 'schedule', label: 'Schedule', icon: 'schedule' },
    { page: 'memory', label: 'Memory files', icon: 'memory' },
    { page: 'config', label: 'Claude setup', icon: 'config' },
  ];
</script>

{#snippet heading(section: Section, title: string, hint: string)}
  <button class="heading" title={hint} aria-expanded={isOpen(section)} onclick={() => toggle(section)}>
    <span class="chevron" class:open={isOpen(section)}><Icon name="chevron" size={12} /></span>
    {title}
  </button>
{/snippet}

{#snippet item(icon: IconName, label: string, current: boolean, open: () => void, count: number | string | null, alert = false)}
  <button class="item" aria-current={current} title={alert ? `${count} waiting for you` : undefined} onclick={open}>
    <Icon name={icon} />
    <span class="name">{label}</span>
    {#if count !== null}<span class="count" class:alert>{count}</span>{/if}
  </button>
{/snippet}

<nav aria-label="Views">
  <button class="new" onclick={onnew}><Icon name="plus" size={14} /> New session</button>

  <div class="scroll">
    {@render heading('sessions', 'Sessions', 'Every Claude Code session on this computer')}
    {#if isOpen('sessions')}
      {@render item('all', 'All sessions', view.kind === 'all', () => onview({ kind: 'all' }), active.length)}
      {#if liveCount || view.kind === 'activity'}
        {@render item(
          'activity',
          'Running now',
          view.kind === 'activity',
          () => onview({ kind: 'activity' }),
          needsYou || liveCount,
          needsYou > 0,
        )}
      {/if}
      {@render item('pinned', 'Pinned', view.kind === 'pinned', () => onview({ kind: 'pinned' }), pinned)}
      {@render item('archived', 'Archived', view.kind === 'archived', () => onview({ kind: 'archived' }), archived)}
      {@render item('search', 'Search inside sessions', view.kind === 'search', () => onview({ kind: 'search' }), null)}
    {/if}

    <div class="split">
      {@render heading('folders', 'My folders', 'Groups you make yourself. They exist only in Harbor.')}
      <button class="add" title="New folder" aria-label="New folder" onclick={() => ((addingFolder = true), isOpen('folders') || toggle('folders'))}>
        <Icon name="plus" size={13} />
      </button>
    </div>
    {#if isOpen('folders')}
      <FolderList
        {folders}
        {sessions}
        bind:adding={addingFolder}
        currentId={view.kind === 'folder' ? view.id : null}
        onopen={(id) => onview({ kind: 'folder', id })}
        oncreate={oncreatefolder}
        onrename={onrenamefolder}
        ondelete={ondeletefolder}
      />
    {/if}

    {@render heading('projects', 'Projects', 'Sessions grouped by the folder they were started in')}
    {#if isOpen('projects')}
      {#each repos as repo (repo.cwd)}
        {@const open = view.kind === 'repo' && view.cwd === repo.cwd}
        <button
          class="item"
          title={repo.cwd}
          aria-current={open && view.branch === undefined}
          aria-expanded={open}
          onclick={() => onview({ kind: 'repo', cwd: repo.cwd })}
        >
          <Icon name="project" />
          <span class="name">{repo.name}</span><span class="count">{repo.count}</span>
        </button>
        {#if open}
          {@const list = branches(sessions, repo.cwd)}
          <!-- One branch would only repeat the row above it. -->
          {#if list.length > 1}
            {#each list as branch (branch.name)}
              <button
                class="item branch"
                title={branch.name}
                aria-current={view.branch === branch.name}
                onclick={() => onview({ kind: 'repo', cwd: repo.cwd, branch: branch.name })}
              >
                <Icon name="branch" size={13} />
                <span class="name">{branch.name}</span><span class="count">{branch.count}</span>
              </button>
            {/each}
          {/if}
        {/if}
      {:else}
        <p class="empty">No sessions yet.</p>
      {/each}
    {/if}

    {@render heading('tools', 'Tools', 'Pages about your usage and your Claude Code setup')}
    {#if isOpen('tools')}
      {#each TOOLS as tool (tool.page)}
        {@render item(tool.icon, tool.label, openPage === tool.page, () => onpage(tool.page), null)}
      {/each}
    {/if}
  </div>

  <div class="foot">
    {@render item('settings', 'Settings', openPage === 'settings', () => onpage('settings'), null)}
  </div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    width: 216px;
    flex: none;
    min-height: 0;
    padding: 10px 8px 8px;
    background: var(--surface-1);
    border-right: 1px solid var(--border-subtle);
  }

  .scroll {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-height: 0;
    margin-top: 6px;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  button {
    display: flex;
    align-items: center;
    gap: 9px;
    flex: none;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  .new {
    justify-content: center;
    gap: 6px;
    height: 30px;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 500;
  }

  .new:hover {
    background: var(--accent-hover);
  }

  .heading {
    gap: 4px;
    /* Not allowed to grow: in this column that would stretch the heading over any free space below. */
    flex: none;
    height: 26px;
    margin-top: 10px;
    padding: 0 4px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-3);
  }

  .heading:hover {
    color: var(--text-1);
  }

  .chevron {
    display: grid;
    transition: transform 0.12s;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .split {
    display: flex;
    align-items: flex-end;
  }

  .split .heading {
    flex: 1;
  }

  .add {
    justify-content: center;
    width: 24px;
    height: 24px;
    margin-bottom: 1px;
    color: var(--text-3);
  }

  .add:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .item {
    position: relative;
    width: 100%;
    height: var(--nav-h, 28px);
    padding: 0 8px 0 10px;
    color: var(--text-2);
  }

  .item :global(svg) {
    color: var(--text-3);
  }

  .item:hover,
  .item[aria-current='true'] {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .item[aria-current='true'] {
    font-weight: 500;
  }

  .item[aria-current='true'] :global(svg) {
    color: var(--accent-text);
  }

  /* A bar on the left edge says "you are here" even when the row colours are close. */
  .item[aria-current='true']::before {
    content: '';
    position: absolute;
    left: 0;
    top: 6px;
    bottom: 6px;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }

  .branch {
    padding-left: 30px;
    font-family: var(--font-mono);
    font-size: 11.5px;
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

  .count.alert {
    background: var(--warning-subtle);
    color: var(--warning-text);
  }

  .empty {
    margin: 0;
    padding: 2px 10px;
    font-size: 12px;
    color: var(--text-3);
  }

  .foot {
    flex: none;
    margin-top: 6px;
    padding-top: 6px;
    border-top: 1px solid var(--border-subtle);
  }
</style>
