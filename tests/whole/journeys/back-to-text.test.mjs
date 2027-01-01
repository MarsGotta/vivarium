// What the author finds in the text when a root leaves the centre: the part as its file is now, never as it was when she opened it.
// The editor of the part is made anew each time it comes back, and what it is given is what the next save writes.
// gdd:writing-4 (a pause saves), E16 (what another program changed is already here).
import assert from 'node:assert/strict';
import { existsSync, rmSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { outside } from '../support/outside-files.mjs';
import { PART_2 } from '../support/paths.mjs';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { NORA, choosePlace, editInput, inRoots, openRoot } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { eventually, expandAll, openBranch, page, typeAtEnd } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';
import { PART_1_ID, branchDialog, chooseFromBranchMenu, openBranchMenu, typeInDialog } from '../support/workspace-shell.mjs';

const SAVED = ' La marea subía.';
const MORE = ' Y luego bajaba.';
const THEIRS = 'Una gaviota se posó en la barandilla.';
const NAME = 'input[aria-label="Nombre de la raíz"]';

const inFile = (space, words) => eventually(() => text(space, PART_2), (source) => source.includes(words), { message: `«${words.trim()}» in the file` });
const shown = (browser, words) => eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)' && editor.text.includes(words.trim()), {
  timeout: 8000, message: `the part on screen with «${words.trim()}»`,
});

/** Part 2 with words typed at its end that its file already has, and the roots in the lateral. */
const withSavedWords = (run) => inRoots(async (browser, space) => {
  await page(browser, 'click', 'Ramas', 'navigator');
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await typeAtEnd(browser, -1, SAVED, { gap: 10 });
  await inFile(space, SAVED);
  await page(browser, 'click', 'Raíces', 'navigator');
  await run(browser, space);
});

const escape = (browser) => browser.execute((selector) => {
  document.querySelector(selector).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
}, NAME);

const deleteRoot = async (browser, space) => {
  await chooseFromRootMenu(browser, 'Nora Vance', 'Eliminar…');
  await eventually(() => page(browser, 'regionExists', 'dialog'), Boolean, { message: 'the question before deleting' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'the file of the root gone' });
};

/** Goes on writing and waits for the save: the file must keep what it already had, and no question may appear. */
async function goOnWriting(browser, space, words) {
  await typeAtEnd(browser, -1, MORE, { gap: 10 });
  await inFile(space, MORE);
  for (const kept of words) assert.ok(text(space, PART_2).includes(kept.trim()), `the file still has «${kept.trim()}»`);
  assert.equal(await browser.execute(() => document.querySelector('vv-conflict-dialog') !== null), false, 'no question about two versions');
}

test('back-to-text-1 · Escape in the form of a new root comes back to the part with the words saved before, and the next save keeps them', () => withSavedWords(async (browser, space) => {
  await choosePlace(browser);
  await editInput(browser, NAME, 'Casa de Iris');
  await escape(browser);
  await shown(browser, SAVED);
  await goOnWriting(browser, space, [SAVED]);
}));

test('back-to-text-2 · deleting the root on screen comes back to the part with the words saved before, and the next save keeps them', () => withSavedWords(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await deleteRoot(browser, space);
  await shown(browser, SAVED);
  await goOnWriting(browser, space, [SAVED]);
}));

test('back-to-text-3 · what another program writes in the part while a root is on screen is there when the text comes back, by deleting the root or by Escape', () => withSavedWords(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  outside.write(space, PART_2, `${text(space, PART_2).trimEnd()}\n\n${THEIRS}\n`);
  await sleep(2500); // the watcher has told the app by now
  await deleteRoot(browser, space);
  await shown(browser, THEIRS);
  await page(browser, 'click', 'Raíces', 'navigator');
  await choosePlace(browser);
  outside.replace(space, PART_2, THEIRS, `${THEIRS} Era enorme.`);
  await sleep(2500);
  await escape(browser);
  await shown(browser, 'Era enorme.');
  await goOnWriting(browser, space, [SAVED, THEIRS, 'Era enorme.']);
}));

test('back-to-text-4 · letting go of the changes of a root whose file is not there leaves her page and her words where they are', () => withSavedWords(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  rmSync(path.join(space, NORA));
  await typeAtEnd(browser, -1, ' Mira el mar.', { gap: 10 });
  const discard = 'Descartar mis cambios y recargar';
  await eventually(() => page(browser, 'find', discard, 'editor'), (hits) => hits.length > 0, { message: 'the page saying it could not be saved' });
  await page(browser, 'click', discard, 'editor');
  await sleep(1500);
  const editor = await page(browser, 'editor');
  assert.equal(editor.title, 'Nora Vance', 'the root is still on screen');
  assert.ok(editor.text.includes('Mira el mar.'), `with her words: ${editor.text}`);
}));

test('back-to-text-5 · a root read again because another program changed its file does not come back over the part she has gone to meanwhile', () => withSavedWords(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await slow(browser, 'open_root', 5000);
  outside.write(space, NORA, `${text(space, NORA).trimEnd()}\n\nMira el mar.\n`);
  await eventually(() => answersHeld(browser), (held) => held > 0, { timeout: 10_000, message: 'the root being read again' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await shown(browser, SAVED);
  await eventually(() => answersHeld(browser), (held) => held === 0, { timeout: 10_000, message: 'the root that arrives late' });
  await sleep(500);
  await shown(browser, SAVED);
  await goOnWriting(browser, space, [SAVED]);
}));

test('back-to-text-6 · a change of the tree made while the root on screen cannot be read brings the part back with the words saved before', () => withSavedWords(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  rmSync(path.join(space, NORA));
  await sleep(2500); // the watcher has told the app by now
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranchMenu(browser, PART_1_ID);
  await chooseFromBranchMenu(browser, 'rename');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'rename', { message: 'the question for the name' });
  await typeInDialog(browser, 'El muelle');
  await page(browser, 'click', 'Renombrar', 'dialog');
  await shown(browser, SAVED);
  await goOnWriting(browser, space, [SAVED]);
}));
