<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { repoName, ticketOf } from '../../lib/utils/format';

  interface Props {
    session: Session;
    live: boolean;
    onpin: (pinned: boolean) => void;
  }

  let { session, live, onpin }: Props = $props();

  const ticket = $derived(ticketOf(session.gitBranch));
</script>

<header>
  <div class="top">
    <h1>{session.title ?? 'Untitled session'}</h1>
    <button aria-pressed={session.pinned} onclick={() => onpin(!session.pinned)}>{session.pinned ? 'Unpin' : 'Pin'}</button>
  </div>
  <p>
    <span class:live>{live ? 'Live terminal' : 'Saved transcript'}</span>
    {#if ticket}<span>{ticket}</span>{/if}
    <span title={session.cwd}>{repoName(session.cwd)}</span>
    {#if session.gitBranch}<span>⎇ {session.gitBranch}</span>{/if}
    {#if session.model}<span>{session.model}</span>{/if}
    <span>{session.messages} messages</span>
  </p>
</header>

<style>
  header {
    flex: none;
    padding: 12px 20px 10px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .top {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 3px;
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

  button:hover,
  button[aria-pressed='true'] {
    background: var(--surface-3);
    color: var(--text-1);
  }

  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font-size: 15px;
    font-weight: 550;
  }

  p {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    margin: 0;
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-3);
  }

  .live {
    color: var(--success-text);
  }
</style>
