<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { repositories, type View } from '../features/sessions/views';

  interface Props {
    sessions: Session[];
    view: View;
    onview: (view: View) => void;
    onusage: () => void;
    usageOpen: boolean;
  }

  let { sessions, view, onview, onusage, usageOpen }: Props = $props();

  const repos = $derived(repositories(sessions));
  const pinned = $derived(sessions.filter((s) => s.pinned).length);
</script>

<nav aria-label="Views">
  <p class="brand">Harbor</p>

  <h2>Sessions</h2>
  <button aria-current={view.kind === 'all'} onclick={() => onview({ kind: 'all' })}>
    <span class="name">All sessions</span><span class="count">{sessions.length}</span>
  </button>
  <button aria-current={view.kind === 'pinned'} onclick={() => onview({ kind: 'pinned' })}>
    <span class="name">Pinned</span><span class="count">{pinned}</span>
  </button>

  <h2>Workspace</h2>
  <button aria-current={view.kind === 'search'} onclick={() => onview({ kind: 'search' })}>
    <span class="name">Search transcripts</span>
  </button>
  <button aria-current={usageOpen} onclick={onusage}>
    <span class="name">Token usage</span>
  </button>

  <h2>Repositories</h2>
  <div class="scroll">
    {#each repos as repo (repo.cwd)}
      <button
        title={repo.cwd}
        aria-current={view.kind === 'repo' && view.cwd === repo.cwd}
        onclick={() => onview({ kind: 'repo', cwd: repo.cwd })}
      >
        <span class="name">{repo.name}</span><span class="count">{repo.count}</span>
      </button>
    {/each}
  </div>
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

  .brand {
    margin: 0;
    padding: 2px 8px 6px;
    font-weight: 550;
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
    height: 28px;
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

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    font-size: 11.5px;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
</style>
