import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const themesDir = join(here, '../../themes');

const rules = readdirSync(themesDir)
  .filter((file) => file.endsWith('.json'))
  .sort()
  .map((file) => {
    const theme = JSON.parse(readFileSync(join(themesDir, file), 'utf8'));
    const vars = Object.entries(theme.tokens).map(([name, value]) => `  --${name}: ${value};`);
    return `.th-${theme.id} {\n  color-scheme: ${theme.mode};\n${vars.join('\n')}\n}`;
  });

mkdirSync(join(here, 'dist'), { recursive: true });
writeFileSync(join(here, 'dist/tokens.css'), rules.join('\n\n') + '\n');
console.log(`tokens: ${rules.length} themes`);
