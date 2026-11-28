<script lang="ts">
  import type { Session } from '@harbor/bindings';
  import { listSessions } from '../lib/api/sessions';

  let sessions = $state<Session[]>([]);
  let error = $state('');

  $effect(() => {
    listSessions()
      .then((list) => (sessions = list))
      .catch((e) => (error = String(e)));
  });
</script>

<main class="th-harbor-dark">
  <h1>Harbor</h1>
  {#if error}
    <p role="alert">{error}</p>
  {:else}
    <p>{sessions.length} sessions</p>
    <ul>
      {#each sessions as session (session.id)}
        <li><code>{session.id}</code> {session.project}</li>
      {/each}
    </ul>
  {/if}
</main>

<style>
  main {
    height: 100%;
    padding: 24px;
    overflow: auto;
    color: var(--text-1);
    background: var(--surface-0);
  }

  h1 {
    margin: 0 0 8px;
    font-size: 19px;
    font-weight: 550;
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
