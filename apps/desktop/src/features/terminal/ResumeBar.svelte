<script lang="ts">
  import type { Session } from '@harbor/bindings';

  interface Props {
    session: Session;
    onresume: () => void;
    onfork: () => void;
  }

  let { session, onresume, onfork }: Props = $props();

  const RECENT_SECONDS = 120;
  const recent = $derived(session.updatedUnix !== null && Date.now() / 1000 - session.updatedUnix < RECENT_SECONDS);
</script>

<div class="bar" class:warn={recent}>
  <p>
    {#if recent}
      <b>This session changed in the last two minutes.</b> It may be open in another terminal. Resuming it here as well
      can leave two copies writing to the same session.
    {:else}
      <b>Saved transcript.</b> Nothing is running. Resume starts Claude Code in {session.cwd ?? 'its project folder'}.
    {/if}
  </p>
  <button class="quiet" title="Continue in a copy. This session stays as it is." onclick={onfork}>Fork</button>
  <button onclick={onresume}>{recent ? 'Resume anyway' : 'Resume session'}</button>
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
    flex: none;
    margin: 0 10px 10px;
    padding: 8px 8px 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface-2);
  }

  .bar.warn {
    border-color: var(--warning-border);
    background: var(--warning-subtle);
    color: var(--warning-text);
  }

  p {
    flex: 1 1 260px;
    margin: 0;
    color: var(--text-2);
  }

  .warn p {
    color: inherit;
  }

  b {
    font-weight: 500;
    color: var(--text-1);
  }

  .warn b {
    color: inherit;
  }

  button {
    height: 28px;
    padding: 0 12px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 500;
  }

  button:hover {
    background: var(--accent-hover);
  }

  .warn button {
    border-color: var(--warning-border);
    background: transparent;
    color: inherit;
  }

  .bar button.quiet,
  .bar button.quiet:hover {
    border-color: var(--border);
    background: transparent;
    color: var(--text-2);
  }

  .bar button.quiet:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }
</style>
