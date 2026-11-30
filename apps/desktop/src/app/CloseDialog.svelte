<script lang="ts">
  interface Props {
    /** Terminals that will be stopped if the window closes. */
    running: number;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { running, onconfirm, oncancel }: Props = $props();

  let dialog: HTMLDialogElement;

  // showModal gives a focus trap and Escape to cancel with no extra code.
  $effect(() => dialog.showModal());
</script>

<dialog bind:this={dialog} onclose={oncancel} aria-labelledby="close-title">
  <h2 id="close-title">Close Harbor?</h2>
  <p>
    {#if running > 0}
      {running === 1 ? 'One terminal is' : `${running} terminals are`} running and will be stopped. The sessions
      themselves are saved and can be resumed later.
    {:else}
      Nothing is running. Your sessions stay as they are.
    {/if}
  </p>
  <div class="actions">
    <button type="button" onclick={() => dialog.close()}>Cancel</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button type="button" class="primary" autofocus onclick={onconfirm}>Close Harbor</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(420px, calc(100vw - 32px));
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
    margin: 0 0 16px;
    color: var(--text-2);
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

  .primary:hover {
    background: var(--accent-hover);
  }
</style>
