<script lang="ts">
  import type { FileDiff, Session } from '@harbor/bindings';

  import { getFileDiff } from '../../lib/api/sessions';

  interface Props {
    session: Session;
    file: string;
    onclose: () => void;
  }

  let { session, file, onclose }: Props = $props();

  let diff = $state<FileDiff | null>(null);
  let error = $state('');

  const SIGN = { context: ' ', added: '+', removed: '−', hunk: '' } as const;

  $effect(() => {
    const wanted = `${session.id}\n${file}`;
    diff = null;
    error = '';
    getFileDiff(session, file)
      .then((result) => {
        if (wanted === `${session.id}\n${file}`) diff = result;
      })
      .catch((e) => (error = String(e)));
  });
</script>

<section aria-label="Changes in {file}">
  <header>
    <span class="path" title={file}>{file}</span>
    {#if diff}
      <span class="added">+{diff.added}</span>
      <span class="removed">−{diff.removed}</span>
    {/if}
    <button aria-label="Close file preview" title="Close file preview" onclick={onclose}>×</button>
  </header>

  <div class="scroll" aria-busy={!diff && !error}>
    {#if error}
      <p role="alert">{error}</p>
    {:else if !diff}
      <p class="note">Reading changes…</p>
    {:else if diff.binary}
      <p class="note">This is a binary file. Its contents cannot be shown as text.</p>
    {:else if diff.lines.length === 0}
      <p class="note">No changes since the last commit.</p>
    {:else}
      <table>
        <caption class="sr-only">Changes since the last commit</caption>
        <tbody>
          {#each diff.lines as line, i (i)}
            {#if line.kind === 'hunk'}
              <tr class="hunk"><td colspan="4">{line.text}</td></tr>
            {:else}
              <tr class={line.kind}>
                <td class="num">{line.old ?? ''}</td>
                <td class="num">{line.new ?? ''}</td>
                <td class="sign">{SIGN[line.kind]}</td>
                <td class="code">{line.text}</td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
      {#if diff.truncated}<p class="note">Only the first part of this diff is shown.</p>{/if}
    {/if}
  </div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    height: 100%;
  }

  header {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
    height: 36px;
    padding: 0 6px 0 12px;
    border-bottom: 1px solid var(--border-subtle);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
  }

  .added {
    color: var(--success-text);
  }

  .removed {
    color: var(--danger-text);
  }

  button {
    width: 24px;
    height: 24px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-3);
    font-family: var(--font-ui);
    font-size: 15px;
    line-height: 1;
  }

  button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
  }

  table {
    min-width: 100%;
    border-collapse: collapse;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.65;
  }

  td {
    padding: 0;
    white-space: pre;
  }

  .num {
    width: 1%;
    padding: 0 8px;
    text-align: right;
    color: var(--text-3);
    user-select: none;
  }

  .sign {
    width: 1%;
    padding-right: 6px;
    color: var(--text-2);
    user-select: none;
  }

  .code {
    padding-right: 16px;
  }

  .added td {
    background: var(--success-subtle);
  }

  .removed td {
    background: var(--danger-subtle);
  }

  .hunk td {
    padding: 2px 12px;
    background: var(--surface-2);
    color: var(--text-3);
  }

  .note,
  [role='alert'] {
    margin: 0;
    padding: 16px;
    color: var(--text-3);
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
