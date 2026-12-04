<script lang="ts">
  import themes from '@harbor/tokens/themes.json';

  import type { DataPaths, Folder, PlanSetup } from '@harbor/bindings';

  import { getPlanSetup, setPlanSetup } from '../../lib/api/plan';
  import { getDataPaths } from '../../lib/api/sessions';
  import AskDialog from '../../lib/components/AskDialog.svelte';
  import { plan } from '../../lib/stores/plan.svelte';
  import { shortcutList } from '../../lib/shortcuts';
  import type { Repository } from '../sessions/views';
  import { Dropdown } from '@harbor/ui';

  import { EDITORS, type EditorId, layout } from '../../lib/stores/layout.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import ModelPicker from '../../lib/components/ModelPicker.svelte';
  import { extraFoldersProblem, fontProblem, formatBudget, parseBudget, requiredProblem } from '../../lib/utils/validate';

  const SIZES = [11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24];
  const ZOOMS = [80, 90, 100, 110, 125, 150];
  const DENSITIES: { value: 'comfortable' | 'compact'; label: string }[] = [
    { value: 'comfortable', label: 'Comfortable' },
    { value: 'compact', label: 'Compact' },
  ];
  const EDITOR_OPTIONS = (Object.keys(EDITORS) as EditorId[]).map((id) => ({ value: id, label: EDITORS[id] }));

  let { folders, projects }: { folders: Folder[]; projects: Repository[] } = $props();

  function setKey(id: string, letter: string) {
    if (/^[a-zA-Z]$/.test(letter)) settings.keys[id] = letter.toLowerCase();
  }

  function projectField(cwd: string, field: 'model' | 'addDirs', value: string) {
    const next = { ...(settings.projects[cwd] ?? { model: '', addDirs: '' }), [field]: value };
    if (next.model || next.addDirs.trim()) settings.projects[cwd] = next;
    else delete settings.projects[cwd];
  }

  let paths = $state<DataPaths | null>(null);

  let planSetup = $state<PlanSetup | null>(null);
  let planAsk = $state(false);
  let planError = $state('');

  const readPlanSetup = () =>
    getPlanSetup()
      .then((found) => (planSetup = found))
      .catch((e) => (planError = String(e)));
  $effect(() => void readPlanSetup());

  async function switchPlan(on: boolean) {
    planAsk = false;
    planError = '';
    try {
      await setPlanSetup(on);
    } catch (e) {
      planError = String(e);
    }
    await readPlanSetup();
  }

  // What is wrong with a budget field, by field name, while its text cannot be read as a number.
  let budgetErrors = $state<Record<string, string>>({});

  function setBudget(field: string, text: string, save: (tokens: number) => void) {
    const { tokens, problem } = parseBudget(text);
    if (problem) budgetErrors[field] = problem;
    else {
      delete budgetErrors[field];
      save(tokens);
    }
  }

  const addTemplate = () =>
    settings.templates.push({ id: crypto.randomUUID(), name: 'New template', prompt: '', model: '' });

  $effect(() => {
    getDataPaths()
      .then((found) => (paths = found))
      .catch(() => (paths = null));
  });
</script>

<div class="page">
  <h1>Settings</h1>

  <section aria-labelledby="set-theme">
    <h2 id="set-theme">Theme</h2>
    <div class="themes" role="radiogroup" aria-labelledby="set-theme">
      {#each themes as theme (theme.id)}
        <button role="radio" aria-checked={layout.theme === theme.id} onclick={() => (layout.theme = theme.id)}>
          <!-- Each card wears its own theme class, so the swatch is drawn from that theme's real tokens. -->
          <span class="swatch th-{theme.id}" aria-hidden="true">
            <span class="bar"></span><span class="line"></span><span class="line short"></span>
          </span>
          <span class="name">{theme.name}</span>
          <span class="mode">{theme.mode === 'light' ? 'Light' : 'Dark'}</span>
        </button>
      {/each}
    </div>
  </section>

  <section aria-labelledby="set-look">
    <h2 id="set-look">Text and spacing</h2>
    <p class="note">Type the name of any font installed on this computer. Leave empty for the built-in one.</p>
    <label class="row">
      <span>Interface font</span>
      <input list="set-ui-fonts" placeholder="Inter" maxlength="60" aria-invalid={fontProblem(layout.uiFont) !== null} bind:value={layout.uiFont} />
    </label>
    {#if fontProblem(layout.uiFont)}<p class="field-error right">{fontProblem(layout.uiFont)}</p>{/if}
    <label class="row">
      <span>Terminal and code font</span>
      <input
        list="set-mono-fonts"
        placeholder="JetBrains Mono"
        maxlength="60"
        aria-invalid={fontProblem(layout.monoFont) !== null}
        bind:value={layout.monoFont}
      />
    </label>
    {#if fontProblem(layout.monoFont)}<p class="field-error right">{fontProblem(layout.monoFont)}</p>{/if}
    <datalist id="set-ui-fonts">
      {#each ['Ubuntu', 'Cantarell', 'Noto Sans', 'IBM Plex Sans', 'system-ui'] as font (font)}<option value={font}></option>{/each}
    </datalist>
    <datalist id="set-mono-fonts">
      {#each ['Ubuntu Mono', 'Fira Code', 'IBM Plex Mono', 'DejaVu Sans Mono', 'monospace'] as font (font)}<option value={font}
        ></option>{/each}
    </datalist>
    <label class="row">
      <span>Zoom</span>
      <Dropdown label="Zoom" bind:value={layout.zoom} options={ZOOMS.map((z) => ({ value: z, label: `${z}%` }))} />
    </label>
    <label class="row">
      <span>Spacing</span>
      <Dropdown label="Spacing" bind:value={layout.density} options={DENSITIES} />
    </label>
  </section>

  <section aria-labelledby="set-term">
    <h2 id="set-term">Terminal</h2>
    <label class="row">
      <span>Text size</span>
      <Dropdown
        label="Terminal text size"
        bind:value={layout.terminalFontSize}
        options={SIZES.map((size) => ({ value: size, label: `${size} px` }))}
      />
    </label>
  </section>

  <section aria-labelledby="set-editor">
    <h2 id="set-editor">Editor</h2>
    <label class="row">
      <span>Open folders and files in</span>
      <Dropdown label="Editor" bind:value={layout.editor} options={EDITOR_OPTIONS} />
    </label>
  </section>

  <section aria-labelledby="set-plan">
    <h2 id="set-plan">Real plan limits</h2>
    <p class="note">
      Claude Code tells its status line how much of your plan's 5-hour and weekly limits you have used, when they
      reset, and the true size of each session's context window. Turning this on puts Harbor in front of your status
      line: it saves those figures on this computer and then runs your own status line exactly as before. This is the
      one place Harbor changes Claude Code's settings, and turning it off puts them back.
    </p>
    {#if planSetup}
      <label class="row">
        <span>Show real plan limits and context</span>
        <input type="checkbox" checked={planSetup.enabled} onclick={(e) => (e.preventDefault(), (planAsk = true))} />
      </label>
      <p class="note">
        {#if planSetup.enabled && plan.status.windows.length}
          Working: last figures arrived from Claude Code.
        {:else if planSetup.enabled}
          On. Figures arrive after the next reply in any session. They are sent only on Pro, Max and Ultra plans.
        {:else}
          Off. Budgets below are Harbor's own token counts.
        {/if}
      </p>
    {/if}
    {#if planError}<p class="field-error">{planError}</p>{/if}
  </section>

  {#if planAsk && planSetup}
    <AskDialog
      title={planSetup.enabled ? 'Put your status line back?' : 'Change the status line in Claude Code’s settings?'}
      body={planSetup.enabled
        ? `Harbor will restore the status line it replaced in ${planSetup.settingsFile}. Plan limits and measured context will stop updating.`
        : `In ${planSetup.settingsFile} the status line command ${planSetup.current ? `“${planSetup.current}”` : '(none yet)'} becomes “${planSetup.proposed}”. A copy of the file is kept beside it as settings.json.harbor-backup.`}
      confirm={planSetup.enabled ? 'Put it back' : 'Change it'}
      onconfirm={() => void switchPlan(!planSetup?.enabled)}
      oncancel={() => (planAsk = false)}
    />
  {/if}

  <section aria-labelledby="set-budgets">
    <h2 id="set-budgets">Budgets</h2>
    <p class="note">
      How many new tokens you are comfortable with in each window. These are Harbor's own counts, not your plan's
      limits, which Harbor cannot read; run /usage in a session for those. Type a number of tokens, with <code>k</code> for thousands or
      <code>M</code> for millions: <code>500k</code>, <code>2.5M</code>, <code>750000</code>. Leave empty for no budget.
      Harbor only warns, in the status bar and on the usage page; it never stops a session.
    </p>
    {#snippet budget(field: string, name: string, tokens: number, save: (tokens: number) => void)}
      <label class="row">
        <span>{name}</span>
        <span class="control">
          <input
            class="num"
            placeholder="none"
            aria-invalid={budgetErrors[field] !== undefined}
            value={formatBudget(tokens)}
            onchange={(e) => setBudget(field, e.currentTarget.value, save)}
          />
          <span class="unit">tokens</span>
        </span>
      </label>
      {#if budgetErrors[field]}<p class="field-error right">{budgetErrors[field]}</p>{/if}
    {/snippet}
    {@render budget('five', 'Last 5 hours', settings.fiveHourBudget, (tokens) => (settings.fiveHourBudget = tokens))}
    {@render budget('all', 'Today', settings.dailyBudget, (tokens) => (settings.dailyBudget = tokens))}
    {@render budget('week', 'Last 7 days', settings.weekBudget, (tokens) => (settings.weekBudget = tokens))}
    {@render budget('fable', 'Fable, last 7 days', settings.weekFableBudget, (tokens) => (settings.weekFableBudget = tokens))}
    {#each folders as folder (folder.id)}
      {@render budget(
        `folder-${folder.id}`,
        `Folder: ${folder.name}, today`,
        settings.folderBudgets[folder.id] ?? 0,
        (tokens) => (settings.folderBudgets[folder.id] = tokens),
      )}
    {/each}
  </section>

  <section aria-labelledby="set-projects">
    <h2 id="set-projects">Project defaults</h2>
    <p class="note">What the New session dialog starts with for each project folder.</p>
    {#each projects as project (project.cwd)}
      <div class="row" title={project.cwd}>
        <span>{project.name}</span>
        <span class="fields">
          <ModelPicker
            label="Model for {project.name}"
            value={settings.projects[project.cwd]?.model ?? ''}
            onchange={(model) => projectField(project.cwd, 'model', model)}
          />
          <input
            aria-label="Extra folders for {project.name}"
            placeholder="Extra folders, e.g. ../shared"
            aria-invalid={extraFoldersProblem(settings.projects[project.cwd]?.addDirs ?? '') !== null}
            title={extraFoldersProblem(settings.projects[project.cwd]?.addDirs ?? '') ?? 'Paths separated by spaces or commas'}
            value={settings.projects[project.cwd]?.addDirs ?? ''}
            onchange={(e) => projectField(project.cwd, 'addDirs', e.currentTarget.value)}
          />
        </span>
      </div>
    {:else}
      <p class="note">No projects yet.</p>
    {/each}
  </section>

  <section aria-labelledby="set-start">
    <h2 id="set-start">Opening and closing</h2>
    <label class="row">
      <span>Reopen the tabs from last time</span>
      <input type="checkbox" bind:checked={settings.restoreTabs} />
    </label>
    <label class="row">
      <span>Ask before closing Harbor</span>
      <input type="checkbox" bind:checked={settings.confirmClose} />
    </label>
  </section>

  <section aria-labelledby="set-live">
    <h2 id="set-live">Live status</h2>
    <p class="note">
      Shows which sessions are working, need you, or have finished, in any terminal. It needs Harbor's plugin for
      Claude Code, which you install yourself; Harbor never changes Claude Code's settings. The plugin reads no
      prompts or file contents and sends nothing over the network. Run these two lines inside Claude Code:
    </p>
    <pre>/plugin marketplace add Sk-Azraf-Sami/harbor
/plugin install harbor-live@harbor</pre>
    <p class="note">
      {Object.keys(live.bySession).length
        ? 'The plugin is working: sessions are reporting.'
        : 'Nothing has reported yet. After installing, send a prompt in any session.'}
    </p>
    <label class="row">
      <span>Notify me when a session finishes or needs me (works without the plugin for sessions run in Harbor)</span>
      <input type="checkbox" bind:checked={settings.notify} />
    </label>
  </section>

  <section aria-labelledby="set-auto">
    <h2 id="set-auto">Automations</h2>
    <p class="note">
      Shell commands of your own, run when you resume a session here and when its terminal ends. Each gets
      <code>HARBOR_EVENT</code>, <code>HARBOR_SESSION_ID</code> and <code>HARBOR_CWD</code>, and starts in the session's
      folder. Leave empty for none.
    </p>
    <label class="row">
      <span>When a session starts</span>
      <input class="command" placeholder="notify-send 'Session started'" bind:value={settings.automations.onStart} />
    </label>
    <label class="row">
      <span>When a session ends</span>
      <input class="command" placeholder="notify-send 'Session ended'" bind:value={settings.automations.onEnd} />
    </label>
  </section>

  <section aria-labelledby="set-scripts">
    <h2 id="set-scripts">Scripts</h2>
    <p class="note">
      Executable files in the folder below appear in the command palette as “Run script: name”, and get the same
      three values for the open session.
    </p>
    {#if paths}<p class="path left">{paths.scripts}</p>{/if}
  </section>

  <section aria-labelledby="set-templates">
    <h2 id="set-templates">Templates</h2>
    <p class="note">Starting prompts offered in the New session dialog.</p>
    {#each settings.templates as template, i (template.id)}
      <div class="template">
        <input
          aria-label="Template name"
          placeholder="Name"
          maxlength="60"
          aria-invalid={requiredProblem(template.name, 'A name', 60) !== null}
          bind:value={template.name}
        />
        <ModelPicker label="Model for {template.name}" bind:value={template.model} />
        <button onclick={() => settings.templates.splice(i, 1)}>Remove</button>
        <textarea aria-label="Prompt for {template.name}" rows="2" placeholder="Prompt" bind:value={template.prompt}
        ></textarea>
      </div>
    {/each}
    <div><button onclick={addTemplate}>Add template</button></div>
  </section>

  <section aria-labelledby="set-keys">
    <h2 id="set-keys">Keyboard</h2>
    <p class="note">Every shortcut uses Ctrl+Shift or Alt, so plain Ctrl keys always reach the terminal.</p>
    <dl>
      {#each shortcutList(settings.keys) as shortcut (shortcut.id)}
        <div class="row">
          <dt>{shortcut.name}</dt>
          <dd>
            {#if shortcut.letter}
              <kbd>Ctrl+Shift+</kbd>
              <!-- Pressing a letter replaces the one shown; a letter already in use is refused and the old one stays. -->
              <input
                class="key"
                aria-label="Letter for {shortcut.name}"
                maxlength="1"
                value={shortcut.letter}
                readonly
                onkeydown={(e) => {
                  // The key itself is read, not what lands in the box, so it works wherever the cursor is.
                  if (e.ctrlKey || e.altKey || e.metaKey || !/^[a-zA-Z]$/.test(e.key)) return;
                  e.preventDefault();
                  setKey(shortcut.id, e.key);
                }}
              />
            {:else}
              <kbd>{shortcut.keys}</kbd>
            {/if}
          </dd>
        </div>
      {/each}
    </dl>
    {#if Object.keys(settings.keys).length}
      <div><button onclick={() => (settings.keys = {})}>Reset to the built-in letters</button></div>
    {/if}
  </section>

  <section aria-labelledby="set-data">
    <h2 id="set-data">Data and privacy</h2>
    <ul>
      <li>
        Harbor only reads Claude Code's session files and never changes them. The one exception is Delete, which you
        start yourself and which moves a session to the trash.
      </li>
      <li>
        Harbor leaves Claude Code's settings alone, unless you turn on Real plan limits above, which wraps the status
        line and is undone by turning it off.
      </li>
      <li>Nothing leaves this computer. Harbor makes no network requests of its own.</li>
      <li>Pins and other marks you add are kept in Harbor's own database, separate from Claude Code.</li>
    </ul>
    {#if paths}
      <dl>
        <div class="row"><dt>Session files (read-only)</dt><dd class="path">{paths.sessions}</dd></div>
        <div class="row"><dt>Harbor database</dt><dd class="path">{paths.database}</dd></div>
      </dl>
      {#if !paths.database_saved}
        <p role="alert">The database could not be opened, so pins will be forgotten when Harbor closes.</p>
      {/if}
    {/if}
  </section>
</div>

<style>
  /* Two columns when the window is wide enough, so the right half is not left empty. */
  .page {
    max-width: 1500px;
    padding: 22px 26px 28px;
    columns: 2 560px;
    column-gap: 14px;
  }

  .page > :global(*) {
    margin-bottom: 14px;
    break-inside: avoid;
  }

  h1,
  section:first-of-type {
    column-span: all;
  }

  h1 {
    margin: 0 0 2px;
    font-size: 18px;
    font-weight: 550;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    border: 1px solid var(--border-subtle);
    border-radius: 10px;
    background: var(--surface-2);
    /* A column is only as wide as it is; nothing inside may spill into the next one. */
    min-width: 0;
    overflow: hidden;
  }

  h2 {
    margin: 0;
    font-size: inherit;
    font-weight: 550;
  }

  .note,
  ul {
    margin: 0;
    color: var(--text-2);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-left: 18px;
  }

  .themes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: 10px;
  }

  .themes button {
    /* The plain buttons further down have a fixed height; a theme card is as tall as its swatch. */
    height: auto;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px 8px;
    padding: 6px 6px 8px;
    border: 1px solid var(--border-subtle);
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  .themes button:hover {
    border-color: var(--border);
  }

  .themes button[aria-checked='true'] {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
    color: var(--text-1);
  }

  .swatch {
    display: flex;
    flex-direction: column;
    gap: 5px;
    grid-column: 1 / -1;
    height: 58px;
    padding: 9px;
    border: 1px solid var(--border-subtle);
    border-radius: 5px;
    background: var(--surface-0);
  }

  .bar {
    width: 34%;
    height: 8px;
    border-radius: 3px;
    background: var(--accent);
  }

  .line {
    width: 80%;
    height: 5px;
    border-radius: 3px;
    background: var(--text-1);
    opacity: 0.85;
  }

  .line.short {
    width: 52%;
    background: var(--text-3);
  }

  .name {
    padding-left: 2px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mode {
    font-size: 11.5px;
    color: var(--text-3);
  }

  dl {
    display: flex;
    flex-direction: column;
    margin: 0;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 16px;
    min-height: 32px;
    min-width: 0;
  }

  .row > span:first-child {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  dl .row + .row {
    border-top: 1px solid var(--border-subtle);
  }

  dt {
    color: var(--text-2);
  }

  dd {
    margin: 0;
    min-width: 0;
  }

  .path {
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
    font-size: 12px;
    text-align: right;
  }

  kbd {
    padding: 2px 6px;
    border: 1px solid var(--border-subtle);
    border-radius: 4px;
    background: var(--surface-inset);
    font-family: var(--font-mono);
    font-size: 11.5px;
  }

  .key {
    width: 30px;
    padding: 2px 0;
    font-family: var(--font-mono);
    font-size: 11.5px;
    text-align: center;
    text-transform: uppercase;
  }

  .fields {
    display: flex;
    flex: 1 1 300px;
    justify-content: flex-end;
    gap: 6px;
    min-width: 0;
  }

  .fields input {
    flex: 1 1 120px;
    max-width: 220px;
  }

  .command {
    flex: 1;
    max-width: 420px;
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .left {
    margin: 0;
    text-align: left;
  }

  code {
    font-family: var(--font-mono);
    font-size: 12px;
  }

  pre {
    margin: 0;
    padding: 8px 10px;
    overflow-x: auto;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-inset);
    font-family: var(--font-mono);
    font-size: 12px;
    user-select: all;
  }

  .control {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .unit {
    font-size: 12px;
    color: var(--text-3);
    white-space: nowrap;
  }

  .right {
    text-align: right;
  }

  .num {
    width: 90px;
    text-align: right;
  }

  .template {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: 6px;
  }

  .template textarea {
    grid-column: 1 / -1;
    resize: vertical;
  }

  input,
  textarea {
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-inset);
    color: var(--text-1);
    font: inherit;
  }

  section button {
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
  }

  section button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }


  [role='alert'] {
    margin: 0;
    color: var(--danger-text);
  }
</style>
