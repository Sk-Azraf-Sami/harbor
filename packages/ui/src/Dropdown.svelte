<script lang="ts" generics="T">
  import { tick } from 'svelte';

  import { moveCursor, place, type Placement } from './listbox';

  interface Item {
    value: T;
    label: string;
    /** Items sharing a group get one small heading above the first of them. */
    group?: string;
  }

  interface Props {
    options: Item[];
    /** The chosen value. Leave out, and give `text`, for a menu of actions that has no current choice. */
    value?: T;
    /** Fixed button text for a menu of actions. */
    text?: string;
    /** What the control is for, read out by screen readers and shown as a tooltip. */
    label: string;
    id?: string;
    small?: boolean;
    /** Fill the width of the place it sits in, as a form field does. */
    wide?: boolean;
    /** Only a small arrow, for the second half of a split button. */
    caretOnly?: boolean;
    onchange?: (value: T) => void;
  }

  let { options, value = $bindable(), text, label, id, small = false, wide = false, caretOnly = false, onchange }: Props = $props();

  let button: HTMLButtonElement;
  let list = $state<HTMLDivElement>();
  let open = $state(false);
  let cursor = $state(0);
  let spot = $state<Placement | null>(null);

  const isMenu = $derived(text !== undefined || caretOnly);
  const shown = $derived(text ?? options.find((o) => o.value === value)?.label ?? '');

  async function show() {
    cursor = Math.max(0, isMenu ? 0 : options.findIndex((o) => o.value === value));
    spot = null;
    open = true;
    await tick();
    settle();
    // Focus only once the list is shown: a hidden element cannot take it, and the keys would go nowhere.
    await tick();
    list?.focus();
  }

  /** Works out where the list goes; again whenever the window changes size while it is open. */
  function settle() {
    if (!open || !list) return;
    spot = place(
      button.getBoundingClientRect(),
      { width: list.offsetWidth, height: list.scrollHeight },
      { width: window.innerWidth, height: window.innerHeight },
    );
  }

  function hide(refocus = true) {
    open = false;
    if (refocus) button.focus();
  }

  function pick(item: Item) {
    if (!isMenu) value = item.value;
    hide();
    onchange?.(item.value);
  }

  function key(event: KeyboardEvent) {
    const next = moveCursor(cursor, event.key, options.length);
    if (next !== null) cursor = next;
    else if (event.key === 'Enter' || event.key === ' ') pick(options[cursor]);
    else if (event.key === 'Escape' || event.key === 'Tab') hide();
    else return;
    // The keys used here must not also scroll the page or reach a dialog behind the list.
    event.preventDefault();
    event.stopPropagation();
  }

  function outside(event: Event) {
    if (!open || !(event.target instanceof Node)) return;
    if (!list?.contains(event.target) && !button.contains(event.target)) hide(false);
  }

  // The list sits at fixed coordinates, so it closes when something that holds the button scrolls and
  // carries the button away. Scrolling elsewhere, such as terminal output, leaves it open.
  function scrolled(event: Event) {
    if (open && event.target instanceof Node && event.target.contains(button)) hide(false);
  }
</script>

<svelte:window onpointerdown={outside} onresize={settle} onscrollcapture={scrolled} />

<button
  bind:this={button}
  {id}
  type="button"
  class="trigger"
  class:small
  class:wide
  class:caretOnly
  title={label}
  aria-label={label}
  aria-haspopup="listbox"
  aria-expanded={open}
  onclick={() => (open ? hide() : void show())}
  onkeydown={(e) => {
    if (!open && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
      e.preventDefault();
      void show();
    }
  }}
>
  {#if !caretOnly}<span class="text">{shown}</span>{/if}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
</button>

{#if open}
  <div
    bind:this={list}
    class="list"
    role="listbox"
    aria-label={label}
    tabindex="-1"
    style:top="{spot?.top ?? 0}px"
    style:left="{spot?.left ?? 0}px"
    style:min-width="{spot?.minWidth ?? 0}px"
    style:max-height="{spot?.maxHeight ?? 400}px"
    style:visibility={spot ? 'visible' : 'hidden'}
    onkeydown={key}
    onclick={(e) => {
      // Inside a <label> a click that reached the label would press the button again and reopen the list.
      e.preventDefault();
      e.stopPropagation();
    }}
  >
    {#each options as item, i (i)}
      {#if item.group && item.group !== options[i - 1]?.group}<p class="group">{item.group}</p>{/if}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div
        class="item"
        class:on={i === cursor}
        role="option"
        tabindex="-1"
        aria-selected={!isMenu && item.value === value}
        onclick={() => pick(item)}
        onpointermove={() => (cursor = i)}
      >
        <span>{item.label}</span>
        {#if !isMenu && item.value === value}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12l5 5 9-10" /></svg>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .trigger {
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    flex: 0 1 auto;
    min-width: 0;
    max-width: 100%;
    height: 28px;
    padding: 0 6px 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-inset);
    color: var(--text-1);
    font: inherit;
  }

  .trigger:hover {
    border-color: var(--text-3);
  }

  .wide {
    display: flex;
    width: 100%;
  }

  .small {
    height: 24px;
    background: transparent;
    font-size: 12px;
    color: var(--text-2);
  }

  .caretOnly {
    justify-content: center;
    width: 22px;
    padding: 0;
  }

  .text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    width: 13px;
    height: 13px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .list {
    position: fixed;
    z-index: 50;
    padding: 4px;
    overflow-y: auto;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface-2);
    box-shadow: 0 10px 30px rgb(0 0 0 / 35%);
    color: var(--text-1);
    font-size: 13px;
    outline: none;
  }

  .group {
    margin: 0;
    padding: 6px 8px 2px;
    font-size: 11px;
    color: var(--text-3);
  }

  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 5px 8px;
    border-radius: 5px;
    white-space: nowrap;
    cursor: default;
  }

  .item.on {
    background: var(--surface-3);
  }

  .item[aria-selected='true'] {
    color: var(--accent-text);
  }
</style>
