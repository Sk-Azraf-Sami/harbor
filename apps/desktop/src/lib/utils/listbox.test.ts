import { moveCursor, place } from '@harbor/ui/listbox';
import { describe, expect, it } from 'vitest';

describe('moveCursor', () => {
  it('wraps at both ends and jumps with Home and End', () => {
    expect(moveCursor(2, 'ArrowDown', 3)).toBe(0);
    expect(moveCursor(0, 'ArrowUp', 3)).toBe(2);
    expect(moveCursor(1, 'Home', 3)).toBe(0);
    expect(moveCursor(1, 'End', 3)).toBe(2);
  });

  it('ignores other keys and empty lists', () => {
    expect(moveCursor(1, 'a', 3)).toBeNull();
    expect(moveCursor(0, 'ArrowDown', 0)).toBeNull();
  });
});

describe('place', () => {
  const view = { width: 1000, height: 600 };

  it('opens under the button when there is room', () => {
    const spot = place({ top: 100, bottom: 128, left: 50, right: 150, width: 100 }, { width: 160, height: 200 }, view);
    expect(spot).toMatchObject({ top: 132, left: 50, minWidth: 100 });
  });

  it('opens above a button near the bottom', () => {
    const spot = place({ top: 540, bottom: 568, left: 50, right: 150, width: 100 }, { width: 160, height: 200 }, view);
    expect(spot.top).toBe(540 - 4 - 200);
  });

  it('stays inside the right edge', () => {
    const spot = place({ top: 100, bottom: 128, left: 950, right: 990, width: 40 }, { width: 200, height: 100 }, view);
    expect(spot.left).toBe(1000 - 200 - 8);
  });
});
