// gdd:publish-1 … publish-6, publish-13, publish-14, publish-15 — Marking a part as published from
// its dialog: the check's summary that blocks nothing, the dialog, the mark in the part's own file,
// and the changes another program makes around it.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { assertSameBytes } from '../support/bytes.mjs';
import { saveClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import {
  COPY,
  OUTSIDE_LINE,
  TODAY,
  clipboard,
  commentsOf,
  decisionLines,
  dialogWords,
  dismissCycleClose,
  frontMatterOf,
  holdPublish,
  makePublishSpace,
  markedBytes,
  openDialogFromTitleBar,
  openPart2,
  panelWords,
  part2Row,
  pressComprobar,
  pressConfirm,
  proseOf,
  publishEnv,
  withLineAtEnd,
} from '../support/publish.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page, showsPhrase } from '../support/ui.mjs';

/** The dialog's line about open comments, or nothing when it says nothing about comments. */
const commentsLine = (words) => words.find((word) => /comentarios? abiertos?/.test(word)) ?? null;

test('publish-1 · the summary counts the open findings by label: "Norma 3", then "Norma 2" once the quotes are fixed by hand and the part is checked again', async () => {
  const space = makePublishSpace();
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    const first = await pressComprobar(browser);
    assert.ok(first.includes(COPY.normThree), `the check panel says "${COPY.normThree}"; it shows: ${first.join(' | ')}`);
    assert.ok((await page(browser, 'find', 'Norma 3', 'sidePanel')).length > 0, 'the end of the check panel shows "Norma 3"');
    assert.equal((await panelWords(browser)).filter((word) => /^Continuidad\b/.test(word)).length, 0, 'the end of the check panel shows no continuity count');
    // R15 of the design review (PropComprobar): no count of what is not open («Voz 0»), and the panel's foot is only its
    // sentence: the one ink action, «Marcar como publicada», is the bar's.
    assert.deepEqual((await panelWords(browser)).filter((word) => /^Voz\b/.test(word)), []);
    assert.ok(showsPhrase(await panelWords(browser), COPY.nothingBlocks), `the end of the check panel says "${COPY.nothingBlocks}"`);
    assert.equal((await page(browser, 'find', COPY.markInPanel, 'sidePanel')).length, 0, `the end of the check panel has no "${COPY.markInPanel}"`);
    assert.ok((await page(browser, 'find', COPY.mark, 'titleBar')).length > 0, `the bar offers "${COPY.mark}"`);

    // The author replaces the straight quotes around "el Faro" with «» by hand, then stops typing.
    await page(browser, 'selectBetween', '"el Faro"', 0, '"el Faro"', 9);
    await page(browser, 'insert', '«el Faro»');
    const typed = await page(browser, 'editor');
    assert.ok(typed.text.includes('«el Faro»'), `the editor shows the quotes replaced by hand; it shows: ${typed.text}`);
    await sleep(2500);

    const second = await pressComprobar(browser);
    assert.ok(second.includes(COPY.normTwo), `after the fix the check panel says "${COPY.normTwo}"; it shows: ${second.join(' | ')}`);
    assert.ok((await page(browser, 'find', 'Norma 2', 'sidePanel')).length > 0, 'the end of the check panel shows "Norma 2"');
    assert.equal((await page(browser, 'find', 'Norma 3', 'sidePanel')).length, 0, 'the end of the check panel no longer shows "Norma 3"');
    assert.equal((await panelWords(browser)).filter((word) => /^Continuidad\b/.test(word)).length, 0, 'the end of the check panel shows no continuity count');
    assert.deepEqual((await panelWords(browser)).filter((word) => /^Voz\b/.test(word)), []);
    assert.ok(showsPhrase(await panelWords(browser), COPY.nothingBlocks), `the end of the check panel still says "${COPY.nothingBlocks}"`);
    assert.equal((await page(browser, 'find', COPY.markInPanel, 'sidePanel')).length, 0, `still no "${COPY.markInPanel}" in the panel`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-2 · confirming with every finding still open marks the part published and leaves the three slips open', async () => {
  const space = makePublishSpace();
  const before = bytes(space, PART_2);
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    const found = await pressComprobar(browser);
    assert.ok(found.includes(COPY.normThree), `the check panel says "${COPY.normThree}"; it shows: ${found.join(' | ')}`);
    // R15 of the design review: the panel has no second ink button; the part is marked from the bar.
    await openDialogFromTitleBar(browser);
    await pressConfirm(browser);
    await dismissCycleClose(browser);

    await eventually(() => frontMatterOf(space), (fields) => fields.status === 'stable', {
      timeout: 10_000,
      message: 'part-2.md saying "status: stable"',
    });
    const fields = frontMatterOf(space);
    assert.equal(fields.status, 'stable', 'the front matter of part-2.md reads "status: stable"');
    assert.equal(fields['x-vivarium-published'], TODAY, `the front matter of part-2.md reads "x-vivarium-published: ${TODAY}"`);
    assertSameBytes(bytes(space, PART_2), markedBytes(before, TODAY), 'part-2.md differs from what it was only in its two front-matter lines');

    const words = await panelWords(browser);
    assert.ok(words.includes(COPY.normThree), `the three norm slips are still open: the check panel says "${COPY.normThree}"; it shows: ${words.join(' | ')}`);
    assert.ok((await page(browser, 'find', 'Norma 3', 'sidePanel')).length > 0, 'the end of the check panel still shows "Norma 3"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-3 · marking part 2 as published on 9 December 2026 changes only its two front-matter lines, shows it as "publicada" and takes the title bar\'s offer away', async () => {
  const space = makePublishSpace();
  const before = snapshot(space);
  const original = bytes(space, PART_2);
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    await openDialogFromTitleBar(browser);
    await pressConfirm(browser);
    await dismissCycleClose(browser);

    await eventually(() => part2Row(browser), (row) => row?.status === 'publicada', {
      timeout: 10_000,
      message: 'the navigator showing part 2 marked "publicada"',
    });
    const fields = frontMatterOf(space);
    assert.equal(fields.status, 'stable', 'the front matter of part-2.md reads "status: stable"');
    assert.equal(fields['x-vivarium-published'], TODAY, `the front matter of part-2.md reads "x-vivarium-published: ${TODAY}"`);
    assertSameBytes(bytes(space, PART_2), markedBytes(original, TODAY), 'every other byte of part-2.md is as it was');
    assert.equal(snapshotDiff(before, snapshot(space)), `changed ${PART_2}`, 'every other file of the space is as it was');
    assert.equal((await page(browser, 'find', COPY.mark, 'titleBar')).length, 0, 'the title bar no longer offers "Marcar como publicada"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-4 · cancelling the dialog changes nothing', async () => {
  const space = makePublishSpace();
  const before = snapshot(space);
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    await openDialogFromTitleBar(browser);
    await page(browser, 'click', COPY.cancel, 'topDialog');
    await eventually(() => page(browser, 'regionExists', 'topDialog'), (open) => open === false, {
      timeout: 5000,
      message: 'the publish dialog closing after "Cancelar"',
    });
    await sleep(2500); // a save after the dialog closed would have landed by now
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'every file of the space is byte for byte as it was');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-5 · with two comments open the dialog says what marking does and that nothing blocks', async () => {
  const space = makePublishSpace({ comments: commentsOf(2) });
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    const words = await openDialogFromTitleBar(browser);
    for (const line of [COPY.title, COPY.body, COPY.comments]) {
      assert.ok(words.includes(line), `the dialog says "${line}"; it shows: ${words.join(' | ')}`);
    }
    assert.ok(words.includes(COPY.reading), `the dialog shows "${COPY.reading}"; it shows: ${words.join(' | ')}`);
    assert.ok(words.includes(COPY.marking), `the dialog shows the box "${COPY.marking}"; it shows: ${words.join(' | ')}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-14 · with every comment resolved the dialog shows the cycle close line and says nothing about comments', async () => {
  const space = makePublishSpace({ comments: commentsOf(0) });
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    const words = await openDialogFromTitleBar(browser);
    assert.ok(words.includes(COPY.title), `the dialog says "${COPY.title}"; it shows: ${words.join(' | ')}`);
    assert.ok(words.includes(COPY.body), `the dialog says "${COPY.body}"; it shows: ${words.join(' | ')}`);
    assert.ok(words.includes(COPY.marking), 'the dialog tells the author what happens when they publish');
    assert.ok(words.includes('Se abre el cierre de ciclo para dejar escrito lo que cambió.'));
    assert.equal(commentsLine(words), null, `the dialog says nothing about comments; it shows: ${words.join(' | ')}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-13 · another program adds a line to part 2 while the dialog is open: the mark goes onto the file as the other program left it', async () => {
  const space = makePublishSpace();
  const before = snapshot(space);
  const original = bytes(space, PART_2);
  const theirs = withLineAtEnd(original, OUTSIDE_LINE);
  const app = await launchApp(space, { env: publishEnv() });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(500);
    await openDialogFromTitleBar(browser);

    writeFileSync(path.join(space, PART_2), theirs);
    await eventually(() => page(browser, 'editor'), (editor) => editor.text?.includes(OUTSIDE_LINE), {
      timeout: 5000,
      message: `the editor showing "${OUTSIDE_LINE}"`,
    });

    await pressConfirm(browser);
    await dismissCycleClose(browser);
    await eventually(() => part2Row(browser), (row) => row?.status === 'publicada', {
      timeout: 10_000,
      message: 'the navigator showing part 2 marked "publicada"',
    });

    const now = bytes(space, PART_2);
    assert.ok(now.toString('utf8').endsWith(`${OUTSIDE_LINE}\n`), `"part-2.md" still ends with the line "${OUTSIDE_LINE}"`);
    assertSameBytes(now, markedBytes(theirs, TODAY), 'every other byte of "part-2.md" is as the other program left it');
    const fields = frontMatterOf(space);
    assert.equal(fields.status, 'stable', 'the front matter reads "status: stable"');
    assert.equal(fields['x-vivarium-published'], TODAY, `the front matter reads "x-vivarium-published: ${TODAY}"`);
    assert.equal(snapshotDiff(before, snapshot(space)), `changed ${PART_2}`, 'every other file of the space is as it was');
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes(OUTSIDE_LINE), `the editor still shows "${OUTSIDE_LINE}"; it shows: ${editor.text}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('publish-15 · another program changes part 2 while its mark is being written: nothing is written and the part does not show as published', async () => {
  const space = makePublishSpace();
  const before = snapshot(space);
  const original = bytes(space, PART_2);
  const theirs = withLineAtEnd(original, OUTSIDE_LINE);
  const hold = holdPublish();
  const app = await launchApp(space, { env: publishEnv({ hold }) });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(500);
    await openDialogFromTitleBar(browser);

    await pressConfirm(browser, {
      hold,
      during: () => writeFileSync(path.join(space, PART_2), theirs),
    });

    await eventually(() => page(browser, 'editor'), (editor) => editor.text?.includes(OUTSIDE_LINE), {
      timeout: 10_000,
      message: `the editor showing "${OUTSIDE_LINE}" after the refused write`,
    });
    await sleep(2000); // a retry of the mark would have landed by now

    assertSameBytes(bytes(space, PART_2), theirs, `"part-2.md" is byte for byte as the other program left it`);
    const fields = frontMatterOf(space);
    assert.equal(fields['x-vivarium-published'], undefined, '"part-2.md" holds no "x-vivarium-published" line');
    assert.equal(fields.status, 'draft', 'the front matter still reads "status: draft"');
    assert.equal(snapshotDiff(before, snapshot(space)), `changed ${PART_2}`, 'every other file of the space is as it was');
    const row = await part2Row(browser);
    assert.notEqual(row?.status, 'publicada', 'the navigator does not show part 2 marked "publicada"');
    assert.ok((await page(browser, 'find', COPY.mark, 'titleBar')).length > 0, 'the title bar still offers "Marcar como publicada"');
  } finally {
    hold.release();
    await app.close();
    hold.dispose();
    removeSpace(space);
  }
});

test('publish-6 · copying from the publish dialog puts the prose on the clipboard as HTML and as text, says so, records the copy and leaves the dialog open', async () => {
  const space = makePublishSpace();
  const before = snapshot(space);
  const original = bytes(space, PART_2);
  let app;
  let restoreClipboard;
  try {
    restoreClipboard = await saveClipboard();
    app = await launchApp(space, { env: publishEnv() });
    const { browser } = app;
    await openPart2(browser);
    await openDialogFromTitleBar(browser);
    await page(browser, 'click', COPY.copy, 'topDialog');

    const notice = await eventually(() => page(browser, 'shownWords', null), (words) => words.some((word) => word.includes(COPY.copied)), {
      timeout: 10_000,
      message: `the notice saying "${COPY.copied}"`,
    });
    assert.ok(notice.some((word) => word.includes(COPY.copied)), `a notice says "${COPY.copied}"`);

    const held = clipboard();
    const prose = proseOf(original);
    assert.equal(held.text, prose, 'the clipboard holds the prose of part 2 as plain text, with no line of its front matter');
    // Publish-6 uses the reviewed copy path from copy-1 and copy-2, including its HTML formatting.
    const paragraphs = await browser.execute((markup) => {
      const doc = new DOMParser().parseFromString(markup, 'text/html');
      return [...doc.body.children].map((element) => [element.tagName, element.textContent]);
    }, held.html);
    assert.deepEqual(paragraphs, prose.trim().split('\n\n').map((paragraph) => ['P', paragraph]), 'the clipboard holds the prose of part 2 as HTML, one paragraph for each');
    assert.equal(held.html.includes('status:'), false, 'the HTML holds no line of the front matter');

    const lines = decisionLines(space);
    assert.equal(lines.length, 1, `the decision log holds exactly one new entry; it holds ${lines.length}`);
    const entry = JSON.parse(lines[0]);
    assert.equal(entry.date, TODAY, `the entry is dated ${TODAY}`);
    assert.equal(entry.kind, 'copy', 'the entry says part 2 was copied');
    assert.equal(entry.branch, PART_2.slice('tidewater/'.length), 'the entry names part 2 of chapter 5');

    assert.ok(await page(browser, 'regionExists', 'topDialog'), 'the publish dialog is still open');
    const after = snapshot(space);
    const outside = Object.keys(after).filter((rel) => !rel.includes('.vivarium'));
    const changed = outside.filter((rel) => before[rel] !== after[rel]);
    assert.deepEqual(changed, [], 'every file outside ".vivarium/" is byte for byte as it was');
  } finally {
    try {
      await app?.close();
    } finally {
      try {
        await restoreClipboard?.();
      } finally {
        removeSpace(space);
      }
    }
  }
});
