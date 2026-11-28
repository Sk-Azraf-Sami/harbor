<script lang="ts">
  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    /** 1 when dragging right grows the panel, -1 when the panel sits to the right of the handle. */
    direction?: 1 | -1;
    reset: number;
    onchange: (value: number) => void;
  }

  let { label, value, min, max, direction = 1, reset, onchange }: Props = $props();

  const STEP = 16;
  let drag: { x: number; start: number } | null = null;

  const clamp = (n: number) => Math.max(min, Math.min(max, Math.round(n)));

  function down(event: PointerEvent) {
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    drag = { x: event.clientX, start: value };
    event.preventDefault();
  }

  function move(event: PointerEvent) {
    if (drag) onchange(clamp(drag.start + direction * (event.clientX - drag.x)));
  }

  function key(event: KeyboardEvent) {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    onchange(clamp(value + direction * (event.key === 'ArrowRight' ? STEP : -STEP)));
  }
</script>

<!-- A focusable separator is an interactive widget, which the linter cannot tell from a plain divider. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="splitter"
  role="separator"
  aria-orientation="vertical"
  aria-label={label}
  aria-valuenow={value}
  aria-valuemin={min}
  aria-valuemax={max}
  tabindex="0"
  title="Drag to resize. Double-click to reset."
  onpointerdown={down}
  onpointermove={move}
  onpointerup={() => (drag = null)}
  onpointercancel={() => (drag = null)}
  ondblclick={() => onchange(reset)}
  onkeydown={key}
></div>

<style>
  .splitter {
    position: relative;
    z-index: 2;
    flex: none;
    width: 9px;
    margin: 0 -4px;
    cursor: col-resize;
    touch-action: none;
  }

  .splitter::after {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: 4px;
    width: 1px;
    background: var(--border-subtle);
  }

  .splitter:hover::after,
  .splitter:focus-visible::after {
    left: 3px;
    width: 3px;
    background: var(--accent);
  }

  .splitter:focus-visible {
    outline: none;
  }
</style>
