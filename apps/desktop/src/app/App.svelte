<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import SessionList from '../features/sessions/SessionList.svelte';
  import { listSessions } from '../lib/api/sessions';

  let sessions = $state<Session[]>([]);
  let selectedId = $state<string | null>(null);
  let error = $state('');

  const selected = $derived(sessions.find((s) => s.id === selectedId) ?? null);

  $effect(() => {
    listSessions()
      .then((list) => (sessions = list))
      .catch((e) => (error = String(e)));
  });
</script>

<div class="app th-harbor-dark">
  <aside>
    <SessionList {sessions} {selectedId} onselect={(id) => (selectedId = id)} />
  </aside>
  <main>
    {#if error}
      <p role="alert">{error}</p>
    {:else if selected}
      <h1>{selected.title ?? 'Untitled session'}</h1>
    {:else}
      <p class="hint">Pick a session from the list.</p>
    {/if}
  </main>
</div>

<style>
  .app {
    display: flex;
    height: 100%;
    color: var(--text-1);
    background: var(--surface-1);
  }

  aside {
    width: 300px;
    flex: none;
    min-height: 0;
    border-right: 1px solid var(--border-subtle);
    background: var(--surface-0);
  }

  main {
    flex: 1;
    min-width: 0;
    padding: 20px 24px;
    overflow: auto;
    background: var(--surface-0);
  }

  h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 550;
  }

  .hint {
    color: var(--text-3);
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
