<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { repoName, ticketOf } from '../../lib/utils/format';

  let { session, live }: { session: Session; live: boolean } = $props();

  const ticket = $derived(ticketOf(session.gitBranch));
</script>

<header>
  <h1>{session.title ?? 'Untitled session'}</h1>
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

  h1 {
    margin: 0 0 3px;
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
