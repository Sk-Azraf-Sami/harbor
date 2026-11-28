<script lang="ts">
  import type { Session } from '@harbor/bindings';

  import { exportSession } from '../../lib/api/sessions';
  import { repoName, ticketOf } from '../../lib/utils/format';

  interface Props {
    session: Session;
    live: boolean;
    onpin: (pinned: boolean) => void;
    onarchive: (archived: boolean) => void;
    /** An empty title goes back to the one Claude Code recorded. */
    onrename: (title: string) => void;
  }

  let { session, live, onpin, onarchive, onrename }: Props = $props();

  let draft = $state<string | null>(null);
  let notice = $state('');

  // A name being typed or an export message belongs to one session only.
  $effect(() => {
    void session.id;
    draft = null;
    notice = '';
  });

  function saveName(event: SubmitEvent) {
    event.preventDefault();
    if (draft !== null && draft.trim() !== (session.title ?? '')) onrename(draft);
    draft = null;
  }

  async function exportNow() {
    try {
      notice = `Saved to ${await exportSession(session)}`;
    } catch (e) {
      notice = `Export failed: ${e}`;
    }
  }

  const ticket = $derived(ticketOf(session.gitBranch));
</script>

<header>
  <div class="top">
    {#if draft === null}
      <h1>{session.title ?? 'Untitled session'}</h1>
      <button onclick={() => (draft = session.title ?? '')}>Rename</button>
      <button title="Save the transcript as Markdown in Downloads" onclick={exportNow}>Export</button>
      <button aria-pressed={session.pinned} onclick={() => onpin(!session.pinned)}>{session.pinned ? 'Unpin' : 'Pin'}</button>
      <button onclick={() => onarchive(!session.archived)}>{session.archived ? 'Unarchive' : 'Archive'}</button>
    {:else}
      <form onsubmit={saveName}>
        <label class="sr-only" for="session-name">Session name</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          id="session-name"
          autofocus
          maxlength="200"
          placeholder={session.renamed ? 'Leave empty to bring back the original name' : 'Session name'}
          bind:value={draft}
          onkeydown={(e) => e.key === 'Escape' && (draft = null)}
        />
        <button type="submit">Save</button>
        <button type="button" onclick={() => (draft = null)}>Cancel</button>
      </form>
    {/if}
  </div>
  {#if notice}<p class="notice" role="status">{notice}</p>{/if}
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

  form {
    display: flex;
    gap: 10px;
    flex: 1;
    min-width: 0;
  }

  input {
    flex: 1;
    min-width: 0;
    height: 24px;
    padding: 0 8px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: var(--surface-inset);
    color: var(--text-1);
  }

  .notice {
    margin-bottom: 3px;
    color: var(--text-2);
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
