<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { contextLevel, contextPercent, relativeTime, repoName, ticketOf } from '../../lib/utils/format';

  interface Props {
    session: Session;
    selected: boolean;
    marked: boolean;
    now: number;
    onselect: (id: string) => void;
  }

  let { session, selected, marked, now, onselect }: Props = $props();

  const percent = $derived(contextPercent(session.contextTokens));
  const level = $derived(contextLevel(percent));
  const ticket = $derived(ticketOf(session.gitBranch));
</script>

<button
  id="session-row-{session.id}"
  class="row"
  class:selected
  class:marked
  aria-current={selected}
  tabindex="-1"
  onclick={() => onselect(session.id)}
>
  <span class="line">
    <span class="title">{session.title ?? 'Untitled session'}</span>
    <span class="time">{relativeTime(session.updatedUnix, now)}</span>
  </span>
  <span class="line meta">
    {#if ticket}<span class="ticket">{ticket}</span>{/if}
    <span class="where">{repoName(session.cwd)}{session.gitBranch ? `  ⎇ ${session.gitBranch}` : ''}</span>
    {#if level !== 'ok'}<span class="context {level}" title="Context used">{percent}%</span>{/if}
  </span>
</button>

<style>
  .row {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
    padding: var(--row-pad, 8px 10px);
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
  }

  .row:hover {
    background: var(--surface-2);
  }

  .row.selected {
    background: var(--surface-3);
  }

  .row.marked {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .title,
  .where {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    font-weight: 500;
  }

  .time,
  .meta {
    font-size: 11.5px;
    color: var(--text-3);
  }

  .time {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .where {
    font-family: var(--font-mono);
  }

  .ticket {
    padding: 0 5px;
    border-radius: 4px;
    background: var(--surface-3);
    color: var(--text-2);
  }

  .context {
    font-variant-numeric: tabular-nums;
  }

  .context.high {
    color: var(--warning-text);
  }

  .context.crit {
    color: var(--danger-text);
  }
</style>
