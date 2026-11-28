<script lang="ts">
  import type { Session } from '@harbor/bindings';
  import { Splitter } from '@harbor/ui';

  import GitPanel from '../features/details/GitPanel.svelte';
  import UsagePanel from '../features/details/UsagePanel.svelte';
  import SessionHeader from '../features/sessions/SessionHeader.svelte';
  import SessionList from '../features/sessions/SessionList.svelte';
  import ResumeBar from '../features/terminal/ResumeBar.svelte';
  import Terminal from '../features/terminal/Terminal.svelte';
  import Transcript from '../features/transcript/Transcript.svelte';
  import { listSessions, setPinned } from '../lib/api/sessions';
  import { layout, LAYOUT_DEFAULTS, saveLayout } from '../lib/stores/layout.svelte';
  import Toolbar from './Toolbar.svelte';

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

  $effect(() => saveLayout($state.snapshot(layout)));

  async function pin(session: Session, pinned: boolean) {
    try {
      await setPinned(session.id, pinned);
      session.pinned = pinned;
    } catch (e) {
      error = String(e);
    }
  }
</script>

<div class="app th-{layout.theme}">
  {#if layout.listOpen}
    <aside style:width="{layout.listWidth}px">
      <SessionList {sessions} {selectedId} onselect={(id) => (selectedId = id)} />
    </aside>
    <Splitter
      label="Resize session list"
      value={layout.listWidth}
      min={220}
      max={480}
      reset={LAYOUT_DEFAULTS.listWidth}
      onchange={(w) => (layout.listWidth = w)}
    />
  {/if}

  <main>
    <Toolbar />
    {#if error}
      <p role="alert">{error}</p>
    {:else if selected}
      <SessionHeader session={selected} live={liveId === selected.id} onpin={(pinned) => pin(selected, pinned)} />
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
        {#if layout.detailsOpen}
          <Splitter
            label="Resize session details"
            value={layout.detailsWidth}
            min={220}
            max={480}
            direction={-1}
            reset={LAYOUT_DEFAULTS.detailsWidth}
            onchange={(w) => (layout.detailsWidth = w)}
          />
          <div class="details" style:width="{layout.detailsWidth}px">
            <UsagePanel session={selected} />
            <GitPanel session={selected} />
          </div>
        {/if}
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
    background: var(--surface-0);
  }

  aside,
  .details {
    flex: none;
    min-height: 0;
  }

  main {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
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
    min-width: 280px;
    min-height: 0;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .details {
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
