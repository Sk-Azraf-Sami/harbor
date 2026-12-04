<script lang="ts">
  import type { Activity, Session } from '@harbor/bindings';

  import { getActivity } from '../../lib/api/sessions';
  import { type DetailsTab, layout } from '../../lib/stores/layout.svelte';
  import ActivityPanel from './ActivityPanel.svelte';
  import PastedPanel from './PastedPanel.svelte';
  import GitPanel from './GitPanel.svelte';
  import UsagePanel from './UsagePanel.svelte';

  interface Props {
    session: Session;
    openFile: string | null;
    /** A pasted item to open, picked by clicking its placeholder in the terminal. */
    wantedPaste: { kind: 'image' | 'text'; number: number } | null;
    onopenfile: (path: string) => void;
    onprompt: (index: number) => void;
  }

  let { session, openFile, wantedPaste, onopenfile, onprompt }: Props = $props();

  const TABS: [DetailsTab, string][] = [
    ['usage', 'Usage'],
    ['changes', 'Changes'],
    ['prompts', 'Prompts'],
    ['files', 'Files'],
    ['commands', 'Shell'],
    ['tasks', 'Tasks'],
    ['pasted', 'Pasted'],
  ];

  let activity = $state<Activity | null>(null);
  let activityFor = '';
  const tab = $derived(layout.detailsTab);
  const needsActivity = $derived(tab === 'prompts' || tab === 'files' || tab === 'commands' || tab === 'tasks');

  $effect(() => {
    const wanted = session.id;
    // Reading the whole transcript is only worth doing once one of its tabs is opened.
    if (!needsActivity) return;
    // The same session growing keeps its list on screen until the new one arrives.
    if (wanted !== activityFor) activity = null;
    getActivity(session)
      .then((result) => {
        if (wanted !== session.id) return;
        activity = result;
        activityFor = wanted;
      })
      .catch(() => (activity = { prompts: [], files: [], commands: [], tasks: [] }));
  });

  function key(event: KeyboardEvent) {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    const index = TABS.findIndex(([id]) => id === tab);
    const next = TABS[(index + (event.key === 'ArrowRight' ? 1 : -1) + TABS.length) % TABS.length][0];
    layout.detailsTab = next;
    document.getElementById(`details-tab-${next}`)?.focus();
  }
</script>

<div class="panel">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="tabs" role="tablist" aria-label="Session details" tabindex="-1" onkeydown={key}>
    {#each TABS as [id, label] (id)}
      <button
        id="details-tab-{id}"
        role="tab"
        aria-selected={tab === id}
        tabindex={tab === id ? 0 : -1}
        onclick={() => (layout.detailsTab = id)}>{label}</button
      >
    {/each}
  </div>

  <div class="body" role="tabpanel" aria-labelledby="details-tab-{tab}">
    {#if tab === 'usage'}
      <UsagePanel {session} />
    {:else if tab === 'changes'}
      <GitPanel {session} {openFile} onopen={onopenfile} />
    {:else if tab === 'pasted'}
      <PastedPanel {session} wanted={wantedPaste} />
    {:else}
      <ActivityPanel kind={tab} {activity} {onprompt} />
    {/if}
  </div>
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .tabs {
    display: flex;
    flex: none;
    height: 36px;
    padding: 0 6px;
    overflow-x: auto;
    border-bottom: 1px solid var(--border-subtle);
    scrollbar-width: none;
  }

  [role='tab'] {
    flex: none;
    padding: 0 4px;
    border: 0;
    background: transparent;
    color: var(--text-3);
    font-size: 12px;
  }

  [role='tab']:hover {
    color: var(--text-1);
  }

  [role='tab'][aria-selected='true'] {
    color: var(--text-1);
    font-weight: 500;
    box-shadow: inset 0 -1.5px 0 var(--text-1);
  }

  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
</style>
