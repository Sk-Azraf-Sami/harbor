<script lang="ts">
  import { type Command, filterCommands } from './commands';

  interface Props {
    commands: Command[];
    onclose: () => void;
  }

  let { commands, onclose }: Props = $props();

  let dialog: HTMLDialogElement;
  let query = $state('');
  let index = $state(0);

  const shown = $derived(filterCommands(commands, query));

  $effect(() => dialog.showModal());

  // Typing changes the list, so the highlight goes back to the top.
  $effect(() => {
    void query;
    index = 0;
  });

  function run(command: Command | undefined) {
    if (!command) return;
    dialog.close();
    command.run();
  }

  function key(event: KeyboardEvent) {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      index = (index + step + shown.length) % Math.max(1, shown.length);
      document.getElementById(`palette-${index}`)?.scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'Enter') {
      event.preventDefault();
      run(shown[index]);
    }
  }
</script>

<dialog bind:this={dialog} onclose={onclose} aria-label="Command palette">
  <input
    type="text"
    role="combobox"
    aria-label="Search sessions, actions and themes"
    aria-expanded="true"
    aria-controls="palette-list"
    aria-activedescendant={shown.length ? `palette-${index}` : undefined}
    placeholder="Search sessions, actions, themes"
    autocomplete="off"
    bind:value={query}
    onkeydown={key}
  />
  <ul id="palette-list" role="listbox">
    {#each shown as command, i (command.id)}
      {#if i === 0 || shown[i - 1].group !== command.group}<li class="group" role="presentation">{command.group}</li>{/if}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li id="palette-{i}" role="option" aria-selected={i === index} onclick={() => run(command)} onpointermove={() => (index = i)}>
        <span class="label">{command.label}</span>
        {#if command.hint}<span class="hint">{command.hint}</span>{/if}
      </li>
    {:else}
      <li class="none" role="presentation">Nothing matches.</li>
    {/each}
  </ul>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 32px));
    margin-top: 12vh;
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

  input {
    width: 100%;
    height: 44px;
    padding: 0 14px;
    border: 0;
    border-bottom: 1px solid var(--border-subtle);
    background: transparent;
    color: var(--text-1);
    font: inherit;
    font-size: 14px;
    outline: none;
  }

  ul {
    max-height: 360px;
    margin: 0;
    padding: 6px;
    overflow-y: auto;
    list-style: none;
  }

  li[role='option'] {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 30px;
    padding: 0 9px;
    border-radius: 6px;
    cursor: pointer;
  }

  li[aria-selected='true'] {
    background: var(--surface-3);
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hint {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-3);
  }

  .group {
    padding: 8px 9px 3px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-3);
  }

  .none {
    padding: 20px;
    text-align: center;
    color: var(--text-3);
  }
</style>
