export type Block =
  | { kind: 'heading'; level: 1 | 2 | 3; text: string }
  | { kind: 'item'; text: string; marker: string }
  | { kind: 'code'; text: string }
  | { kind: 'text'; text: string };

/** Enough Markdown for memory files and transcripts: headings, lists, fenced code and paragraphs. */
export function toBlocks(markdown: string): Block[] {
  const blocks: Block[] = [];
  let code: string[] | null = null;
  let paragraph: string[] = [];

  const flush = () => {
    if (paragraph.length) blocks.push({ kind: 'text', text: paragraph.join(' ') });
    paragraph = [];
  };

  for (const line of markdown.split('\n')) {
    if (line.trimStart().startsWith('```')) {
      if (code) blocks.push({ kind: 'code', text: code.join('\n') });
      else flush();
      code = code ? null : [];
      continue;
    }
    if (code) {
      code.push(line);
      continue;
    }
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    const item = /^\s*([-*]|\d{1,3}[.)])\s+(.*)$/.exec(line);
    if (heading) {
      flush();
      blocks.push({ kind: 'heading', level: Math.min(3, heading[1].length) as 1 | 2 | 3, text: heading[2] });
    } else if (item) {
      flush();
      blocks.push({ kind: 'item', text: item[2], marker: /\d/.test(item[1]) ? item[1] : '•' });
    } else if (line.trim() === '') {
      flush();
    } else {
      paragraph.push(line.trim());
    }
  }
  if (code) blocks.push({ kind: 'code', text: code.join('\n') });
  flush();
  return blocks;
}

export interface Span {
  kind: 'text' | 'bold' | 'italic' | 'code' | 'link';
  text: string;
  /** Where a link points. Shown as a hint only; nothing in Harbor opens it. */
  href?: string;
}

// Code first, so marks inside backticks stay as typed. Italic needs a word edge so snake_case is left alone.
const INLINE = /`([^`\n]+)`|\*\*([^*\n]+)\*\*|\[([^\]\n]+)\]\(([^)\s]+)\)|(?<![\w*])\*(?!\s)([^*\n]+)(?<!\s)\*(?![\w*])|(?<!\w)_([^_\n]+)_(?!\w)/g;

/** Inline marks within one block: code, bold, italic and links. Anything else is plain text. */
export function toSpans(text: string): Span[] {
  const spans: Span[] = [];
  let last = 0;
  for (const m of text.matchAll(INLINE)) {
    if (m.index > last) spans.push({ kind: 'text', text: text.slice(last, m.index) });
    if (m[1] !== undefined) spans.push({ kind: 'code', text: m[1] });
    else if (m[2] !== undefined) spans.push({ kind: 'bold', text: m[2] });
    else if (m[3] !== undefined) spans.push({ kind: 'link', text: m[3], href: m[4] });
    else spans.push({ kind: 'italic', text: m[5] ?? m[6] });
    last = m.index + m[0].length;
  }
  if (last < text.length) spans.push({ kind: 'text', text: text.slice(last) });
  return spans;
}
