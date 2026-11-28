<script lang="ts">
  import type { FileState, GitStatus, Session } from '@harbor/bindings';

  import { getGitStatus } from '../../lib/api/sessions';

  let { session }: { session: Session } = $props();

  let status = $state<GitStatus | null>(null);
  let loaded = $state(false);

  const LABEL: Record<FileState, string> = {
    modified: 'Modified',
    added: 'Added',
    deleted: 'Deleted',
    renamed: 'Renamed',
    untracked: 'New',
    conflicted: 'Conflict',
  };

  $effect(() => {
    const wanted = session.id;
    loaded = false;
    getGitStatus(session)
      .then((result) => {
        if (wanted !== session.id) return;
        status = result;
        loaded = true;
      })
      .catch(() => {
        status = null;
        loaded = true;
      });
  });
</script>

<section aria-label="Working tree" aria-busy={!loaded}>
  <h2>Working tree</h2>
  {#if !loaded}
    <p class="note">Reading git status…</p>
  {:else if !status}
    <p class="note">This folder is not a git repository.</p>
  {:else}
    <p class="branch">
      <span>⎇ {status.branch ?? 'detached'}</span>
      {#if status.ahead}<span title="Commits not pushed">↑{status.ahead}</span>{/if}
      {#if status.behind}<span title="Commits to pull">↓{status.behind}</span>{/if}
    </p>
    {#if status.files.length === 0}
      <p class="note">Nothing to commit.</p>
    {:else}
      <p class="note">{status.files.length} uncommitted {status.files.length === 1 ? 'file' : 'files'}</p>
      <ul>
        {#each status.files as file (file.path)}
          <li>
            <span class="state {file.state}">{LABEL[file.state]}</span>
            <span class="path" title={file.path}>{file.path}</span>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 14px;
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

  .branch {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    font-family: var(--font-mono);
    font-size: 12px;
    overflow-wrap: anywhere;
  }

  .note {
    font-size: 12px;
    color: var(--text-2);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 2px 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: baseline;
    gap: 8px;
    font-size: 12px;
  }

  .state {
    flex: none;
    width: 58px;
    color: var(--text-3);
  }

  .state.added,
  .state.untracked {
    color: var(--success-text);
  }

  .state.modified,
  .state.renamed {
    color: var(--warning-text);
  }

  .state.deleted,
  .state.conflicted {
    color: var(--danger-text);
  }

  .path {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    direction: rtl;
    text-align: left;
  }
</style>
