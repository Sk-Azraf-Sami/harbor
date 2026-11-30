<script lang="ts">
  import { canPickFolder, checkFolder, pickFolder } from '../api/client';
  import { folderPathProblem } from '../utils/validate';

  interface Props {
    value: string;
    id: string;
    /** Folders offered while typing, usually the projects that already have sessions. */
    suggestions: string[];
    /** What is wrong with the folder, for the form to show and to block on. Null when it is fine. */
    problem?: string | null;
    /** True once the folder is known to be a git repository. */
    isGit?: boolean;
  }

  let { value = $bindable(), id, suggestions, problem = $bindable(null), isGit = $bindable(false) }: Props = $props();

  const CHECK_DELAY_MS = 250;

  // The path is checked on disk a moment after typing stops, so each keystroke does not ask.
  $effect(() => {
    const path = value.trim();
    const typed = folderPathProblem(path);
    if (typed) {
      problem = typed;
      isGit = false;
      return;
    }
    const timer = setTimeout(async () => {
      const found = await checkFolder(path).catch(() => null);
      if (path !== value.trim() || !found) return;
      problem = !found.exists ? 'That folder does not exist.' : !found.isFolder ? 'That is a file, not a folder.' : null;
      isGit = found.isGit;
    }, CHECK_DELAY_MS);
    return () => clearTimeout(timer);
  });

  async function browse() {
    const picked = await pickFolder(value.trim() || null).catch(() => null);
    if (picked) value = picked;
  }
</script>

<div class="field">
  <input {id} class="mono" list="{id}-list" placeholder="/home/you/project" aria-invalid={problem !== null} bind:value />
  {#if canPickFolder}<button type="button" onclick={browse}>Browse…</button>{/if}
  <datalist id="{id}-list">
    {#each suggestions as folder (folder)}<option value={folder}></option>{/each}
  </datalist>
</div>

<style>
  .field {
    display: flex;
    gap: 6px;
  }

  input {
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-0);
    color: var(--text-1);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  button {
    flex: none;
    height: 30px;
    padding: 0 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--text-1);
  }

  button:hover {
    background: var(--surface-3);
  }
</style>
