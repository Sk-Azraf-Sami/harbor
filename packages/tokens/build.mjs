import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const themesDir = join(here, '../../themes');

const themes = readdirSync(themesDir)
  .filter((file) => file.endsWith('.json'))
  .sort()
  .map((file) => JSON.parse(readFileSync(join(themesDir, file), 'utf8')));

const rules = themes.map((theme) => {
  const vars = Object.entries(theme.tokens).map(([name, value]) => `  --${name}: ${value};`);
  return `.th-${theme.id} {\n  color-scheme: ${theme.mode};\n${vars.join('\n')}\n}`;
});

mkdirSync(join(here, 'dist'), { recursive: true });
writeFileSync(join(here, 'dist/tokens.css'), rules.join('\n\n') + '\n');
const list = themes.map(({ id, name, mode }) => ({ id, name, mode }));
writeFileSync(join(here, 'dist/themes.json'), JSON.stringify(list, null, 2) + '\n');
console.log(`tokens: ${rules.length} themes`);
