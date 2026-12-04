export interface MenuItem {
  label: string;
  run: () => void;
  /** Shown in the warning colour, for things that cannot be taken back with one click. */
  danger?: boolean;
  disabled?: boolean;
  /** Draws a line above this item. */
  divider?: boolean;
  /** Small text on the right, such as the current state. */
  hint?: string;
}

/** The one right-click menu that can be open, and where. */
export const menu = $state({ items: [] as MenuItem[], x: 0, y: 0 });

export function openMenu(event: MouseEvent, items: MenuItem[]) {
  event.preventDefault();
  event.stopPropagation();
  menu.items = items;
  menu.x = event.clientX;
  menu.y = event.clientY;
}

export function closeMenu() {
  menu.items = [];
}
