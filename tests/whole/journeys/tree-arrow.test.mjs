// The arrow of a row shows only while something is inside it right now (polish after the author's test): a chapter that
// lost its last part reads as a leaf, and shows the arrow again when it gets another.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { eventually, expandAll, page } from '../support/ui.mjs';
import { branchDialog, chooseFromBranchMenu, openBranchMenu, withWork } from '../support/workspace-shell.mjs';

const EPISODE = 'branches/ep3-harvest-festival';
const WORK = 'tidewater';
const SOLO = `${EPISODE}/solo.md`;
const FOLDER = `${EPISODE}/solo/branch.md`;

function plant(space) {
  const target = path.join(space, WORK, SOLO);
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, '---\ntype: Branch\nx-vivarium-level: chapter\nstatus: draft\nx-vivarium-order: 9\n---\n\nEl texto del capítulo.\n');
}

/** What the row of a branch shows: its arrow, and whether the tree says it opens out. */
const arrowOf = (browser, id) => browser.execute((id) => {
  const row = document.querySelector(`[data-branch="${CSS.escape(id)}"]`);
  return row ? { arrow: Boolean(row.querySelector('.vv-row-toggle:not(.none)')), expanded: row.getAttribute('aria-expanded') } : null;
}, id);

const children = (browser, folder) => browser.execute((folder) => [...document.querySelectorAll('[data-branch]')]
  .map((row) => row.getAttribute('data-branch')).filter((id) => id.startsWith(folder)), folder);

test('polish-1 · a chapter shows the arrow only while it holds a part: it goes with its last part and comes back with the next', () => withWork(async ({ browser }) => {
  assert.deepEqual(await arrowOf(browser, SOLO), { arrow: false, expanded: null }, 'a chapter with no parts shows no arrow');
  await browser.execute((id) => document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-add`).click(), SOLO);
  await eventually(() => arrowOf(browser, FOLDER), (row) => row?.arrow === true, { message: 'the arrow once it holds a part' });
  assert.equal((await arrowOf(browser, FOLDER)).expanded, 'true', 'and it opens out to show it');
  const [part] = await eventually(() => children(browser, `${EPISODE}/solo/part-`), (ids) => ids.length === 1, { message: 'the new part in the tree' });

  await openBranchMenu(browser, part);
  await chooseFromBranchMenu(browser, 'archive');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'archive', { message: 'the question to archive the part' });
  await page(browser, 'click', 'Archivar', 'dialog');
  await eventually(() => children(browser, `${EPISODE}/solo/part-`), (ids) => ids.length === 0, { message: 'the part out of the tree' });
  assert.deepEqual(await arrowOf(browser, FOLDER), { arrow: false, expanded: null }, 'with nothing inside, the chapter shows no arrow');

  await browser.execute((id) => document.querySelector(`[data-branch="${CSS.escape(id)}"] .vv-row-add`).click(), FOLDER);
  await eventually(() => arrowOf(browser, FOLDER), (row) => row?.arrow === true, { message: 'the arrow back with the next part' });
  assert.equal((await children(browser, `${EPISODE}/solo/part-`)).length, 1, 'one part inside again');
}, { beforeOpen: plant }));

test('polish-1 · a folder of roots shows its arrow only while it holds a root', () => withWork(async ({ browser, space }) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  const folders = () => browser.execute(() => [...document.querySelectorAll('vv-root-folder')].map((folder) => ({
    name: folder.getAttribute('aria-label'),
    arrow: Boolean(folder.querySelector('.disclosure:not(.none)')),
    expanded: folder.querySelector('.folder-toggle').getAttribute('aria-expanded'),
    hint: folder.textContent.includes('Arrastra aquí raíces'),
  })));
  const found = await eventually(folders, (list) => list.length >= 2, { message: 'the folders of roots' });
  const empty = found.find((folder) => folder.name === 'vacia');
  const full = found.find((folder) => folder.name === 'clase');
  assert.deepEqual(empty, { name: 'vacia', arrow: false, expanded: null, hint: true }, 'an empty folder shows no arrow, and its hint');
  assert.equal(full.arrow, true, `a folder with roots shows it: ${JSON.stringify(found)}`);
  assert.ok(space);
}, {
  additions: [['roots', 'tidewater/roots']],
  beforeOpen: (space) => {
    mkdirSync(path.join(space, WORK, 'roots/characters/vacia'), { recursive: true });
    mkdirSync(path.join(space, WORK, 'roots/characters/clase'), { recursive: true });
    writeFileSync(path.join(space, WORK, 'roots/characters/clase/ana.md'), '---\ntype: Character\ntitle: Ana\nstatus: draft\n---\n\nAna llegó tarde.\n');
  },
}));
