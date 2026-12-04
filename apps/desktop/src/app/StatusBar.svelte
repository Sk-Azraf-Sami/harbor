<script lang="ts">
  import type { GitStatus, Session } from '@harbor/bindings';

  import { limitRows, tightest, tokensToday } from '../features/usage/report';
  import { live } from '../lib/stores/live.svelte';
  import { contextOf, fullest, plan, planLevel, resetsIn, windowName } from '../lib/stores/plan.svelte';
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

  const liveContext = $derived(selected ? contextOf(selected.id) : null);
  const percent = $derived(liveContext ? Math.round(liveContext.usedPercent) : selected ? contextPercent(selected) : 0);
  // Claude Code's own figure for the plan window nearest its limit, when the user has switched that on.
  const real = $derived(fullest(plan.status.windows));
  // Read afresh each time new figures arrive, so the time left counts down from the clock, not from the last report.
  const nowUnix = $derived(plan.status && Math.floor(Date.now() / 1000));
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
  {#if real}
    <span class="plan {planLevel(real)}" title="From Claude Code. {plan.status.windows.map((w) => `${windowName(w)} ${Math.round(w.usedPercent)}%`).join(', ')}">
      <span class="extra">{windowName(real)}&nbsp;</span><span class="brief">Plan&nbsp;</span>{Math.round(real.usedPercent)}%{#if resetsIn(real, nowUnix)}<span class="extra">, resets {resetsIn(real, nowUnix)}</span>{/if}
    </span>
  {/if}
  {#if waiting}<span class="high">{waiting}<span class="extra">&nbsp;{waiting === 1 ? 'session needs' : 'sessions need'} you</span><span class="brief">&nbsp;waiting</span></span>{/if}
  {#if running}<span class="live">{running} {running === 1 ? 'terminal' : 'terminals'} running</span>{/if}
  <button class={limit?.state ?? 'off'} title="Open token usage" onclick={onusage}>
    {#if limit}
      {limit.name}: {formatTokens(limit.used)} of {formatTokens(limit.budget)}{limit.state === 'over' ? ' · over budget' : ''}
    {:else}
      {formatTokens(today)}<span class="extra">&nbsp;new</span> tokens today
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
  .plan.near,
  button.near {
    color: var(--warning-text);
  }

  .crit,
  .plan.over,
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

  footer {
    container-type: inline-size;
  }

  /* In a narrow window the right-hand items keep their figures and drop the words around them. */
  .brief {
    display: none;
  }

  @container (max-width: 700px) {
    .extra {
      display: none;
    }

    .brief {
      display: inline;
    }

    .left {
      flex-basis: 60px;
    }
  }
</style>
