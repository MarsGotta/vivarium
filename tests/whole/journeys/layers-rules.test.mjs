// The interface is built in layers that only look inwards, and every layer has the same domains. This reads the imports of
// ui/src and of the phone and opens no app: it fails when a file looks at something above it, or when two domains need each other.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const ROOT = path.resolve(import.meta.dirname, '../../..');
const UI = path.join(ROOT, 'ui/src');
const PHONE = path.join(ROOT, 'mobile');

/**
 * What each layer may look at, besides itself. `types` is only the shape of something, which leaves nothing behind in the app;
 * `plain` is what asks the engine for nothing.
 */
const MAY = {
  engine: {},
  copy: { rules: 'all', engine: 'types' },
  rules: { copy: 'all', engine: 'types' },
  editor: { copy: 'all', rules: 'all', engine: 'plain' },
  shared: { copy: 'all', rules: 'all', engine: 'all', editor: 'types' },
  state: { copy: 'all', rules: 'all', engine: 'all', editor: 'types' },
  features: { copy: 'all', rules: 'all', engine: 'all', editor: 'all', shared: 'all', state: 'all' },
  app: { copy: 'all', rules: 'all', engine: 'all', editor: 'all', shared: 'all', state: 'all', features: 'all' },
};

/** The files that talk to the engine. */
const CALLS = /^engine\/(client\/|client\.ts|engine\.service\.ts|call\.ts)/;

/** The layers with a folder for each domain. */
const DOMAINS = ['rules', 'state', 'features'];

/** Pairs of domains that still need each other, by layer. The list only gets shorter: what is no longer true has to leave it. */
const STILL = [
  'rules: cloud -> writing',
  'rules: writing -> cloud',
  'state: language -> writing',
  'state: notebook -> roots',
  'state: notebook -> writing',
  'state: review -> roots',
  'state: review -> team',
  'state: review -> writing',
  'state: roots -> writing',
  'state: shell -> language',
  'state: shell -> roots',
  'state: shell -> team',
  'state: shell -> writing',
  'state: team -> notebook',
  'state: team -> review',
  'state: team -> roots',
  'state: team -> shell',
  'state: team -> writing',
  'state: writing -> review',
  'state: writing -> roots',
  'state: writing -> team',
];

/** What the phone reads of the Mac's interface: plain TypeScript, the same for both. */
const PLAIN = ['copy', 'rules', 'editor', 'engine'];

/** The phone's names for the folders of ui/src, as its tsconfig.json gives them. */
const ALIASES = { '@ui/': '', '@engine/': 'engine/' };

const IMPORT = /^\s*(?:import|export)\s+(type\s+)?(?:([^;'"]*?)\s+from\s+)?['"]([^'"]+)['"]/gm;
const LAZY = /\bimport\(\s*['"]([^'"]+)['"]\s*\)/g;

function sources(folder) {
  return readdirSync(folder, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && /\.tsx?$/.test(entry.name) && !entry.parentPath.includes('node_modules'))
    .map((entry) => path.join(entry.parentPath, entry.name));
}

const onlyTypes = (names) => {
  const each = (names ?? '').replace(/[{}]/g, '').split(',').map((name) => name.trim()).filter(Boolean);
  return each.length > 0 && each.every((name) => name.startsWith('type '));
};

/** Every import of a file: where it leads and whether it takes only types. */
function imports(file) {
  const text = readFileSync(file, 'utf8');
  return [
    ...[...text.matchAll(IMPORT)].map(([, type, names, to]) => ({ to, types: Boolean(type) || onlyTypes(names) })),
    ...[...text.matchAll(LAZY)].map(([, to]) => ({ to, types: false })),
  ];
}

/** The file of ui/src an import leads to, from the folder of ui/src; null when it leads somewhere else. */
function inside(from, to) {
  const target = to.startsWith('.') ? path.resolve(path.dirname(from), to) : null;
  if (!target) return null;
  const file = [`${target}.ts`, path.join(target, 'index.ts'), target].find((one) => existsSync(one));
  const place = path.relative(UI, file ?? target);
  return place.startsWith('..') ? null : place;
}

/** Every import from one file of ui/src to another. */
const EDGES = sources(UI).flatMap((file) =>
  imports(file).flatMap(({ to, types }) => {
    const place = inside(file, to);
    return place ? [{ from: path.relative(UI, file), to: place, types }] : [];
  }));

const layer = (file) => file.split('/')[0];
const domain = (file) => (DOMAINS.includes(layer(file)) && file.split('/').length > 2 ? file.split('/')[1] : null);

test('each layer of the interface looks only at the ones below it', () => {
  const wrong = EDGES.filter(({ from, to, types }) => {
    const [own, other] = [layer(from), layer(to)];
    if (own === other || !(own in MAY)) return false;
    const may = MAY[own][other];
    return !may || (may === 'types' && !types) || (may === 'plain' && CALLS.test(to));
  });
  assert.deepEqual(wrong.map(({ from, to }) => `${from} -> ${to}`), []);
});

test('the copy, the rules and the editor, which the phone reads as they are, need neither Angular nor Tauri', () => {
  const wrong = ['copy', 'rules', 'editor'].flatMap((folder) => sources(path.join(UI, folder))).flatMap((file) =>
    imports(file).filter(({ to }) => /^@(angular|tauri-apps|kimen\/angular)(\/|$)/.test(to))
      .map(({ to }) => `${path.relative(UI, file)} -> ${to}`));
  assert.deepEqual(wrong, []);
});

/** The groups of domains that reach each other, which is what closes a circle. */
function circles(edges) {
  const next = new Map();
  for (const [from, to] of edges) next.set(from, (next.get(from) ?? new Set()).add(to));
  const reach = (start) => {
    const seen = new Set();
    const go = (one) => [...(next.get(one) ?? [])].filter((to) => !seen.has(to)).forEach((to) => (seen.add(to), go(to)));
    go(start);
    return seen;
  };
  const reached = new Map([...next.keys()].map((one) => [one, reach(one)]));
  return edges.filter(([from, to]) => reached.get(to)?.has(from)).map(([from, to]) => `${from} -> ${to}`);
}

test('no two domains of a layer need each other', () => {
  const found = DOMAINS.flatMap((name) => {
    const pairs = EDGES.filter(({ from, to }) => layer(from) === name && layer(to) === name && domain(from) && domain(to) && domain(from) !== domain(to));
    const edges = [...new Set(pairs.map(({ from, to }) => `${domain(from)} ${domain(to)}`))].map((pair) => pair.split(' '));
    return circles(edges).map((pair) => `${name}: ${pair}`);
  }).sort();
  assert.deepEqual(found.filter((pair) => !STILL.includes(pair)), [], 'these domains need each other');
  assert.deepEqual(STILL.filter((pair) => !found.includes(pair)), [], 'take them out of STILL');
});

test('the phone reads of the Mac only what is plain', () => {
  const wrong = ['src', 'editor-web'].flatMap((folder) => sources(path.join(PHONE, folder))).flatMap((file) =>
    imports(file).flatMap(({ to }) => {
      const alias = Object.keys(ALIASES).find((name) => to.startsWith(name));
      const place = alias ? ALIASES[alias] + to.slice(alias.length) : inside(file, to);
      const plain = !place || (PLAIN.includes(layer(place)) && !CALLS.test(`${place}.ts`));
      return plain ? [] : [`${path.relative(ROOT, file)} -> ${place}`];
    }));
  assert.deepEqual(wrong, []);
});
