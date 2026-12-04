/**
 * Tells when a terminal has gone quiet after a stretch of work, which for Claude Code means it has
 * finished or is waiting for an answer. It needs no plugin: it only watches when output arrives.
 */

/** Output must have kept coming for this long to count as work; typing echoes are shorter. */
export const WORK_MS = 4_000;
/** Silence for this long after work means the terminal is waiting. */
export const QUIET_MS = 6_000;
/** Gaps shorter than this are part of the same stretch of output. */
const GAP_MS = 1_500;

export interface Watch {
  stretchStart: number;
  lastOutput: number;
  /** True once this stretch of work has been reported, so it is reported once. */
  told: boolean;
}

export function onOutput(watch: Watch | undefined, now: number): Watch {
  if (!watch || now - watch.lastOutput > GAP_MS) return { stretchStart: now, lastOutput: now, told: false };
  return { ...watch, lastOutput: now };
}

/** True exactly once per stretch: when work of at least WORK_MS has been followed by QUIET_MS of silence. */
export function wentQuiet(watch: Watch, now: number): boolean {
  return !watch.told && watch.lastOutput - watch.stretchStart >= WORK_MS && now - watch.lastOutput >= QUIET_MS;
}

const watches = new Map<string, Watch>();

/** Tab keys whose terminal went quiet while the user was looking elsewhere. */
export const attention = $state({ waiting: [] as string[] });

export function noteOutput(key: string) {
  watches.set(key, onOutput(watches.get(key), Date.now()));
}

export function forget(key: string) {
  watches.delete(key);
  attention.waiting = attention.waiting.filter((k) => k !== key);
}

/** Called on a timer. Returns the tabs that have just gone quiet. */
export function sweep(now = Date.now()): string[] {
  const quiet: string[] = [];
  for (const [key, watch] of watches) {
    if (!wentQuiet(watch, now)) continue;
    watch.told = true;
    quiet.push(key);
  }
  return quiet;
}
