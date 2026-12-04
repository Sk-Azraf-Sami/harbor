<script lang="ts">
  import { untrack } from 'svelte';

  import { focusWhenShown } from '../utils/focus';

  interface Props {
    title: string;
    body?: string;
    /** When set, the dialog has a text box that starts with this value. */
    value?: string;
    placeholder?: string;
    confirm: string;
    danger?: boolean;
    onconfirm: (value: string) => void;
    oncancel: () => void;
  }

  let { title, body = '', value, placeholder = '', confirm, danger = false, onconfirm, oncancel }: Props = $props();

  let dialog: HTMLDialogElement;
  // Only the starting text is wanted; what is typed afterwards belongs to the dialog.
  let text = $state(untrack(() => value ?? ''));

  // showModal gives a focus trap and Escape to cancel with no extra code.
  $effect(() => dialog.showModal());

  function submit(event: SubmitEvent) {
    event.preventDefault();
    onconfirm(text);
  }
</script>

<dialog bind:this={dialog} onclose={oncancel} aria-labelledby="ask-title">
  <form onsubmit={submit}>
    <h2 id="ask-title">{title}</h2>
    {#if body}<p>{body}</p>{/if}
    {#if value !== undefined}
      <input aria-label={title} {placeholder} maxlength="200" bind:value={text} use:focusWhenShown />
    {/if}
    <div class="actions">
      <button type="button" onclick={() => dialog.close()}>Cancel</button>
      <button type="submit" class="primary" class:danger>{confirm}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(440px, calc(100vw - 32px));
    padding: 18px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--text-1);
    box-shadow: 0 20px 56px rgb(0 0 0 / 38%);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 45%);
  }

  h2 {
    margin: 0 0 6px;
    font-size: 15px;
    font-weight: 550;
  }

  p {
    margin: 0 0 12px;
    color: var(--text-2);
  }

  input {
    width: 100%;
    height: 30px;
    margin-bottom: 14px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-0);
    color: var(--text-1);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  button {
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

  .primary {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 500;
  }

  .primary.danger {
    border-color: var(--danger);
    background: var(--danger);
  }
</style>
