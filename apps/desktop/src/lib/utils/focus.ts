/**
 * Puts the cursor in a field as soon as it appears. The `autofocus` attribute is not enough for a field
 * that shows up in answer to a click: the clicked button takes focus back a moment later.
 */
export function focusWhenShown(node: HTMLElement) {
  const timer = setTimeout(() => node.focus());
  return { destroy: () => clearTimeout(timer) };
}
