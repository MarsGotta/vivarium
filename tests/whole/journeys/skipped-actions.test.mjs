// What the author asks for while the open part cannot be saved is not done, since leaving the part would lose her words. The app
// says so where she asked: it never closes the question, nor tells her it is done.
// gdd:writing-13 (a save that fails keeps the text and says it), delete-4, obsolete-1.
import assert from 'node:assert/strict';
import { chmodSync, existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { NORA, inRoots } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { eventually, expandAll, openBranch, page, statusBar, typeAtEnd } from '../support/ui.mjs';

const WORDS = ' Se oyó el ferry.';
const dialog = (browser) => browser.execute(() => document.querySelector('dialog[open]')?.textContent.replace(/\s+/g, ' ').trim() ?? null);
const said = (browser, words) => eventually(() => dialog(browser), (shown) => shown?.includes(words), { timeout: 8000, message: `the question still there, saying «${words}»` });

/** Part 2 with words typed that its folder does not take, and the roots in the lateral. `letSave` gives the folder back. */
const withUnsavedWords = (run) => inRoots(async (browser, space) => {
  const folder = path.join(space, CHAPTER_5);
  await page(browser, 'click', 'Ramas', 'navigator');
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  chmodSync(folder, 0o555);
  try {
    await typeAtEnd(browser, -1, WORDS, { gap: 10 });
    await eventually(() => statusBar(browser), (words) => /sin guardar|no se ha/i.test(words ?? ''), { message: 'the status bar saying it is not saved' });
    await page(browser, 'click', 'Raíces', 'navigator');
    await run(browser, space, () => chmodSync(folder, 0o755));
  } finally {
    chmodSync(folder, 0o755);
  }
});

test('skipped-1 · a root is not said to be deleted while the open part cannot be saved, and it is deleted once it can', () => withUnsavedWords(async (browser, space, letSave) => {
  await chooseFromRootMenu(browser, 'Nora Vance', 'Eliminar…');
  await eventually(() => dialog(browser), Boolean, { message: 'the question before deleting' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await said(browser, 'No se ha podido eliminar y no se ha tocado nada.');
  assert.ok(existsSync(path.join(space, NORA)), 'the root is where it was');
  assert.ok(!(await page(browser, 'shownWords', null)).includes('Recuperar'), 'no notice of a deletion');
  letSave();
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'the root deleted' });
  assert.ok(text(space, PART_2).includes(WORDS.trim()), 'after her words were saved');
}));

test('skipped-2 · a root is not said to be obsolete while the open part cannot be saved, and it is marked once it can', () => withUnsavedWords(async (browser, space, letSave) => {
  await chooseFromRootMenu(browser, 'Nora Vance', 'Marcar como obsoleta…');
  await eventually(() => dialog(browser), Boolean, { message: 'the question' });
  await page(browser, 'click', 'Marcar como obsoleta', 'dialog');
  await said(browser, 'No se ha podido marcar la raíz como obsoleta.');
  assert.ok(!text(space, NORA).includes('deprecated'));
  letSave();
  await page(browser, 'click', 'Marcar como obsoleta', 'dialog');
  await eventually(() => text(space, NORA), (source) => source.includes('status: deprecated'), { message: 'the root marked' });
  assert.ok(text(space, PART_2).includes(WORDS.trim()), 'after her words were saved');
}));
