<script lang="ts">
  import type { Folder, Session, UsageBucket, UsageReport } from '@harbor/bindings';

  import { getUsageReport } from '../../lib/api/sessions';
  import { formatTokens, freshTokens } from '../../lib/utils/format';
  import { settings } from '../../lib/stores/settings.svelte';
  import { budgetState, lastDays, limitRows, tokensToday } from './report';
  import { plan, planLevel, resetsIn, windowName } from '../../lib/stores/plan.svelte';
  import { limitsOf } from '../../lib/stores/settings.svelte';

  interface Props {
    sessions: Session[];
    folders: Folder[];
    onopen: (sessionId: string) => void;
  }

  let { sessions, folders, onopen }: Props = $props();

  const DAYS = 14;

  let report = $state<UsageReport | null>(null);
  let error = $state('');

  $effect(() => {
    getUsageReport()
      .then((r) => (report = r))
      .catch((e) => (error = String(e)));
  });

  const bars = $derived(report ? lastDays(report.days, DAYS, new Date()) : []);
  const peak = $derived(Math.max(1, ...bars.map((b) => b.fresh)));
  const week = $derived(bars.slice(-7).reduce((n, b) => n + b.fresh, 0));
  const nowUnix = $derived(plan.status && Math.floor(Date.now() / 1000));
  const budgets = $derived.by(() => {
    const now = new Date();
    const folderRows = folders
      .filter((f) => (settings.folderBudgets[f.id] ?? 0) > 0)
      .map((f) => {
        const used = tokensToday(
          sessions.filter((s) => s.folderId === f.id),
          now,
        );
        const budget = settings.folderBudgets[f.id];
        return { name: `${f.name}, today`, used, budget, state: budgetState(used, budget) };
      });
    return [...limitRows(sessions, limitsOf(settings), now), ...folderRows];
  });
  const share = (bucket: UsageBucket, list: UsageBucket[]) =>
    Math.round((freshTokens(bucket.usage) / Math.max(1, freshTokens(list[0].usage))) * 100);
</script>

<div class="page">
  <header>
    <h1>Token usage</h1>
    <p>New tokens are what you send and what Claude writes. Cached reads are counted apart because they cost far less.</p>
  </header>

  {#if error}
    <p role="alert">{error}</p>
  {:else if !report}
    <p class="note">Adding up every session…</p>
  {:else}
    <div class="tiles">
      <div class="card"><h2>Today</h2><p class="num">{formatTokens(bars.at(-1)?.fresh ?? 0)}</p><p class="sub">new tokens</p></div>
      <div class="card"><h2>Last 7 days</h2><p class="num">{formatTokens(week)}</p><p class="sub">new tokens</p></div>
      <div class="card">
        <h2>All time</h2>
        <p class="num">{formatTokens(freshTokens(report.total))}</p>
        <p class="sub">new · {formatTokens(report.total.cacheRead)} cached reads · {report.sessions} sessions</p>
      </div>
    </div>

    {#if plan.status.windows.length}
      <section class="card">
        <h2>Plan limits</h2>
        <p class="note">Claude Code's own figures, passed on by its status line.</p>
        {#each plan.status.windows as window (window.name)}
          <div class="row">
            <span class="name">{windowName(window)}</span>
            <span class="amount {planLevel(window)}">
              {Math.round(window.usedPercent)}% used{resetsIn(window, nowUnix) ? ` · resets ${resetsIn(window, nowUnix)}` : ''}
            </span>
            <span class="meter"><span class={planLevel(window)} style:width="{Math.min(100, window.usedPercent)}%"></span></span>
          </div>
        {/each}
      </section>
    {/if}

    {#if budgets.length}
      <section class="card">
        <h2>Your budgets</h2>
        <p class="note">Counted by Harbor from the session files. For your plan's real limits, run /usage in a session.</p>
        {#each budgets as row (row.name)}
          <div class="row">
            <span class="name">{row.name}</span>
            <span class="amount {row.state}">
              {formatTokens(row.used)} of {formatTokens(row.budget)}{row.state === 'over' ? ' · over' : ''}
            </span>
            <span class="meter"><span class={row.state} style:width="{Math.min(100, (row.used / row.budget) * 100)}%"></span></span>
          </div>
        {/each}
      </section>
    {/if}

    <section class="card">
      <h2>New tokens per day, last {DAYS} days</h2>
      <div class="chart" role="img" aria-label="New tokens per day for the last {DAYS} days">
        {#each bars as bar (bar.day)}
          <div class="col" title="{bar.day}: {formatTokens(bar.fresh)} new tokens">
            <span class="value">{bar.fresh === peak && bar.fresh > 0 ? formatTokens(bar.fresh) : ''}</span>
            <span class="bar" style:height="{Math.round((bar.fresh / peak) * 100)}%"></span>
          </div>
        {/each}
      </div>
      <div class="axis">{#each bars as bar (bar.day)}<span>{bar.label}</span>{/each}</div>
    </section>

    <div class="pair">
      {#each [['By repository', report.byRepo], ['By model', report.byModel]] as const as [title, list] (title)}
        <section class="card">
          <h2>{title}</h2>
          {#each list.slice(0, 8) as bucket (bucket.name)}
            <div class="row">
              <span class="name">{bucket.name}</span>
              <span class="amount">{formatTokens(freshTokens(bucket.usage))}</span>
              <span class="meter"><span style:width="{share(bucket, list)}%"></span></span>
            </div>
          {/each}
        </section>
      {/each}
    </div>

    <section class="card">
      <h2>Sessions that used the most</h2>
      {#each report.topSessions as top (top.sessionId)}
        <button class="session" onclick={() => onopen(top.sessionId)}>
          <span class="name">{top.title ?? 'Untitled session'}</span>
          <span class="repo">{top.repo}</span>
          <span class="amount">{formatTokens(freshTokens(top.usage))} new</span>
          <span class="amount dim">{formatTokens(top.usage.cacheRead)} cached</span>
        </button>
      {/each}
    </section>
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 940px;
    padding: 22px 26px 28px;
  }

  h1 {
    margin: 0 0 2px;
    font-size: 18px;
    font-weight: 550;
  }

  header p,
  .note {
    margin: 0;
    color: var(--text-2);
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    border: 1px solid var(--border-subtle);
    border-radius: 10px;
    background: var(--surface-2);
  }

  h2 {
    margin: 0;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-3);
  }

  .tiles,
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(220px, 100%), 1fr));
    gap: 12px;
  }

  .tiles .card {
    gap: 2px;
  }

  .num {
    margin: 0;
    font-size: 24px;
    font-weight: 550;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }

  .sub {
    margin: 0;
    font-size: 12px;
    color: var(--text-2);
  }

  .chart {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    height: 140px;
    border-bottom: 1px solid var(--border);
  }

  .col {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: 3px;
    flex: 1;
    height: 100%;
  }

  .value {
    min-height: 1.3em;
    font-size: 11px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }

  .bar {
    width: 100%;
    max-width: 34px;
    border-radius: 3px 3px 0 0;
    background: var(--accent);
  }

  .axis {
    display: flex;
    gap: 6px;
    font-size: 11px;
    color: var(--text-3);
  }

  .axis span {
    flex: 1;
    overflow: hidden;
    text-align: center;
    white-space: nowrap;
  }

  .row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 12px;
  }

  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .amount {
    font-size: 12px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .dim,
  .repo {
    color: var(--text-3);
  }

  .meter {
    grid-column: 1 / -1;
    height: 5px;
    overflow: hidden;
    border-radius: 99px;
    background: var(--track);
  }

  .meter span {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: var(--accent);
  }

  .session {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 120px 90px 100px;
    gap: 12px;
    align-items: center;
    padding: 6px 8px;
    margin: 0 -8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
  }

  .session:hover {
    background: var(--surface-3);
  }

  .session .name {
    font-weight: 500;
  }

  .repo {
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: 11.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .session .amount {
    text-align: right;
  }

  [role='alert'] {
    margin: 0;
    color: var(--danger-text);
  }

  .amount.near {
    color: var(--warning-text);
  }

  .amount.over {
    color: var(--danger-text);
  }

  .meter .near {
    background: var(--warning);
  }

  .meter .over {
    background: var(--danger);
  }
</style>
