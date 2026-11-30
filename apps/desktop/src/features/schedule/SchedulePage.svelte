<script lang="ts">
  import type { Schedule } from '@harbor/bindings';

  import { deleteSchedule, listSchedules, saveSchedule } from '../../lib/api/schedules';
  import { repoName } from '../../lib/utils/format';
  import FolderField from '../../lib/components/FolderField.svelte';
  import ModelPicker from '../../lib/components/ModelPicker.svelte';
  import { requiredProblem } from '../../lib/utils/validate';
  import { fromLocalInput, toLocalInput } from './when';

  interface Props {
    folders: string[];
    /** Changes whenever a schedule has just been started, so the list is read again. */
    stamp: number;
  }

  let { folders, stamp }: Props = $props();

  let schedules = $state<Schedule[] | null>(null);
  let error = $state('');

  const HOUR = 3600;
  const blank = () => ({
    name: '',
    cwd: folders[0] ?? '',
    prompt: '',
    model: '',
    when: toLocalInput(Math.floor(Date.now() / 1000) + HOUR),
    daily: false,
  });
  let draft = $state(blank());

  async function reload() {
    try {
      schedules = await listSchedules();
    } catch (e) {
      error = String(e);
    }
  }

  $effect(() => {
    void stamp;
    void reload();
  });

  let tried = $state(false);
  let folderProblem = $state<string | null>(null);

  async function add(event: SubmitEvent) {
    event.preventDefault();
    tried = true;
    const wrong = requiredProblem(draft.name, 'A name', 80) ?? folderProblem ?? requiredProblem(draft.prompt, 'A prompt', 20_000);
    if (wrong) return void (error = wrong);
    const nextUnix = fromLocalInput(draft.when);
    if (nextUnix === null) return void (error = 'Choose a date and time.');
    if (nextUnix * 1000 < Date.now()) return void (error = 'That time has already passed.');
    try {
      await saveSchedule({
        id: 0,
        name: draft.name,
        cwd: draft.cwd,
        prompt: draft.prompt,
        model: draft.model || null,
        nextUnix,
        repeat: draft.daily ? 'daily' : 'once',
        enabled: true,
        lastRunUnix: null,
      });
      error = '';
      draft = blank();
      tried = false;
      await reload();
    } catch (e) {
      error = String(e);
    }
  }

  async function change(action: Promise<unknown>) {
    try {
      await action;
      await reload();
    } catch (e) {
      error = String(e);
    }
  }

  const time = (unix: number) =>
    new Date(unix * 1000).toLocaleString(undefined, { weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
</script>

<div class="page">
  <header>
    <h1>Schedule</h1>
    <p>
      Start a prompt in a project at a set time. It opens in a terminal tab here, so Harbor has to be running; a
      schedule more than an hour late is skipped, not run.
    </p>
  </header>

  {#if error}<p role="alert">{error}</p>{/if}

  <section>
    <h2>Planned</h2>
    {#each schedules ?? [] as schedule (schedule.id)}
      <div class="item" class:off={!schedule.enabled}>
        <div class="text">
          <p class="name">{schedule.name} <span class="soft">in {repoName(schedule.cwd)}</span></p>
          <p class="prompt" title={schedule.prompt}>{schedule.prompt}</p>
          <p class="soft">
            {#if schedule.enabled}{schedule.repeat === 'daily' ? 'Every day, next' : 'Once,'} {time(schedule.nextUnix)}{:else}Off{/if}
            {#if schedule.lastRunUnix} · last started {time(schedule.lastRunUnix)}{/if}
          </p>
        </div>
        {#if schedule.enabled || schedule.nextUnix * 1000 > Date.now()}
          <button onclick={() => change(saveSchedule({ ...schedule, enabled: !schedule.enabled }))}>
            {schedule.enabled ? 'Turn off' : 'Turn on'}
          </button>
        {/if}
        <button onclick={() => change(deleteSchedule(schedule.id))}>Delete</button>
      </div>
    {:else}
      <p class="soft">{schedules ? 'Nothing is planned.' : 'Reading schedules…'}</p>
    {/each}
  </section>

  <section>
    <h2>Add a schedule</h2>
    <form onsubmit={add}>
      <label>Name <input required maxlength="80" placeholder="Morning review" bind:value={draft.name} /></label>
      <div class="stack">
        <label for="sched-folder">Project folder</label>
        <FolderField id="sched-folder" suggestions={folders} bind:value={draft.cwd} bind:problem={folderProblem} />
        {#if folderProblem && (tried || draft.cwd.trim())}<p class="field-error">{folderProblem}</p>{/if}
      </div>
      <label class="wide">
        Prompt
        <textarea required rows="3" placeholder="What should Claude start with?" bind:value={draft.prompt}></textarea>
      </label>
      <label>When <input required type="datetime-local" bind:value={draft.when} /></label>
      <label>
        Model
        <ModelPicker wide label="Model" bind:value={draft.model} />
      </label>
      <label class="check wide"><input type="checkbox" bind:checked={draft.daily} /> Repeat every day at this time</label>
      <div class="wide"><button type="submit" class="primary">Add schedule</button></div>
    </form>
  </section>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 820px;
    padding: 22px 26px 28px;
  }

  h1 {
    margin: 0 0 2px;
    font-size: 18px;
    font-weight: 550;
  }

  header p {
    margin: 0;
    color: var(--text-2);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    border: 1px solid var(--border-subtle);
    border-radius: 10px;
    background: var(--surface-2);
  }

  h2 {
    margin: 0;
    font-size: inherit;
    font-weight: 550;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--border-subtle);
  }

  .item.off .text {
    opacity: 0.6;
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  .text p {
    margin: 0;
  }

  .name {
    font-weight: 500;
  }

  .prompt {
    overflow: hidden;
    color: var(--text-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .soft {
    margin: 0;
    font-size: 12px;
    font-weight: 400;
    color: var(--text-3);
  }

  form {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(260px, 100%), 1fr));
    gap: 10px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--text-2);
  }

  .wide {
    grid-column: 1 / -1;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    font-size: 12px;
    color: var(--text-2);
  }

  .check {
    flex-direction: row;
    align-items: center;
    gap: 8px;
  }

  input:not([type='checkbox']),
  textarea {
    min-width: 0;
    padding: 6px 8px;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-inset);
    color: var(--text-1);
    font: inherit;
    font-size: 13px;
  }

  textarea {
    resize: vertical;
  }


  button {
    flex: none;
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
  }

  button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .primary {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 500;
  }

  .primary:hover {
    background: var(--accent-hover);
    color: var(--on-accent);
  }

  [role='alert'] {
    margin: 0;
    color: var(--danger-text);
  }
</style>
