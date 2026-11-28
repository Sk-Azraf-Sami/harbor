<script lang="ts">
  import type { Folder, Session } from '@harbor/bindings';

  import FolderList from '../features/folders/FolderList.svelte';

  import { branches, repositories, type View } from '../features/sessions/views';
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
</script>

<nav aria-label="Views">
  <div class="head">
    <p class="brand">Harbor</p>
    <button class="new" onclick={onnew}>New session</button>
  </div>

  <h2>Sessions</h2>
  <button aria-current={view.kind === 'all'} onclick={() => onview({ kind: 'all' })}>
    <span class="name">All sessions</span><span class="count">{active.length}</span>
  </button>
  {#if liveCount || view.kind === 'activity'}
    <button aria-current={view.kind === 'activity'} onclick={() => onview({ kind: 'activity' })}>
      <span class="name">Activity</span>
      <span class="count" class:alert={needsYou > 0}>{needsYou ? `${needsYou} need you` : liveCount}</span>
    </button>
  {/if}
  <button aria-current={view.kind === 'pinned'} onclick={() => onview({ kind: 'pinned' })}>
    <span class="name">Pinned</span><span class="count">{pinned}</span>
  </button>
  <button aria-current={view.kind === 'archived'} onclick={() => onview({ kind: 'archived' })}>
    <span class="name">Archived</span><span class="count">{archived}</span>
  </button>

  <h2>Workspace</h2>
  <button aria-current={view.kind === 'search'} onclick={() => onview({ kind: 'search' })}>
    <span class="name">Search transcripts</span>
  </button>
  <button aria-current={openPage === 'usage'} onclick={() => onpage('usage')}>
    <span class="name">Token usage</span>
  </button>
  <button aria-current={openPage === 'memory'} onclick={() => onpage('memory')}>
    <span class="name">Memory</span>
  </button>
  <button aria-current={openPage === 'config'} onclick={() => onpage('config')}>
    <span class="name">Configuration</span>
  </button>
  <button aria-current={openPage === 'schedule'} onclick={() => onpage('schedule')}>
    <span class="name">Schedule</span>
  </button>

  <div class="scroll">
    <FolderList
      {folders}
      {sessions}
      currentId={view.kind === 'folder' ? view.id : null}
      onopen={(id) => onview({ kind: 'folder', id })}
      oncreate={oncreatefolder}
      onrename={onrenamefolder}
      ondelete={ondeletefolder}
    />
    <h2>Repositories</h2>
    {#each repos as repo (repo.cwd)}
      {@const open = view.kind === 'repo' && view.cwd === repo.cwd}
      <button
        title={repo.cwd}
        aria-current={open && view.branch === undefined}
        aria-expanded={open}
        onclick={() => onview({ kind: 'repo', cwd: repo.cwd })}
      >
        <span class="name">{repo.name}</span><span class="count">{repo.count}</span>
      </button>
      {#if open}
        {@const list = branches(sessions, repo.cwd)}
        <!-- One branch would only repeat the row above it. -->
        {#if list.length > 1}
          {#each list as branch (branch.name)}
            <button
              class="branch"
              title={branch.name}
              aria-current={view.branch === branch.name}
              onclick={() => onview({ kind: 'repo', cwd: repo.cwd, branch: branch.name })}
            >
              <span class="name">⎇ {branch.name}</span><span class="count">{branch.count}</span>
            </button>
          {/each}
        {/if}
      {/if}
    {/each}
  </div>
  <button aria-current={openPage === 'settings'} onclick={() => onpage('settings')}>
    <span class="name">Settings</span>
  </button>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 1px;
    width: 196px;
    flex: none;
    min-height: 0;
    padding: 10px 8px;
    background: var(--surface-1);
    border-right: 1px solid var(--border-subtle);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 0 4px 8px;
  }

  .brand {
    flex: 1;
    margin: 0;
    font-weight: 550;
  }

  button.new {
    width: auto;
    height: 26px;
    padding: 0 9px;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 12px;
    font-weight: 500;
  }

  button.new:hover {
    background: var(--accent-hover);
    color: var(--on-accent);
  }

  h2 {
    margin: 0;
    padding: 12px 8px 4px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-3);
  }

  .scroll {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  button {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
    width: 100%;
    height: var(--nav-h, 28px);
    padding: 0 8px;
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

  .branch {
    padding-left: 20px;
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

  .count.alert {
    color: var(--warning-text);
  }

  .count {
    font-size: 11.5px;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
</style>
