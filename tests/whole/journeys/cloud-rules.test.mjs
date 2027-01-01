// What «Últimos cambios» says of a change, for the Mac and the phone alike. Plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { changeGroups, changeWords, destinationOf, openWords, questionWords, removedWhy } = await import('../../../ui/src/rules/cloud/cloud.ts');

const row = (over) => ({ path: 'tidewater/branches/the-pier.md', level: null, decisions: [], ...over });
/** Each line of a change as one text: what came goes between «[+» and «]», and what went between «[-» and «]». */
const told = (before, after, data = []) => changeWords(row(), { before, after, joined: [], data })
  .lines.map((line) => line.map(({ text, mark }) => (mark ? `[${mark === 'add' ? '+' : '-'}${text}]` : text)).join(''));

test('E126 · only the words that changed are marked, never the word or the sign beside them', () => {
  assert.deepEqual(told('The boat stayed at the pier all morning.', 'The boat stayed at the pier.'), ['The boat stayed at the pier[- all morning].']);
  assert.deepEqual(told('La luz se apaga de noche.', 'La luz se apaga antes de noche.'), ['La luz se apaga [+antes ]de noche.']);
  assert.deepEqual(told('Una cancio\u0301n lejana.', 'Una canción lejana.'), ['Una [-cancio\u0301n][+canción] lejana.']);
});

test('E126 · a change is read after the paragraph that stands before it, and with no marks of Markdown', () => {
  assert.deepEqual(
    told('---\ntype: Part\n---\n\nNora waited.\n\nNobody *came*.\n', '---\ntype: Part\n---\n\nNora waited.\n\nNobody *came*.\n\nThe [lamp](lamp.md) went **out**.\n'),
    ['Nobody came.', '[+The lamp went out.]'],
  );
  assert.deepEqual(told('Nobody came.', 'Nobody *came*.'), ['Nobody [+*]came[+*].'], 'the marks are said when they are all that changed');
});

test('E126 · a paragraph written anew is told as one that went and one that came', () => {
  assert.deepEqual(told('Nora waited at the pier.', 'Iris, meanwhile, slept.'), ['[-Nora waited at the pier.]', '[+Iris, meanwhile, slept.]']);
});

test('E126 · a very long paragraph changed at both ends is told whole, not compared word by word', () => {
  const long = 'La marea sube. '.repeat(1000).trim();
  const [first, last] = told(`Nora. ${long} Iris.`, `Theo. ${long} Lena.`);
  assert.ok(first.startsWith('[-Nora. La marea') && first.endsWith('Iris.]'), first.slice(0, 40));
  assert.ok(last.startsWith('[+Theo. La marea') && last.endsWith('Lena.]'), last.slice(0, 40));
  assert.deepEqual(told(`${long} Nora. ${long}`, `${long} Theo. ${long}`), [`${long} [-Nora][+Theo]. ${long}`], 'one word of it is still marked alone');
});

test('E126 · its data are told by their names when the words stay, and never by the key of the file', () => {
  const from = (label, was, is) => ({ label, pieces: [{ kind: 'removed', text: was }, { kind: 'same', text: ' ' }, { kind: 'added', text: is }] });
  const text = '---\ntype: Character\n---\n\nThe same.\n';
  assert.deepEqual(told(text, text, [from('Barca', 'roja', 'verde'), from('x-vivarium-order', '1', '2')]), ['Barca: [-roja] [+verde]']);
  assert.deepEqual(told(text, text, [from('x-vivarium-order', '1', '2')]), ['Otro dato']);
});

test('E126 · decisions are told by what they say, and what is no text says nothing', () => {
  const [first, second] = ['The lamp stays out.', 'Iris comes back.'];
  assert.deepEqual(changeWords(row({ decisions: [first, second] }), { before: null, after: first, joined: [], data: [] }).lines, [[{ text: first, mark: 'add' }], [{ text: second, mark: 'add' }]]);
  assert.equal(changeWords(row(), { before: null, after: null, joined: [], data: [] }), null);
});

test('E126 · the button of a change says what it opens, as its own tree calls it', () => {
  assert.equal(openWords(row({ level: { noun: 'parte', gender: 'feminine' } })), 'Abrir la parte');
  assert.equal(openWords(row({ level: { noun: 'texto', gender: 'masculine' } })), 'Abrir el texto');
  assert.equal(openWords(row({ path: 'tidewater/roots/characters/nora.md' })), 'Abrir la raíz');
  assert.equal(openWords(row({ path: 'tidewater/notebook/notes/the-lamp.md' })), 'Abrir la nota');
  assert.equal(openWords(row({ path: 'tidewater/notebook/decisions/the-lamp.md', decisions: ['The lamp stays out.'] })), 'Abrir Decisiones');
  assert.equal(openWords(row({ path: 'tidewater/tone.md' })), 'Abrir el documento');
});

/** The one row of a version that did this to these files. */
const rowsOfVersion = (files, over = {}) => changeGroups([{
  day: '2026-12-13',
  changes: [{ id: 'abc', at: 1_765_620_000, device: null, here: true, waiting: false, removedTree: null, files, ...over }],
}], 1_765_630_000)[0].rows;
const file = (path, kind) => ({ path, kind, title: null, tree: 'Tidewater', level: null, summary: null, joined: [] });
const removedTree = (...paths) => rowsOfVersion(['tidewater/index.md', ...paths].map((path) => file(path, 'removed')), { removedTree: 'tidewater' })[0];

test('E126, E127 · a tree that was taken away says how many texts went with it', () => {
  const [episode, part] = ['tidewater/branches/ep-3/branch.md', 'tidewater/branches/ep-3/part-1.md'];
  const others = ['tidewater/branches/ep-3/notes.md', 'tidewater/roots/characters/nora.md', 'tidewater/notebook/notes/the-lamp.md', 'tidewater/tone.md'];
  const why = (words) => `Se quitó de todos tus dispositivos${words}. La copia los guarda.`;
  assert.equal(removedWhy(removedTree(episode, part, 'tidewater/branches/part-2.md', 'tidewater/branches/the-pier.md', ...others)), why(', con 3 textos y sus raíces'));
  assert.equal(removedWhy(removedTree(episode, part, ...others)), why(', con 1 texto y sus raíces'));
  assert.equal(removedWhy(removedTree(episode, ...others)), why(''));
});

test('E126 · new decisions carry the flag they have everywhere else', () => {
  const [decisions] = rowsOfVersion([file('tidewater/notebook/decisions/the-lamp.md', 'added')]);
  assert.equal(decisions.icon, 'flag');
});

test('E126 · what joined by itself carries the icon of a join, and any other row the icon of what it is', () => {
  const joined = [{ device: 'iPhone', count: 1 }, { device: null, count: 2 }];
  const [one] = rowsOfVersion([{ ...file('tidewater/branches/the-pier.md', 'changed'), joined }]);
  assert.equal(one.icon, 'git-merge');
  assert.equal(rowsOfVersion([file('tidewater/branches/the-pier.md', 'changed')])[0].icon, 'file-text');
});

test('E126 · the file of a tree is told as the tree, never as a text of hers', () => {
  const mark = (kind) => ({ ...file('tidewater/index.md', kind), title: 'Tidewater' });
  const told = ['changed', 'added'].map((kind) => rowsOfVersion([mark(kind)])[0]).map(({ icon, title, sub }) => [icon, title, sub]);
  assert.deepEqual(told, [['trees', 'Tidewater', 'Árbol cambiado'], ['trees', 'Tidewater', 'Árbol nuevo']]);
  assert.equal(destinationOf('tidewater/index.md'), null, 'there is no text to open');
  assert.equal(destinationOf('tidewater/tone.md').kind, 'document');
});

/** A moment at noon of a day of December 2026, on the clock of this computer. */
const noon = (day) => new Date(2026, 11, day, 12).getTime() / 1000;
const whyDeleted = (over) => questionWords({
  path: 'tidewater/branches/the-pier.md', title: '6 (I)', kind: 'deleted', device: 'iPad', mineDevice: null, mineAt: noon(13), at: noon(12), deletedHere: false, ...over,
}, noon(13)).why;

test('E125 · what was deleted in one place and changed in another says who, where and on which day, on both sides', () => {
  assert.equal(whyDeleted(), 'La eliminaste en tu iPad ayer, pero aquí la has cambiado hoy.');
  assert.equal(whyDeleted({ deletedHere: true, mineAt: noon(10), at: noon(13) }), 'La eliminaste aquí el jueves 10, pero se ha cambiado en tu iPad hoy.');
  assert.equal(whyDeleted({ mineAt: null }), 'La eliminaste en tu iPad ayer, pero aquí la has cambiado.', 'a day nobody knows is not made up');
  // A copy joined loose carries no day of hers, and the question keeps it as zero.
  assert.equal(whyDeleted({ deletedHere: true, mineAt: noon(10), at: 0 }), 'La eliminaste aquí el jueves 10, pero se ha cambiado en tu iPad.');
});
