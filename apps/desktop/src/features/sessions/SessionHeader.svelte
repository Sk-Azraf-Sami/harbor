<script lang="ts">
  import type { Folder, Session } from '@harbor/bindings';

  import {
    EXPORT_FORMATS,
    type ExportFormat,
    exportSession,
    openExternalTerminal,
    openInEditor,
  } from '../../lib/api/sessions';
  import { EDITORS, layout } from '../../lib/stores/layout.svelte';
  import { LIVE_LABELS, live } from '../../lib/stores/live.svelte';
  import { repoName, ticketOf } from '../../lib/utils/format';

  interface Props {
    session: Session;
    live: boolean;
    folders: Folder[];
    onmove: (folder: number | null) => void;
    onpin: (pinned: boolean) => void;
    onarchive: (archived: boolean) => void;
    /** An empty title goes back to the one Claude Code recorded. */
    onrename: (title: string) => void;
  }

  let { session, live: isLive, folders, onmove, onpin, onarchive, onrename }: Props = $props();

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

  const openFolder = () => openInEditor(layout.editor, session).catch((e) => (notice = String(e)));

  const ticket = $derived(ticketOf(session.gitBranch));
  const status = $derived(live.bySession[session.id]);

  // Single quotes keep a folder name with spaces or symbols as one word in a shell.
  const quoted = (text: string) => `'${text.replaceAll("'", "'\\''")}'`;

  async function more(action: string) {
    try {
      if (action.startsWith('export:')) {
        notice = `Saved to ${await exportSession(session, action.slice(7) as ExportFormat)}`;
      } else if (action.startsWith('editor:')) {
        await openInEditor(action.slice(7), session);
      } else if (action === 'terminal') {
        await openExternalTerminal(session);
      } else if (action === 'command') {
        const cd = session.cwd ? `cd ${quoted(session.cwd)} && ` : '';
        await navigator.clipboard.writeText(`${cd}claude --resume ${session.id}`);
        notice = 'Resume command copied.';
      } else if (action === 'link') {
        await navigator.clipboard.writeText(`harbor://session/${session.id}`);
        notice = 'Link copied. Opening it brings up this session in Harbor.';
      } else if (action === 'id') {
        await navigator.clipboard.writeText(session.id);
        notice = 'Session ID copied.';
      }
    } catch (e) {
      notice = String(e);
    }
  }
</script>

<header>
  <div class="top">
    {#if draft === null}
      <h1>{session.title ?? 'Untitled session'}</h1>
      {#if folders.length}
        <label class="sr-only" for="session-folder">Folder</label>
        <select
          id="session-folder"
          title="Folder"
          value={session.folderId ?? ''}
          onchange={(e) => onmove(e.currentTarget.value === '' ? null : Number(e.currentTarget.value))}
        >
          <option value="">No folder</option>
          {#each folders as folder (folder.id)}
            <option value={folder.id}>{folder.name}</option>
          {/each}
        </select>
      {/if}
      {#if session.cwd}<button title={session.cwd} onclick={openFolder}>Open in {EDITORS[layout.editor]}</button>{/if}
      <button onclick={() => (draft = session.title ?? '')}>Rename</button>
      <label class="sr-only" for="session-more">More actions</label>
      <!-- The first option is only a label, so the control snaps back to it after each action. -->
      <select
        id="session-more"
        value=""
        onchange={(e) => {
          void more(e.currentTarget.value);
          e.currentTarget.value = '';
        }}
      >
        <option value="">More…</option>
        <optgroup label="Export to Downloads">
          {#each Object.entries(EXPORT_FORMATS) as [id, name] (id)}
            <option value="export:{id}">{name}</option>
          {/each}
        </optgroup>
        <optgroup label="Elsewhere">
          {#if session.cwd}
            {#each Object.entries(EDITORS) as [id, name] (id)}
              {#if id !== layout.editor}<option value="editor:{id}">Open folder in {name}</option>{/if}
            {/each}
            <option value="terminal">Open folder in system terminal</option>
          {/if}
          <option value="link">Copy link to this session</option>
          <option value="command">Copy resume command</option>
          <option value="id">Copy session ID</option>
        </optgroup>
      </select>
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
  {#if status?.state === 'waiting'}
    <p class="asking" role="status">{status.message ?? 'Claude is waiting for you.'}</p>
  {/if}
  <p>
    <span class:live={isLive}>{isLive ? 'Live terminal' : 'Saved transcript'}</span>
    {#if status}<span class="state {status.state}">{LIVE_LABELS[status.state]}</span>{/if}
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

  select {
    flex: none;
    max-width: 150px;
    height: 24px;
    padding: 0 4px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    font-size: 12px;
    color: var(--text-2);
  }

  #session-more {
    width: 74px;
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

  .asking {
    margin-bottom: 3px;
    font-family: var(--font-ui);
    font-size: 12px;
    color: var(--warning-text);
  }

  .state.waiting {
    color: var(--warning-text);
  }

  .state.running {
    color: var(--success-text);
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
