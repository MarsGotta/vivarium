// gdd:writing-13, gdd:writing-16 — When a save fails, the text stays in the editor, the status bar
// says it is not saved, and the next pause after the folder becomes writable saves it to the same file.
import assert from 'node:assert/strict';
import { chmodSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { appendTo, assertSameBytes } from '../support/bytes.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, listFolder, makeSpace, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, showsPhrase, statusBar, typeAtEnd } from '../support/ui.mjs';

const LAST = 'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.';
const FERRY = 'Se oyó el ferry.';
const NOTHING = 'Luego, nada.';
// "Not saved", as the status bar may say it in Spanish: no guardado, no se ha guardado, no se pudo guardar, sin guardar…
const NOT_SAVED = /\bno\s+(?:est[áa]\s+|se\s+ha\s+|se\s+han\s+|se\s+pudo\s+|se\s+)?guard|\bsin\s+guardar/i;

const readOnly = (space) => chmodSync(path.join(space, CHAPTER_5), 0o555);
const writable = (space) => chmodSync(path.join(space, CHAPTER_5), 0o755);

/** Part 2 open with the folder read-only, "Se oyó el ferry." typed at the end and the 2-second pause waited out. */
async function failedSave(browser, space) {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await sleep(500);
  const original = bytes(space, PART_2);
  const before = snapshot(space);
  readOnly(space);
  const lastKey = await typeAtEnd(browser, -1, ` ${FERRY}`, { gap: 30 });
  const status = await eventually(() => statusBar(browser), (s) => NOT_SAVED.test(s ?? ''), {
    timeout: Math.max(0, lastKey + 4000 - Date.now()),
    message: 'the status bar saying part 2 is not saved, after the 2-second pause',
  });
  return { original, before, lastKey, status };
}

test('writing-13 · with "ch-05-iris" read-only, the pause after "Se oyó el ferry." leaves part-2.md untouched, the text in the editor and the status bar saying it is not saved', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { original, before, lastKey, status } = await failedSave(browser, space);
    await sleep(Math.max(0, lastKey + 4000 - Date.now()));

    const words = await page(browser, 'shownWords', 'statusBar');
    assert.ok(!showsPhrase(words, 'Guardado'), `the status bar still says "Guardado" while part 2 is not saved: ${status}`);
    assert.ok((await statusBar(browser)).match(NOT_SAVED), 'the status bar keeps saying part 2 is not saved');
    const editor = await page(browser, 'editor');
    assert.equal(editor.title, 'Parte (II)', 'part 2 is still the branch in the editor');
    assert.ok(editor.text.includes(FERRY), `the editor still shows "Se oyó el ferry."; it shows: ${editor.text}`);
    assertSameBytes(bytes(space, PART_2), original, 'part-2.md is byte for byte as it was');
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'the failed save wrote nothing anywhere in the space');
  } finally {
    writable(space);
    await app.close();
    removeSpace(space);
  }
});

test('writing-16 · once "ch-05-iris" is writable again, the pause after "Luego, nada." saves both sentences to part-2.md and leaves no other file there', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { original } = await failedSave(browser, space);
    assert.ok((await page(browser, 'editor')).text.includes(FERRY), 'the editor shows "Se oyó el ferry."');

    writable(space);
    const lastKey = await typeAtEnd(browser, -1, ` ${NOTHING}`, { gap: 30 });
    const expected = appendTo(original, LAST, ` ${FERRY} ${NOTHING}`);
    await eventually(() => bytes(space, PART_2), (b) => b.equals(expected), {
      timeout: Math.max(0, lastKey + 4000 - Date.now()),
      message: 'part-2.md holding "Se oyó el ferry." and "Luego, nada." after the pause',
    }).catch(() => assertSameBytes(bytes(space, PART_2), expected, 'part-2.md holds "Se oyó el ferry." and "Luego, nada."'));
    await sleep(1000);
    assert.deepEqual(listFolder(space, CHAPTER_5), ['branch.md', 'part-1.md', 'part-2.md'], '"ch-05-iris" holds exactly branch.md, part-1.md and part-2.md');
  } finally {
    writable(space);
    await app.close();
    removeSpace(space);
  }
});
