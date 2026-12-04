<script lang="ts">
  import type { GitStatus, Session } from '@harbor/bindings';

  import { limitRows, tightest, tokensToday } from '../features/usage/report';
  import { live } from '../lib/stores/live.svelte';
  import { limitsOf, settings } from '../lib/stores/settings.svelte';
  import { getGitStatus } from '../lib/api/sessions';
  import { contextLevel, contextPercent, formatTokens } from '../lib/utils/format';

  interface Props {
    sessions: Session[];
    selected: Session | null;
    running: number;
    onusage: () => void;
  }

  let { sessions, selected, running, onusage }: Props = $props();

  let git = $state<GitStatus | null>(null);

  $effect(() => {
    const wanted = selected?.id;
    git = null;
    if (!selected) return;
    getGitStatus(selected)
      .then((status) => {
        if (wanted === selected?.id) git = status;
      })
      .catch(() => (git = null));
  });

  const percent = $derived(selected ? contextPercent(selected) : 0);
  const today = $derived(tokensToday(sessions, new Date()));
  const waiting = $derived(Object.values(live.bySession).filter((s) => s.state === 'waiting').length);
  // The budget nearest its limit is the one worth showing.
  const limit = $derived(tightest(limitRows(sessions, limitsOf(settings), new Date())));
</script>

<footer aria-label="Status">
  <!-- The left group gives way first, so the budget on the right is never the part that gets cut. -->
  <div class="left">
  {#if selected}
    {#if git?.branch ?? selected.gitBranch}
      <span title="Branch">⎇ {git?.branch ?? selected.gitBranch}</span>
    {/if}
    {#if git}
      {#if git.files.length}<span title="Files changed since the last commit">{git.files.length} changed</span>{/if}
      {#if git.ahead}<span title="Commits not pushed yet">↑{git.ahead}</span>{/if}
      {#if git.behind}<span title="Commits to pull">↓{git.behind}</span>{/if}
    {/if}
    {#if selected.model}<span title="Model">{selected.model}</span>{/if}
    <span class={contextLevel(percent)} title="Context window used">Context {percent}%</span>
  {/if}
  </div>
  {#if waiting}<span class="high">{waiting} {waiting === 1 ? 'session needs' : 'sessions need'} you</span>{/if}
  {#if running}<span class="live">{running} {running === 1 ? 'terminal' : 'terminals'} running</span>{/if}
  <button class={limit?.state ?? 'off'} title="Open token usage" onclick={onusage}>
    {#if limit}
      {limit.name}: {formatTokens(limit.used)} of {formatTokens(limit.budget)}{limit.state === 'over' ? ' · over budget' : ''}
    {:else}
      {formatTokens(today)} new tokens today
    {/if}
  </button>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 14px;
    flex: none;
    height: 26px;
    padding: 0 8px 0 12px;
    overflow: hidden;
    border-top: 1px solid var(--border-subtle);
    background: var(--surface-1);
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-3);
    white-space: nowrap;
  }

  .left {
    display: flex;
    gap: 14px;
    flex: 1 1 0;
    min-width: 0;
    overflow: hidden;
  }

  .left span:first-child {
    min-width: 3ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  footer > span,
  footer > button {
    flex: none;
  }

  .high,
  button.near {
    color: var(--warning-text);
  }

  .crit,
  button.over {
    color: var(--danger-text);
  }

  .live {
    color: var(--success-text);
  }

  button {
    height: 22px;
    padding: 0 4px;
    border: 0;
    background: transparent;
    font: inherit;
    color: inherit;
  }

  button:hover {
    color: var(--text-1);
  }
</style>
