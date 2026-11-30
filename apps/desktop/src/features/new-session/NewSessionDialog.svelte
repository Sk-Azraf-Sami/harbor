<script lang="ts">
  import { untrack } from 'svelte';

  import type { Folder } from '@harbor/bindings';
  import { Dropdown } from '@harbor/ui';

  import { settings } from '../../lib/stores/settings.svelte';
  import FolderField from '../../lib/components/FolderField.svelte';
  import ModelPicker from '../../lib/components/ModelPicker.svelte';
  import { type Draft, type NewSessionForm, preview, problems, toForm } from './form';

  interface Props {
    folders: string[];
    initialFolder: string | null;
    /** Harbor's own folders, and the one being looked at when the dialog opened. */
    groups: Folder[];
    initialGroup: number | null;
    oncreate: (form: NewSessionForm) => void;
    onclose: () => void;
  }

  let { folders, initialFolder, groups, initialGroup, oncreate, onclose }: Props = $props();

  let dialog: HTMLDialogElement;
  let draft = $state<Draft>({
    // Only the starting value is wanted; the field must not jump when the list behind the dialog refreshes.
    cwd: untrack(() => initialFolder ?? folders[0] ?? ''),
    model: '',
    prompt: '',
    addDirs: '',
    worktree: false,
    branch: '',
    folderId: untrack(() => initialGroup),
  });
  let template = $state('');

  // A project's saved defaults fill the fields that are still untouched.
  $effect(() => {
    const saved = settings.projects[draft.cwd.trim()];
    if (!saved) return;
    untrack(() => {
      if (!draft.model) draft.model = saved.model;
      if (!draft.addDirs) draft.addDirs = saved.addDirs;
    });
  });

  // A template left without a name or a prompt in Settings is not offered.
  const usable = $derived(settings.templates.filter((t) => t.name.trim() && t.prompt.trim()));

  function useTemplate() {
    const chosen = settings.templates.find((t) => t.id === template);
    if (!chosen) return;
    draft.prompt = chosen.prompt;
    draft.model = chosen.model;
  }
  let tried = $state(false);
  // Set by the folder field once it has looked on disk.
  let folderProblem = $state<string | null>(null);
  let folderIsGit = $state(false);

  const wrong = $derived.by(() => {
    const found = problems(draft);
    if (!found.cwd && folderProblem) found.cwd = folderProblem;
    if (!found.branch && draft.worktree && !found.cwd && !folderIsGit) found.branch = 'A worktree needs a git repository; this folder is not one.';
    return found;
  });
  const issue = $derived(Object.values(wrong)[0] ?? null);
  const isHome = $derived(/^\/(home|Users)\/[^/]+\/?$/.test(draft.cwd.trim()));

  // showModal gives a focus trap, Escape to close and an inert page behind, with no extra code.
  $effect(() => dialog.showModal());

  function submit(event: SubmitEvent) {
    event.preventDefault();
    tried = true;
    if (!issue) oncreate(toForm(draft));
  }
</script>

<dialog bind:this={dialog} onclose={onclose} aria-labelledby="new-session-title">
  <form onsubmit={submit}>
    <h2 id="new-session-title">New session</h2>

    <label for="ns-folder">Project folder</label>
    <FolderField id="ns-folder" suggestions={folders} bind:value={draft.cwd} bind:problem={folderProblem} bind:isGit={folderIsGit} />
    {#if wrong.cwd && (tried || draft.cwd.trim())}<p class="field-error">{wrong.cwd}</p>{/if}
    <p class="help">Claude works inside this folder and loads its CLAUDE.md and settings. It cannot be changed later.</p>
    {#if isHome}<p class="warn">This is your home folder. Claude would get every file in it as its workspace.</p>{/if}

    {#if usable.length || groups.length}
      <div class="pair">
        {#if usable.length}
          <div>
            <label for="ns-template">Template <span class="soft">(optional)</span></label>
            <Dropdown
              id="ns-template"
              wide
              label="Template"
              bind:value={template}
              options={[{ value: '', label: 'None' }, ...usable.map((t) => ({ value: t.id, label: t.name }))]}
              onchange={useTemplate}
            />
          </div>
        {/if}
        {#if groups.length}
          <div>
            <label for="ns-group">Put in folder <span class="soft">(optional)</span></label>
            <Dropdown
              id="ns-group"
              wide
              label="Put in folder"
              bind:value={draft.folderId}
              options={[{ value: null, label: 'No folder' }, ...groups.map((g) => ({ value: g.id as number | null, label: g.name }))]}
            />
          </div>
        {/if}
      </div>
    {/if}

    <div class="pair">
      <div>
        <label for="ns-model">Model</label>
        <ModelPicker id="ns-model" wide label="Model" bind:value={draft.model} />
      </div>
      <div>
        <label for="ns-dirs">Extra folders <span class="soft">(optional)</span></label>
        <input
          id="ns-dirs"
          class="mono"
          aria-invalid={wrong.addDirs !== undefined}
          bind:value={draft.addDirs}
          placeholder="../shared-types"
        />
        {#if wrong.addDirs}<p class="field-error">{wrong.addDirs}</p>{/if}
      </div>
    </div>

    <label for="ns-prompt">Starting prompt <span class="soft">(optional)</span></label>
    <textarea id="ns-prompt" rows="2" bind:value={draft.prompt} placeholder="What should Claude start with?"></textarea>

    <label class="check"><input type="checkbox" bind:checked={draft.worktree} /> Work in a new git worktree</label>
    {#if draft.worktree}
      <label for="ns-branch">New branch name</label>
      <input
        id="ns-branch"
        class="mono"
        aria-invalid={wrong.branch !== undefined && (tried || draft.branch !== '')}
        bind:value={draft.branch}
        placeholder="feat/new-task"
      />
      {#if wrong.branch && (tried || draft.branch)}<p class="field-error">{wrong.branch}</p>{/if}
    {/if}

    <p class="label">Harbor will run</p>
    <pre>{preview(draft)}</pre>

    {#if wrong.prompt}<p class="field-error">{wrong.prompt}</p>{/if}
    {#if tried && issue}<p role="alert">Fix the marked fields first.</p>{/if}

    <div class="actions">
      <button type="button" onclick={() => dialog.close()}>Cancel</button>
      <button type="submit" class="primary">Create session</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(580px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--text-1);
    box-shadow: 0 20px 56px rgb(0 0 0 / 38%);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 45%);
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 18px;
    overflow-y: auto;
  }

  h2 {
    margin: 0 0 6px;
    font-size: 15px;
    font-weight: 550;
  }

  label,
  .label {
    margin: 8px 0 0;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-2);
  }

  .soft {
    font-weight: 400;
    color: var(--text-3);
  }

  input:not([type='checkbox']),
  textarea {
    width: 100%;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-0);
    color: var(--text-1);
    font: inherit;
  }

  input:not([type='checkbox']) {
    height: 30px;
  }

  textarea {
    padding: 7px 9px;
    line-height: 1.5;
    resize: vertical;
  }

  .mono {
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(200px, 100%), 1fr));
    gap: 0 12px;
  }

  .pair > div {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-1);
    font-size: inherit;
  }

  .check input {
    margin: 0;
    accent-color: var(--accent);
  }

  .help,
  .warn {
    margin: 0;
    font-size: 12px;
    color: var(--text-3);
  }

  .warn {
    color: var(--warning-text);
  }

  pre {
    margin: 0;
    padding: 9px 11px;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-inset);
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.6;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  [role='alert'] {
    margin: 4px 0 0;
    color: var(--danger-text);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 10px;
  }

  button {
    height: 28px;
    padding: 0 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--text-1);
    font-weight: 500;
  }

  button:hover {
    background: var(--surface-3);
  }

  .primary {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }

  .primary:hover {
    background: var(--accent-hover);
  }
</style>
