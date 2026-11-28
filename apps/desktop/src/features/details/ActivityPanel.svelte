<script lang="ts">
  import type { Activity, FileTouch } from '@harbor/bindings';

  interface Props {
    kind: 'prompts' | 'files' | 'commands' | 'tasks';
    activity: Activity | null;
    onprompt: (index: number) => void;
  }

  let { kind, activity, onprompt }: Props = $props();

  let copied = $state(-1);

  const OP: Record<FileTouch['op'], string> = { read: 'Read', edited: 'Edited', written: 'New' };

  async function copy(command: string, index: number) {
    try {
      await navigator.clipboard.writeText(command);
      copied = index;
    } catch {
      copied = -1;
    }
  }
</script>

<section aria-busy={!activity}>
  {#if !activity}
    <p class="note">Reading the transcript…</p>
  {:else if kind === 'prompts'}
    <p class="note">Your prompts, in order. Click one to find it in the transcript.</p>
    {#each activity.prompts as prompt, i (i)}
      <button class="item" onclick={() => onprompt(i)}>
        <span class="n">{i + 1}</span><span class="clamp">{prompt}</span>
      </button>
    {:else}
      <p class="note">No prompts yet.</p>
    {/each}
  {:else if kind === 'files'}
    <p class="note">Files Claude read or changed, according to the transcript.</p>
    {#each activity.files as file (file.path)}
      <div class="file">
        <span class="op {file.op}">{OP[file.op]}</span>
        <!-- The mark keeps a leading slash at the front; right-to-left truncation would move it to the end. -->
        <span class="path" title={file.path}>&lrm;{file.path}</span>
        {#if file.times > 1}<span class="times" title="Times touched">×{file.times}</span>{/if}
      </div>
    {:else}
      <p class="note">No files touched yet.</p>
    {/each}
  {:else if kind === 'tasks'}
    <p class="note">
      Work Claude started in the background: shell commands left running and subagents. The transcript does not say
      whether each has finished.
    </p>
    {#each activity.tasks as task, i (i)}
      <div class="file">
        <span class="op {task.kind === 'agent' ? 'edited' : 'read'}">{task.kind === 'agent' ? 'Agent' : 'Shell'}</span>
        <span class="path start" title={task.label}>{task.label}</span>
      </div>
    {:else}
      <p class="note">Nothing was started in the background.</p>
    {/each}
  {:else}
    <p class="note">Shell commands Claude ran, oldest first.</p>
    {#each activity.commands as command, i (i)}
      <div class="command">
        <code>{command}</code>
        <button class="copy" onclick={() => copy(command, i)}>{copied === i ? 'Copied' : 'Copy'}</button>
      </div>
    {:else}
      <p class="note">No commands run yet.</p>
    {/each}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 14px;
  }

  .note {
    margin: 0 0 4px;
    font-size: 12px;
    color: var(--text-3);
  }

  .item {
    display: flex;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    margin: 0 -8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
  }

  .item:hover {
    background: var(--surface-3);
  }

  .n {
    flex: none;
    width: 1.4em;
    color: var(--text-3);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
  }

  .clamp {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }

  .file {
    display: flex;
    align-items: baseline;
    gap: 8px;
    font-size: 12px;
  }

  .op {
    flex: none;
    width: 44px;
    color: var(--text-3);
  }

  .op.edited {
    color: var(--warning-text);
  }

  .op.written {
    color: var(--success-text);
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-family: var(--font-mono);
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
  }

  /* A command or a description is recognised by how it begins, a path by how it ends. */
  .path.start {
    direction: ltr;
  }

  .times {
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }

  .command {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 6px 6px 6px 8px;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-2);
  }

  code {
    flex: 1;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: 12px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .copy {
    flex: none;
    height: 22px;
    padding: 0 7px;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: var(--text-3);
    font-size: 11.5px;
  }

  .copy:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }
</style>
