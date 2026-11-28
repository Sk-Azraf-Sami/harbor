<script lang="ts">
  import type { GitStatus, Session } from '@harbor/bindings';

  import { budgetState, tokensToday } from '../features/usage/report';
  import { live } from '../lib/stores/live.svelte';
  import { settings } from '../lib/stores/settings.svelte';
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

  const percent = $derived(selected ? contextPercent(selected.contextTokens) : 0);
  const today = $derived(tokensToday(sessions, new Date()));
  const waiting = $derived(Object.values(live.bySession).filter((s) => s.state === 'waiting').length);
  const budget = $derived(budgetState(today, settings.dailyBudget));
</script>

<footer aria-label="Status">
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
  <span class="gap"></span>
  {#if waiting}<span class="high">{waiting} {waiting === 1 ? 'session needs' : 'sessions need'} you</span>{/if}
  {#if running}<span class="live">{running} {running === 1 ? 'terminal' : 'terminals'} running</span>{/if}
  <button class={budget} title="Open token usage" onclick={onusage}>
    {formatTokens(today)}{budget === 'off' ? '' : ` of ${formatTokens(settings.dailyBudget)}`} new tokens today{budget === 'over'
      ? ' · over budget'
      : ''}
  </button>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 14px;
    flex: none;
    height: 24px;
    padding: 0 12px;
    overflow: hidden;
    border-top: 1px solid var(--border-subtle);
    background: var(--surface-1);
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-3);
    white-space: nowrap;
  }

  .gap {
    flex: 1;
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
    padding: 0;
    border: 0;
    background: transparent;
    font: inherit;
    color: inherit;
  }

  button:hover {
    color: var(--text-1);
  }
</style>
