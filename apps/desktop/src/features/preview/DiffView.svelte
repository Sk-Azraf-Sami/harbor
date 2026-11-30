<script lang="ts">
  import type { FileDiff, Session } from '@harbor/bindings';

  import { getFileDiff, openInEditor } from '../../lib/api/sessions';
  import { Dropdown } from '@harbor/ui';

  import { EDITOR_OPTIONS, EDITORS, layout } from '../../lib/stores/layout.svelte';
  import { languageOf, tokenize } from '../../lib/utils/highlight';
  import { sideBySide } from './pairs';

  interface Props {
    session: Session;
    file: string;
    onclose: () => void;
  }

  let { session, file, onclose }: Props = $props();

  let diff = $state<FileDiff | null>(null);
  let error = $state('');

  const rows = $derived(diff && layout.diffMode === 'split' ? sideBySide(diff.lines) : []);

  const language = $derived(languageOf(file));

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

{#snippet code(text: string)}{#each tokenize(text, language) as token, t (t)}{#if token.kind}<span class="s-{token.kind}">{token.text}</span>{:else}{token.text}{/if}{/each}{/snippet}

<section aria-label="Changes in {file}">
  <header>
    <span class="path" title={file}>&lrm;{file}</span>
    {#if diff}
      <span class="added">+{diff.added}</span>
      <span class="removed">−{diff.removed}</span>
    {/if}
    <div class="modes" role="group" aria-label="Layout">
      <button aria-pressed={layout.diffMode === 'unified'} onclick={() => (layout.diffMode = 'unified')}>Unified</button>
      <button aria-pressed={layout.diffMode === 'split'} onclick={() => (layout.diffMode = 'split')}>Side by side</button>
    </div>
    <div class="modes">
      <button onclick={() => openInEditor(layout.editor, session, file).catch((e) => (error = String(e)))}>
        Open in {EDITORS[layout.editor]}
      </button>
      <Dropdown
        small
        caretOnly
        label="Open in another editor"
        options={EDITOR_OPTIONS}
        onchange={(editor) => {
          layout.editor = editor;
          openInEditor(editor, session, file).catch((e) => (error = String(e)));
        }}
      />
    </div>
    <button class="close" aria-label="Close file preview" title="Close file preview" onclick={onclose}>×</button>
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
    {:else if layout.diffMode === 'split'}
      <table class="split">
        <caption class="sr-only">Before on the left, after on the right</caption>
        <!-- With a fixed layout the first row sets the widths, and that row is a full-width hunk header. -->
        <colgroup><col class="n" /><col /><col class="n" /><col /></colgroup>
        <tbody>
          {#each rows as row, i (i)}
            {#if 'hunk' in row}
              <tr class="hunk"><td colspan="4">{row.hunk}</td></tr>
            {:else}
              <tr>
                <td class="num {row.left?.kind ?? 'gap'}">{row.left?.old ?? ''}</td>
                <td class="code {row.left?.kind ?? 'gap'}">{@render code(row.left?.text ?? '')}</td>
                <td class="num {row.right?.kind ?? 'gap'}">{row.right?.new ?? ''}</td>
                <td class="code {row.right?.kind ?? 'gap'}">{@render code(row.right?.text ?? '')}</td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
      {#if diff.truncated}<p class="note">Only the first part of this diff is shown.</p>{/if}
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
                <td class="code">{@render code(line.text)}</td>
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

  header .added {
    color: var(--success-text);
  }

  header .removed {
    color: var(--danger-text);
  }

  .modes {
    display: flex;
    gap: 1px;
    padding: 2px;
    border-radius: 6px;
    background: var(--surface-3);
    font-family: var(--font-ui);
  }

  .modes button {
    height: 22px;
    padding: 0 8px;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: var(--text-2);
    font-size: 12px;
  }

  .modes button[aria-pressed='true'] {
    background: var(--surface-0);
    color: var(--text-1);
  }

  .close {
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

  .close:hover {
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

  .added td,
  td.added {
    background: var(--success-subtle);
  }

  .removed td,
  td.removed {
    background: var(--danger-subtle);
  }

  td.gap {
    background: var(--surface-1);
  }

  .split {
    table-layout: fixed;
    width: 100%;
  }

  .split col.n {
    width: 46px;
  }

  .split .num {
    width: auto;
    vertical-align: top;
  }

  .split .code {
    padding-left: 4px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .split td:nth-child(3) {
    border-left: 1px solid var(--border-subtle);
  }

  .s-kw,
  .s-num {
    color: var(--syn-kw);
  }

  .s-str {
    color: var(--syn-str);
  }

  .s-fn {
    color: var(--syn-fn);
  }

  .s-com {
    color: var(--syn-com);
    font-style: italic;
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
