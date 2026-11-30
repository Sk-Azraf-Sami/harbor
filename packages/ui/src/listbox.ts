/** Where the highlight goes for a key press in an open list of `length` items; null for keys that do not move it. */
export function moveCursor(cursor: number, key: string, length: number): number | null {
  if (length === 0) return null;
  if (key === 'ArrowDown') return (cursor + 1) % length;
  if (key === 'ArrowUp') return (cursor - 1 + length) % length;
  if (key === 'Home') return 0;
  if (key === 'End') return length - 1;
  return null;
}

export interface Placement {
  top: number;
  left: number;
  minWidth: number;
  maxHeight: number;
}

const GAP = 4;
const EDGE = 8;

/** Puts a list under its button, or above it when there is more room there, and keeps it inside the window. */
export function place(
  button: { top: number; bottom: number; left: number; right: number; width: number },
  list: { width: number; height: number },
  view: { width: number; height: number },
): Placement {
  const below = view.height - button.bottom - GAP - EDGE;
  const above = button.top - GAP - EDGE;
  const goesBelow = list.height <= below || below >= above;
  const maxHeight = Math.max(80, goesBelow ? below : above);
  const height = Math.min(list.height, maxHeight);
  const width = Math.max(list.width, button.width);
  return {
    top: goesBelow ? button.bottom + GAP : button.top - GAP - height,
    left: Math.max(EDGE, Math.min(button.left, view.width - width - EDGE)),
    minWidth: button.width,
    maxHeight,
  };
}
