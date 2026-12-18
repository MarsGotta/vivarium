// Round 6, backlog row deleted-in-versions-panel: a deleted file has no version to open in the Versiones of the open branch, so the panel
// says where it went, with a way there: «Ver Borrados» opens the group at the foot of the tree. With nothing deleted the panel says nothing.
// (The look of the line is judged by tests/whole/design/minor-states.test.mjs.)
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { CHAPTER_5 } from '../support/paths.mjs';
import { chooseVersionsTab } from '../support/versions.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';
import { PART_2_ID, branchDialog, chooseFromBranchMenu, openBranchMenu, withWork } from '../support/workspace-shell.mjs';

const PART_2 = `${CHAPTER_5}/part-2.md`;
const LINE = 'Lo que borraste no sale en esta lista.';

async function deletePart2(browser, space) {
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'delete');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'delete', { message: 'the question before deleting' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, PART_2)), Boolean, { message: 'the file gone from the disk' });
  await eventually(() => page(browser, 'shownWords', null), (list) => list.includes('Borrados'), { message: 'the foot of the tree has its row of deleted files' });
}

test('with nothing deleted the versions of the open branch say nothing of deleted files', () => withWork(async ({ browser }) => {
  await openBranch(browser, 'Parte (I)');
  await chooseVersionsTab(browser);
  const words = await page(browser, 'shownWords', 'panel');
  assert.ok(!words.includes(LINE) && !words.includes('Ver Borrados'), JSON.stringify(words));
}));

test('after a deletion the versions of the open branch say where it went, and «Ver Borrados» opens the list with «Recuperar»', () => withWork(async ({ browser, space }) => {
  await deletePart2(browser, space);
  await openBranch(browser, 'Parte (I)');
  await chooseVersionsTab(browser);
  const words = await eventually(() => page(browser, 'shownWords', 'panel'), (list) => list.includes('Ver Borrados'), { message: 'the line in the versions panel' });
  assert.ok(words.includes(LINE), JSON.stringify(words));
  assert.ok(!(await page(browser, 'shownWords', 'navigator')).includes('Recuperar'), 'the group is closed until the author opens it');
  await page(browser, 'click', 'Ver Borrados', 'panel');
  await eventually(() => page(browser, 'shownWords', 'navigator'), (list) => list.includes('Recuperar'), { message: 'the list of deleted files opened from the line' });
  // The group opens whole above the foot of the lateral: its heading and every row are in sight, none cut under it.
  const seen = await eventually(() => browser.execute(() => {
    const list = document.querySelector('nav[aria-label="Navegador del árbol"] .scroll').getBoundingClientRect();
    return [...document.querySelectorAll('.deleted-head, .deleted-row')].map((item) => { const box = item.getBoundingClientRect(); return [box.top - list.top, list.bottom - box.bottom]; });
  }), (boxes) => boxes.length >= 2 && boxes.every(([top, bottom]) => top >= -1 && bottom >= -1), { message: 'the heading and the rows of Borrados whole above the foot' });
  assert.ok(seen.length >= 2);
  // The name stays on one line, cut in its middle when it is long so that its last place («› Parte (II)») stays, and the whole is in the tooltip.
  const name = await browser.execute(() => {
    const item = document.querySelector('.deleted-row .deleted-name');
    const head = item.querySelector('.deleted-head-part');
    const tail = item.querySelector('.deleted-tail-part');
    const before = tail.getBoundingClientRect().width;
    const row = item.closest('.deleted-row');
    row.style.width = '120px';
    const squeezed = { head: head.scrollWidth > head.clientWidth, tail: tail.getBoundingClientRect().width };
    row.style.width = '';
    return { wrap: getComputedStyle(item).whiteSpace, cut: getComputedStyle(head).textOverflow, title: item.title, text: item.textContent.trim(), tail: tail.textContent.trim(), before, squeezed };
  });
  assert.deepEqual([name.wrap, name.cut], ['nowrap', 'ellipsis']);
  assert.ok(name.title && name.title === name.text, `the whole name in the tooltip: ${JSON.stringify(name)}`);
  assert.ok(name.tail.startsWith('› ') && name.text.endsWith(name.tail), `the last place is the end that stays: ${JSON.stringify(name)}`);
  assert.ok(name.squeezed.head && name.squeezed.tail === name.before, `the start gives way and the part stays whole: ${JSON.stringify(name.squeezed)}`);
}));
