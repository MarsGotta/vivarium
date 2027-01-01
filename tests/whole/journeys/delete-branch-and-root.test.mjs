// gdd:delete-branch-and-root — what the author deletes from the tree: a part, a chapter with its parts, a root. A calm question says
// what goes and that a copy stays in the history; the files go from the disk, the tree follows and the history records the
// deletion, with the text still in the version before it. What is published is never deleted.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { CHAPTER_5 } from '../support/paths.mjs';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { NORA, ROOTS, inRoots, openRoot, openRootView } from '../support/roots.mjs';
import { git, snapshot, text } from '../support/space.mjs';
import { eventually, page, rowsInside, typeAtEnd } from '../support/ui.mjs';
import { CH5_ID, PART_2_ID, branchDialog, chooseFromBranchMenu, openBranchMenu, withWork } from '../support/workspace-shell.mjs';

const EPISODE = 'tidewater/branches/ep3-harvest-festival';
const CH6 = `${EPISODE}/ch-06-draft`;
const CH6_ID = 'branches/ep3-harvest-festival/ch-06-draft/branch.md';
const PART_2 = `${CHAPTER_5}/part-2.md`;
const DRAFT_CHAPTER = [['space-additions/ch-06-draft', CH6]];

/** The files the newest version of the space deleted. */
const deletedByLastVersion = (space) => git(space, 'log', '--diff-filter=D', '--name-only', '--format=', '-1').split('\n').filter(Boolean);

test('delete-1 · deleting a part asks first, removes its file, renumbers the tree and the history keeps its text', () => withWork(async ({ browser, space }) => {
  const before = snapshot(space);
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'delete');
  const asked = await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'delete', { message: 'the question before deleting' });
  // Corrected for R72 of the design review (PropEstados «Eliminar»): the branch is named in full, «Capítulo 5 › Parte (II)» (V10 of the verification review), and
  // it stays in «Borrados» at the foot of the tree (U7 of the fourth review).
  assert.match(asked.text, /¿Eliminar Capítulo 5 › Parte \(II\)\?/);
  assert.match(asked.text, /Queda en Borrados, al pie del árbol, por si quieres recuperarla/);
  assert.doesNotMatch(asked.text, /Versiones|historial/, 'one name for the place');
  assert.doesNotMatch(asked.text, /piezas/, 'a part holds nothing else');
  assert.deepEqual(snapshot(space), before, 'asking writes nothing');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, PART_2)), Boolean, { message: 'the file gone from the disk' });
  const words = await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Parte (II) eliminada'), { message: 'the notice of what was deleted' });
  assert.ok(words.includes('Recuperar'), 'the notice offers the way back');
  assert.ok(!words.includes('Deshacer'));
  const rows = await eventually(() => page(browser, 'rows'), (list) => rowsInside(list, 'Capítulo 5').length === 1, { message: 'the part leaves the tree' });
  assert.deepEqual(rowsInside(rows, 'Capítulo 5').map((row) => row.label), ['Parte (I)']);
  assert.deepEqual(deletedByLastVersion(space), [PART_2], 'the deletion is a version of its own');
  assert.match(git(space, 'show', `HEAD~1:${PART_2}`), /El muelle olía a sal/, 'the version before still holds the text');
  assert.equal(git(space, 'status', '--porcelain'), '', 'nothing is left over');
}));

test('delete-2 · deleting a chapter says how many pieces go with it and removes its whole folder', () => withWork(async ({ browser, space }) => {
  await openBranchMenu(browser, CH6_ID);
  await chooseFromBranchMenu(browser, 'delete');
  const asked = await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'delete', { message: 'the question before deleting' });
  // Corrected for S7 of the second review: a branch that is not the one open is named with the branch that holds it.
  assert.match(asked.text, /¿Eliminar Episodio 3 › Capítulo \d+\?/);
  assert.match(asked.text, /Se borra con las 2 piezas que contiene\./);
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, CH6)), Boolean, { message: 'the folder gone from the disk' });
  await eventually(() => page(browser, 'rows'), (list) => !list.some((row) => /Capítulo 6/.test(row.label)), { message: 'the chapter and its parts leave the tree' });
  assert.deepEqual(deletedByLastVersion(space).sort(), ['branch.md', 'part-1.md', 'part-2.md'].map((name) => `${CH6}/${name}`));
  assert.ok(existsSync(path.join(space, CHAPTER_5, 'part-1.md')), 'what is next to it stays');
  assert.equal(git(space, 'status', '--porcelain'), '');
}, { additions: DRAFT_CHAPTER }));

test('delete-3 · what is published is not deleted: the menu says so and nothing is asked', () => withWork(async ({ browser, space }) => {
  const before = snapshot(space);
  const items = await openBranchMenu(browser, CH5_ID);
  const remove = items.find((item) => item.id === 'delete');
  assert.equal(remove.blocked, true);
  assert.match(remove.reason, /algo publicado/);
  await chooseFromBranchMenu(browser, 'delete');
  assert.equal(await branchDialog(browser), null);
  assert.deepEqual(snapshot(space), before);
}));

test('delete-4 · deleting a root removes its file, it leaves the list, and the history keeps it', () => inRoots(async (browser, space) => {
  await chooseFromRootMenu(browser, 'Nora Vance', 'Eliminar…');
  const text = await eventually(() => browser.execute(() => document.querySelector('dialog[open]')?.textContent.replace(/\s+/g, ' ').trim() ?? ''), Boolean, { message: 'the question before deleting' });
  assert.match(text, /¿Eliminar «Nora Vance»\?/);
  assert.match(text, /Queda en Borrados, al pie del árbol, por si quieres recuperarla/);
  assert.ok(existsSync(path.join(space, NORA)), 'asking writes nothing');
  // The only red is on the action that deletes (owner-decisions.md, 13 December).
  assert.equal(await browser.execute(() => [...document.querySelectorAll('dialog[open] ki-button')].find((button) => button.textContent.trim() === 'Eliminar').getAttribute('tone')), 'danger');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'the file gone from the disk' });
  await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length === 0, { message: 'the root leaves the list' });
  // The row goes as soon as the file does; the version of the deletion is in its branch a moment later, once git has run.
  await eventually(() => deletedByLastVersion(space), (files) => files.includes(NORA), { message: 'the deletion is a version of its own' });
  assert.deepEqual(deletedByLastVersion(space), [NORA]);
  assert.match(git(space, 'show', `HEAD~1:${NORA}`), /Nora/);
  assert.equal(git(space, 'status', '--porcelain'), '');
}));

/** Deletes part 2 of chapter 5 through its menu and waits until the foot of the tree offers it back. */
async function deletePart2(browser, space) {
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'delete');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'delete', { message: 'the question before deleting' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, PART_2)), Boolean, { message: 'the file gone from the disk' });
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Borrados'), { message: 'the foot of the tree has its row of deleted files' });
}

test('delete-1, E15 · the root on its page stays when a part is deleted beside it, and what she writes on in it is saved', () => withWork(async ({ browser, space }) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.'), { message: 'the text of the root' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await deletePart2(browser, space);
  await openRootView(browser, 'Nora Vance');
  await typeAtEnd(browser, 0, ' Nadie miraba.');
  await eventually(() => text(space, NORA), (source) => source.includes('Nadie miraba.'), { message: 'what she writes on saved in the root' });
}, { additions: [['roots', ROOTS]] }));

// gdd:deleted-in-the-app — the deleted part is listed quietly at the foot of the tree and «Recuperar» gives it back from the history.
test('deleted-1 · «Borrados» lists the deleted part and «Recuperar» puts it back at its path with the same bytes', () => withWork(async ({ browser, space }) => {
  const original = readFileSync(path.join(space, PART_2));
  await deletePart2(browser, space);
  await page(browser, 'click', 'Borrados', 'navigator');
  const words = await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Recuperar'), { message: 'the list of deleted files opens' });
  assert.ok(words.some((word) => /Capítulo 5 › Parte \(II\)/.test(word)), `the deleted part is named with its chapter, as the tree named it: ${JSON.stringify(words.filter((word) => /part-2|Capítulo|Parte/.test(word)))}`);
  // Its two halves are drawn apart, so that a long chapter name is cut and the part never is: the space between them stays.
  const gap = await browser.execute(() => {
    const [head, tail] = ['.deleted-head-part', '.deleted-tail-part'].map((part) => document.querySelector(`.deleted-row ${part}`));
    const mark = document.createRange();
    mark.setStart(tail.firstChild, tail.textContent.indexOf('›'));
    mark.setEnd(tail.firstChild, tail.textContent.indexOf('›') + 1);
    return mark.getBoundingClientRect().left - head.getBoundingClientRect().right;
  });
  assert.ok(gap >= 2, `a space stands before «›»: ${gap}`);
  await page(browser, 'click', 'Recuperar', 'navigator');
  await eventually(() => existsSync(path.join(space, PART_2)), Boolean, { message: 'the file is back' });
  assert.deepEqual(readFileSync(path.join(space, PART_2)), original, 'the same bytes as before it was deleted');
  await eventually(() => page(browser, 'find', 'Borrados', 'navigator'), (hits) => hits.length === 0, { message: 'nothing is left to recover' });
  const rows = await eventually(() => page(browser, 'rows'), (list) => rowsInside(list, 'Capítulo 5').length === 2, { message: 'the part is in the tree again' });
  assert.deepEqual(rowsInside(rows, 'Capítulo 5').map((row) => row.label), ['Parte (I)', 'Parte (II)']);
}));

test('deleted-2 · «Recuperar» refuses with a clear line when something now occupies the path, and touches nothing', () => withWork(async ({ browser, space }) => {
  await deletePart2(browser, space);
  writeFileSync(path.join(space, PART_2), 'Otro texto, puesto ahí desde fuera.\n');
  await page(browser, 'click', 'Borrados', 'navigator');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Recuperar'), { message: 'the list of deleted files opens' });
  await page(browser, 'click', 'Recuperar', 'navigator');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.some((word) => /ya hay otro archivo en su sitio/.test(word)), { message: 'the line that says why' });
  assert.equal(readFileSync(path.join(space, PART_2), 'utf8'), 'Otro texto, puesto ahí desde fuera.\n', 'what is there is left as it is');
}));

test('deleted-3 · the notice after deleting offers «Recuperar» and it brings the part back', () => withWork(async ({ browser, space }) => {
  const original = readFileSync(path.join(space, PART_2));
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'delete');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'delete', { message: 'the question before deleting' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Parte (II) eliminada') && list.includes('Recuperar'), { message: 'the notice with its action' });
  await page(browser, 'click', 'Recuperar');
  await eventually(() => existsSync(path.join(space, PART_2)), Boolean, { message: 'the file is back' });
  assert.deepEqual(readFileSync(path.join(space, PART_2)), original);
}));

test('deleted-4 · scrolled to the end, the last deleted entry, its detail and «Recuperar» are fully in view above the footer', () => withWork(async ({ browser, space }) => {
  await deletePart2(browser, space);
  await page(browser, 'click', 'Borrados', 'navigator');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Recuperar'), { message: 'the list opens' });
  const seen = await eventually(() => browser.execute(() => {
    const scrollers = [...document.querySelectorAll('nav .scroll')];
    for (const box of scrollers) box.scrollTop = box.scrollHeight;
    const foot = document.querySelector('nav .footer');
    const row = document.querySelector('nav .deleted-row');
    if (!row || !foot) return null;
    const edge = foot.getBoundingClientRect().top;
    const parts = [row, row.querySelector('.vv-row-sub'), row.querySelector('.deleted-restore')].map((el) => el.getBoundingClientRect());
    return { edge, bottoms: parts.map((box) => Math.round(box.bottom)) };
  }), (value) => value !== null, { message: 'the entry measured' });
  for (const bottom of seen.bottoms) assert.ok(bottom <= seen.edge + 0.5, `a part of the entry ends at ${bottom}, below the footer edge ${seen.edge}`);
}));

test('deleted-5 · «Recuperar» right after deleting a chapter brings back every part it held', () => withWork(async ({ browser, space }) => {
  const held = () => ['branch.md', 'part-1.md', 'part-2.md'].map((name) => (existsSync(path.join(space, CH6, name)) ? readFileSync(path.join(space, CH6, name), 'utf8') : null));
  const before = held();
  await openBranchMenu(browser, CH6_ID);
  await chooseFromBranchMenu(browser, 'delete');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'delete', { message: 'the question before deleting' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Recuperar'), { message: 'the notice with its action' });
  await page(browser, 'click', 'Recuperar');
  await eventually(held, (now) => now.every((bytes) => bytes !== null), { message: 'the chapter and its parts are back' });
  assert.deepEqual(held(), before, 'the same bytes as before it was deleted');
  await eventually(() => page(browser, 'find', 'Borrados', 'navigator'), (hits) => hits.length === 0, { message: 'nothing is left to recover' });
}, { additions: DRAFT_CHAPTER }));

test('deleted-6 · «Recuperar» in the notice says why when something now occupies the path, and touches nothing', () => withWork(async ({ browser, space }) => {
  await deletePart2(browser, space);
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Parte (II) eliminada') && list.includes('Recuperar'), { message: 'the notice with its action' });
  writeFileSync(path.join(space, PART_2), 'Otro texto, puesto ahí desde fuera.\n');
  await page(browser, 'click', 'Recuperar');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.some((word) => /ya hay otro archivo en su sitio/.test(word)), { message: 'the notice that says why' });
  assert.equal(readFileSync(path.join(space, PART_2), 'utf8'), 'Otro texto, puesto ahí desde fuera.\n', 'what is there is left as it is');
}));

test('archived-1 · «Deshacer» in the notice of a part archived says so when it cannot be written', () => withWork(async ({ browser, space }) => {
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'archive');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'archive', { message: 'the question before archiving' });
  await page(browser, 'click', 'Archivar', 'dialog');
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Parte (II) archivada') && list.includes('Deshacer'), { message: 'the notice with its action' });
  const archived = readFileSync(path.join(space, PART_2));
  const folder = path.join(space, CHAPTER_5);
  chmodSync(folder, 0o555);
  try {
    await page(browser, 'click', 'Deshacer');
    await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('No se ha podido desarchivar. Vuelve a intentarlo.'), { message: 'the notice that says it was refused' });
  } finally {
    chmodSync(folder, 0o755);
  }
  assert.deepEqual(readFileSync(path.join(space, PART_2)), archived, 'the part stays as it was archived');
}));
