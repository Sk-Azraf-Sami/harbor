<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import UsagePanel from '../features/details/UsagePanel.svelte';
  import SessionHeader from '../features/sessions/SessionHeader.svelte';
  import SessionList from '../features/sessions/SessionList.svelte';
  import ResumeBar from '../features/terminal/ResumeBar.svelte';
  import Terminal from '../features/terminal/Terminal.svelte';
  import Transcript from '../features/transcript/Transcript.svelte';
  import { listSessions } from '../lib/api/sessions';

  let sessions = $state<Session[]>([]);
  let selectedId = $state<string | null>(new URLSearchParams(location.search).get('session'));
  let error = $state('');
  let liveId = $state<string | null>(null);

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
      <SessionHeader session={selected} live={liveId === selected.id} />
      <div class="work">
        <div class="pane">
          {#if liveId === selected.id}
            {#key selected.id}
              <Terminal session={selected} onexit={() => (liveId = null)} />
            {/key}
          {:else}
            <div class="scroll"><Transcript session={selected} /></div>
            <ResumeBar session={selected} onresume={() => (liveId = selected.id)} />
          {/if}
        </div>
        <UsagePanel session={selected} />
      </div>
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
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
    background: var(--surface-0);
  }

  .work {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .pane {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .hint,
  [role='alert'] {
    margin: 0;
    padding: 20px 24px;
  }

  .hint {
    color: var(--text-3);
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
