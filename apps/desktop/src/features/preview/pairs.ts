import type { DiffLine } from '@harbor/bindings';

export type Row = { hunk: string } | { left: DiffLine | null; right: DiffLine | null };

/** Lays a unified diff out in two columns: each run of removed lines sits beside the added lines that replaced it. */
export function sideBySide(lines: DiffLine[]): Row[] {
  const rows: Row[] = [];
  let removed: DiffLine[] = [];
  let added: DiffLine[] = [];

  const flush = () => {
    for (let i = 0; i < Math.max(removed.length, added.length); i++) {
      rows.push({ left: removed[i] ?? null, right: added[i] ?? null });
    }
    removed = [];
    added = [];
  };

  for (const line of lines) {
    if (line.kind === 'removed') removed.push(line);
    else if (line.kind === 'added') added.push(line);
    else {
      flush();
      rows.push(line.kind === 'hunk' ? { hunk: line.text } : { left: line, right: line });
    }
  }
  flush();
  return rows;
}
