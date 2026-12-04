import { describe, expect, it } from 'vitest';

import { onOutput, QUIET_MS, type Watch, wentQuiet, WORK_MS } from './attention.svelte';

/** Output every 200 ms from `from` for `ms`. */
function stream(from: number, ms: number, start?: Watch): Watch {
  let watch = start;
  for (let t = from; t <= from + ms; t += 200) watch = onOutput(watch, t);
  return watch!;
}

describe('attention', () => {
  it('reports silence after a real stretch of work, once', () => {
    const watch = stream(0, WORK_MS + 1000);
    expect(wentQuiet(watch, watch.lastOutput + QUIET_MS - 1)).toBe(false);
    expect(wentQuiet(watch, watch.lastOutput + QUIET_MS)).toBe(true);
    expect(wentQuiet({ ...watch, told: true }, watch.lastOutput + QUIET_MS * 2)).toBe(false);
  });

  it('ignores a short burst such as typing a line', () => {
    const watch = stream(0, 800);
    expect(wentQuiet(watch, watch.lastOutput + QUIET_MS * 3)).toBe(false);
  });

  it('starts a new stretch after a pause', () => {
    const first = stream(0, WORK_MS + 500);
    const second = stream(first.lastOutput + 10_000, 600, { ...first, told: true });
    expect(second.told).toBe(false);
    expect(second.stretchStart).toBe(first.lastOutput + 10_000);
    expect(wentQuiet(second, second.lastOutput + QUIET_MS)).toBe(false);
  });
});
