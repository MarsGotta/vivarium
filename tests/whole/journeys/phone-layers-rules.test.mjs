// The app of the iPhone and the iPad has the domains of the Mac's interface, each in a folder of `features`, over what every one of
// them uses. This reads the imports of mobile/src and opens no app: it fails when something shared looks at a domain, and when two
// folders need each other, when the phone takes from the Mac more than plain TypeScript, or a normal build would hold the runs of
// the tests.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const SRC = path.resolve(import.meta.dirname, '../../../mobile/src');

/** What no domain owns, and what each of them may look at. The routes (`app`) and the runs of the tests (`e2e`) look at everything. */
const SHARED = {
  theme: [],
  copy: [],
  platform: ['copy'],
  ui: ['theme', 'copy', 'platform'],
  space: ['copy', 'platform', 'ui', 'theme'],
  editor: ['theme', 'copy', 'platform', 'ui', 'space'],
};

const IMPORT = /^\s*(?:import|export)\s+(?:type\s+)?(?:[^;'"]*?\s+from\s+)?['"](\.[^'"]+)['"]/gm;
const LAZY = /\b(?:import|require)\(\s*['"](\.[^'"]+)['"]\s*\)/g;

function sources() {
  return readdirSync(SRC, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && /\.tsx?$/.test(entry.name) && !entry.parentPath.endsWith('generated'))
    .map((entry) => path.join(entry.parentPath, entry.name));
}

/** The folder a file belongs to: its domain, or the shared one it stands in. */
const place = (file) => {
  const [first, second] = path.relative(SRC, file).split('/');
  return first === 'features' ? second : first;
};

const EDGES = [...new Set(sources().flatMap((file) => {
  const text = readFileSync(file, 'utf8');
  return [...text.matchAll(IMPORT), ...text.matchAll(LAZY)].flatMap(([, to]) => {
    const target = path.resolve(path.dirname(file), to);
    const found = [`${target}.ts`, `${target}.tsx`, path.join(target, 'index.ts'), target].find((one) => existsSync(one));
    const [own, other] = [place(file), found && !path.relative(SRC, found).startsWith('..') ? place(found) : null];
    return other && own !== other && !['app', 'e2e', 'generated'].includes(own) && !['e2e', 'generated'].includes(other) ? [`${own} -> ${other}`] : [];
  });
}))].map((edge) => edge.split(' -> '));

test('what is shared looks at no domain, and no two folders need each other', () => {
  const up = EDGES.filter(([from, to]) => from in SHARED && !SHARED[from].includes(to)).map(([from, to]) => `${from} -> ${to}`);
  const known = new Set(EDGES.map((edge) => edge.join(' ')));
  const both = EDGES.filter(([from, to]) => from < to && !(from in SHARED) && !(to in SHARED) && known.has(`${to} ${from}`)).map(([from, to]) => `${from} <-> ${to}`);
  assert.deepEqual([...up, ...both].sort(), [], 'these folders need each other');
});

const MOBILE = path.resolve(SRC, '..');
const UI = path.resolve(MOBILE, '../ui/src');

/** What the phone takes from the Mac: the rules, the words, the editor and the plain files of the engine's client. */
const TAKEN = /^(?:(?:rules|copy|editor)\/|engine\/(?:bindings|error|media|media-bytes|offsets|trouble)\.ts$)/;

const specifiers = (file) => {
  const text = readFileSync(file, 'utf8');
  return [...text.matchAll(/(?:\bfrom\s+|\bimport\s+|\bimport\(\s*|\brequire\(\s*)['"]([^'"]+)['"]/g)].map(([, to]) => to);
};

/** The file a specifier names, by one of the phone's two aliases or by its path; null for a package. */
const target = (file, to) => {
  const named = to.startsWith('@ui/') ? path.join(UI, to.slice(4)) : to.startsWith('@engine/') ? path.join(UI, 'engine', to.slice(8)) : to.startsWith('.') ? path.resolve(path.dirname(file), to) : null;
  return named && [`${named}.ts`, `${named}.tsx`, path.join(named, 'index.ts'), named].find((one) => existsSync(one));
};

const phone = () => [...sources(), ...readdirSync(path.join(MOBILE, 'editor-web'), { withFileTypes: true }).filter((entry) => entry.name.endsWith('.ts')).map((entry) => path.join(entry.parentPath, entry.name))];

test('the phone takes from the Mac only what is plain TypeScript', () => {
  const reached = new Set();
  const refused = [];
  for (const file of phone()) {
    for (const to of specifiers(file)) {
      const found = target(file, to);
      if (!found || path.relative(UI, found).startsWith('..')) continue;
      reached.add(found);
      const from = path.relative(MOBILE, file);
      if (!TAKEN.test(path.relative(UI, found))) refused.push(`${from} takes ${to}`);
      if (from.startsWith('src/') && to.startsWith('.')) refused.push(`${from} names ${to} by its path, not by the alias`);
    }
  }
  // What they need in turn is followed too: one import of Angular or of Tauri anywhere under them breaks the phone's bundle.
  for (const file of reached) {
    for (const to of specifiers(file)) {
      if (/^@(?:angular|tauri-apps)\//.test(to)) refused.push(`${path.relative(UI, file)} takes ${to}`);
      const found = target(file, to);
      if (found) reached.add(found);
    }
  }
  assert.deepEqual(refused, [], 'the phone cannot bundle these, or takes them another way');
});

/** What keeps a require out of a normal build: the bundler drops the side of the condition it cannot take. */
const GUARD = "process.env.EXPO_PUBLIC_E2E === '1'";

test('a normal build holds nothing of the runs of the tests', () => {
  const reaching = sources()
    .filter((file) => place(file) !== 'e2e')
    .flatMap((file) => {
      const text = readFileSync(file, 'utf8');
      const name = path.relative(SRC, file);
      const imported = [...text.matchAll(/(?:\bfrom|^import)\s+'[^']*\/e2e\/[^']*'/gm)].map(([found]) => `${name}: ${found}`);
      const open = [...text.matchAll(/(?<!typeof )\b(?:require|import)\('[^']*\/e2e\/[^']*'\)/g)]
        .filter(({ index }) => !text.slice(Math.max(0, text.lastIndexOf('\n\n', index)), index).includes(GUARD))
        .map(([found]) => `${name}: ${found}`);
      return [...imported, ...open];
    });
  assert.deepEqual(reaching, [], 'only a require under the guard may reach e2e/');
});
