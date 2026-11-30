<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { contextLevel, contextPercent } from '../../lib/utils/format';

  interface Props {
    session: Session;
    live: boolean;
    oncompact: () => void;
  }

  let { session, live, oncompact }: Props = $props();

  let hiddenFor = $state<string | null>(null);

  const percent = $derived(contextPercent(session.contextTokens));
  const shown = $derived(contextLevel(percent) === 'crit' && hiddenFor !== session.id);
</script>

{#if shown}
  <div class="banner" role="status">
    <p>
      <strong>Context is {percent}% full.</strong>
      Claude Code will soon shorten the conversation on its own. Compacting now lets you pick the moment.
    </p>
    {#if live}
      <button class="main" title="Types /compact into this session's terminal" onclick={oncompact}>Compact now</button>
    {:else}
      <span class="note">Resume the session to compact it.</span>
    {/if}
    <button onclick={() => (hiddenFor = session.id)}>Dismiss</button>
  </div>
{/if}

<style>
  .banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    flex: none;
    padding: 7px 20px;
    border-bottom: 1px solid var(--warning-border);
    background: var(--warning-subtle);
    font-size: 12px;
  }

  p {
    flex: 1 1 260px;
    min-width: 0;
    margin: 0;
    color: var(--text-2);
  }

  strong {
    font-weight: 550;
    color: var(--warning-text);
  }

  .note {
    flex: none;
    color: var(--text-3);
  }

  button {
    flex: none;
    height: 24px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    font-size: 12px;
    color: var(--text-2);
  }

  button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .main {
    border-color: var(--warning-border);
    color: var(--warning-text);
  }
</style>
