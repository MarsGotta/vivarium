// gdd:types-titles-and-numbers-1 … 12 — A work's tree has no fixed levels (owner decision 2026-12-12): each branch has a
// type she picks, a free title and a number its type gives; what the app does follows the type.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { bytes, frontMatterFields, splitBranch } from '../support/space.mjs';
import { ROOTS } from '../support/roots.mjs';
import { removeSpace } from '../support/space.mjs';
import { CLOSE_PART_2, NOW, TEXT, at, commitAt, launchAt, prepareSpace, readResume, waitForOffer, writeWhereWeAre } from '../support/resume.mjs';
import { eventually, openBranch, openWork, page, openView, type, typeAtEnd } from '../support/ui.mjs';
import { branchDialog, chooseFromBranchMenu, openBranchMenu, typeInDialog, withWork } from '../support/workspace-shell.mjs';

const EPISODE = 'branches/ep3-harvest-festival';
const WORK = 'tidewater';

function branch(level, order, status, extra, text) {
  return `---\ntype: Branch\n${level ? `x-vivarium-level: ${level}\n` : ''}status: ${status}\nx-vivarium-order: ${order}\n${extra}---\n\n${text}\n`;
}

/** Writes branches under the work before the app opens. */
function plant(space, files) {
  for (const [relative, source] of files) {
    const target = path.join(space, WORK, relative);
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, source);
  }
}

const rowsOf = async (browser) => (await page(browser, 'rows')).map((row) => row.label);

test('types-titles-and-numbers-1 · titles show, with the number of a numbering type before them, and an eve shows no number', () => withWork(async ({ browser }) => {
  const labels = await eventually(() => rowsOf(browser), (found) => found.some((label) => label.includes('La primera marea') && label.includes('7')), { message: 'a chapter with its title and its number' });
  assert.ok(labels.includes('Capítulo 8'), `a chapter with no title shows what its type generates: ${labels.join(' | ')}`);
  assert.ok(labels.includes('Víspera · Marta'), `an eve shows its own label: ${labels.join(' | ')}`);
  assert.ok(!labels.some((label) => /Víspera.*\(/.test(label)), 'no eve shows a number');
}, {
  beforeOpen: (space) => plant(space, [
    [`${EPISODE}/ch-07/branch.md`, branch('chapter', 7, 'draft', 'title: "La primera marea"\nx-vivarium-number: 7\n', '')],
    [`${EPISODE}/ch-08/branch.md`, branch('chapter', 8, 'draft', 'x-vivarium-number: 8\n', '')],
    [`${EPISODE}/eve-marta.md`, branch('part', 0, 'draft', 'x-vivarium-label: "Víspera · Marta"\n', 'Marta barría.')],
  ]),
}));

test('types-titles-and-numbers-2 · renaming edits the title and the row shows the number before it', () => withWork(async ({ browser, space }) => {
  const id = `${EPISODE}/solo.md`;
  const original = splitBranch(bytes(space, `${WORK}/${id}`));
  await openBranchMenu(browser, id);
  await chooseFromBranchMenu(browser, 'rename');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'rename', { message: 'the question for the title' });
  await typeInDialog(browser, 'El faro');
  await page(browser, 'click', 'Renombrar', 'dialog');
  await eventually(() => rowsOf(browser), (labels) => labels.some((label) => label.includes('El faro') && /\d/.test(label)), { message: 'the row with its number and title' });
  const named = splitBranch(bytes(space, `${WORK}/${id}`));
  assert.equal(frontMatterFields(named.frontMatter)['x-vivarium-name'], 'El faro');
  assert.equal(named.body, original.body, 'the prose is the same bytes');
}, { beforeOpen: (space) => plant(space, [[`${EPISODE}/solo.md`, branch('chapter', 9, 'draft', '', 'Solo.')]]) }));

test('types-titles-and-numbers-3 · changing a branch\'s type changes one line of its file, and a branch with none is a text', () => withWork(async ({ browser, space }) => {
  const id = `${EPISODE}/suelto.md`;
  const file = `${WORK}/${id}`;
  const before = splitBranch(bytes(space, file));
  await eventually(() => rowsOf(browser), (labels) => labels.includes('Texto'), { message: 'a branch with no type shows as a text' });
  await openBranchMenu(browser, id);
  await chooseFromBranchMenu(browser, 'type');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'type', { message: 'the question for the type' });
  await browser.execute(() => {
    const select = document.querySelector('dialog[data-branch-dialog="type"] ki-select');
    select.value = 'chapter';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await new Promise((resolve) => setTimeout(resolve, 250));
  await page(browser, 'click', 'Cambiar', 'dialog');
  await eventually(() => frontMatterFields(splitBranch(bytes(space, file)).frontMatter)['x-vivarium-level'], (level) => level === 'chapter', { message: 'the type written in the file' });
  const after = splitBranch(bytes(space, file));
  assert.equal(after.body, before.body);
  assert.equal(frontMatterFields(after.frontMatter)['x-vivarium-order'], frontMatterFields(before.frontMatter)['x-vivarium-order']);
  await eventually(() => rowsOf(browser), (labels) => !labels.includes('Texto'), { message: 'the row now says what its type says' });
}, { beforeOpen: (space) => plant(space, [[`${EPISODE}/suelto.md`, branch('', 9, 'draft', '', 'Suelto.')]]) }));

test('types-titles-and-numbers-4 · adding inside a file turns it into a folder with its text byte for byte', () => withWork(async ({ browser, space }) => {
  const id = `${EPISODE}/solo.md`;
  const file = path.join(space, WORK, id);
  const text = readFileSync(file);
  await browser.execute((id) => document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-add`).click(), id);
  const folder = path.join(space, WORK, EPISODE, 'solo');
  await eventually(async () => existsSync(path.join(folder, 'branch.md')), Boolean, { message: 'the chapter moved into a folder' });
  assert.ok(readFileSync(path.join(folder, 'branch.md')).equals(text), 'its text is byte for byte');
  assert.equal(existsSync(file), false, 'the single file is gone');
  await eventually(async () => existsSync(path.join(folder, 'part-1.md')), Boolean, { message: 'the new part is inside' });
}, { beforeOpen: (space) => plant(space, [[`${EPISODE}/solo.md`, branch('chapter', 9, 'draft', '', 'El texto del capítulo.')]]) }));

function drag(browser, from, to) {
  return browser.execute((source, target) => {
    const handle = document.querySelector(`[data-branch="${CSS.escape(source)}"] [draggable="true"]`);
    const row = document.querySelector(`[data-branch="${CSS.escape(target)}"]`);
    const dataTransfer = new DataTransfer();
    const send = (el, type) => el.dispatchEvent(new DragEvent(type, {
      bubbles: true, cancelable: true, dataTransfer, clientY: row.getBoundingClientRect().top + row.offsetHeight / 2,
    }));
    send(handle, 'dragstart');
    send(row, 'dragover');
    send(row, 'drop');
    send(handle, 'dragend');
  }, from, to);
}

test('types-titles-and-numbers-5 · a branch is dragged across depths: into the episode, and never into what it holds', () => withWork(async ({ browser, space }) => {
  await drag(browser, `${EPISODE}/ch-05-iris/part-2.md`, `${EPISODE}/branch.md`);
  await eventually(async () => existsSync(path.join(space, WORK, EPISODE, 'part-2.md')), Boolean, { message: 'the part moved up to the episode' });
  const chapter = `${EPISODE}/ch-07/branch.md`;
  const before = readFileSync(path.join(space, WORK, chapter));
  await drag(browser, chapter, `${EPISODE}/ch-07/part-1.md`);
  await new Promise((resolve) => setTimeout(resolve, 500));
  assert.ok(readFileSync(path.join(space, WORK, chapter)).equals(before), 'a chapter dropped on its own part does not move');
  assert.ok(existsSync(path.join(space, WORK, EPISODE, 'ch-07/part-1.md')), 'and its parts are where they were');
}, {
  beforeOpen: (space) => plant(space, [
    [`${EPISODE}/ch-07/branch.md`, branch('chapter', 7, 'draft', 'x-vivarium-number: 7\n', '')],
    [`${EPISODE}/ch-07/part-1.md`, branch('part', 1, 'draft', '', 'Uno.')],
  ]),
}));

test('types-titles-and-numbers-5 · the part she has open, dragged to another place, keeps the caret where it was and what she typed can still be undone', () => withWork(async ({ browser, space }) => {
  const first = async () => (await page(browser, 'editor')).blocks[0]?.text ?? '';
  await openBranch(browser, 'Parte (II)');
  const before = await first();
  await typeAtEnd(browser, 0, ' Antes.');
  await drag(browser, `${EPISODE}/ch-05-iris/part-2.md`, `${EPISODE}/branch.md`);
  await eventually(async () => existsSync(path.join(space, WORK, EPISODE, 'part-2.md')), Boolean, { message: 'the part moved up to the episode' });
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks?.[0]?.editable, { message: 'the part open where it went' });
  await browser.execute(() => document.querySelector('.ProseMirror').focus());
  await type(browser, ' Después.');
  assert.equal(await first(), `${before} Antes. Después.`);
  await browser.keys(['Meta', 'z']);
  await browser.keys(['Meta', 'z']);
  await eventually(first, (words) => words === before, { message: 'what she typed before the move undone' });
}));

test('types-titles-and-numbers-6 · a published eve neither blocks the parts from changing places nor shifts their numbers', () => withWork(async ({ browser, space }) => {
  const chapter = `${EPISODE}/ch-06`;
  await browser.execute((id) => {
    const opener = document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-open`);
    opener.focus();
    opener.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, altKey: true, key: 'ArrowUp' }));
  }, `${chapter}/part-2.md`);
  await eventually(
    async () => frontMatterFields(splitBranch(bytes(space, `${WORK}/${chapter}/part-2.md`)).frontMatter)['x-vivarium-order'],
    (order) => order === '1' || order === '2',
    { message: 'the second part moved up past the first one' },
  );
  const labels = await rowsOf(browser);
  assert.ok(labels.includes('Víspera · Marta'), `the published eve is still there: ${labels.join(' | ')}`);
  const six = labels.slice(labels.indexOf('Capítulo 6'));
  assert.deepEqual(six.filter((label) => /^Parte \(/.test(label)), ['Parte (I)', 'Parte (II)'], 'the eve is no part: the parts keep their numbers');
}, {
  beforeOpen: (space) => plant(space, [
    [`${EPISODE}/ch-06/branch.md`, branch('chapter', 6, 'draft', 'x-vivarium-number: 6\n', '')],
    [`${EPISODE}/ch-06/eve-marta.md`, branch('part', 0, 'stable', 'x-vivarium-label: "Víspera · Marta"\nx-vivarium-published: 2026-12-01\n', 'Marta barría.')],
    [`${EPISODE}/ch-06/part-1.md`, branch('part', 1, 'draft', '', 'Uno.')],
    [`${EPISODE}/ch-06/part-2.md`, branch('part', 2, 'draft', '', 'Dos.')],
  ]),
}));

test('types-titles-and-numbers-7 · «Sigues en» skips an eve and lands on the next numbered part', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  plant(space, [[`${EPISODE}/eve-tarde.md`, branch('part', 0, 'draft', 'x-vivarium-label: "Víspera · Tarde"\n', 'Tarde.')]]);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, TEXT, { message: 'the offer to follow the thread' });
    const { offers } = await readResume(browser, TEXT);
    assert.equal(offers.length, 1, 'one offer');
    assert.ok(!/Víspera/.test(offers[0].text), `the thread is not an eve: ${offers[0].text}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('types-titles-and-numbers-8 · a type of her own that is published can be published and is numbered', () => withWork(async ({ browser, space }) => {
  const labels = await eventually(() => rowsOf(browser), (found) => found.includes('Poema 1'), { message: 'the poem numbered by its type' });
  assert.ok(labels.includes('Poema 1'));
  const id = `${EPISODE}/poema.md`;
  await openBranchMenu(browser, id);
  const items = await browser.execute(() => [...document.querySelectorAll('.branch-menu [role="menuitem"]')].map((item) => item.textContent.trim()));
  assert.ok(items.some((label) => /Marcar como publicado/.test(label)), `its menu offers to publish it: ${items.join(' | ')}`);
  // The bar over the poem and what it asks before marking it say it of a poem too.
  await openBranch(browser, 'Poema 1');
  const says = (selector) => browser.execute((find) => [...document.querySelectorAll(find)].map((button) => button.textContent.trim()), selector);
  assert.deepEqual(await eventually(() => says('vv-cycle-actions .cycle-mark'), (found) => found.length > 0, { message: 'the button of the bar' }), ['Marcar como publicado']);
  await browser.execute(() => document.querySelector('vv-cycle-actions .cycle-mark').click());
  const asked = await eventually(() => says('vv-publish-dialog ki-button[slot="footer"]'), (found) => found.length > 0, { message: 'the publish dialog' });
  assert.ok(asked.includes('Marcar como publicado'), `what the dialog marks it as: ${asked.join(' | ')}`);
}, {
  beforeOpen: (space) => {
    mkdirSync(path.join(space, WORK, '.vivarium'), { recursive: true });
    writeFileSync(path.join(space, WORK, '.vivarium/types.json'), JSON.stringify({ types: [{ id: 'poem', label: 'Poema', noun: 'poema', plural: 'poemas', gender: 'masculine', numbering: { mode: 'work', numerals: 'arabic' }, publishable: true }] }));
    plant(space, [[`${EPISODE}/poema.md`, branch('poem', 9, 'draft', '', 'Verso.')]]);
  },
}));

test('types-titles-and-numbers-9 · the metrics columns follow the type that groups', () => withWork(async ({ browser }) => {
  await openView(browser, 'Métricas');
  // E72, Metricas.dc.html: each column is a part, and what groups them is named over them.
  const header = await eventually(() => browser.execute(() => document.querySelector('vv-metrics-grid .group')?.textContent.trim() ?? ''), Boolean, { message: 'what the columns sit in' });
  assert.match(header, /Episodio 3|^3 /, `the episode is the type that groups, so it names the columns: ${header}`);
  assert.doesNotMatch(header, /Cap/, header);
}, {
  additions: [['roots', ROOTS]],
  beforeOpen: (space) => {
    mkdirSync(path.join(space, WORK, '.vivarium'), { recursive: true });
    const type = (id, label, noun, plural, groups) => ({ id, label, noun, plural, gender: 'masculine', numbering: { mode: 'work', numerals: 'arabic' }, groups });
    writeFileSync(path.join(space, WORK, '.vivarium/types.json'), JSON.stringify({ types: [type('chapter', 'Capítulo', 'capítulo', 'capítulos', false), type('episode', 'Episodio', 'episodio', 'episodios', true)] }));
  },
}));
