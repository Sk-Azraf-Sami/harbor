<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { contextOf } from '../../lib/stores/plan.svelte';
  import { contextLevel, contextPercent, contextWindow, formatTokens, freshTokens } from '../../lib/utils/format';

  let { session }: { session: Session } = $props();

  // Claude Code's own measure when it is on hand; otherwise worked out from the session file.
  const measured = $derived(contextOf(session.id));
  const percent = $derived(measured ? Math.round(measured.usedPercent) : contextPercent(session));
  const window = $derived(measured?.size ?? contextWindow(session));
  const held = $derived(measured ? Math.round((measured.size * measured.usedPercent) / 100) : session.contextTokens);
  const level = $derived(contextLevel(percent));
  const usage = $derived(session.usage);
  const total = $derived(usage.input + usage.output + usage.cacheRead + usage.cacheWrite);
  const fresh = $derived(freshTokens(usage));
  const rows = $derived([
    ['Input', usage.input],
    ['Output', usage.output],
    ['Cache read', usage.cacheRead],
    ['Cache write', usage.cacheWrite],
  ] as const);
</script>

<aside aria-label="Usage">
  <section>
    <h2>Context window</h2>
    <p class="big">
      <span class="num">{percent}%</span>
      <span class="sub">{formatTokens(held)} of {formatTokens(window)}</span>
    </p>
    <div class="meter" role="meter" aria-label="Context used" aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent}>
      <span class={level} style:width="{percent}%"></span>
    </div>
    <p class="sub">{formatTokens(Math.max(0, window - held))} left · {measured ? 'measured by Claude Code' : 'estimated from the session file'}</p>
  </section>

  <section>
    <h2>Tokens in this session</h2>
    <p class="big"><span class="num">{formatTokens(fresh)}</span><span class="sub">new</span></p>
    <p class="sub">{formatTokens(total)} in all, counting cached reads</p>
    <dl>
      {#each rows as [label, value] (label)}
        <dt>{label}</dt>
        <dd>{formatTokens(value)}</dd>
      {/each}
      <dt>Messages</dt>
      <dd>{session.messages}</dd>
    </dl>
  </section>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 14px;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  section + section {
    padding-top: 14px;
    border-top: 1px solid var(--border-subtle);
  }

  h2 {
    margin: 0;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-3);
  }

  p {
    margin: 0;
  }

  .big {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }

  .num {
    font-size: 24px;
    font-weight: 550;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }

  .sub {
    font-size: 12px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }

  .meter {
    height: 6px;
    overflow: hidden;
    border-radius: 99px;
    background: var(--track);
  }

  .meter span {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: var(--text-2);
  }

  .meter .high {
    background: var(--warning);
  }

  .meter .crit {
    background: var(--danger);
  }

  dl {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 5px 12px;
    margin: 4px 0 0;
    font-size: 12px;
  }

  dt {
    color: var(--text-2);
  }

  dd {
    margin: 0;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
</style>
