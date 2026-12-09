// gdd:writing-10, gdd:writing-11, gdd:writing-12 — When a file changes outside Vivarium, Vivarium
// reloads it and never overwrites the outside change: whenever the other program wrote, however
// little of the file it changed, and whatever the author has or has not looked at.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { Worker } from 'node:worker_threads';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { appendTo, assertSameBytes } from '../support/bytes.mjs';
import { holdSaveOf } from '../support/hold-rename.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, makeSpace, removeSpace, replaceLastParagraph, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, typeAtEnd } from '../support/ui.mjs';

const LAST = 'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.';
const OUTSIDE = 'La marea subía.';
const MINE = 'Theo no dijo nada.';

/** Another program writing a file: in place (truncate and write), or as editors often do, a new file renamed over it. */
function writeAsAnotherProgram(space, rel, content, { atomic = false } = {}) {
  const file = path.join(space, rel);
  if (!atomic) return writeFileSync(file, content);
  const temp = path.join(path.dirname(file), `.${path.basename(file)}.otro-programa~`);
  writeFileSync(temp, content);
  renameSync(temp, file);
}

async function openPart2(browser) {
  await openWork(browser);
  await expandAll(browser);
  return openBranch(browser, 'Parte (II)');
}

/** A copy of the space as it lies now: the folder as a crash at this moment would leave it. */
function crashCopy(space) {
  const dir = path.join(mkdtempSync(path.join(tmpdir(), 'vivarium-crash-')), 'space');
  cpSync(space, dir, { recursive: true });
  return dir;
}

const blocksOf = (shown) => shown.blocks.map((b) => b.text);

test('writing-10 · with nothing unsaved, an outside edit of the last paragraph shows "La marea subía." within 2 seconds and the file keeps what the other program wrote', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const opened = await openPart2(browser);
    assert.equal(blocksOf(opened).at(-1), LAST, 'part 2 opens with its own last paragraph');
    await sleep(2500); // part 2 is open with everything saved
    const before = snapshot(space);

    const theirs = replaceLastParagraph(bytes(space, PART_2), OUTSIDE);
    const wroteAt = Date.now();
    writeAsAnotherProgram(space, PART_2, theirs);
    const shown = await eventually(() => page(browser, 'editor'), (e) => e.exists && blocksOf(e).at(-1) === OUTSIDE, {
      timeout: Math.max(0, wroteAt + 2000 - Date.now()),
      message: 'the editor showing "La marea subía." as the last paragraph within 2 seconds of the outside edit',
    });
    assert.deepEqual(blocksOf(shown).slice(0, -1), blocksOf(opened).slice(0, -1), 'the other paragraphs are still shown as they were');

    await sleep(3000); // a save or an echo of the reload would land by now
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md holds exactly what the other program wrote');
    const diff = snapshotDiff(before, snapshot(space));
    assert.equal(diff, `changed ${PART_2}`, 'nothing but the other program\'s edit changed in the space');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

/**
 * Part 2 open, "Theo no dijo nada." typed at the end of the last paragraph, and before the 2-second
 * pause another program replaces that paragraph with "La marea subía." (a new file renamed over it).
 */
async function conflict(browser, space) {
  await openPart2(browser);
  await sleep(500);
  const original = bytes(space, PART_2);
  const lastKey = await typeAtEnd(browser, -1, ` ${MINE}`, { gap: 30 });
  const theirs = replaceLastParagraph(original, OUTSIDE);
  writeAsAnotherProgram(space, PART_2, theirs, { atomic: true });
  const wroteAfter = Date.now() - lastKey;
  assert.ok(wroteAfter < 1000, `the other program wrote ${wroteAfter} ms after the last key; the check needs it well before the 2-second pause`);
  return { original, theirs, lastKey };
}

/** The question on screen, opened to show both versions when it draws them behind "Ver diferencias". */
async function questionShowingBoth(browser) {
  const words = await eventually(() => page(browser, 'shownWords', 'dialog'), (w) => Array.isArray(w) && w.length > 0, {
    timeout: 5000,
    message: 'Vivarium asking which version of part 2 to keep',
  });
  const both = (w) => w.join(' ').includes(MINE) && w.join(' ').includes(OUTSIDE);
  if (both(words)) return words;
  if ((await page(browser, 'find', 'Ver diferencias', 'dialog')).length) await page(browser, 'click', 'Ver diferencias', 'dialog');
  return eventually(() => page(browser, 'shownWords', null), both, {
    timeout: 3000,
    message: `the question showing both versions, "${MINE}" and "${OUTSIDE}"`,
  });
}

/**
 * The question as it first asks: it shows both versions, the other program's "La marea subía." and the
 * author's "Theo no dijo nada.", with nothing opened by the author first ("Vivarium asks the author
 * which version to keep, showing both"). Nothing here is clicked.
 */
async function questionShowingBothAtOnce(browser) {
  await eventually(() => page(browser, 'regionExists', 'dialog'), Boolean, {
    timeout: 5000,
    interval: 50,
    message: 'Vivarium asking which version of part 2 to keep',
  });
  const both = (words) => words.join(' ').includes(MINE) && words.join(' ').includes(OUTSIDE);
  return eventually(() => page(browser, 'shownWords', null), both, {
    timeout: 1500,
    interval: 50,
    message: `the question showing both versions, "${MINE}" and "${OUTSIDE}", the moment it asks, without the author opening anything`,
  });
}

test('writing-11 · an outside edit while "Theo no dijo nada." is unsaved leaves the file as the other program wrote it and asks which version to keep, showing both', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { theirs, lastKey } = await conflict(browser, space);

    await questionShowingBothAtOnce(browser);
    // The choice as drawn in design/canvas/EstadosEditor.dc.html ("Cambios hechos fuera de Vivarium").
    for (const choice of ['Mantener la mía', 'Seguir con la de fuera']) {
      assert.ok((await page(browser, 'find', choice, 'dialog')).length > 0, `the question offers "${choice}"`);
    }
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes(MINE), `the author's unsaved text stays in the editor; it shows: ${editor.text}`);

    // Past the pause that would have saved it: the outside version is still on disk, the question still open.
    await sleep(Math.max(0, lastKey + 4500 - Date.now()));
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md still holds what the other program wrote');
    assert.ok((await page(browser, 'regionExists', 'dialog')), 'the question is still waiting for the author\'s choice');
    assert.ok((await page(browser, 'editor')).text.includes(MINE), 'the author\'s unsaved text is still in the editor until they choose');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-12 · choosing their own version writes "Theo no dijo nada." over "La marea subía." only after the choice', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { original, theirs, lastKey } = await conflict(browser, space);
    await questionShowingBoth(browser);
    await sleep(Math.max(0, lastKey + 3500 - Date.now()));
    assertSameBytes(bytes(space, PART_2), theirs, 'before the choice, part-2.md holds the other program\'s version');

    await page(browser, 'click', 'Mantener la mía', 'dialog');
    const mine = appendTo(original, LAST, ` ${MINE}`);
    await eventually(() => bytes(space, PART_2), (b) => b.equals(mine), {
      timeout: 4000,
      message: 'part-2.md holding the author\'s version after "Mantener la mía"',
    }).catch(() => assertSameBytes(bytes(space, PART_2), mine, 'part-2.md holds the author\'s version, "Theo no dijo nada." and not "La marea subía."'));
    const saved = bytes(space, PART_2).toString('utf8');
    assert.ok(saved.includes(MINE) && !saved.includes(OUTSIDE), 'part-2.md holds "Theo no dijo nada." and not "La marea subía."');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// While the question is open and the author has looked at the differences, the other program saves again.
// The author must not lose that newer version without ever having seen it: either the question shows it
// before the author chooses, or choosing does not write over it and the question comes back with it.
const NEWER = 'La marea bajaba.';

test('writing-12 · variation: a newer outside version saved after "Ver diferencias" is shown before the author\'s choice replaces it, or is still in part-2.md when the choice is made', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { original, lastKey } = await conflict(browser, space);
    await questionShowingBoth(browser);
    await sleep(Math.max(0, lastKey + 3000 - Date.now()));

    // The other program saves once more, with another last paragraph, while the question is still open.
    const newer = replaceLastParagraph(original, NEWER);
    writeAsAnotherProgram(space, PART_2, newer, { atomic: true });
    await sleep(2500); // time for the outside change to reach the screen, if it is going to
    const shownBeforeChoosing = (await page(browser, 'shownWords', null)).join(' ').includes(NEWER);
    const askedBeforeChoosing = await page(browser, 'regionExists', 'dialog');
    assert.ok(askedBeforeChoosing, 'the question is still waiting for the author\'s choice');

    await page(browser, 'click', 'Mantener la mía', 'dialog');
    await sleep(3000); // a write after the choice would have landed by now
    const onDisk = bytes(space, PART_2).toString('utf8');
    if (shownBeforeChoosing) {
      assert.ok(onDisk.includes(MINE) && !onDisk.includes(NEWER), 'the author saw the newer version in the question and chose theirs: part-2.md holds "Theo no dijo nada."');
    } else {
      assert.ok(onDisk.includes(NEWER), `the question never showed "${NEWER}" and the choice replaced it: part-2.md now holds ${JSON.stringify(onDisk.slice(-160))}`);
      assertSameBytes(bytes(space, PART_2), newer, 'part-2.md is as the other program saved it the second time');
      const words = (await page(browser, 'shownWords', null)).join(' ');
      assert.ok(await page(browser, 'regionExists', 'dialog'), 'the choice left the author with no question about the newer version');
      assert.ok(words.includes(NEWER) && words.includes(MINE), `the question asks again, showing "${MINE}" and "${NEWER}": ${words.slice(0, 300)}`);
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// An outside program saves the same file in the middle of Vivarium's own save. A save that replaces a
// file puts its bytes beside it first, so a new entry shows up in the folder before the file changes:
// the worker of support/inject-on-save.mjs renames the other program's version over part-2.md the
// instant it sees one. Vivarium may keep either version on disk but never the author's over the other
// program's without the author having chosen: whatever it does has to leave "La marea subía." in
// part-2.md, the author's "Theo no dijo nada." in the editor, and the question asked.
test('writing-11 · variation: another program saving part-2.md while Vivarium is saving it leaves what the other program wrote, keeps the unsaved text in the editor and asks which version to keep', async () => {
  const space = makeSpace();
  const staging = mkdtempSync(path.join(tmpdir(), 'vivarium-other-program-'));
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(500);
    const original = bytes(space, PART_2);
    const theirs = replaceLastParagraph(original, OUTSIDE);
    const staged = path.join(staging, 'part-2.md');
    writeFileSync(staged, theirs);

    const lastKey = await typeAtEnd(browser, -1, ` ${MINE}`, { gap: 30 });
    // The save is due 2 seconds after the last key: from then on, any new entry beside the file is it.
    const watch = [path.join(space, CHAPTER_5), path.join(space, path.dirname(CHAPTER_5)), space];
    const worker = new Worker(new URL('../support/inject-on-save.mjs', import.meta.url), {
      workerData: { watch, staged, target: path.join(space, PART_2), notBefore: lastKey + 1500, giveUpAt: lastKey + 9000 },
    });
    const outcome = await new Promise((resolve, reject) => {
      worker.once('message', resolve);
      worker.once('error', reject);
    });
    assert.ok(outcome.injected, 'Vivarium never began a save beside part-2.md, so the check could not play the other program in the middle of it');

    await sleep(Math.max(0, outcome.at + 3500 - Date.now()));
    assertSameBytes(bytes(space, PART_2), theirs, `part-2.md is what the other program wrote: Vivarium replaced it while saving (the other program wrote when ${outcome.entry} appeared)`);
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes(MINE), `the author's unsaved text stays in the editor; it shows: ${editor.text}`);
    assert.ok(await page(browser, 'regionExists', 'dialog'), 'Vivarium asks the author which version to keep');
    const words = (await page(browser, 'shownWords', null)).join(' ');
    assert.ok(words.includes(MINE), `the question or the editor shows "${MINE}": ${words.slice(0, 300)}`);
  } finally {
    await app.close();
    removeSpace(space);
    rmSync(staging, { recursive: true, force: true });
  }
});

// The last look at a file before a save replaces it is not the last moment the other program can write,
// and a save that puts its bytes in part-2.md first and looks at what it displaced afterwards leaves the
// author's bytes over the other program's, if only for an instant, and for good if Vivarium stops in that
// instant. The library of support/hold-rename.c stops the app in front of each call of its save that
// touches "part-2.md", one after the other. The other program saves while the app stands in front of the
// first one, after every look the save could have made; the save then goes on a call at a time, and at each
// stop the folder is read as a crash there would leave it: part-2.md must hold the other program's
// version if present, and that version must still be a file in the folder. Each of those folders is
// then opened again in another app, as after a crash. The outside version must be back at its path,
// whether it was there or only under the name the save moved it to. In the end part-2.md holds
// "La marea subía.", the author's "Theo no dijo nada." is in the editor, and the question is asked.
test('writing-11 · variation: another program replacing part-2.md after Vivarium\'s last look at it and before its save goes on never meets the author\'s text in part-2.md, leaves what the other program wrote, keeps the unsaved text in the editor and asks which version to keep', async () => {
  const space = makeSpace();
  const staging = mkdtempSync(path.join(tmpdir(), 'vivarium-other-program-'));
  const crashes = []; // the folder as each stop would leave it
  const hold = holdSaveOf('part-2.md');
  const app = await launchApp(space, { env: hold.env });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(500);
    const original = bytes(space, PART_2);
    const theirs = replaceLastParagraph(original, OUTSIDE);
    const staged = path.join(staging, 'part-2.md');
    writeFileSync(staged, theirs);

    const lastKey = await typeAtEnd(browser, -1, ` ${MINE}`, { gap: 30 });
    await hold.reached(1, { timeout: Math.max(0, lastKey + 9000 - Date.now()) });
    assertSameBytes(bytes(space, PART_2), original, 'part-2.md is still what it was when Vivarium stopped in front of its first call that touches it');
    const wroteAt = Date.now();
    renameSync(staged, path.join(space, PART_2)); // the other program saves, after the save's last look
    const folder = path.join(space, CHAPTER_5);
    for (let call = 1; ; call += 1) {
      hold.release(call);
      if (!(await hold.reachedWithin(call + 1, 2500))) break;
      // The save stands between two of its calls: a crash here leaves the folder as it is now.
      const inFrontOf = hold.call(call + 1);
      if (existsSync(path.join(space, PART_2))) {
        assertSameBytes(bytes(space, PART_2), theirs, `in front of the save's call (${inFrontOf}), part-2.md holds what the other program wrote`);
      }
      const kept = readdirSync(folder).some((name) => bytes(space, `${CHAPTER_5}/${name}`).equals(theirs));
      assert.ok(kept, `in front of the save's call (${inFrontOf}), no file in the folder holds what the other program wrote: ${readdirSync(folder).join(', ')}`);
      crashes.push({ dir: crashCopy(space), inFrontOf });
    }

    await sleep(Math.max(0, wroteAt + 3500 - Date.now()));
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md is what the other program wrote');
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes(MINE), `the author's unsaved text stays in the editor; it shows: ${editor.text}`);
    assert.ok(await page(browser, 'regionExists', 'dialog'), 'Vivarium asks the author which version to keep');
    const words = (await page(browser, 'shownWords', null)).join(' ');
    assert.ok(words.includes(MINE), `the question or the editor shows "${MINE}": ${words.slice(0, 300)}`);

    // What a crash at each of those moments leaves behind must be whole: opening the work again shows
    // the part and puts back the version the other program wrote when the save had moved it aside.
    for (const crash of crashes) {
      const reopened = await launchApp(crash.dir);
      try {
        await openPart2(reopened.browser);
        assertSameBytes(
          bytes(crash.dir, PART_2),
          theirs,
          `opening the work after a crash in front of the save's call (${crash.inFrontOf}) leaves what the other program wrote at part-2.md`,
        );
      } finally {
        await reopened.close();
        removeSpace(crash.dir);
      }
    }
  } finally {
    hold.releaseAll();
    await app.close();
    hold.dispose();
    removeSpace(space);
    for (const crash of crashes) removeSpace(crash.dir);
    rmSync(staging, { recursive: true, force: true });
  }
});

// The author may choose the very first moment the question is on screen, before anything else has been
// read or opened. A choice is a choice between versions the question has put in front of the author: when it
// has not shown the outside version yet, "Mantener la mía" must not replace it. When it has shown it, the
// author chooses with it in front of them and the choice writes their text.
test('writing-12 · variation: choosing "Mantener la mía" the first moment the question is on screen does not replace an outside version the question has not shown', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { original, theirs } = await conflict(browser, space);
    const first = await eventually(() => page(browser, 'chooseIfNotShown', OUTSIDE, 'Mantener la mía'), (seen) => seen.asked, {
      timeout: 5000,
      interval: 25,
      message: 'Vivarium asking which version of part 2 to keep',
    });
    if (first.shown) {
      assert.ok(await page(browser, 'regionExists', 'dialog'), 'the question that shows the outside version waits for the author\'s choice');
      await page(browser, 'click', 'Mantener la mía', 'dialog');
      const mine = appendTo(original, LAST, ` ${MINE}`);
      await eventually(() => bytes(space, PART_2), (b) => b.equals(mine), {
        timeout: 4000,
        message: 'part-2.md holding the author\'s version after the author chose it with the outside version in front of them',
      });
      return;
    }
    await sleep(3500); // a write after the choice would have landed by now
    assertSameBytes(bytes(space, PART_2), theirs, `the question had not shown "${OUTSIDE}" when the author chose "Mantener la mía" (${first.clicked ? 'clicked' : 'nothing to click'}), and part-2.md no longer holds it`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

/**
 * A paragraph that starts with `start` and takes exactly `size` bytes in UTF-8, made of plain words
 * and ending in one the size makes up: what another program leaves when it rewrites a paragraph of the
 * same length.
 */
function paragraphOfSize(start, size) {
  const words = ['y', 'el', 'faro', 'la', 'sal', 'luz', 'mar'];
  let text = start;
  for (let i = 0; size - Buffer.byteLength(text) > 8; i += 1) text += ` ${words[i % words.length]}`;
  const gap = size - Buffer.byteLength(text);
  assert.ok(gap >= 2, `a paragraph of ${size} bytes starting with "${start}" can be made`);
  return `${text} ${'o'.repeat(gap - 1)}`;
}

// Another program can leave a file with other bytes and still the size and the modification time it
// had: a synchronization that keeps times, a restore of an older revision of the same length. Neither
// the size nor the time says it changed, so the reload has to come from the bytes themselves.
test('writing-10 · variation: an outside edit that keeps the size and the modification time of part-2.md is still reloaded in a clean editor within 2 seconds', async () => {
  const space = makeSpace();
  const staging = mkdtempSync(path.join(tmpdir(), 'vivarium-other-program-'));
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const opened = await openPart2(browser);
    assert.equal(blocksOf(opened).at(-1), LAST, 'part 2 opens with its own last paragraph');
    await sleep(2500); // part 2 is open with everything saved
    const target = path.join(space, PART_2);
    const original = bytes(space, PART_2);
    const rewritten = paragraphOfSize(OUTSIDE, Buffer.byteLength(LAST));
    const theirs = replaceLastParagraph(original, rewritten);
    assert.equal(theirs.length, original.length, 'the other program\'s version takes as many bytes as the one it replaces');

    // The version is prepared aside with the time of the file and then renamed over it, so there is no
    // instant in which the file has the new bytes and another time: from the outside, only the bytes change.
    const staged = path.join(staging, 'part-2.md');
    writeFileSync(staged, theirs);
    execFileSync('touch', ['-r', target, staged]);
    const [was, prepared] = [statSync(target, { bigint: true }), statSync(staged, { bigint: true })];
    assert.equal(prepared.mtimeNs, was.mtimeNs, 'the check could not give the other program\'s version the file\'s modification time');
    assert.equal(prepared.size, was.size, 'the other program\'s version has the size of the file');
    const wroteAt = Date.now();
    renameSync(staged, target);
    const now = statSync(target, { bigint: true });
    assert.deepEqual([now.size, now.mtimeNs], [was.size, was.mtimeNs], 'the size and the modification time of part-2.md are what they were');

    const shown = await eventually(() => page(browser, 'editor'), (e) => e.exists && blocksOf(e).at(-1) === rewritten, {
      timeout: Math.max(0, wroteAt + 2000 - Date.now()),
      message: `the editor showing "${rewritten}" as the last paragraph within 2 seconds of the outside edit`,
    });
    assert.deepEqual(blocksOf(shown).slice(0, -1), blocksOf(opened).slice(0, -1), 'the other paragraphs are still shown as they were');
    await sleep(3000); // a save or an echo of the reload would land by now
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md holds exactly what the other program wrote');
  } finally {
    await app.close();
    removeSpace(space);
    rmSync(staging, { recursive: true, force: true });
  }
});
