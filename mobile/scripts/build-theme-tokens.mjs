// Reads the design tokens of the desktop (design/canvas/vivarium.css) and writes the values the phone's Kimen theme
// derives from: the `--vv-*` tokens and the literal `--ki-*` ones, light and dark. Run `pnpm tokens` after the design
// changes; the output is committed so the app builds without reading the design folder.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const source = join(here, '..', '..', 'design', 'canvas', 'vivarium.css');
const target = join(here, '..', 'src', 'theme', 'vivarium-tokens.json');

const css = readFileSync(source, 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
const blocks = [];
for (const match of css.matchAll(/(^|\n)(:root|\.vv-dark)\s*\{([^}]*)\}/g)) blocks.push({ selector: match[2], body: match[3] });

const declarations = (body) => {
  const found = {};
  for (const match of body.matchAll(/(--[a-z0-9-]+)\s*:\s*([^;]+);/g)) found[match[1]] = match[2].trim();
  return found;
};

const light = {};
const dark = {};
for (const { selector, body } of blocks) {
  const into = selector === ':root' ? light : dark;
  for (const [name, value] of Object.entries(declarations(body))) {
    // The first dark block only re-derives Kimen's computed tokens with light-dark(); the values come from the second.
    if (/light-dark\(/.test(value) || /^var\(--ki-color-/.test(value)) continue;
    into[name] = value;
  }
}

const resolve = (value, scope) => {
  let current = value;
  for (let depth = 0; depth < 8 && /var\(--/.test(current); depth += 1) {
    current = current.replace(/var\((--[a-z0-9-]+)\)/g, (whole, name) => scope[name] ?? whole);
  }
  return current;
};
const finish = (scope) => {
  const out = {};
  for (const [name, value] of Object.entries(scope)) {
    const resolved = resolve(value, scope);
    if (!/var\(--/.test(resolved) && /^(--vv-|--ki-)/.test(name)) out[name] = resolved;
  }
  return out;
};
const lightTokens = finish(light);
const darkTokens = finish({ ...light, ...dark });
writeFileSync(target, `${JSON.stringify({ light: lightTokens, dark: darkTokens }, null, 2)}\n`);
console.log(`${Object.keys(lightTokens).length} light and ${Object.keys(darkTokens).length} dark tokens into ${relative(process.cwd(), target)}`);
