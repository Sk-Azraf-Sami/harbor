/** A CSS font stack: the typed family first when there is one, then the bundled font and a generic fallback. */
export function fontStack(custom: string, fallback: string): string {
  // Only what a font name can hold is kept, so the value cannot carry other CSS along with it.
  const name = custom.replace(/[^\p{L}\p{N} _-]/gu, '').trim();
  return name ? `'${name}', ${fallback}` : fallback;
}

export const UI_FALLBACK = "'Inter Variable', system-ui, sans-serif";
export const MONO_FALLBACK = "'JetBrains Mono Variable', ui-monospace, monospace";
