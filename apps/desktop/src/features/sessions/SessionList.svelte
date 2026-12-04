<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { dayGroup, type DayGroup } from '../../lib/utils/format';
  import SessionRow from './SessionRow.svelte';

  interface Props {
    title: string;
    sessions: Session[];
    selectedId: string | null;
    /** Keep the order given and show no day headings. */
    ungrouped?: boolean;
    onselect: (id: string) => void;
    onmenu: (event: MouseEvent, session: Session) => void;
  }

  let { title, sessions, selectedId, ungrouped = false, onselect, onmenu }: Props = $props();

  let query = $state('');
  const now = Math.floor(Date.now() / 1000);

  const ORDER: (DayGroup | 'Pinned')[] = ['Pinned', 'Today', 'Yesterday', 'This week', 'Older'];
  const groupOf = (s: Session) => (s.pinned ? 'Pinned' : dayGroup(s.updatedUnix, now));

  const groups = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const shown = q
      ? sessions.filter((s) => `${s.title} ${s.cwd} ${s.gitBranch}`.toLowerCase().includes(q))
      : sessions;
    if (ungrouped) return shown.length ? [{ name: '', items: shown }] : [];
    return ORDER.map((name) => ({ name, items: shown.filter((s) => groupOf(s) === name) })).filter(
      (g) => g.items.length > 0,
    );
  });

  let cursor = $state(-1);
  const flat = $derived(groups.flatMap((g) => g.items));

  function key(event: KeyboardEvent) {
    if ((event.target as HTMLElement).tagName === 'INPUT') return;
    const step = event.key === 'j' || event.key === 'ArrowDown' ? 1 : event.key === 'k' || event.key === 'ArrowUp' ? -1 : 0;
    if (step) {
      event.preventDefault();
      cursor = Math.max(0, Math.min(flat.length - 1, cursor + step));
      document.getElementById(`session-row-${flat[cursor]?.id}`)?.scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'G' || event.key === 'g') {
      // As in vim and less: G is the last row, g the first.
      event.preventDefault();
      cursor = event.key === 'G' ? flat.length - 1 : 0;
      document.getElementById(`session-row-${flat[cursor]?.id}`)?.scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'Enter' && flat[cursor]) {
      event.preventDefault();
      onselect(flat[cursor].id);
    }
  }
</script>

<section aria-label="Sessions">
  <header>
    <h2>{title} <span class="count">{sessions.length}</span></h2>
    <label class="sr-only" for="session-filter">Filter sessions</label>
    <input id="session-filter" type="search" placeholder="Filter by title, folder or branch" bind:value={query} />
  </header>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div class="scroll" role="group" aria-label="Session list. j and k move, g and G jump to the ends, Enter opens." tabindex="0" onkeydown={key}>
    {#each groups as group (group.name)}
      {#if group.name}<h3>{group.name}</h3>{/if}
      {#each group.items as session (session.id)}
        <SessionRow {session} {now} selected={session.id === selectedId} marked={flat[cursor]?.id === session.id} {onselect} {onmenu} />
      {/each}
    {:else}
      <p class="empty">{query ? 'No session matches that filter.' : 'No sessions yet.'}</p>
    {/each}
  </div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
    height: 100%;
  }

  header {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 8px 6px;
  }

  h2 {
    margin: 0 4px;
    font-size: inherit;
    font-weight: 550;
  }

  .count {
    padding-left: 4px;
    font-weight: 400;
    color: var(--text-3);
  }

  input {
    height: 26px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-1);
    font-size: 12px;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    padding: 0 6px 6px;
    overflow-y: auto;
  }

  h3 {
    margin: 0;
    padding: 9px 10px 3px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-3);
  }

  .empty {
    padding: 32px 16px;
    text-align: center;
    color: var(--text-3);
  }
</style>
