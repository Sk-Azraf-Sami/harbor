export type TokenKind = 'kw' | 'str' | 'com' | 'num' | 'fn' | '';

export interface Token {
  kind: TokenKind;
  text: string;
}

interface Language {
  keywords: Set<string>;
  lineComment: string | null;
}

const words = (list: string) => new Set(list.split(' '));

const C_LIKE = words(
  'as async await break case catch class const continue default delete do else enum export extends false finally for from function if implements import in instanceof interface let new null of return static super switch this throw true try type typeof undefined var void while yield',
);
const RUST = words(
  'as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while',
);
const PYTHON = words(
  'and as assert async await break class continue def del elif else except False finally for from global if import in is lambda None nonlocal not or pass raise return True try while with yield',
);
const SHELL = words('case do done elif else esac export fi for function if in local return then until while');
const GO = words(
  'break case chan const continue default defer else fallthrough false for func go goto if import interface map nil package range return select struct switch true type var',
);

const BY_EXTENSION: Record<string, Language> = {
  ts: { keywords: C_LIKE, lineComment: '//' },
  rs: { keywords: RUST, lineComment: '//' },
  py: { keywords: PYTHON, lineComment: '#' },
  sh: { keywords: SHELL, lineComment: '#' },
  go: { keywords: GO, lineComment: '//' },
  json: { keywords: words('true false null'), lineComment: null },
  toml: { keywords: words('true false'), lineComment: '#' },
};
const ALIASES: Record<string, string> = {
  tsx: 'ts', js: 'ts', jsx: 'ts', mjs: 'ts', cjs: 'ts', svelte: 'ts', java: 'ts', c: 'ts', h: 'ts', cpp: 'ts', cs: 'ts', css: 'ts',
  bash: 'sh', zsh: 'sh', yaml: 'toml', yml: 'toml',
};

export function languageOf(path: string): Language | null {
  const ext = path.split('.').pop()?.toLowerCase() ?? '';
  return BY_EXTENSION[ALIASES[ext] ?? ext] ?? null;
}

const PARTS = /("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|`(?:[^`\\]|\\.)*`)|(\b\d[\d_.]*\b)|([A-Za-z_$][\w$]*)|(\s+|.)/g;

/** Colours one line. It looks at a line alone, so a comment or string spanning lines is only coloured on its first. */
export function tokenize(line: string, language: Language | null): Token[] {
  if (!language) return [{ kind: '', text: line }];
  const tokens: Token[] = [];
  const push = (kind: TokenKind, text: string) => {
    const last = tokens.at(-1);
    if (last && last.kind === kind) last.text += text;
    else tokens.push({ kind, text });
  };

  PARTS.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = PARTS.exec(line))) {
    const comment = language.lineComment;
    if (comment && line.startsWith(comment, match.index)) {
      push('com', line.slice(match.index));
      break;
    }
    const [text, string, number, word] = match;
    if (string) push('str', text);
    else if (number) push('num', text);
    else if (word) push(language.keywords.has(word) ? 'kw' : line[PARTS.lastIndex] === '(' ? 'fn' : '', text);
    else push('', text);
  }
  return tokens;
}
