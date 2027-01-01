// A style that names a token nobody defines says nothing: the line is not marked, the height is left to chance. Every `--vv-*`
// the app reads is one it sets itself, and every `--ki-*` is one Kimen has. This reads the sources, and opens no app.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const ROOT = path.resolve(import.meta.dirname, '../../..');

const sources = (folder, ending) => readdirSync(path.join(ROOT, folder), { withFileTypes: true, recursive: true })
  .filter((entry) => entry.isFile() && ending.test(entry.name))
  .map((entry) => path.join(entry.parentPath, entry.name));

const app = sources('ui/src', /\.(css|ts|html)$/).map((file) => ({ file: path.relative(ROOT, file), text: readFileSync(file, 'utf8') }));
const KIMEN = path.join('ui', 'node_modules', '@kimen');
const kimen = [...sources(path.join(KIMEN, 'elements', 'dist', 'components'), /\.js$/), ...sources(path.join(KIMEN, 'tokens', 'dist', 'css'), /\.css$/)]
  .map((file) => readFileSync(file, 'utf8')).join('\n');

const names = (text, pattern) => [...text.matchAll(pattern)].map((found) => found[1] ?? found[2]);
/** Set in a sheet, in a component's styles, bound on an element or given from code. */
const SET = /(--vv-[a-z0-9-]*[a-z0-9])(?:['"]?\s*:|(?:\.px)?\](?:=|['"]\s*:))|setProperty\(\s*['"](--vv-[a-z0-9-]+)/g;

const set = new Set(app.flatMap(({ text }) => names(text, SET)));
const known = new Set(names(kimen, /(--ki-[a-z0-9-]*[a-z0-9])/g));

const unknown = (pattern, has) => app.flatMap(({ file, text }) => names(text, pattern).filter((name) => !has.has(name)).map((name) => `${file}: ${name}`));

test('the tokens of the app and of Kimen were read', () => {
  assert.ok(set.size > 100 && known.size > 1000, `${set.size} of the app, ${known.size} of Kimen`);
});

test('every token of Vivarium that a style reads is one the app sets', () => {
  assert.deepEqual([...new Set(unknown(/var\(\s*(--vv-[a-z0-9-]*[a-z0-9])/g, set))], []);
});

test('every name of Kimen that the app reads or sets is one Kimen has', () => {
  assert.deepEqual([...new Set(unknown(/(--ki-[a-z0-9-]*[a-z0-9])/g, known))], []);
});
