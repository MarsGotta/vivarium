// gdd:writing-13, gdd:writing-16 — When a save fails, the text stays in the editor, the status bar
// says it is not saved, and the next pause after the folder becomes writable saves it to the same file.
import assert from 'node:assert/strict';
import { chmodSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { appendTo, assertSameBytes } from '../support/bytes.mjs';
import { mountExfat } from '../support/exfat.mjs';
import { CHAPTER_5, PART_2, ROOT } from '../support/paths.mjs';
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

// The window the app allows is the app's own: its smallest size is in its configuration, so the check
// takes it from there. A failed save has to be seen at that size too, because the author may work in it.
const smallestWindow = () => {
  const [main] = JSON.parse(readFileSync(path.join(ROOT, 'src-tauri', 'tauri.conf.json'), 'utf8')).app.windows;
  assert.ok(Number.isFinite(main.minWidth) && Number.isFinite(main.minHeight), 'the app declares the smallest window it allows (minWidth and minHeight)');
  return { width: main.minWidth, height: main.minHeight };
};

test('writing-13 · variation: in the smallest window the app allows, the status bar is whole on screen and says part 2 is not saved', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const smallest = smallestWindow();
    await browser.setWindowSize(smallest.width, smallest.height);
    const viewport = await eventually(() => page(browser, 'viewport'), (v) => v.height <= smallest.height + 1 && v.width <= smallest.width + 1, {
      timeout: 5000,
      message: `the window taking its smallest size, ${smallest.width}×${smallest.height}`,
    });
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    await sleep(500);
    const original = bytes(space, PART_2);
    const before = snapshot(space);
    readOnly(space);
    const lastKey = await typeAtEnd(browser, -1, ` ${FERRY}`, { gap: 30 });
    await sleep(Math.max(0, lastKey + 3500 - Date.now())); // the 2-second pause, and time to show what it found

    const box = await page(browser, 'regionBox', 'statusBar');
    assert.ok(box, `the page has no status bar at all in a ${viewport.width}×${viewport.height} window`);
    assert.ok(
      box.top >= 0 && box.bottom <= viewport.height + 0.5,
      `the status bar (from ${box.top} to ${box.bottom}) is cut off by a ${viewport.height}-point window: the author cannot see whether part 2 is saved`,
    );
    const saying = box.texts.filter((t) => NOT_SAVED.test(t.text));
    assert.ok(saying.length > 0, `the status bar does not say part 2 is not saved: ${JSON.stringify(box.texts.map((t) => t.text))}`);
    for (const t of saying) {
      assert.ok(
        t.top >= 0 && t.bottom <= viewport.height + 0.5 && t.left >= 0 && t.right <= viewport.width + 0.5,
        `"${t.text}" is cut off by the window: ${JSON.stringify(t)} in ${viewport.width}×${viewport.height}`,
      );
    }
    assert.ok((await page(browser, 'editor')).text.includes(FERRY), 'the editor still shows "Se oyó el ferry."');
    assertSameBytes(bytes(space, PART_2), original, 'part-2.md is byte for byte as it was');
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'the failed save wrote nothing anywhere in the space');
  } finally {
    writable(space);
    await app.close();
    removeSpace(space);
  }
});

// A save that cannot be made safely is not made. On a volume that cannot exchange two files atomically
// (exFAT, FAT, some network shares) a plain rename would replace whatever another program wrote after
// the last look at the file, and nothing could tell: Vivarium does not save there, the text stays in the
// editor and the status bar says it is not saved (the person's answer, 2026-12-09: the author space on
// the Mac's own APFS disk is what v1 supports). Nothing is written in the space, no scratch file included.
test('writing-13 · variation: on a volume that cannot exchange two files (exFAT), the pause after "Se oyó el ferry." leaves part-2.md untouched, the text in the editor, the status bar saying it is not saved and nothing new in the folder', async () => {
  const volume = mountExfat();
  let app;
  try {
    const space = makeSpace({ root: volume.root });
    app = await launchApp(space);
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    await sleep(500);
    const original = bytes(space, PART_2);
    const before = snapshot(space);
    const listing = listFolder(space, CHAPTER_5); // the volume adds its own "._" files beside the ones it was given
    const lastKey = await typeAtEnd(browser, -1, ` ${FERRY}`, { gap: 30 });
    const status = await eventually(() => statusBar(browser), (s) => NOT_SAVED.test(s ?? ''), {
      timeout: Math.max(0, lastKey + 4000 - Date.now()),
      message: 'the status bar saying part 2 is not saved, after the 2-second pause, on a volume that cannot exchange two files',
    });
    await sleep(Math.max(0, lastKey + 4500 - Date.now()));

    const words = await page(browser, 'shownWords', 'statusBar');
    assert.ok(!showsPhrase(words, 'Guardado'), `the status bar says "Guardado" while part 2 is not saved: ${status}`);
    assert.ok((await statusBar(browser)).match(NOT_SAVED), 'the status bar keeps saying part 2 is not saved');
    assert.ok((await page(browser, 'editor')).text.includes(FERRY), 'the editor still shows "Se oyó el ferry."');
    assertSameBytes(bytes(space, PART_2), original, 'part-2.md is byte for byte as it was: nothing was saved there');
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'the refused save wrote nothing anywhere in the space, no scratch file included');
    assert.deepEqual(listFolder(space, CHAPTER_5), listing, '"ch-05-iris" holds exactly the files it held before the pause: no scratch file is left beside part-2.md');
  } finally {
    await app?.close();
    volume.unmount();
  }
});
