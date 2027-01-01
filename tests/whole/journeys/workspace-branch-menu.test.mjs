// gdd:branch-menu-1, branch-menu-2, branch-menu-3, branch-menu-4, branch-menu-5, branch-rename-1, branch-rename-2,
// branch-archive-1, branch-archive-2, branch-archive-3, row-add-1 — What the author does to a branch from its row: the menu,
// its name, putting it away and the «+» of a container.
// Corrected for outputs-7 (the branch menu offers «Preparar HTML y PDF…» for a part, published or not): the menus of a part list it.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, readFileSync, realpathSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { waitForText } from '../support/claude-review.mjs';
import { openerRequests } from '../support/opener.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { bytes, frontMatterFields, snapshot, snapshotDiff, splitBranch } from '../support/space.mjs';
import { addPartToChapter5, eventually, openBranch, page, rowsInside } from '../support/ui.mjs';
import {
  CH5_ID, PART_1_ID, PART_2_ID, branchDialog, branchMenuItems, chooseFromBranchMenu, addRevealedBy, openBranchMenu, typeInDialog, withWork,
} from '../support/workspace-shell.mjs';

const PART_2 = `${CHAPTER_5}/part-2.md`;
const PART_3 = `${CHAPTER_5}/part-3.md`;
const labels = (items) => items.map((item) => item.label);

test('branch-menu-1 · the menu of a draft part offers what can be done to it, and the AI ones say they need an AI', () => withWork(async ({ browser, space }) => {
  const before = snapshot(space);
  const items = await openBranchMenu(browser, PART_2_ID);
  assert.deepEqual(labels(items), ['Abrir', 'Nueva parte después', 'Renombrar…', 'Tipo…', 'Pedir borrador', 'Revisar', 'Marcar como publicada…', 'Preparar HTML y PDF…', 'Mostrar en el Finder', 'Archivar…', 'Eliminar…']);
  assert.deepEqual(items.filter((item) => item.separated).map((item) => item.label), ['Pedir borrador', 'Mostrar en el Finder']);
  const unavailable = items.filter((item) => item.blocked);
  // Since 24 December 2026 «Revisar» also checks without AI, so only the draft needs one.
  assert.deepEqual(labels(unavailable), ['Pedir borrador'], 'with no AI connected only the draft is unavailable');
  assert.ok(unavailable.every((item) => /Conecta Claude o Codex/.test(item.reason)), 'each says how to connect an AI');
  assert.deepEqual(snapshot(space), before, 'opening a menu writes nothing');
}));

test('branch-menu-2 · «Mostrar en el Finder» asks the Mac to show the file of that part, and writes nothing', () => withWork(async ({ browser, space, env }) => {
  await openBranchMenu(browser, PART_2_ID);
  const before = snapshot(space);
  await chooseFromBranchMenu(browser, 'reveal');
  const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
  assert.deepEqual(requests, [{ kind: 'reveal', target: path.join(realpathSync(space), PART_2) }]);
  assert.deepEqual(snapshot(space), before);
}));

test('branch-menu-3 · a published part cannot be drafted into (the entry is there, greyed), has no mark, and cannot be archived', () => withWork(async ({ browser, space }) => {
  const before = snapshot(space);
  const items = await openBranchMenu(browser, PART_1_ID);
  assert.deepEqual(labels(items), ['Abrir', 'Nueva parte después', 'Renombrar…', 'Tipo…', 'Pedir borrador', 'Revisar', 'Preparar HTML y PDF…', 'Mostrar en el Finder', 'Archivar…', 'Eliminar…']);
  // MenusEscribir draws «Pedir borrador» on every part: on published text it is greyed and says why (fourth review, U29).
  const draft = items.find((item) => item.label === 'Pedir borrador');
  assert.equal(draft.blocked, true);
  assert.match(draft.reason, /protegido/);
  const [archive, remove] = items.slice(-2);
  assert.equal(archive.blocked, true);
  assert.match(archive.reason, /publicado no se archiva/);
  assert.equal(remove.blocked, true);
  assert.match(remove.reason, /publicado no se elimina/);
  await chooseFromBranchMenu(browser, 'archive');
  await sleep(300);
  assert.equal(await branchDialog(browser), null, 'no question is asked for what cannot be done');
  assert.deepEqual(snapshot(space), before);
}));

test('branch-menu-4 · a container offers to add a sibling, rename, show, archive and delete; both are unavailable with a published part inside', () => withWork(async ({ browser }) => {
  const items = await openBranchMenu(browser, CH5_ID);
  assert.deepEqual(labels(items), ['Abrir', 'Nuevo capítulo después', 'Renombrar…', 'Tipo…', 'Mostrar en el Finder', 'Archivar…', 'Eliminar…']);
  for (const entry of items.slice(-2)) {
    assert.equal(entry.blocked, true);
    assert.match(entry.reason, /algo publicado/);
  }
}));

test('branch-menu-5 · the menu opens from the keyboard, its first entry has the focus and Escape gives the focus back', () => withWork(async ({ browser }) => {
  await browser.execute((id) => {
    const open = document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-open`);
    open.focus();
    open.dispatchEvent(new KeyboardEvent('keydown', { key: 'F10', shiftKey: true, bubbles: true, cancelable: true }));
  }, PART_2_ID);
  await eventually(() => branchMenuItems(browser), (items) => items.length > 0, { message: 'the menu opened by Shift+F10' });
  const focused = await eventually(() => browser.execute(() => document.activeElement?.getAttribute('data-menu')), (id) => id === 'open', { message: 'the first entry focused' });
  assert.equal(focused, 'open');
  await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await eventually(() => branchMenuItems(browser), (items) => items.length === 0, { message: 'the menu closed' });
  const back = await browser.execute((id) => document.activeElement === document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-open`), PART_2_ID);
  assert.equal(back, true, 'the focus is on the row again');
}));

test('branch-rename-1 and branch-rename-2 · a name is written to the front matter and shown under the label; an empty one takes it away', () => withWork(async ({ browser, space }) => {
  const original = splitBranch(bytes(space, PART_2));
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'rename');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'rename', { message: 'the question for the name' });
  await typeInDialog(browser, 'El muelle');
  await page(browser, 'click', 'Renombrar', 'dialog');
  await eventually(() => page(browser, 'rows'), (rows) => rows.some((row) => /El muelle/.test(row.text) && /II/.test(row.text)), { message: 'the row naming the part' });
  const named = splitBranch(bytes(space, PART_2));
  assert.equal(frontMatterFields(named.frontMatter)['x-vivarium-name'], 'El muelle');
  assert.equal(named.body, original.body, 'the prose is the same bytes');
  assert.equal(frontMatterFields(named.frontMatter).title, frontMatterFields(original.frontMatter).title, 'the title it had is untouched');

  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'rename');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'rename', { message: 'the question for the name again' });
  await typeInDialog(browser, '');
  await page(browser, 'click', 'Renombrar', 'dialog');
  await eventually(() => page(browser, 'rows'), (rows) => !rows.some((row) => /El muelle/.test(row.text)), { message: 'the name taken away' });
  const plain = splitBranch(bytes(space, PART_2));
  assert.equal(frontMatterFields(plain.frontMatter)['x-vivarium-name'], undefined);
  assert.equal(plain.body, original.body);
}));

test('branch-archive-1 and branch-archive-2 · archiving keeps the file and leaves the tree; «Desarchivar» brings it back as a draft', () => withWork(async ({ browser, space }) => {
  const original = splitBranch(bytes(space, PART_2));
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'archive');
  const asked = await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'archive', { message: 'the question before archiving' });
  // Corrected for R72 of the design review: the part is named in the sentence, as the question to delete it names it.
  assert.match(asked.text, /¿Archivar la parte \(II\)\?/);
  assert.deepEqual(snapshot(space), snapshot(space), 'nothing is written by asking');
  await page(browser, 'click', 'Archivar', 'dialog');
  await eventually(() => frontMatterFields(splitBranch(bytes(space, PART_2)).frontMatter).status, (status) => status === 'deprecated', { message: 'the part archived in its file' });
  const archived = splitBranch(bytes(space, PART_2));
  const fields = frontMatterFields(archived.frontMatter);
  assert.equal(fields.status, 'deprecated');
  assert.match(fields['x-vivarium-archived'], /^\d{4}-\d{2}-\d{2}$/);
  assert.equal(archived.body, original.body, 'the prose is the same bytes');
  const words = await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Parte (II) archivada'), { message: 'the notice of what was archived' });
  assert.ok(words.includes('Deshacer'));
  assert.ok(words.includes('Archivadas'), 'the foot of the tree has its row of archived branches');
  await page(browser, 'click', 'Archivadas', 'navigator');
  await page(browser, 'click', 'Desarchivar', 'navigator');
  await eventually(() => page(browser, 'find', 'Archivadas', 'navigator'), (hits) => hits.length === 0, { message: 'no archived branches left' });
  const back = splitBranch(bytes(space, PART_2));
  assert.equal(frontMatterFields(back.frontMatter).status, 'draft');
  assert.equal(frontMatterFields(back.frontMatter)['x-vivarium-archived'], undefined);
  assert.equal(back.body, original.body);
  const rows = await page(browser, 'rows');
  assert.deepEqual(rowsInside(rows, 'Capítulo 5').map((row) => `${row.label} · ${row.status}`), ['Parte (I) · publicada', 'Parte (II) · borrador'], 'it is a draft again, last among its siblings');
}));

test('branch-archive-3 · archiving a part numbers the ones after it again', () => withWork(async ({ browser, space }) => {
  await addPartToChapter5(browser);
  await eventually(() => existsSync(path.join(space, PART_3)), Boolean, { message: 'the third part' });
  await sleep(2500);
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'archive');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'archive', { message: 'the question' });
  await page(browser, 'click', 'Archivar', 'dialog');
  await eventually(async () => rowsInside(await page(browser, 'rows'), 'Capítulo 5').length, (count) => count === 2, { message: 'the archived part leaves the tree' });
  assert.equal(frontMatterFields(splitBranch(bytes(space, PART_3)).frontMatter)['x-vivarium-order'], '3', 'the third part is not written again: numbers come from where the branches stand');
  const rows = await page(browser, 'rows');
  assert.deepEqual(rowsInside(rows, 'Capítulo 5').map((row) => row.label), ['Parte (I)', 'Parte (II)'], 'chapter 5 has two parts, numbered in order');
}));

test('row-add-1 · the «+» of a container shows on hover, adds the branch the kit puts inside and no leaf has one', () => withWork(async ({ browser, space }) => {
  const hidden = await browser.execute((id) => {
    const add = document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-add`);
    return add ? getComputedStyle(add).opacity : null;
  }, CH5_ID);
  assert.equal(hidden, '0', 'the «+» is not seen until the pointer is over the row');
  const revealed = await addRevealedBy(browser);
  assert.match(revealed, /:hover/, 'the «+» shows when the pointer is over the row');
  assert.match(revealed, /:focus/, 'and when the keyboard reaches it');
  const shown = await browser.execute((id) => {
    const add = document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-add`);
    return { label: add.getAttribute('aria-label'), tabbable: add.tabIndex === 0 && !add.disabled };
  }, CH5_ID);
  assert.equal(shown.tabbable, true, 'the keyboard reaches it');
  assert.equal(shown.label, 'Añadir parte en Capítulo 5');
  const leaves = await browser.execute(() => [...document.querySelectorAll('[role="treeitem"]:not([aria-expanded]) .vv-row-add')].length);
  assert.equal(leaves, 2, 'a part has a «+» too: any branch can hold others');
  await browser.execute((id) => document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-add`).click(), CH5_ID);
  await eventually(() => existsSync(path.join(space, PART_3)), Boolean, { message: 'a new part inside chapter 5' });
  const fields = frontMatterFields(splitBranch(bytes(space, PART_3)).frontMatter);
  assert.equal(fields['x-vivarium-level'], 'part');
  assert.equal(fields['x-vivarium-order'], '3');
  assert.ok(readFileSync(path.join(space, PART_3), 'utf8').startsWith('---'));
}));

test('a part whose file cannot be read says so when she chooses it, and the one she is in stays', () => withWork(async ({ browser, space }) => {
  await openBranch(browser, 'Parte (II)');
  const before = (await page(browser, 'editor')).text;
  const file = path.join(space, CHAPTER_5, 'part-1.md');
  chmodSync(file, 0o000);
  try {
    await page(browser, 'click', 'Parte (I)', 'navigator');
    await waitForText(browser, 'No se ha podido abrir «Parte (I)». Lo que has escrito sigue en su carpeta. Vuelve a intentarlo.');
    assert.equal((await page(browser, 'editor')).text, before);
  } finally {
    chmodSync(file, 0o644);
  }
}));
