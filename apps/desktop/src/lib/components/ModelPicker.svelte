<script lang="ts">
  import { Dropdown } from '@harbor/ui';

  import { modelChoices, modelProblem } from '../models';
  import { models } from '../stores/models.svelte';
  import { focusWhenShown } from '../utils/focus';

  interface Props {
    /** What goes to Claude Code's `--model`; empty leaves the choice to Claude Code. */
    value: string;
    label: string;
    id?: string;
    wide?: boolean;
    onchange?: (value: string) => void;
  }

  let { value = $bindable(), label, id, wide = false, onchange }: Props = $props();

  const OTHER = '\u0000other';
  let typing = $state(false);
  let draft = $state('');

  const options = $derived([...modelChoices(models.used, value), { value: OTHER, label: 'Another model…' }]);
  const problem = $derived(typing ? modelProblem(draft.trim()) : null);

  function chosen(next: string) {
    if (next === OTHER) {
      typing = true;
      draft = '';
      return;
    }
    typing = false;
    value = next;
    onchange?.(next);
  }

  function typed() {
    const id = draft.trim();
    if (!id || modelProblem(id)) return;
    typing = false;
    value = id;
    onchange?.(id);
  }
</script>

<div class="picker" class:wide>
  <Dropdown {id} {wide} {label} value={typing ? OTHER : value} {options} onchange={chosen} />
  {#if typing}
    <input
      use:focusWhenShown
      aria-label="Model name"
      aria-invalid={problem !== null}
      placeholder="claude-opus-5-5"
      maxlength="80"
      bind:value={draft}
      onchange={typed}
      onkeydown={(e) => e.key === 'Enter' && (e.preventDefault(), typed())}
    />
    {#if problem}<p class="field-error">{problem}</p>{/if}
  {/if}
</div>

<style>
  .picker {
    display: inline-flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .wide {
    display: flex;
  }

  input {
    min-width: 0;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-inset);
    color: var(--text-1);
    font-family: var(--font-mono);
    font-size: 12px;
  }
</style>
