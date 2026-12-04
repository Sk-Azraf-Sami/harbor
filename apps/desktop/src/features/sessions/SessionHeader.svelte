<script lang="ts">
  import type { Folder, Session } from '@harbor/bindings';
  import { Dropdown } from '@harbor/ui';

  import { SLASH_COMMANDS } from '../../lib/commands';
  import {
    EXPORT_FORMATS,
    type ExportFormat,
    exportSession,
    openExternalTerminal,
    openInEditor,
  } from '../../lib/api/sessions';
  import { EDITOR_OPTIONS, EDITORS, layout } from '../../lib/stores/layout.svelte';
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
    /** Types a slash command into this session's terminal. Only offered while it is running. */
    oncommand: (command: string) => void;
  }

  let { session, live: isLive, folders, onmove, onpin, onarchive, onrename, oncommand }: Props = $props();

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

  const moreActions = $derived([
    ...Object.entries(EXPORT_FORMATS).map(([id, name]) => ({ value: `export:${id}`, label: name, group: 'Export to Downloads' })),
    ...(session.cwd ? [{ value: 'terminal', label: 'Open folder in system terminal', group: 'Elsewhere' }] : []),
    { value: 'link', label: 'Copy link to this session', group: 'Elsewhere' },
    { value: 'command', label: 'Copy resume command', group: 'Elsewhere' },
    { value: 'id', label: 'Copy session ID', group: 'Elsewhere' },
  ]);

  async function more(action: string) {
    try {
      if (action.startsWith('export:')) {
        notice = `Saved to ${await exportSession(session, action.slice(7) as ExportFormat)}`;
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
        <Dropdown
          small
          label="Folder"
          value={session.folderId}
          options={[{ value: null, label: 'No folder' }, ...folders.map((f) => ({ value: f.id as number | null, label: f.name }))]}
          onchange={onmove}
        />
      {/if}
      {#if session.cwd}
        <span class="split">
          <button title={session.cwd} onclick={openFolder}>Open in {EDITORS[layout.editor]}</button>
          <!-- Picking another editor opens the folder in it and makes it the one the button uses. -->
          <Dropdown
            small
            caretOnly
            label="Open in another editor"
            options={EDITOR_OPTIONS}
            onchange={(editor) => ((layout.editor = editor), openFolder())}
          />
        </span>
      {/if}
      <button onclick={() => (draft = session.title ?? '')}>Rename</button>
      {#if isLive}
        <Dropdown small label="Run a Claude Code command" text="/ Commands" options={SLASH_COMMANDS} onchange={oncommand} />
      {/if}
      <Dropdown small label="More actions" text="More" options={moreActions} onchange={more} />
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

  /* In a narrow window the buttons drop under the title instead of squeezing it to one word a line. */
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    margin-bottom: 3px;
  }



  /* The button and its arrow read as one control. */
  .split {
    display: inline-flex;
    flex: none;
  }

  .split > button {
    border-right: 0;
    border-radius: 6px 0 0 6px;
  }

  .split :global(.trigger) {
    border-radius: 0 6px 6px 0;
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
    flex: 1 1 220px;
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
