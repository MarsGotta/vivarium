// gdd:publish-7, publish-8, publish-10, publish-11, publish-16 … publish-20 — Marking a part as
// published without losing a word or a date: the words typed a moment before go to disk with the
// mark, a write that cannot be made says so and can be tried again, another program's change is
// never written over, and a part already published keeps its publication as it stands.
import assert from 'node:assert/strict';
import { chmodSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { appendTo, assertSameBytes } from '../support/bytes.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import {
  COPY,
  LAST_PARAGRAPH,
  LATER,
  MARGIN_LINE,
  TYPED,
  TODAY,
  dialogWords,
  dismissCycleClose,
  fixturePart2,
  frontMatterOf,
  holdPublish,
  makePublishSpace,
  markedBytes,
  openDialogFromTitleBar,
  openPart2,
  barOffers,
  part2Row,
  pressConfirm,
  pressReview,
  publishEnv,
  waitForDialog,
  watchFile,
  withLineAtEnd,
} from '../support/publish.mjs';
import { slipsOf } from '../support/norm.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page, typeAtEnd } from '../support/ui.mjs';

const MARK = `x-vivarium-published: ${TODAY}`;
const readOnly = (space) => chmodSync(path.join(space, CHAPTER_5), 0o555);
const writable = (space) => chmodSync(path.join(space, CHAPTER_5), 0o755);

/** Types " Fin." at the end of the last paragraph and opens the publish dialog before the pause that would save it. */
async function typeAndOpenDialog(browser, space) {
  await openPart2(browser);
  await sleep(500);
  const original = bytes(space, PART_2);
  await typeAtEnd(browser, -1, TYPED, { gap: 20 });
  await page(browser, 'click', COPY.mark, 'titleBar');
  await waitForDialog(browser);
  const typed = await page(browser, 'editor');
  assert.ok(typed.text.includes('Fin.'), `the editor shows the typed word; it shows: ${typed.text}`);
  assert.equal(bytes(space, PART_2).includes('Fin.'), false, 'the typed word is not saved yet when the dialog is open');
  return { original, withWords: appendTo(original, LAST_PARAGRAPH, TYPED) };
}

/** The question that asks which version to keep, showing both versions behind «Ver diferencias» (E16). */
async function waitForVersionChoice(browser) {
  await eventually(() => page(browser, 'find', 'Ver diferencias', null), (hits) => hits.length > 0, { message: 'Vivarium asking which version to keep' });
  await page(browser, 'click', 'Ver diferencias', null);
  const both = (words) => words.join(' ').includes('Fin.') && words.join(' ').includes(MARGIN_LINE);
  return eventually(() => page(browser, 'shownWords', null), both, {
    timeout: 8000,
    interval: 100,
    message: `Vivarium asking which version to keep, showing "${MARGIN_LINE}" and "Fin."`,
  });
}

test('publish-7 · marking published right after typing keeps the new words: they and the mark go to disk together and stay', async () => {
  const space = makePublishSpace();
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    const { original, withWords } = await typeAndOpenDialog(browser, space);
    await pressConfirm(browser);

    const expected = markedBytes(withWords, TODAY);
    await eventually(() => bytes(space, PART_2), (now) => now.equals(expected), {
      timeout: 10_000,
      message: '"part-2.md" holding the typed "Fin.", "status: stable" and "x-vivarium-published: 2026-12-09"',
    });
    const text = bytes(space, PART_2).toString('utf8');
    assert.ok(text.includes('Fin.'), '"part-2.md" holds the typed "Fin."');
    assert.equal(frontMatterOf(space).status, 'stable', 'the front matter reads "status: stable"');
    assert.equal(frontMatterOf(space)['x-vivarium-published'], TODAY, `the front matter reads "${MARK}"`);

    await sleep(2500); // the pause that would have saved the words, with no more typing
    assertSameBytes(bytes(space, PART_2), expected, '2 seconds later, with no more typing, "part-2.md" still holds all three');
    assert.equal(original.includes('Fin.'), false, 'the part had no "Fin." before the author typed it');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-20 · «Revisar» reads the part published right after typing: the words that went with the mark are saved ones', async () => {
  const space = makePublishSpace();
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await typeAndOpenDialog(browser, space);
    await pressConfirm(browser);
    await dismissCycleClose(browser);
    assert.ok(bytes(space, PART_2).includes('Fin.'), 'the typed word is in the file with the mark');
    const words = await pressReview(browser);
    assert.equal(slipsOf(words), 3, `the panel counts the three slips of the part; it shows: ${words.join(' | ')}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-8 · when the part cannot be written, nothing says it was published and the file never held the words without the mark', async () => {
  const space = makePublishSpace();
  const before = snapshot(space);
  const original = bytes(space, PART_2);
  const hold = holdPublish();
  const watcher = watchFile(space, { first: 'Fin.', second: 'x-vivarium-published' });
  const app = await launchApp(space, { env: publishEnv({ hold }) });
  let broken = null;
  try {
    const { browser } = app;
    await typeAndOpenDialog(browser, space);
    await pressConfirm(browser, { hold, during: () => readOnly(space) });

    const words = await eventually(() => dialogWords(browser), (now) => now.includes(COPY.failed), {
      timeout: 10_000,
      message: `the dialog saying "${COPY.failed}"`,
    });
    assert.ok(words.includes(COPY.failed), `the dialog stays open and says "${COPY.failed}"`);

    assertSameBytes(bytes(space, PART_2), original, '"part-2.md" is byte for byte as it was, with neither "Fin." nor the mark');
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes('Fin.'), `the editor still shows the typed "Fin."; it shows: ${editor.text}`);
    const row = await part2Row(browser);
    assert.notEqual(row?.status, 'publicada', 'the navigator does not show part 2 as "publicada"');
    assert.ok((await page(browser, 'find', COPY.mark, 'titleBar')).length > 0, 'the title bar still offers "Marcar como publicada"');
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'the failed write wrote nothing anywhere in the space');
  } finally {
    broken = await watcher.stop();
    writable(space);
    await app.close();
    hold.release();
    hold.dispose();
    removeSpace(space);
  }
  assert.equal(broken, null, `at no moment did the file hold one without the other: ${broken}`);
});

test('publish-19 · pressing again once the part can be written marks it, with the words still unsaved, in one write', async () => {
  const space = makePublishSpace();
  const original = bytes(space, PART_2);
  const withWords = appendTo(original, LAST_PARAGRAPH, TYPED);
  const hold = holdPublish();
  const watcher = watchFile(space, { first: 'Fin.', second: MARK });
  const app = await launchApp(space, { env: publishEnv({ hold }) });
  let broken = null;
  try {
    const { browser } = app;
    await typeAndOpenDialog(browser, space);
    // publish-8: the folder turns read-only once Vivarium has read the part, and the write fails.
    await pressConfirm(browser, { hold, during: () => readOnly(space) });
    await eventually(() => dialogWords(browser), (now) => now.includes(COPY.failed), {
      timeout: 10_000,
      message: `the dialog saying "${COPY.failed}"`,
    });
    assertSameBytes(bytes(space, PART_2), original, 'the first press wrote nothing');

    // The folder is writable again and the author has typed nothing more: the same dialog is pressed again.
    writable(space);
    await pressConfirm(browser, { hold, during: () => undefined });

    const expected = markedBytes(withWords, TODAY);
    await eventually(() => bytes(space, PART_2), (now) => now.equals(expected), {
      timeout: 10_000,
      message: '"part-2.md" holding "Fin.", "status: stable" and "x-vivarium-published: 2026-12-09"',
    });
    const text = bytes(space, PART_2).toString('utf8');
    assert.equal(text.split('Fin.').length - 1, 1, '"part-2.md" holds "Fin." once');
    assert.equal(text.split(MARK).length - 1, 1, `"part-2.md" holds "${MARK}" once`);
    assertSameBytes(bytes(space, PART_2), expected, 'every other byte is as it was before the first press');

    await eventually(() => page(browser, 'regionExists', 'topDialog'), (open) => open === false, {
      timeout: 5000,
      message: 'the dialog closing after the mark was written',
    });
    await dismissCycleClose(browser);
    const row = await part2Row(browser);
    assert.equal(row?.status, 'publicada', 'the navigator shows part 2 marked "publicada"');
  } finally {
    broken = await watcher.stop();
    writable(space);
    await app.close();
    hold.release();
    hold.dispose();
    removeSpace(space);
  }
  assert.equal(broken, null, `at no moment since the first press did the file hold "Fin." without "${MARK}": ${broken}`);
});

test('publish-10 · words not yet saved and a change from another program: marking writes nothing and says why', async () => {
  const space = makePublishSpace();
  const original = bytes(space, PART_2);
  const theirs = withLineAtEnd(original, MARGIN_LINE);
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await typeAndOpenDialog(browser, space);
    writeFileSync(path.join(space, PART_2), theirs);

    await pressConfirm(browser);
    const words = await eventually(() => dialogWords(browser), (now) => now.includes(COPY.outside), {
      timeout: 10_000,
      message: `the dialog saying "${COPY.outside}"`,
    });
    assert.ok(words.includes(COPY.outside), `the dialog stays open and says "${COPY.outside}"`);

    assertSameBytes(bytes(space, PART_2), theirs, '"part-2.md" holds exactly the bytes the other program left');
    const row = await part2Row(browser);
    assert.notEqual(row?.status, 'publicada', 'the navigator does not show part 2 as "publicada"');
    assert.ok((await page(browser, 'find', COPY.mark, 'titleBar')).length > 0, 'the title bar still offers "Marcar como publicada"');

    await sleep(2500); // the pause that would have saved the words, with no more typing
    assertSameBytes(bytes(space, PART_2), theirs, '2 seconds later "part-2.md" still holds exactly the bytes the other program left');
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes('Fin.'), `the editor still shows the typed "Fin."; it shows: ${editor.text}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-17 · a change from another program lands while the confirmation is being written, with words not yet saved: nothing is written and both versions are put to the author', async () => {
  const space = makePublishSpace();
  const original = bytes(space, PART_2);
  const theirs = withLineAtEnd(original, MARGIN_LINE);
  const hold = holdPublish();
  const app = await launchApp(space, { env: publishEnv({ hold }) });
  try {
    const { browser } = app;
    await typeAndOpenDialog(browser, space);
    await pressConfirm(browser, { hold, during: () => writeFileSync(path.join(space, PART_2), theirs) });

    const words = await eventually(() => dialogWords(browser), (now) => now.includes(COPY.outside), {
      timeout: 10_000,
      message: `the dialog saying "${COPY.outside}"`,
    });
    assert.ok(words.includes(COPY.outside), `the dialog stays open and says "${COPY.outside}"`);

    const now = bytes(space, PART_2);
    assertSameBytes(now, theirs, '"part-2.md" holds exactly the bytes the other program left, with neither "Fin." nor the mark');
    assert.equal(now.includes('Fin.'), false, '"part-2.md" holds no "Fin."');
    assert.equal(now.includes('x-vivarium-published'), false, '"part-2.md" holds no "x-vivarium-published" line');

    await sleep(2500); // 2 seconds later, with no more typing
    assertSameBytes(bytes(space, PART_2), theirs, '2 seconds later "part-2.md" still holds exactly those bytes');
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes('Fin.'), `the editor still shows the typed "Fin."; it shows: ${editor.text}`);
    await waitForVersionChoice(browser);
  } finally {
    await app.close();
    hold.release();
    hold.dispose();
    removeSpace(space);
  }
});

/** A published part's bar offers «Copiar para publicar», and neither the bar nor its «⋯» menu offers a marking or a state change. */
async function assertNoSecondMarking(browser) {
  const { bar, menu } = await eventually(() => barOffers(browser), ({ bar }) => bar.includes(COPY.copyShort), { message: 'the bar of a published part' });
  // Since 24 December 2026 «Revisar» is also the check, and stays on a published part; only the marking goes.
  assert.ok(!bar.includes(COPY.mark), `the title bar does not offer "${COPY.mark}": ${bar.join(' | ')}`);
  assert.deepEqual(menu.filter((item) => /Marcar como publicada|Aprobar|Programar|programación/.test(item)), [], `the «⋯» menu offers no marking: ${menu.join(' | ')}`);
}

const publishedHeader = (browser) => browser.execute(() => document.querySelector('vv-part-meta .published-on')?.textContent.replace(/\s+/g, ' ').trim() ?? null);

test('publish-11 · a published part offers no second marking and keeps its first day; nothing is written', async () => {
  const space = makePublishSpace({ part2: markedBytes(fixturePart2(), TODAY) });
  const original = bytes(space, PART_2);
  assert.equal(frontMatterOf(space)['x-vivarium-published'], TODAY, 'part 2 was marked published on 9 December 2026');
  const app = await launchApp(space, { env: publishEnv({ today: LATER }) });
  try {
    const { browser } = app;
    await openPart2(browser);
    // 13 December (PropBarra `publicada`, R53): the bar of a published part has no «Comprobar»; what shows it is published is the
    // bar's «Copiar para publicar» and the header's badge with its day.
    const header = await eventually(() => publishedHeader(browser), Boolean, { message: 'the published header' });
    assert.match(header, /^mié 9 dic · \d+ min de lectura$/, 'the header says the first day, short, before how long it reads');
    assert.equal((await page(browser, 'find', 'Publicada', 'editor')).length, 1, 'the «Publicada» badge');
    await sleep(500);
    const before = snapshot(space);
    await assertNoSecondMarking(browser);
    await sleep(1500); // a write would have landed by now

    assertSameBytes(bytes(space, PART_2), original, '"part-2.md" is byte for byte as it was');
    assert.equal(frontMatterOf(space)['x-vivarium-published'], TODAY, `"part-2.md" still reads "x-vivarium-published: ${TODAY}"`);
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'every file of the space is as it was');
    const row = await part2Row(browser);
    assert.equal(row?.status, 'publicada', 'the navigator still shows part 2 marked "publicada"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-16 · a stable part with no day stays published and shows «Publicada» without a day', async () => {
  const stable = Buffer.from(fixturePart2().toString('utf8').replace('status: draft', 'status: stable'), 'utf8');
  const space = makePublishSpace({ part2: stable });
  const original = bytes(space, PART_2);
  assert.equal(frontMatterOf(space).status, 'stable', 'the front matter of "part-2.md" reads "status: stable"');
  assert.equal(frontMatterOf(space)['x-vivarium-published'], undefined, 'the front matter holds no "x-vivarium-published" line');
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    await eventually(() => page(browser, 'find', 'Publicada', 'editor'), (matches) => matches.length === 1, { message: 'the «Publicada» badge, with no day beside it' });
    assert.equal(await publishedHeader(browser), null, 'no day is shown');
    await sleep(500);
    const before = snapshot(space);
    await assertNoSecondMarking(browser);
    await sleep(1500);

    assert.equal(frontMatterOf(space)['x-vivarium-published'], undefined, '"part-2.md" still has no "x-vivarium-published" line');
    assertSameBytes(bytes(space, PART_2), original, '"part-2.md" is byte for byte as it was');
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'every file of the space is byte for byte as it was');
    const row = await part2Row(browser);
    assert.equal(row?.status, 'publicada', 'the navigator shows part 2 marked "publicada"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-18 · another program marks the part published while the dialog is open: its publication stands and nothing is written', async () => {
  const space = makePublishSpace();
  const original = bytes(space, PART_2);
  const theirs = markedBytes(original, '2026-12-08');
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(500);
    await openDialogFromTitleBar(browser);

    writeFileSync(path.join(space, PART_2), theirs);

    await pressConfirm(browser);
    await eventually(() => part2Row(browser), (row) => row?.status === 'publicada', {
      timeout: 10_000,
      message: 'the navigator showing part 2 marked "publicada"',
    });
    await sleep(1500); // a write would have landed by now

    assertSameBytes(bytes(space, PART_2), theirs, '"part-2.md" is byte for byte as the other program left it');
    assert.equal(frontMatterOf(space)['x-vivarium-published'], '2026-12-08', '"part-2.md" still reads "x-vivarium-published: 2026-12-08"');
    const row = await part2Row(browser);
    assert.equal(row?.status, 'publicada', 'the navigator shows part 2 marked "publicada"');
    assert.equal((await page(browser, 'find', COPY.mark, 'titleBar')).length, 0, 'the title bar does not offer "Marcar como publicada"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-21 · a part that cannot be read when she asks to mark it says so, instead of doing nothing', async () => {
  const space = makePublishSpace();
  const file = path.join(space, PART_2);
  let app;
  try {
    app = await launchApp(space, { env: publishEnv() });
    await openPart2(app.browser);
    await sleep(500);
    chmodSync(file, 0o000);
    await page(app.browser, 'click', COPY.mark, 'titleBar');
    await waitForText(app.browser, 'No se ha podido leer la parte (II). No se ha marcado como publicada.');
  } finally {
    chmodSync(file, 0o644);
    await app?.close();
    removeSpace(space);
  }
});
